//! A browser that comes back after the hash changed. The store in the fixture
//! was written by the 0.3 code itself (hemera bed2f7d, mudra 3969c7a) from the
//! seed `[7; 32]`: three words, two signals in order, one altered after it was
//! signed, one draft, and a signed offer.

#![allow(dead_code, unused_imports)]

#[path = "../src/deal_cfg.rs"]
mod deal_cfg;
#[path = "../src/deals.rs"]
mod deals;
#[path = "../src/document.rs"]
mod document;
#[path = "../src/land.rs"]
mod land;
#[path = "../src/offer.rs"]
mod offer;
#[path = "../src/orders.rs"]
mod orders;
#[path = "../src/pay.rs"]
mod pay;
#[path = "../src/rehash.rs"]
mod rehash;
#[path = "../src/signal.rs"]
mod signal;
#[path = "../src/terms.rs"]
mod terms;
#[path = "../src/wallet.rs"]
mod wallet;

use serde::de::DeserializeOwned;
use document::DocSignature;
use signal::{Signal, Word};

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
    assert!(!document::verify_document(&text, &s));
    assert!(rehash::rename_document(&text, &mut s));
    assert!(document::verify_document(&text, &s));
    assert_eq!((&s.neuron, &s.pubkey_hex, &s.sig_hex, s.ts_ms), (&before.neuron, &before.pubkey_hex, &before.sig_hex, before.ts_ms));

    // another text under the same signature is not taken in
    let mut s = before.clone();
    assert!(!rehash::rename_document(&text.replace("120000", "90000"), &mut s));
    assert_eq!(s, before);
}

#[test]
fn a_store_that_cannot_be_read_is_left_alone() {
    let (words, signals) = (store()["words"].to_string(), store()["signals"].to_string());
    let moved = |w: Option<&str>, s: Option<&str>| rehash::moved_store(w, s, &key());
    assert!(moved(Some(&words), Some(&signals)).is_some());
    // cut in the middle, or of another shape: neither record is written
    assert!(moved(Some(&words), Some(&signals[..signals.len() / 2])).is_none());
    assert!(moved(Some(&words), Some("{}")).is_none());
    assert!(moved(Some("not json"), Some(&signals)).is_none());
    // absent is not unreadable: a browser with words alone moves them
    let (w, s) = moved(Some(&words), None).unwrap();
    assert_ne!(w, words);
    assert_eq!(s, "[]");
    assert!(moved(None, None).is_none());
}

#[test]
fn a_deal_signed_under_the_old_address_is_not_asked_to_be_signed_again() {
    let (text, sig): (String, DocSignature) = (take("offer_text"), take("offer_sig"));
    let cfg = deal_cfg::DealCfg { offer_text: Some(text.clone()), offer_sig: Some(sig), ..Default::default() };
    let mut all = std::collections::HashMap::from([("sinwood-8".to_string(), cfg), ("empty".to_string(), Default::default())]);
    assert!(deal_cfg::rename_offers(&mut all));
    assert!(!deal_cfg::rename_offers(&mut all));

    // the page builds the offer anew and compares it with the text signed
    let cfg = &all["sinwood-8"];
    let offer = |neuron: String| offer::Offer {
        plot_id: "sinwood-8".into(),
        plot_name: "Sinwood 8".into(),
        price_usd: 120_000.0,
        form: pay::Form::Index,
        premium_pct: 30,
        party: "person".into(),
        origin: "abroad".into(),
        cx_level: Some(1.5),
        neuron,
        ts_ms: 1_767_225_600_000.0,
    };
    let mine = key().bech32;
    assert_eq!(offer(document::signer(cfg.offer_sig.as_ref(), &mine)).canonical(), text);
    assert!(document::verify_document(&text, cfg.offer_sig.as_ref().unwrap()));
    assert_ne!(offer(mine.clone()).canonical(), text);
    assert_eq!(document::signer(None, &mine), mine);
}
