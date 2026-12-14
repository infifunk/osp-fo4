//! Checks of a test plugin that need no game: the structure an error
//! check of a record editor looks at (sizes, group nesting, labels,
//! FormID ranges, the master list, the record count), the read-back of
//! every record by a typed view with every FormID resolved, and the byte
//! round trip of every record. `docs/test-plugin.md` lists them.
use crate::plugin::{interior_block, kind, FIRST_OBJECT_ID, PERSISTENT, TOP_ORDER};
use crate::talk::{Achr, Dial, Dlbr, Info, Npc, Vtyp};
use crate::views::{tag_text, Acti, Cell, Glob, Kywd, Refr};
use fo4_core::{Budget, Limits, Result, SliceSource};
use fo4_plugin::actor::Context;
use fo4_plugin::condition::{flag, Ctda};
use fo4_plugin::quest::{AliasValue, Quest};
use fo4_plugin::scen::Scene;
use fo4_plugin::typed::Store;
use fo4_plugin::vmad::{PropertyValue, Script, Vmad};
use fo4_plugin::writer::{self, owned_subrecords};
use fo4_plugin::{scan_bounded, Header, Record, COMPRESSED, LOCALIZED, MASTER};
use std::collections::{BTreeMap, BTreeSet};

/// What a check found: `passed` names each check that ran clean (with
/// counts), `errors` each failure, `unchecked` what could not be checked
/// (master records without the masters mounted).
#[derive(Debug, Default)]
pub struct Report {
    pub passed: Vec<String>,
    pub errors: Vec<String>,
    pub unchecked: Vec<String>,
    pub notes: Vec<String>,
}
impl Report {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }
    fn check(&mut self, name: &str, errors: Vec<String>, count: usize) {
        if errors.is_empty() {
            self.passed.push(format!("{name}: {count} checked"));
        } else {
            self.errors
                .extend(errors.into_iter().map(|e| format!("{name}: {e}")));
        }
    }
    /// The report as text, one line a finding.
    pub fn text(&self) -> String {
        let mut s = String::new();
        for (head, lines) in [
            ("passed", &self.passed),
            ("error", &self.errors),
            ("unchecked", &self.unchecked),
            ("note", &self.notes),
        ] {
            for l in lines {
                s.push_str(head);
                s.push('\t');
                s.push_str(l);
                s.push('\n');
            }
        }
        s
    }
}

/// A group or record found walking the bytes.
#[derive(Debug, Clone)]
pub enum Item {
    Group {
        offset: usize,
        label: [u8; 4],
        kind: u32,
        children: Vec<Item>,
    },
    Record {
        offset: usize,
        signature: [u8; 4],
        flags: u32,
        form_id: u32,
    },
}

/// Walks `bytes[start..end]` by the sizes stored: every group of at
/// least 24 bytes and inside its parent, every record inside its group.
fn walk(bytes: &[u8], start: usize, end: usize, depth: usize, e: &mut Vec<String>) -> Vec<Item> {
    let mut out = Vec::new();
    let mut o = start;
    while o < end {
        if end - o < 24 {
            e.push(format!(
                "at {o}: {} bytes left, a 24-byte header needed",
                end - o
            ));
            break;
        }
        let sig: [u8; 4] = bytes[o..o + 4].try_into().unwrap();
        let w = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let size = w(o + 4) as usize;
        if sig == *b"GRUP" {
            if size < 24 || size > end - o {
                e.push(format!(
                    "group at {o}: size {size} outside 24..={}",
                    end - o
                ));
                break;
            }
            if depth > 8 {
                e.push(format!("group at {o}: nested deeper than 8"));
                break;
            }
            let children = walk(bytes, o + 24, o + size, depth + 1, e);
            out.push(Item::Group {
                offset: o,
                label: bytes[o + 8..o + 12].try_into().unwrap(),
                kind: w(o + 12),
                children,
            });
            o += size;
        } else {
            if size > end - o - 24 {
                e.push(format!(
                    "record {} at {o}: size {size} past its group's end",
                    tag_text(&sig)
                ));
                break;
            }
            out.push(Item::Record {
                offset: o,
                signature: sig,
                flags: w(o + 8),
                form_id: w(o + 12),
            });
            o += 24 + size;
        }
    }
    out
}

fn count(items: &[Item]) -> (usize, usize) {
    items.iter().fold((0, 0), |(g, r), i| match i {
        Item::Group { children, .. } => {
            let (a, b) = count(children);
            (g + 1 + a, r + b)
        }
        Item::Record { .. } => (g, r + 1),
    })
}

fn records<'a>(items: &'a [Item], out: &mut Vec<&'a Item>) {
    for i in items {
        match i {
            Item::Group { children, .. } => records(children, out),
            r => out.push(r),
        }
    }
}

/// Whether a group may be empty: never, in what the builder writes.
fn group_errors(items: &[Item], e: &mut Vec<String>) {
    for i in items {
        if let Item::Group {
            offset, children, ..
        } = i
        {
            if children.is_empty() {
                e.push(format!("group at {offset}: empty"));
            }
            group_errors(children, e);
        }
    }
}

/// The structural checks, on the bytes alone. `order` is the top group
/// order to hold to (a master's, when one is read; else [`TOP_ORDER`]).
pub fn structure(
    name: &str,
    bytes: &[u8],
    order: Option<&[[u8; 4]]>,
    r: &mut Report,
) -> Option<(Header, Vec<Item>)> {
    let l = Limits::default();
    let b = Budget::new(l.max_memory);
    let src = SliceSource { name, bytes };
    let h = match Header::read(name, &src, &l, &b) {
        Ok(h) => h,
        Err(e) => {
            r.errors.push(format!("header: {e:?}"));
            return None;
        }
    };
    let mut e = Vec::new();
    if h.flags & !MASTER != 0 {
        e.push(format!(
            "header flags {:#x}: only the master flag is written (texts are inline, not localized)",
            h.flags
        ));
    }
    if h.masters.is_empty() {
        e.push("no master".into());
    }
    if h.master_data.iter().any(|d| *d != [0; 8]) {
        e.push("a master's DATA is not zero".into());
    }
    r.check(
        "header (flags, HEDR version, masters)",
        e,
        1 + h.masters.len(),
    );

    let mut e = Vec::new();
    let items = walk(bytes, h.end as usize, bytes.len(), 0, &mut e);
    r.check(
        "sizes (groups and records inside their parents), bytes",
        e,
        bytes.len(),
    );
    // The reader's own scan: every record's subrecords and compression.
    let scan = scan_bounded(&src, &h, &l, &b, |_, _, _| Ok(()));
    match scan {
        Ok(s) => r.check(
            "subrecords read by the plugin reader",
            if s.count_matches {
                Vec::new()
            } else {
                vec![format!(
                    "HEDR declares {} groups and records, the file holds {}",
                    h.declared_records,
                    s.groups + s.records
                )]
            },
            s.records as usize,
        ),
        Err(err) => r.errors.push(format!("plugin reader scan: {err:?}")),
    }
    let (groups, recs) = count(&items);
    r.check(
        "record count (HEDR = groups + records)",
        if h.declared_records as usize == groups + recs {
            Vec::new()
        } else {
            vec![format!("HEDR {} for {}", h.declared_records, groups + recs)]
        },
        groups + recs,
    );
    let mut e = Vec::new();
    group_errors(&items, &mut e);
    r.check("no empty group", e, groups);

    // Top groups.
    let order = order.unwrap_or(&TOP_ORDER);
    let mut e = Vec::new();
    let mut last = None;
    let mut seen = BTreeSet::new();
    for i in &items {
        match i {
            Item::Group {
                offset,
                label,
                kind: k,
                children,
            } if *k == kind::TOP => {
                if !seen.insert(*label) {
                    e.push(format!("top group {} twice", tag_text(label)));
                }
                match order.iter().position(|x| x == label) {
                    None => e.push(format!("top group {} of no known place", tag_text(label))),
                    Some(p) => {
                        if last.is_some_and(|l| p < l) {
                            e.push(format!(
                                "top group {} at {offset} out of order",
                                tag_text(label)
                            ));
                        }
                        last = Some(p);
                    }
                }
                if label == b"QUST" {
                    quest_children_errors(children, &mut e);
                } else if label != b"CELL" {
                    for c in children {
                        match c {
                            Item::Record {
                                signature, offset, ..
                            } if signature != label => e.push(format!(
                                "record {} at {offset} in top group {}",
                                tag_text(signature),
                                tag_text(label)
                            )),
                            Item::Group { offset, .. } => e.push(format!(
                                "group at {offset} inside top group {}",
                                tag_text(label)
                            )),
                            _ => {}
                        }
                    }
                }
            }
            Item::Group {
                offset, kind: k, ..
            } => e.push(format!("group of kind {k} at {offset} at the top level")),
            Item::Record { offset, .. } => {
                e.push(format!("record at {offset} outside every group"))
            }
        }
    }
    r.check(
        "top groups (kind 0, label, order, contents)",
        e,
        items.len(),
    );

    // Interior cells.
    let mut e = Vec::new();
    let mut n = 0;
    for i in &items {
        let Item::Group {
            label: l0,
            kind: kind::TOP,
            children,
            ..
        } = i
        else {
            continue;
        };
        if l0 != b"CELL" {
            continue;
        }
        for blk in children {
            let Item::Group {
                label: bl,
                kind: kind::INTERIOR_BLOCK,
                children: subs,
                offset,
            } = blk
            else {
                e.push("a CELL top group child that is not an interior block group".into());
                continue;
            };
            let _ = offset;
            for sb in subs {
                let Item::Group {
                    label: sl,
                    kind: kind::INTERIOR_SUB_BLOCK,
                    children: cells,
                    ..
                } = sb
                else {
                    e.push("an interior block child that is not a sub-block group".into());
                    continue;
                };
                let mut prev: Option<u32> = None;
                for c in cells {
                    match c {
                        Item::Record {
                            signature: [b'C', b'E', b'L', b'L'],
                            form_id,
                            offset,
                            ..
                        } => {
                            n += 1;
                            let (want_b, want_s) = interior_block(*form_id);
                            if i32::from_le_bytes(*bl) != want_b
                                || i32::from_le_bytes(*sl) != want_s
                            {
                                e.push(format!(
                                    "cell at {offset}: block {} sub-block {}, its id gives {want_b} and {want_s}",
                                    i32::from_le_bytes(*bl),
                                    i32::from_le_bytes(*sl)
                                ));
                            }
                            prev = Some(*form_id);
                        }
                        Item::Group {
                            label,
                            kind: kind::CELL_CHILDREN,
                            children,
                            offset,
                        } => {
                            if prev.take() != Some(u32::from_le_bytes(*label)) {
                                e.push(format!(
                                    "children group at {offset} does not follow the cell it names"
                                ));
                            }
                            let mut kinds = Vec::new();
                            for g in children {
                                let Item::Group {
                                    label: gl,
                                    kind: gk,
                                    children: refs,
                                    offset,
                                } = g
                                else {
                                    e.push(format!(
                                        "a record directly in children group at {offset}"
                                    ));
                                    continue;
                                };
                                if gl != label || !matches!(*gk, kind::PERSISTENT | kind::TEMPORARY)
                                {
                                    e.push(format!(
                                        "group at {offset}: kind {gk}, label not the cell's or not 8 or 9"
                                    ));
                                }
                                kinds.push(*gk);
                                for rf in refs {
                                    match rf {
                                        Item::Record {
                                            signature,
                                            flags,
                                            offset,
                                            ..
                                        } => {
                                            if !matches!(signature, b"REFR" | b"ACHR") {
                                                e.push(format!(
                                                    "{} at {offset} in a cell's children",
                                                    tag_text(signature)
                                                ));
                                            }
                                            if (flags & PERSISTENT != 0)
                                                != (*gk == kind::PERSISTENT)
                                            {
                                                e.push(format!(
                                                    "reference at {offset}: persistent flag {} in a group of kind {gk}",
                                                    flags & PERSISTENT != 0
                                                ));
                                            }
                                        }
                                        Item::Group { offset, .. } => e.push(format!(
                                            "group at {offset} inside a reference group"
                                        )),
                                    }
                                }
                            }
                            if kinds != [kind::PERSISTENT]
                                && kinds != [kind::TEMPORARY]
                                && kinds != [kind::PERSISTENT, kind::TEMPORARY]
                            {
                                e.push(format!(
                                    "children group at {offset}: groups of kinds {kinds:?}"
                                ));
                            }
                        }
                        Item::Record {
                            signature, offset, ..
                        } => e.push(format!(
                            "{} at {offset} in a sub-block",
                            tag_text(signature)
                        )),
                        Item::Group {
                            kind: k, offset, ..
                        } => e.push(format!("group of kind {k} at {offset} in a sub-block")),
                    }
                }
            }
        }
    }
    r.check(
        "interior cells (block, sub-block, children, persistence)",
        e,
        n,
    );

    // FormIDs.
    let mut all = Vec::new();
    records(&items, &mut all);
    let own = h.masters.len() as u32;
    let mut e = Vec::new();
    let mut ids = BTreeSet::new();
    for i in &all {
        let Item::Record {
            form_id,
            offset,
            signature,
            flags,
        } = i
        else {
            continue;
        };
        let (index, id) = (form_id >> 24, form_id & 0xff_ffff);
        if index != own {
            e.push(format!(
                "{} at {offset}: FormID {form_id:08X} is not a new record of this plugin (index {own})",
                tag_text(signature)
            ));
        }
        if id < FIRST_OBJECT_ID || id >= h.next_object_id {
            e.push(format!(
                "{} at {offset}: object id {id:06X} outside {FIRST_OBJECT_ID:06X}..{:06X}",
                tag_text(signature),
                h.next_object_id
            ));
        }
        if !ids.insert(*form_id) {
            e.push(format!("FormID {form_id:08X} twice"));
        }
        if flags & fo4_plugin::DELETED != 0 {
            e.push(format!("{} at {offset}: deleted flag", tag_text(signature)));
        }
    }
    r.check("FormIDs (own index, range, unique)", e, all.len());
    Some((h, items))
}

/// The quest top group's contents: each quest, then at most one children
/// group (kind 10, labelled with the quest's FormID) holding its branches,
/// then each topic with at most one group of lines (kind 7, labelled with
/// the topic's FormID, lines only), then its scenes; each kind by FormID.
fn quest_children_errors(children: &[Item], e: &mut Vec<String>) {
    let mut prev: Option<u32> = None;
    for c in children {
        match c {
            Item::Record {
                signature: [b'Q', b'U', b'S', b'T'],
                form_id,
                ..
            } => prev = Some(*form_id),
            Item::Record {
                signature, offset, ..
            } => e.push(format!(
                "record {} at {offset} in top group QUST",
                tag_text(signature)
            )),
            Item::Group {
                label,
                kind: kind::QUEST_CHILDREN,
                children,
                offset,
            } => {
                if prev.take() != Some(u32::from_le_bytes(*label)) {
                    e.push(format!(
                        "quest children group at {offset} does not follow the quest it names"
                    ));
                }
                const KINDS: [[u8; 4]; 3] = [*b"DLBR", *b"DIAL", *b"SCEN"];
                let mut last: Option<(usize, u32)> = None;
                let mut topic: Option<u32> = None;
                for x in children {
                    match x {
                        Item::Record {
                            signature,
                            form_id,
                            offset,
                            ..
                        } => {
                            topic = (signature == b"DIAL").then_some(*form_id);
                            match KINDS.iter().position(|k| k == signature) {
                                None => e.push(format!(
                                    "{} at {offset} in a quest children group",
                                    tag_text(signature)
                                )),
                                Some(k) => {
                                    if last.is_some_and(|l| (k, *form_id) < l) {
                                        e.push(format!(
                                            "{} at {offset}: quest children out of kind or FormID order",
                                            tag_text(signature)
                                        ));
                                    }
                                    last = Some((k, *form_id));
                                }
                            }
                        }
                        Item::Group {
                            label,
                            kind: kind::TOPIC_CHILDREN,
                            children,
                            offset,
                        } => {
                            if topic.take() != Some(u32::from_le_bytes(*label)) {
                                e.push(format!(
                                    "topic children group at {offset} does not follow the topic it names"
                                ));
                            }
                            for l in children {
                                match l {
                                    Item::Record {
                                        signature: [b'I', b'N', b'F', b'O'],
                                        ..
                                    } => {}
                                    Item::Record {
                                        signature, offset, ..
                                    } => e.push(format!(
                                        "{} at {offset} in a topic children group",
                                        tag_text(signature)
                                    )),
                                    Item::Group { offset, .. } => e.push(format!(
                                        "group at {offset} inside a topic children group"
                                    )),
                                }
                            }
                        }
                        Item::Group {
                            kind: k, offset, ..
                        } => e.push(format!(
                            "group of kind {k} at {offset} in a quest children group"
                        )),
                    }
                }
            }
            Item::Group {
                kind: k, offset, ..
            } => e.push(format!(
                "group of kind {k} at {offset} inside top group QUST"
            )),
        }
    }
}

/// For each record of a quest children group, the quest; for each topic,
/// the count of lines its children group holds.
fn owners(
    items: &[Item],
    quest: Option<u32>,
    own: &mut BTreeMap<u32, u32>,
    lines: &mut BTreeMap<u32, u32>,
) {
    for i in items {
        match i {
            Item::Group {
                label,
                kind: k,
                children,
                ..
            } => {
                let l = u32::from_le_bytes(*label);
                match *k {
                    kind::QUEST_CHILDREN => owners(children, Some(l), own, lines),
                    kind::TOPIC_CHILDREN => {
                        lines.insert(l, children.len() as u32);
                        owners(children, quest, own, lines)
                    }
                    _ => owners(children, quest, own, lines),
                }
            }
            Item::Record { form_id, .. } => {
                if let Some(q) = quest {
                    own.insert(*form_id, q);
                }
            }
        }
    }
}

/// A FormID word found in a record, with the types it may name (empty:
/// any record).
struct Word {
    raw: u32,
    want: &'static [[u8; 4]],
    what: String,
}
const QUST: &[[u8; 4]] = &[*b"QUST"];
const GLOB: &[[u8; 4]] = &[*b"GLOB"];
const KYWD: &[[u8; 4]] = &[*b"KYWD"];
const PLACED: &[[u8; 4]] = &[*b"REFR", *b"ACHR"];
const LGTM: &[[u8; 4]] = &[*b"LGTM"];
const DIAL: &[[u8; 4]] = &[*b"DIAL"];
const DLBR: &[[u8; 4]] = &[*b"DLBR"];
const INFO: &[[u8; 4]] = &[*b"INFO"];
const SCEN: &[[u8; 4]] = &[*b"SCEN"];
const PACK: &[[u8; 4]] = &[*b"PACK"];
const NPC: &[[u8; 4]] = &[*b"NPC_"];
const TEMPLATE: &[[u8; 4]] = &[*b"NPC_", *b"LVLN"];
const VTYP: &[[u8; 4]] = &[*b"VTYP"];
const RACE: &[[u8; 4]] = &[*b"RACE"];
const CLAS: &[[u8; 4]] = &[*b"CLAS"];
const OTFT: &[[u8; 4]] = &[*b"OTFT"];
const ANY: &[[u8; 4]] = &[];
/// The base kinds of the references that store a primitive (XPRM) in the
/// base master: activators, statics (the collision marker's among them),
/// texture sets, acoustic spaces, sounds, containers, furniture, doors.
const PRIMITIVE_BASES: &[[u8; 4]] = &[
    *b"ACTI", *b"STAT", *b"TXST", *b"ASPC", *b"SOUN", *b"CONT", *b"FURN", *b"DOOR",
];
/// Condition functions whose first parameter is a FormID, with the type
/// it names (the reading of `fo4_vm::cond`); other functions' parameter
/// words are left unchecked.
const PARAM1: &[(u16, &[[u8; 4]])] = &[
    (56, QUST),
    (58, QUST),
    (59, QUST),
    (74, GLOB),
    (72, ANY),
    (47, ANY),
    (1, PLACED),
    (248, SCEN),
    (550, SCEN),
];

fn condition_words(c: &[u8; 32], what: &str, w: &mut Vec<Word>, r: &mut Report) {
    let c = Ctda::from_bytes(c);
    if c.byte0 & flag::GLOBAL != 0 {
        w.push(Word {
            raw: c.value,
            want: GLOB,
            what: format!("{what} global"),
        });
    }
    // With the alias or package-data bit the parameters are an alias index
    // or package data, not FormIDs (`cond_flag_parameters_v1`): unchecked.
    let named = c.byte0 & (flag::ALIASES | flag::PACK_DATA) == 0;
    match PARAM1
        .iter()
        .find(|(f, _)| *f == c.function)
        .filter(|_| named)
    {
        Some((_, want)) => w.push(Word {
            raw: c.param1,
            want,
            what: format!("{what} function {} parameter 1", c.function),
        }),
        None => r
            .unchecked
            .push(format!("{what}: parameters of function {}", c.function)),
    }
    if c.run_on == 2 {
        w.push(Word {
            raw: c.reference,
            want: ANY,
            what: format!("{what} run-on reference"),
        });
    }
}

fn script_words(s: &[Script<'_>], what: &str, w: &mut Vec<Word>) {
    fn value(v: &PropertyValue<'_>, what: &str, w: &mut Vec<Word>) {
        match v {
            PropertyValue::Object(o) if o.form_id != 0 => w.push(Word {
                raw: o.form_id,
                want: if o.alias >= 0 { QUST } else { ANY },
                what: what.into(),
            }),
            PropertyValue::Struct(m) => m.iter().for_each(|p| value(&p.value, what, w)),
            PropertyValue::Array(_, v) => v.iter().for_each(|x| value(x, what, w)),
            PropertyValue::StructArray(v) => v
                .iter()
                .for_each(|m| m.iter().for_each(|p| value(&p.value, what, w))),
            _ => {}
        }
    }
    for x in s {
        for p in &x.properties {
            value(
                &p.value,
                &format!(
                    "{what} script {} property {}",
                    String::from_utf8_lossy(x.name),
                    String::from_utf8_lossy(p.name)
                ),
                w,
            );
        }
    }
}

/// The VMAD of a record read and written again: the bytes it was read
/// from, with nothing left as a tail.
fn vmad<'a>(
    d: &'a [u8],
    sig: [u8; 4],
    what: &str,
    b: &Budget,
    e: &mut Vec<String>,
) -> Option<Vmad<'a>> {
    match Vmad::read(d, sig, what, 0, b) {
        Ok(v) => {
            if !v.tail.is_empty() {
                e.push(format!("{what}: VMAD leaves {} bytes unread", v.tail.len()));
            }
            match v.encode(sig) {
                Ok(x) if x == d => {}
                Ok(_) => e.push(format!("{what}: VMAD written again differs")),
                Err(err) => e.push(format!("{what}: VMAD not written again: {err:?}")),
            }
            Some(v)
        }
        Err(err) => {
            e.push(format!("{what}: VMAD not read: {err:?}"));
            None
        }
    }
}

/// Read-back of every record of plugin `plugin` in `store`, whose bytes
/// are `bytes`: a typed view with no unread byte, the view written again
/// equal to the stored subrecords, the envelope written again equal to
/// the stored record, every FormID word resolving. `masters_real` says
/// whether the masters in the store are the game's (else master words
/// are left unchecked).
pub fn read_back(
    store: &Store,
    plugin: usize,
    bytes: &[u8],
    items: &[Item],
    masters_real: bool,
    r: &mut Report,
) {
    let l = store.limits.clone();
    let order = store.order();
    let localized = order.headers()[plugin].flags & LOCALIZED != 0;
    let ctx = || Context { order, plugin };
    let mut keys: Vec<_> = store
        .winners()
        .filter(|w| w.plugin == plugin)
        .map(|w| store.overrides().form_key(w.key, order))
        .collect();
    keys.sort();
    let mut e_view = Vec::new();
    let mut e_trip = Vec::new();
    let mut e_env = Vec::new();
    let mut words: Vec<(String, Word)> = Vec::new();
    let mut quests: BTreeMap<u32, Quest> = BTreeMap::new();
    let mut own = BTreeMap::new();
    let mut held_lines = BTreeMap::new();
    owners(items, None, &mut own, &mut held_lines);
    // (record, quest, stage) of stage fields; (record, quest, alias) of
    // scene actors and actions: checked once every quest is read.
    let mut stage_refs: Vec<(String, u32, i16)> = Vec::new();
    let mut alias_refs: Vec<(String, u32, i32)> = Vec::new();
    for key in &keys {
        let b = Budget::new(l.max_memory);
        let rec: Record = match store.raw(key, &b) {
            Ok(Some(x)) => x,
            other => {
                e_view.push(format!("{key:?}: not read back: {other:?}"));
                continue;
            }
        };
        let what = format!("{} {:08X}", tag_text(&rec.signature), rec.form_id);
        // The envelope written again.
        let at = rec.source.offset as usize;
        let stored = &bytes[at..at + rec.source.length as usize];
        let compressed = rec.flags & COMPRESSED != 0;
        match writer::rewrite(&rec, compressed, &l, &b) {
            Ok(x) if x == stored => {}
            Ok(_) if compressed => r
                .notes
                .push(format!("{what}: compressed; payload compared only")),
            Ok(_) => e_env.push(format!("{what}: written again differs")),
            Err(err) => e_env.push(format!("{what}: not written again: {err:?}")),
        }
        let want = owned_subrecords(&rec);
        let mut w: Vec<Word> = Vec::new();
        let word = |raw: u32, want: &'static [[u8; 4]], field: &str| Word {
            raw,
            want,
            what: field.into(),
        };
        let encoded = match &rec.signature {
            b"GLOB" => Glob::read(&rec).and_then(|v| v.encode()),
            b"KYWD" => Kywd::read(&rec).and_then(|v| v.encode()),
            b"ACTI" => Acti::read(&rec, localized).and_then(|v| {
                if let Some(m) = &v.vmad {
                    if let Some(x) = vmad(m, *b"ACTI", &what, &b, &mut e_view) {
                        script_words(&x.scripts, "VMAD", &mut w);
                    }
                }
                v.encode(localized)
            }),
            b"CELL" => Cell::read(&rec, localized).and_then(|v| {
                if v.template != 0 {
                    w.push(word(v.template, LGTM, "LTMP"));
                }
                if v.flags & 1 == 0 {
                    e_view.push(format!("{what}: DATA bit 0 (interior) clear"));
                }
                v.encode(localized)
            }),
            b"REFR" => Refr::read(&rec).and_then(|v| {
                match &v.primitive {
                    Some(p) => {
                        w.push(word(v.base, PRIMITIVE_BASES, "NAME"));
                        if let Some(why) = crate::case::primitive_fault(p) {
                            e_view.push(format!("{what}: XPRM is not {why}"));
                        }
                    }
                    None => w.push(word(v.base, ANY, "NAME")),
                }
                if let Some(p) = &v.enable_parent {
                    w.push(word(p.parent, PLACED, "XESP"));
                }
                if let Some(m) = &v.vmad {
                    if let Some(x) = vmad(m, *b"REFR", &what, &b, &mut e_view) {
                        script_words(&x.scripts, "VMAD", &mut w);
                    }
                }
                v.encode()
            }),
            b"QUST" => Quest::read(&rec, ctx(), &b).and_then(|q| {
                let mut rep = Report::default();
                for c in &q.conditions {
                    condition_words(&c.data, "quest condition", &mut w, &mut rep);
                }
                for s in &q.stages {
                    for (k, en) in s.entries.iter().enumerate() {
                        for c in &en.conditions {
                            condition_words(
                                &c.data,
                                &format!("stage {} entry {k}", s.stage),
                                &mut w,
                                &mut rep,
                            );
                        }
                    }
                }
                for o in &q.objectives {
                    for t in &o.targets {
                        if t.keyword.raw != 0 {
                            w.push(Word {
                                raw: t.keyword.raw,
                                want: KYWD,
                                what: format!("objective {} target keyword", o.objective),
                            });
                        }
                        for c in &t.conditions {
                            condition_words(&c.data, "objective target", &mut w, &mut rep);
                        }
                    }
                }
                for a in &q.aliases {
                    for v in &a.values {
                        match v {
                            AliasValue::ForcedReference(f) => w.push(Word {
                                raw: f.raw,
                                want: PLACED,
                                what: format!("alias {} ALFR", a.id),
                            }),
                            AliasValue::Condition(c) => condition_words(
                                &c.data,
                                &format!("alias {}", a.id),
                                &mut w,
                                &mut rep,
                            ),
                            other => rep.unchecked.push(format!(
                                "alias {} value {}",
                                a.id,
                                tag_text(&other.tag())
                            )),
                        }
                    }
                }
                r.unchecked
                    .extend(rep.unchecked.into_iter().map(|u| format!("{what}: {u}")));
                let vb = q.vmad.map(|i| rec.data(&rec.subrecords[i]));
                if let Some(d) = vb {
                    if let Some(x) = vmad(d, *b"QUST", &what, &b, &mut e_view) {
                        script_words(&x.scripts, "VMAD", &mut w);
                        if let Some(blk) = &x.quest {
                            script_words(std::slice::from_ref(&blk.script), "fragment", &mut w);
                            for f in &blk.fragments {
                                let ok = q.stage(f.stage).is_some_and(|s| {
                                    f.log_entry >= 0 && (f.log_entry as usize) < s.entries.len()
                                });
                                if !ok {
                                    e_view.push(format!(
                                        "{what}: fragment of stage {} entry {} names no log entry",
                                        f.stage, f.log_entry
                                    ));
                                }
                            }
                            for a in &blk.aliases {
                                if a.object.form_id != rec.form_id
                                    || a.object.alias < 0
                                    || q.alias(a.object.alias as u32).is_none()
                                {
                                    e_view.push(format!(
                                        "{what}: VMAD alias entry {} names no alias of this quest",
                                        a.object.alias
                                    ));
                                }
                                script_words(
                                    &a.scripts,
                                    &format!("alias {}", a.object.alias),
                                    &mut w,
                                );
                            }
                        }
                    }
                }
                let out = q.encode(vb, localized);
                quests.insert(rec.form_id, q);
                out
            }),
            b"VTYP" => Vtyp::read(&rec).and_then(|v| v.encode()),
            b"DLBR" => Dlbr::read(&rec).and_then(|v| {
                w.push(word(v.quest, QUST, "QNAM"));
                w.push(word(v.start, DIAL, "SNAM"));
                if own.get(&rec.form_id) != Some(&v.quest) {
                    e_view.push(format!(
                        "{what}: QNAM is not the quest whose children group holds it"
                    ));
                }
                v.encode()
            }),
            b"DIAL" => Dial::read(&rec, localized).and_then(|v| {
                w.push(word(v.quest, QUST, "QNAM"));
                if let Some(x) = v.branch {
                    w.push(word(x, DLBR, "BNAM"));
                }
                if let Some(x) = v.keyword {
                    w.push(word(x, KYWD, "KNAM"));
                }
                if own.get(&rec.form_id) != Some(&v.quest) {
                    e_view.push(format!(
                        "{what}: QNAM is not the quest whose children group holds it"
                    ));
                }
                let held = held_lines.get(&rec.form_id).copied().unwrap_or(0);
                if held != v.info_count {
                    e_view.push(format!(
                        "{what}: TIFC {} for {held} lines in its children group",
                        v.info_count
                    ));
                }
                v.encode(localized)
            }),
            b"INFO" => Info::read(&rec, localized).and_then(|v| {
                if let Some(m) = &v.vmad {
                    if let Some(x) = vmad(m, *b"INFO", &what, &b, &mut e_view) {
                        script_words(&x.scripts, "VMAD", &mut w);
                        if let Some(blk) = &x.info {
                            script_words(std::slice::from_ref(&blk.script), "fragment", &mut w);
                        }
                    }
                }
                let mut rep = Report::default();
                for c in &v.conditions {
                    condition_words(&c.data, "condition", &mut w, &mut rep);
                }
                r.unchecked
                    .extend(rep.unchecked.into_iter().map(|u| format!("{what}: {u}")));
                if let Some(x) = v.shared {
                    w.push(word(x, INFO, "DNAM"));
                }
                if let Some(x) = v.group {
                    w.push(word(x, INFO, "GNAM"));
                }
                if let Some(x) = v.start_scene {
                    w.push(word(x, SCEN, "TSCE"));
                }
                match own.get(&rec.form_id) {
                    None => e_view.push(format!("{what}: in no quest children group")),
                    Some(q) => {
                        for st in v.stage_fields.into_iter().flatten() {
                            if st != -1 {
                                stage_refs.push((format!("{what} TIQS"), *q, st));
                            }
                        }
                    }
                }
                v.encode(localized)
            }),
            b"SCEN" => Scene::read(&rec, ctx(), &b).and_then(|sc| {
                let q = sc.quest.raw;
                w.push(word(q, QUST, "PNAM"));
                if own.get(&rec.form_id) != Some(&q) {
                    e_view.push(format!(
                        "{what}: PNAM is not the quest whose children group holds it"
                    ));
                }
                let pair = |d: &[u8]| -> Vec<i16> {
                    match d {
                        [a, b, c, d] => vec![i16::from_le_bytes([*a, *b]), i16::from_le_bytes([*c, *d])],
                        _ => Vec::new(),
                    }
                };
                let mut rep = Report::default();
                for (k, p) in sc.phases.iter().enumerate() {
                    for c in p.start.iter().chain(&p.completion) {
                        condition_words(
                            &c.ctda.to_bytes(),
                            &format!("phase {k}"),
                            &mut w,
                            &mut rep,
                        );
                    }
                    for st in p.scqs.as_deref().map(pair).unwrap_or_default() {
                        if st != -1 {
                            stage_refs.push((format!("{what} phase {k} SCQS"), q, st));
                        }
                    }
                }
                for c in &sc.conditions {
                    condition_words(&c.ctda.to_bytes(), "scene condition", &mut w, &mut rep);
                }
                for f in sc.trailer.iter().filter(|f| f.tag == *b"SCQS") {
                    for st in pair(&f.data) {
                        if st != -1 {
                            stage_refs.push((format!("{what} SCQS"), q, st));
                        }
                    }
                }
                for a in &sc.actors {
                    alias_refs.push((format!("{what} actor"), q, a.alias));
                }
                for a in &sc.actions {
                    if a.alias >= 0 {
                        alias_refs.push((format!("{what} action {}", a.index), q, a.alias));
                    }
                    for c in &a.conditions {
                        condition_words(
                            &c.ctda.to_bytes(),
                            &format!("action {}", a.index),
                            &mut w,
                            &mut rep,
                        );
                    }
                    for f in &a.fields {
                        let want = match (a.kind, &f.tag) {
                            (0, b"DATA")
                            | (3 | 5, b"PTOP" | b"NTOP" | b"NETO" | b"QTOP")
                            | (3, b"NPOT" | b"NNGT" | b"NNUT" | b"NQUT") => Some(DIAL),
                            (4, b"LCEP") => Some(SCEN),
                            (1, b"PNAM") => Some(PACK),
                            _ => None,
                        };
                        if let (Some(want), Ok(d)) = (want, <[u8; 4]>::try_from(f.data.as_slice()))
                        {
                            w.push(Word {
                                raw: u32::from_le_bytes(d),
                                want,
                                what: format!("action {} {}", a.index, tag_text(&f.tag)),
                            });
                        }
                    }
                }
                r.unchecked
                    .extend(rep.unchecked.into_iter().map(|u| format!("{what}: {u}")));
                let vb = sc.vmad.map(|i| rec.data(&rec.subrecords[i]));
                if let Some(d) = vb {
                    if let Some(x) = vmad(d, *b"SCEN", &what, &b, &mut e_view) {
                        script_words(&x.scripts, "VMAD", &mut w);
                        if let Some(blk) = &x.scene {
                            script_words(
                                std::slice::from_ref(&blk.block.script),
                                "fragment",
                                &mut w,
                            );
                            for p in &blk.phases {
                                if p.phase as usize >= sc.phases.len() || !matches!(p.flags, 1 | 2) {
                                    e_view.push(format!(
                                        "{what}: phase fragment of phase {} flags {} names no phase slot",
                                        p.phase, p.flags
                                    ));
                                }
                            }
                        }
                    }
                }
                sc.encode(vb)
            }),
            b"NPC_" => Npc::read(&rec, localized).and_then(|v| {
                w.push(word(v.template, TEMPLATE, "TPLT"));
                if let Some(slots) = &v.template_slots {
                    for (k, x) in slots.iter().enumerate() {
                        if (v.template_flags >> k & 1 != 0) != (*x != 0) {
                            e_view.push(format!(
                                "{what}: TPTA slot {k} against template flag bit {k}"
                            ));
                        }
                        if *x != 0 {
                            w.push(Word {
                                raw: *x,
                                want: TEMPLATE,
                                what: format!("TPTA slot {k}"),
                            });
                        }
                    }
                }
                w.push(word(v.race, RACE, "RNAM"));
                w.push(word(v.class, CLAS, "CNAM"));
                if let Some(x) = v.voice_type {
                    w.push(word(x, VTYP, "VTCK"));
                }
                if let Some(x) = v.outfit {
                    w.push(word(x, OTFT, "DOFT"));
                }
                for (x, _) in &v.inventory {
                    w.push(word(*x, ANY, "CNTO"));
                }
                v.encode(localized)
            }),
            b"ACHR" => Achr::read(&rec).and_then(|v| {
                w.push(word(v.base, NPC, "NAME"));
                if let Some(p) = &v.enable_parent {
                    w.push(word(p.parent, PLACED, "XESP"));
                }
                if let Some(m) = &v.vmad {
                    if let Some(x) = vmad(m, *b"ACHR", &what, &b, &mut e_view) {
                        script_words(&x.scripts, "VMAD", &mut w);
                    }
                }
                v.encode()
            }),
            other => {
                e_view.push(format!("{what}: no view reads a {}", tag_text(other)));
                continue;
            }
        };
        words.extend(w.into_iter().map(|x| (what.clone(), x)));
        match encoded {
            Ok(x) if x == want => {}
            Ok(_) => e_trip.push(format!("{what}: written again from its view differs")),
            Err(err) => e_view.push(format!("{what}: {err:?}")),
        }
    }
    // Stage fields name stages, and scene actors aliases, of their quest.
    for (what, q, st) in &stage_refs {
        match quests.get(q) {
            Some(x) if st >= &0 && x.stage(*st as u16).is_some() => {}
            Some(_) => e_view.push(format!("{what}: stage {st} not held by {q:08X}")),
            None => r.unchecked.push(format!(
                "{what}: stage {st} of {q:08X}, a quest not read here"
            )),
        }
    }
    for (what, q, a) in &alias_refs {
        match quests.get(q) {
            Some(x) if *a >= 0 && x.alias(*a as u32).is_some() => {}
            Some(_) => e_view.push(format!("{what}: alias {a} not held by {q:08X}")),
            None => r.unchecked.push(format!(
                "{what}: alias {a} of {q:08X}, a quest not read here"
            )),
        }
    }
    r.check(
        "read-back by a typed view, nothing left unread",
        e_view,
        keys.len(),
    );
    r.check(
        "subrecords written again from the view, byte for byte",
        e_trip,
        keys.len(),
    );
    r.check(
        "records written again by the writer, byte for byte",
        e_env,
        keys.len(),
    );

    // FormID words.
    let masters = order.headers()[plugin].masters.len() as u32;
    let mut e = Vec::new();
    let mut unresolved_master = 0;
    for (rec, w) in &words {
        let index = w.raw >> 24;
        if index > masters {
            e.push(format!("{rec} {}: {:08X} names no master", w.what, w.raw));
            continue;
        }
        let key = match order.remap(plugin, w.raw, "test plugin", 0) {
            Ok(Some(k)) => k,
            Ok(None) => {
                e.push(format!("{rec} {}: FormID zero", w.what));
                continue;
            }
            Err(err) => {
                e.push(format!("{rec} {}: {err:?}", w.what));
                continue;
            }
        };
        match store.signature(&key) {
            Some(sig) if w.want.is_empty() || w.want.contains(&sig) => {}
            Some(sig) => e.push(format!(
                "{rec} {}: {:08X} is a {}, not {}",
                w.what,
                w.raw,
                tag_text(&sig),
                w.want.iter().map(tag_text).collect::<Vec<_>>().join(" or ")
            )),
            None if index < masters && !masters_real => unresolved_master += 1,
            // An id below the first object id of the first master that no
            // record holds: the condition census finds 7,725 run-on
            // references so (the player's among them); what the engine
            // gives them is a rule's matter (`cond_player_reference_word_v1`).
            None if index == 0 && w.raw < FIRST_OBJECT_ID => r.unchecked.push(format!(
                "{rec} {}: {:08X}, an id below {FIRST_OBJECT_ID:#x} that no record of the master holds",
                w.what, w.raw
            )),
            None => e.push(format!("{rec} {}: {:08X} resolves to no record", w.what, w.raw)),
        }
    }
    if unresolved_master > 0 {
        r.unchecked.push(format!(
            "{unresolved_master} FormID words naming master records (no masters mounted)"
        ));
    }
    r.check(
        "FormID words resolve to records of the type named",
        e,
        words.len(),
    );

    // Alias object values name an alias their quest holds.
    let mut e = Vec::new();
    let mut n = 0;
    for key in &keys {
        let Ok(Some(rec)) = store.raw(key, &Budget::new(l.max_memory)) else {
            continue;
        };
        let Some(s) = rec.subrecords.iter().find(|s| s.signature == *b"VMAD") else {
            continue;
        };
        let b = Budget::new(l.max_memory);
        let Ok(v) = Vmad::read(rec.data(s), rec.signature, "VMAD", 0, &b) else {
            continue;
        };
        let mut scripts: Vec<&Script<'_>> = v.scripts.iter().collect();
        if let Some(q) = &v.quest {
            scripts.push(&q.script);
            scripts.extend(q.aliases.iter().flat_map(|a| a.scripts.iter()));
        }
        for p in scripts.iter().flat_map(|s| s.properties.iter()) {
            if let PropertyValue::Object(o) = &p.value {
                if o.alias >= 0 {
                    n += 1;
                    if o.form_id >> 24 == masters {
                        let holds = quests
                            .get(&o.form_id)
                            .is_some_and(|q| q.alias(o.alias as u32).is_some());
                        if !holds {
                            e.push(format!(
                                "{:08X} property {}: alias {} of {:08X} not held",
                                rec.form_id,
                                String::from_utf8_lossy(p.name),
                                o.alias,
                                o.form_id
                            ));
                        }
                    }
                }
            }
        }
    }
    r.check("alias property values name aliases their quest holds", e, n);

    // Every reference of a cell is read back as that cell's child.
    let mut e = Vec::new();
    let mut n = 0;
    let mut cells = Vec::new();
    cell_children(items, &mut cells);
    for (cell, refs) in cells {
        let key = match order.remap(plugin, cell, "test plugin", 0) {
            Ok(Some(k)) => k,
            _ => continue,
        };
        n += 1;
        match store.children(&key, &Budget::new(l.max_memory)) {
            Ok(c) => {
                let mut got: Vec<(u32, u32)> = c
                    .active
                    .iter()
                    .chain(&c.disabled)
                    // Placed actors are listed apart from references.
                    .chain(c.excluded.iter().filter(|x| x.signature == *b"ACHR"))
                    .map(|x| (x.key.object_id, x.group_kind))
                    .collect();
                got.sort_unstable();
                let mut want: Vec<(u32, u32)> =
                    refs.iter().map(|(id, k)| (id & 0xff_ffff, *k)).collect();
                want.sort_unstable();
                if got != want {
                    e.push(format!(
                        "cell {cell:08X}: children read back {got:?}, written {want:?}"
                    ));
                }
            }
            Err(err) => e.push(format!("cell {cell:08X}: {err:?}")),
        }
    }
    r.check("references read back as children of their cell", e, n);

    // The engine's own typed views over the same records, for the note.
    let b = Budget::new(l.max_memory);
    for key in &keys {
        let seen = match store.signature(key).as_ref() {
            Some(b"CELL") => store
                .get::<fo4_plugin::typed::Cell>(key, &b.child())
                .map(|x| x.map(|x| x.data.common.uninterpreted.len())),
            Some(b"REFR") => store
                .get::<fo4_plugin::typed::Refr>(key, &b.child())
                .map(|x| x.map(|x| x.data.common.uninterpreted.len())),
            Some(b"ACTI") => store
                .get::<fo4_plugin::typed::Acti>(key, &b.child())
                .map(|x| x.map(|x| x.data.common.uninterpreted.len())),
            _ => continue,
        };
        match seen {
            Ok(Some(n)) if n > 0 => r.notes.push(format!(
                "{} {:06X}: the engine's typed view leaves {n} subrecords uninterpreted",
                store
                    .signature(key)
                    .map(|s| tag_text(&s))
                    .unwrap_or_default(),
                key.object_id
            )),
            Ok(_) => {}
            Err(err) => r
                .errors
                .push(format!("{key:?}: the engine's typed view fails: {err:?}")),
        }
    }
}

/// (cell FormID, [(reference FormID, group kind)]) of every cell written.
fn cell_children(items: &[Item], out: &mut Vec<(u32, Vec<(u32, u32)>)>) {
    for i in items {
        if let Item::Group {
            label,
            kind: k,
            children,
            ..
        } = i
        {
            if *k == kind::CELL_CHILDREN {
                let mut refs = Vec::new();
                for g in children {
                    if let Item::Group {
                        kind: gk,
                        children: rs,
                        ..
                    } = g
                    {
                        for x in rs {
                            if let Item::Record { form_id, .. } = x {
                                refs.push((*form_id, *gk));
                            }
                        }
                    }
                }
                out.push((u32::from_le_bytes(*label), refs));
            } else {
                cell_children(children, out);
            }
        }
    }
    // Cells without children are listed too.
    let mut all = Vec::new();
    records(items, &mut all);
    for i in all {
        if let Item::Record {
            signature, form_id, ..
        } = i
        {
            if signature == b"CELL" && !out.iter().any(|(c, _)| c == form_id) {
                out.push((*form_id, Vec::new()));
            }
        }
    }
}

/// A plugin source owned in memory, for [`Store::from_sources`].
pub struct Owned {
    pub name: String,
    pub bytes: Vec<u8>,
}
impl fo4_core::ReadAt for Owned {
    fn name(&self) -> &str {
        &self.name
    }
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }
    fn read_exact_at(&self, o: u64, out: &mut [u8]) -> Result<()> {
        SliceSource {
            name: &self.name,
            bytes: &self.bytes,
        }
        .read_exact_at(o, out)
    }
}

/// A master that holds no record: what the read-back mounts in place of
/// a master that is not given, so that the load order holds.
pub fn stand_in_master(name: &str) -> Owned {
    let mut payload = b"HEDR\x0c\x00".to_vec();
    payload.extend(crate::plugin::HEDR_VERSION.to_le_bytes());
    payload.extend(0u32.to_le_bytes());
    payload.extend(FIRST_OBJECT_ID.to_le_bytes());
    let mut bytes = b"TES4".to_vec();
    bytes.extend((payload.len() as u32).to_le_bytes());
    bytes.extend(MASTER.to_le_bytes());
    bytes.extend([0; 8]);
    bytes.extend(crate::plugin::FORM_VERSION.to_le_bytes());
    bytes.extend([0; 2]);
    bytes.extend(payload);
    Owned {
        name: name.into(),
        bytes,
    }
}

/// Every check without the game: the structure, then the read-back over
/// stand-in masters (master words left unchecked).
pub fn check_alone(name: &str, bytes: &[u8]) -> Report {
    let mut r = Report::default();
    let Some((h, items)) = structure(name, bytes, None, &mut r) else {
        return r;
    };
    let mut sources: Vec<(String, Box<dyn fo4_core::ReadAt>)> = h
        .masters
        .iter()
        .map(|m| {
            (
                m.clone(),
                Box::new(stand_in_master(m)) as Box<dyn fo4_core::ReadAt>,
            )
        })
        .collect();
    sources.push((
        name.into(),
        Box::new(Owned {
            name: name.into(),
            bytes: bytes.to_vec(),
        }),
    ));
    let l = Limits::default();
    match Store::from_sources(
        fo4_core::Game::Fallout4,
        sources,
        l.clone(),
        &Budget::new(l.max_memory),
    ) {
        Ok(store) => {
            let plugin = h.masters.len();
            read_back(&store, plugin, bytes, &items, false, &mut r);
        }
        Err(e) => r.errors.push(format!("store: {e:?}")),
    }
    r
}

/// The labels of a plugin's top groups in stored order, read group header
/// by group header (no record is read).
pub fn top_order(path: &std::path::Path) -> Result<Vec<[u8; 4]>> {
    use fo4_core::ReadAt;
    let s = fo4_core::FileSource::open(path)?;
    let mut h = [0u8; 24];
    s.read_exact_at(0, &mut h)?;
    let word = |h: &[u8; 24], o: usize| {
        u64::from(u32::from_le_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]))
    };
    let mut o = 24 + word(&h, 4);
    let mut out: Vec<[u8; 4]> = Vec::new();
    while o + 24 <= s.len() {
        s.read_exact_at(o, &mut h)?;
        let size = word(&h, 4);
        if &h[0..4] != b"GRUP" || size < 24 {
            break;
        }
        let label = [h[8], h[9], h[10], h[11]];
        if !out.contains(&label) {
            out.push(label);
        }
        o += size;
    }
    Ok(out)
}

/// Every check over the game's masters: the manifest's plugins must be
/// the plugin's masters, in order. The top group order is the first
/// master's; every FormID word must name a record of the masters or of
/// the plugin.
pub fn check_over(m: &fo4_core::Manifest, path: &std::path::Path, bytes: &[u8]) -> Report {
    let mut r = Report::default();
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let order = match m
        .plugins
        .first()
        .map(|p| top_order(&m.root.join(&p.path)))
        .transpose()
    {
        Ok(o) => o,
        Err(e) => {
            r.errors.push(format!("first master: {e:?}"));
            return r;
        }
    };
    let Some((h, items)) = structure(&name, bytes, order.as_deref(), &mut r) else {
        return r;
    };
    let names: Vec<&str> = m.plugins.iter().map(|p| p.name.as_str()).collect();
    let masters: Vec<&str> = h.masters.iter().map(String::as_str).collect();
    if names != masters {
        r.errors.push(format!(
            "the manifest's plugins {names:?} are not the plugin's masters {masters:?}"
        ));
        return r;
    }
    match Store::open_overlay(m, Some(path), &Budget::new(m.limits.max_memory)) {
        Ok(store) => read_back(&store, m.plugins.len(), bytes, &items, true, &mut r),
        Err(e) => r.errors.push(format!("store: {e:?}")),
    }
    r
}
