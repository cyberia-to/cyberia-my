//! A browser that comes back after the hash changed. The store in the fixture
//! was written by the 0.3 code itself (hemera bed2f7d, mudra 3969c7a) from the
//! seed `[7; 32]`: three words, two signals in order, one altered after it was
//! signed, one draft, and a signed offer.

#![allow(dead_code)]

#[path = "../src/rehash.rs"]
mod rehash;
#[path = "../src/signal.rs"]
mod signal;

use serde::de::DeserializeOwned;
use signal::{DocSignature, Signal, Word};

fn store() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/browser-store-hemera-0-3.json")).unwrap()
}

fn take<T: DeserializeOwned>(name: &str) -> T {
    serde_json::from_value(store()[name].clone()).unwrap()
}

fn key() -> mudra::domain::DomainKey {
    mudra::domain::DomainKey::derive(&[7; 32], signal::DOMAIN, signal::HRP).unwrap()
}

#[test]
fn the_records_of_an_old_browser_stand_under_its_new_neuron() {
    let (mut words, mut signals): (Vec<Word>, Vec<Signal>) = (take("words"), take("signals"));
    let old_neuron: String = take("neuron");
    let old_words = words.clone();
    assert!(signal::verify_stored_signal(&signals[0]).is_err());

    assert!(rehash::rehash(&mut words, &mut signals, &key()));

    // the words: same forms, particles of today, owned by the new neuron
    for (w, before) in words.iter().zip(&old_words) {
        assert_eq!(w.particle, signal::word_particle(&w.kind, &w.name));
        assert_ne!(w.particle, before.particle);
        assert_eq!((&w.kind, &w.name, &w.note), (&before.kind, &before.name, &before.note));
    }
    assert_eq!(words[0].owner, "", "a word of the system has no owner");
    assert_eq!(words[1].owner, key().bech32);
    assert_ne!(key().bech32, old_neuron);

    // the signal still says: you works_on cyber-valley, and it verifies
    let link = &signals[0].links[0];
    assert_eq!([&link.from, &link.rel, &link.to], [&words[1].particle, &words[0].particle, &words[2].particle]);
    assert_eq!((signals[0].id.as_str(), signals[0].note.as_str(), link.note.as_str()), ("sg-1", "boot", "boot"));
    signal::verify_stored_signal(&signals[0]).unwrap();

    // a particle no word holds stays as written; the signal around it stands
    assert_eq!(signals[1].links[0].to, "ab".repeat(32));
    signal::verify_stored_signal(&signals[1]).unwrap();

    // the draft follows its words
    assert_eq!(signals[3].links[0].to, words[2].particle);
    assert_eq!((signals[3].neuron.as_str(), signals[3].state.as_str()), (key().bech32.as_str(), "draft"));
}

#[test]
fn an_altered_signal_is_not_signed_for() {
    let (mut words, mut signals): (Vec<Word>, Vec<Signal>) = (take("words"), take("signals"));
    let before = signals[2].clone();
    rehash::rehash(&mut words, &mut signals, &key());
    assert_eq!(signals[2], before);
    assert!(signal::verify_stored_signal(&signals[2]).is_err());
}

#[test]
fn the_move_is_made_once_and_finishes_if_it_was_cut() {
    let (mut words, mut signals): (Vec<Word>, Vec<Signal>) = (take("words"), take("signals"));
    rehash::rehash(&mut words, &mut signals, &key());
    let done = (words.clone(), signals.clone());
    assert!(!rehash::rehash(&mut words, &mut signals, &key()));
    assert_eq!((&words, &signals), (&done.0, &done.1));

    // the page was closed after the signals were written and before the words
    let mut words: Vec<Word> = take("words");
    assert!(rehash::rehash(&mut words, &mut signals, &key()));
    assert_eq!((words, signals), done);
}

#[test]
fn a_signed_offer_keeps_its_signature() {
    let (text, before): (String, DocSignature) = (take("offer_text"), take("offer_sig"));
    let mut s = before.clone();
    assert!(!signal::verify_document(&text, &s));
    assert!(rehash::rename_document(&text, &mut s));
    assert!(signal::verify_document(&text, &s));
    assert_eq!((&s.neuron, &s.pubkey_hex, &s.sig_hex, s.ts_ms), (&before.neuron, &before.pubkey_hex, &before.sig_hex, before.ts_ms));

    // another text under the same signature is not taken in
    let mut s = before.clone();
    assert!(!rehash::rename_document(&text.replace("120000", "90000"), &mut s));
    assert_eq!(s, before);
}
