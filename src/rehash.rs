//! The browser's records move to the hash of today.
//!
//! hemera 0.4 (the owner, 2026-12-21 and 2026-12-31) gives every word another
//! particle and every seed another key. The seed stays, so this browser can
//! bring its own records over: words take their new particles, links follow
//! them, and the signals this browser signed are signed again by its new
//! neuron. A record is judged by itself — its particle is today's or it is
//! not — so the move needs no flag, and running it twice changes nothing.
//!
//! What is left as it was: a signal whose old signature does not stand under
//! its links, and a particle no word here holds. A signed offer is a paper a
//! person put a name to: it keeps the neuron, the key and the signature it was
//! signed with, and only its particle, the name of the text, is made again.

use crate::signal::{
    canonical_body, domain_key, has_seed, load_signals, load_words, save_signals, save_words,
    sign_body, signature_stands, text_particle, word_particle, DocSignature, Signal, Word,
};
use std::collections::HashMap;

/// Run before any page reads the store.
pub fn run() {
    if !has_seed() {
        return;
    }
    let (mut words, mut signals) = (load_words(), load_signals());
    if rehash(&mut words, &mut signals, &domain_key()) {
        // signals first: were the page closed between the two, the words would
        // still hold the old particles and the next visit would finish the move
        save_signals(&signals);
        save_words(&words);
    }
}

/// True when something moved.
pub fn rehash(
    words: &mut [Word],
    signals: &mut [Signal],
    key: &mudra::domain::DomainKey,
) -> bool {
    let mut moved: HashMap<String, String> = HashMap::new();
    for w in words.iter_mut() {
        let now = word_particle(&w.kind, &w.name);
        if w.particle != now {
            moved.insert(std::mem::replace(&mut w.particle, now.clone()), now);
            if !w.owner.is_empty() {
                w.owner = key.bech32.clone();
            }
        }
    }
    let mut changed = !moved.is_empty();
    for s in signals.iter_mut() {
        let body = canonical_body(&s.links);
        let committed = s.state == "committed";
        let current = s.neuron == key.bech32 && (!committed || s.body_particle == text_particle(&body));
        if current || (committed && !signature_stands(&s.neuron, &s.pubkey_hex, &s.sig_hex, &body)) {
            continue;
        }
        for l in s.links.iter_mut() {
            for end in [&mut l.from, &mut l.rel, &mut l.to] {
                if let Some(now) = moved.get(end.as_str()) {
                    *end = now.clone();
                }
            }
        }
        if committed {
            sign_body(s, key);
        } else {
            s.neuron = key.bech32.clone();
        }
        changed = true;
    }
    changed
}

/// Name a signed text by the hash of today, if the signature stands under it.
pub fn rename_document(text: &str, s: &mut DocSignature) -> bool {
    let now = text_particle(text);
    if s.particle == now || !signature_stands(&s.neuron, &s.pubkey_hex, &s.sig_hex, text) {
        return false;
    }
    s.particle = now;
    true
}
