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
//!
//! These are the only copies a person has, so the move is careful with them:
//! a store it cannot read is left alone, and the store as it was is kept under
//! its own keys before the first write.

use crate::document::{signature_stands, text_particle, DocSignature};
use crate::signal::{
    canonical_body, domain_key, has_seed, ls_get, ls_set, sign_body, word_particle, Signal, Word,
    SIGNALS_KEY, WORDS_KEY,
};
use serde::de::DeserializeOwned;
use std::collections::HashMap;

/// Where the store as hemera 0.3 left it is kept: the key it had, and this.
pub const KEPT: &str = "_hemera_0_3";

/// Run before any page reads the store.
pub fn run() {
    if !has_seed() {
        return;
    }
    let (words, signals) = (ls_get(WORDS_KEY), ls_get(SIGNALS_KEY));
    let Some(moved) = moved_store(words.as_deref(), signals.as_deref(), &domain_key()) else {
        return;
    };
    if !keep(WORDS_KEY, words.as_deref()) || !keep(SIGNALS_KEY, signals.as_deref()) {
        return; // no room for the copy: nothing is moved without a way back
    }
    // signals first: were the page closed between the two, the words would
    // still hold the old particles and the next visit would finish the move
    if signals.is_some() {
        ls_set(SIGNALS_KEY, &moved.1);
    }
    if words.is_some() {
        ls_set(WORDS_KEY, &moved.0);
    }
}

/// Copy a raw record aside, once: the first copy is the original.
fn keep(key: &str, raw: Option<&str>) -> bool {
    let Some(raw) = raw else { return true };
    let aside = format!("{key}{KEPT}");
    if ls_get(&aside).is_none() {
        ls_set(&aside, raw);
    }
    ls_get(&aside).is_some()
}

/// The words and the signals as they are to be stored, from the raw records.
/// None when nothing has to move, and when a record is there but unreadable:
/// it must not be taken for an empty one and written over.
pub fn moved_store(
    words: Option<&str>,
    signals: Option<&str>,
    key: &mudra::domain::DomainKey,
) -> Option<(String, String)> {
    fn read<T: DeserializeOwned>(raw: Option<&str>) -> Option<Vec<T>> {
        raw.map_or(Some(Vec::new()), |raw| serde_json::from_str(raw).ok())
    }
    let (mut words, mut signals): (Vec<Word>, Vec<Signal>) = (read(words)?, read(signals)?);
    if !rehash(&mut words, &mut signals, key) {
        return None;
    }
    Some((serde_json::to_string(&words).ok()?, serde_json::to_string(&signals).ok()?))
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
