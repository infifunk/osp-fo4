//! The builders against the game's own records: each record of a kind
//! that a view reads is written again from the view and compared with
//! its stored subrecords. Equal bytes show that the reading covers every
//! field the builder writes; a record the view refuses holds subrecords
//! the builder does not write and is counted by the error code.
use crate::talk::{Achr, Dial, Dlbr, Info, Npc, Vtyp};
use crate::views::{tag_text, Acti, Cell, Glob, Kywd, Refr};
use fo4_core::{Budget, Result};
use fo4_plugin::actor::Context;
use fo4_plugin::quest::Quest;
use fo4_plugin::scen::Scene;
use fo4_plugin::typed::Store;
use fo4_plugin::vmad::Vmad;
use fo4_plugin::writer::{owned_subrecords, OwnedSubrecord};
use fo4_plugin::{Record, LOCALIZED};
use serde::Serialize;
use std::collections::BTreeMap;

/// The kinds rebuilt, in this order.
pub const KINDS: [[u8; 4]; 13] = [
    *b"GLOB", *b"KYWD", *b"ACTI", *b"CELL", *b"REFR", *b"QUST", *b"VTYP", *b"DLBR", *b"DIAL",
    *b"INFO", *b"SCEN", *b"NPC_", *b"ACHR",
];

#[derive(Debug, Default, Serialize)]
pub struct KindResult {
    pub kind: String,
    /// Records of the kind looked at (at most the cap given).
    pub records: u64,
    /// Read by the view.
    pub in_view: u64,
    /// Written again equal to the stored subrecords.
    pub equal: u64,
    /// Written again different (the first ten object ids in hex are kept
    /// for a local look; never commit them).
    pub differ: u64,
    pub differ_first: Vec<String>,
    /// VMAD subrecords read and written again equal, and different.
    pub vmad_equal: u64,
    pub vmad_differ: u64,
    /// Refused by the view, by error code.
    pub outside: BTreeMap<String, u64>,
}

fn vmad_again(d: &[u8], sig: [u8; 4], b: &Budget) -> Option<Vec<u8>> {
    let v = Vmad::read(d, sig, "vmad", 0, b).ok()?;
    v.encode(sig).ok()
}

/// One record written again from its view: `None` when the view
/// refuses it (with the code), else whether the bytes are equal.
fn again(
    rec: &Record,
    ctx: Context<'_>,
    localized: bool,
    b: &Budget,
    k: &mut KindResult,
) -> std::result::Result<bool, String> {
    let code = |e: fo4_core::Error| e.code;
    let mut vm = |d: &Option<Vec<u8>>, sig: [u8; 4]| {
        if let Some(d) = d {
            if vmad_again(d, sig, b).as_deref() == Some(d) {
                k.vmad_equal += 1;
            } else {
                k.vmad_differ += 1;
            }
        }
    };
    let out: Vec<OwnedSubrecord> = match &rec.signature {
        b"GLOB" => Glob::read(rec).and_then(|v| v.encode()).map_err(code)?,
        b"KYWD" => Kywd::read(rec).and_then(|v| v.encode()).map_err(code)?,
        b"ACTI" => {
            let v = Acti::read(rec, localized).map_err(code)?;
            vm(&v.vmad, *b"ACTI");
            v.encode(localized).map_err(code)?
        }
        b"CELL" => Cell::read(rec, localized)
            .and_then(|v| v.encode(localized))
            .map_err(code)?,
        b"REFR" => {
            let v = Refr::read(rec).map_err(code)?;
            vm(&v.vmad, *b"REFR");
            v.encode().map_err(code)?
        }
        b"QUST" => {
            let q = Quest::read(rec, ctx, b).map_err(code)?;
            let stored = q.vmad.map(|i| rec.data(&rec.subrecords[i]).to_vec());
            vm(&stored, *b"QUST");
            // The quest written again around its VMAD written again.
            let vb = match &stored {
                Some(d) => Some(
                    vmad_again(d, *b"QUST", b).ok_or_else(|| "VmadNotWrittenAgain".to_string())?,
                ),
                None => None,
            };
            q.encode(vb.as_deref(), localized).map_err(code)?
        }
        b"VTYP" => Vtyp::read(rec).and_then(|v| v.encode()).map_err(code)?,
        b"DLBR" => Dlbr::read(rec).and_then(|v| v.encode()).map_err(code)?,
        b"DIAL" => Dial::read(rec, localized)
            .and_then(|v| v.encode(localized))
            .map_err(code)?,
        b"INFO" => {
            let v = Info::read(rec, localized).map_err(code)?;
            vm(&v.vmad, *b"INFO");
            v.encode(localized).map_err(code)?
        }
        b"SCEN" => {
            let s = Scene::read(rec, ctx, b).map_err(code)?;
            let stored = s.vmad.map(|i| rec.data(&rec.subrecords[i]).to_vec());
            vm(&stored, *b"SCEN");
            let vb = match &stored {
                Some(d) => Some(
                    vmad_again(d, *b"SCEN", b).ok_or_else(|| "VmadNotWrittenAgain".to_string())?,
                ),
                None => None,
            };
            s.encode(vb.as_deref()).map_err(code)?
        }
        b"NPC_" => Npc::read(rec, localized)
            .and_then(|v| v.encode(localized))
            .map_err(code)?,
        b"ACHR" => {
            let v = Achr::read(rec).map_err(code)?;
            vm(&v.vmad, *b"ACHR");
            v.encode().map_err(code)?
        }
        other => return Err(format!("no view for {}", tag_text(other))),
    };
    Ok(out == owned_subrecords(rec))
}

/// Every record of `plugin` of the [`KINDS`] (at most `cap` a kind)
/// written again from its view.
pub fn rebuild(store: &Store, plugin: usize, cap: Option<u64>) -> Result<Vec<KindResult>> {
    let order = store.order();
    let localized = order.headers()[plugin].flags & LOCALIZED != 0;
    let mut out = Vec::new();
    for kind in KINDS {
        let mut k = KindResult {
            kind: tag_text(&kind),
            ..Default::default()
        };
        let keys: Vec<_> = store
            .winners()
            .filter(|w| w.plugin == plugin && w.signature == kind && !w.deleted)
            .map(|w| store.overrides().form_key(w.key, order))
            .take(cap.unwrap_or(u64::MAX) as usize)
            .collect();
        let mut reads = store.reads();
        for key in &keys {
            let b = Budget::new(store.limits.max_memory);
            let Some((rec, p)) = reads.raw_with_plugin(key, &b)? else {
                continue;
            };
            k.records += 1;
            match again(&rec, Context { order, plugin: p }, localized, &b, &mut k) {
                Ok(true) => {
                    k.in_view += 1;
                    k.equal += 1;
                }
                Ok(false) => {
                    k.in_view += 1;
                    k.differ += 1;
                    if k.differ_first.len() < 10 {
                        k.differ_first.push(format!("{:06X}", key.object_id));
                    }
                }
                Err(c) => *k.outside.entry(c).or_default() += 1,
            }
        }
        reads.end()?;
        out.push(k);
    }
    Ok(out)
}
