//! What this browser knows about the deal on a flat.

use crate::document::DocSignature;
use crate::pay::Form;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const CFG_KEY: &str = "cyberia.dealcfg.v1";

/// The Holder's choices and own acts on one flat's deal — this browser only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DealCfg {
    pub form: Form,
    pub pct: u32,
    /// `person` | `company`
    pub party: String,
    /// `id` (Indonesia) | `abroad`
    pub origin: String,
    /// `bank` | `eth`
    pub rail: String,
    /// `person` (at the notary's table) | `proxy` (by power of attorney)
    pub notary: String,
    #[serde(default)]
    pub requested_ms: Option<f64>,
    #[serde(default)]
    pub dd_read_ms: Option<f64>,
    #[serde(default)]
    pub notary_asked_ms: Option<f64>,
    /// the offer as it was signed, and the signature under it
    #[serde(default)]
    pub offer_text: Option<String>,
    #[serde(default)]
    pub offer_sig: Option<DocSignature>,
    /// the moment the offer was made and the index fix read then, frozen
    /// when it was signed — the text under the signature must not move
    #[serde(default)]
    pub offer_ts_ms: Option<f64>,
    #[serde(default)]
    pub offer_cx: Option<f64>,
}

impl Default for DealCfg {
    fn default() -> Self {
        DealCfg {
            form: Form::Upfront,
            pct: 30,
            party: "person".into(),
            origin: "abroad".into(),
            rail: "bank".into(),
            notary: "person".into(),
            requested_ms: None,
            dd_read_ms: None,
            notary_asked_ms: None,
            offer_text: None,
            offer_sig: None,
            offer_ts_ms: None,
            offer_cx: None,
        }
    }
}

impl DealCfg {
    pub fn share(&self) -> u32 {
        if self.form == Form::Upfront { 100 } else { self.pct }
    }
}

fn load_cfgs() -> HashMap<String, DealCfg> {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|ls| ls.get_item(CFG_KEY).ok().flatten())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn load_cfg(id: &str) -> DealCfg {
    load_cfgs().remove(id).unwrap_or_default()
}

/// The offers signed in this browser before the hash changed keep their
/// signature and take the particle of today (`rehash.rs`).
pub fn rename_signed_offers() {
    let mut all = load_cfgs();
    if rename_offers(&mut all) {
        save_cfgs(&all);
    }
}

pub fn rename_offers(all: &mut HashMap<String, DealCfg>) -> bool {
    let mut moved = false;
    for cfg in all.values_mut() {
        if let (Some(text), Some(sig)) = (&cfg.offer_text, &mut cfg.offer_sig) {
            moved |= crate::rehash::rename_document(text, sig);
        }
    }
    moved
}

pub fn save_cfg(id: &str, cfg: &DealCfg) {
    let mut all = load_cfgs();
    all.insert(id.to_string(), cfg.clone());
    save_cfgs(&all);
}

fn save_cfgs(all: &HashMap<String, DealCfg>) {
    if let Some(ls) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        if let Ok(s) = serde_json::to_string(all) {
            let _ = ls.set_item(CFG_KEY, &s);
        }
    }
}

/// Carry the share the buyer picked on the flat page into their deal. It is
/// their own choice until the request is sent or the offer signed; after
/// that the figures the valley holds and the signature covers stand.
pub fn set_share(id: &str, share: u32) {
    let mut cfg = load_cfg(id);
    if cfg.requested_ms.is_some() || cfg.offer_sig.is_some() {
        return;
    }
    if share >= 100 {
        cfg.form = Form::Upfront;
    } else {
        cfg.form = Form::Index;
        cfg.pct = share.clamp(10, 90);
    }
    save_cfg(id, &cfg);
}

/// Has this browser started a deal on the flat?
pub fn deal_started(id: &str) -> bool {
    load_cfgs().get(id).map(|c| c.requested_ms.is_some()).unwrap_or(false)
}
