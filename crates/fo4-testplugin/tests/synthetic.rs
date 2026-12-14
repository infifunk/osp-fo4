//! A synthetic case built, read back and checked, and each structural
//! fault the checks name caught. No game data: the master is a stand-in
//! named `Base.esm` and every role is ours.
use fo4_core::{Budget, Limits, ReadAt};
use fo4_plugin::actor::Context;
use fo4_plugin::quest::{Quest, Text};
use fo4_plugin::typed::Store;
use fo4_plugin::vmad::{PropertyValue, Vmad};
use fo4_testplugin::case::{build, Case, Output};
use fo4_testplugin::check::{check_alone, stand_in_master, Owned};
use fo4_testplugin::plugin::{interior_block, PERSISTENT};
use fo4_testplugin::views::{Acti, Cell, Glob, Kywd, Lighting, Refr};

const CASE: &str = r#"{
  "plugin": "synthetic_lab.esp",
  "author": "fo4-testplugin",
  "masters": ["Base.esm"],
  "globals": [
    {"role": "g_a", "editor_id": "labGlobA", "type": "f", "value": 0.0},
    {"role": "g_b", "editor_id": "labGlobB", "value": 2.0, "constant": true}
  ],
  "keywords": [{"role": "kw", "editor_id": "labKeyword"}],
  "activators": [{
    "role": "acti", "editor_id": "labActi", "bounds": [-8, -8, 0, 8, 8, 16],
    "scripts": [{"name": "lab_acti", "properties": [
      {"name": "pShared", "value": {"int": 10}},
      {"name": "pKeyword", "value": {"object": "ours:kw"}}
    ]}]
  }],
  "cells": [{
    "role": "room", "editor_id": "labRoom", "name": "Lab",
    "lighting": {
      "ambient": [80, 80, 80, 0], "directional": [100, 100, 100, 0], "fog_near_color": [0, 0, 0, 0],
      "fog_near": 0.0, "fog_far": 20000.0, "rotation_xy": 0, "rotation_z": 0,
      "directional_fade": 1.0, "fog_clip": 20000.0, "fog_power": 1.0,
      "directional_ambient": [[60,60,60,0],[60,60,60,0],[60,60,60,0],[60,60,60,0],[60,60,60,0],[60,60,60,0]],
      "specular": [0, 0, 0, 0], "scale": 1.0, "fog_far_color": [0, 0, 0, 0], "fog_max": 1.0,
      "light_fade_begin": 10000.0, "light_fade_end": 20000.0, "inherits": 0
    },
    "water_height": 0.0,
    "references": [
      {"role": "floor", "base": "Base.esm:000ABC", "position": [0, 0, 0]},
      {"role": "marker", "editor_id": "labMarkerRef", "base": "Base.esm:000123", "persistent": true, "position": [0, 0, 8]},
      {"role": "acti_1", "base": "ours:acti", "persistent": true, "position": [64, 0, 8]},
      {"role": "acti_2", "base": "ours:acti", "persistent": true, "position": [-64, 0, 8], "rotation": [0, 0, 1.5],
       "scale": 2.0,
       "scripts": [{"name": "lab_acti", "properties": [{"name": "pShared", "value": {"int": 20}}]}]}
    ]
  }],
  "quests": [{
    "role": "q", "editor_id": "labQuest", "name": "Lab quest", "flags": 8, "priority": 50,
    "scripts": [{"name": "lab_quest", "properties": [
      {"name": "pAlias", "value": {"alias": {"quest": "ours:q", "id": 0}}},
      {"name": "pGlobal", "value": {"object": "ours:g_a"}},
      {"name": "pText", "flags": 1, "value": {"string": "x"}}
    ]}],
    "fragment_script": "lab_frag",
    "stages": [
      {"stage": 0, "flags": 2, "entries": [{"fragment": "Frag_0"}]},
      {"stage": 10, "entries": [
        {"conditions": [{"function": 74, "op": 0, "value": 1.0, "param1": "ours:g_a"}], "text": "first", "fragment": "Frag_10_0"},
        {"conditions": [
          {"function": 74, "op": 0, "value": 2.0, "param1": "ours:g_a", "or": true},
          {"function": 74, "op": 0, "global": "ours:g_b", "param1": "ours:g_a"}
        ], "fragment": "Frag_10_1"},
        {"fragment": "Frag_10_2"}
      ]},
      {"stage": 20, "entries": [
        {"conditions": [{"function": 72, "op": 0, "value": 1.0, "param1": "Base.esm:000123", "run_on": 5, "param3": 0}], "fragment": "Frag_20_0"},
        {"conditions": [{"function": 58, "op": 0, "value": 20.0, "param1": "ours:q"}]}
      ]}
    ],
    "objectives": [{"objective": 10, "text": "Do the thing"}],
    "aliases": [
      {"id": 0, "name": "Marker", "forced_reference": "ours:marker",
       "scripts": [{"name": "lab_alias", "properties": [{"name": "pCount", "value": {"int": 3}}]}]},
      {"id": 1, "name": "Acti", "forced_reference": "ours:acti_1"}
    ]
  }]
}"#;

fn case() -> Case {
    serde_json::from_str(CASE).unwrap()
}
fn built(c: &Case) -> Output {
    let l = Limits::default();
    build(c, &l, &Budget::new(l.max_memory)).unwrap()
}
fn id(o: &Output, role: &str) -> u32 {
    let e = o.ids.iter().find(|i| i.role == role).unwrap();
    u32::from_str_radix(&e.object_id, 16).unwrap()
}
fn store(bytes: &[u8]) -> Store {
    let sources: Vec<(String, Box<dyn ReadAt>)> = vec![
        ("Base.esm".into(), Box::new(stand_in_master("Base.esm"))),
        (
            "synthetic_lab.esp".into(),
            Box::new(Owned {
                name: "synthetic_lab.esp".into(),
                bytes: bytes.to_vec(),
            }),
        ),
    ];
    let l = Limits::default();
    Store::from_sources(
        fo4_core::Game::Fallout4,
        sources,
        l.clone(),
        &Budget::new(l.max_memory),
    )
    .unwrap()
}
fn key(id: u32) -> fo4_plugin::FormKey {
    fo4_plugin::FormKey {
        plugin: "synthetic_lab.esp".into(),
        object_id: id,
    }
}

#[test]
fn the_case_builds_and_passes_every_check_without_the_game() {
    let o = built(&case());
    let r = check_alone("synthetic_lab.esp", &o.bytes);
    assert!(r.ok(), "{}", r.text());
    // Ten check groups ran clean; the master words are left unchecked.
    assert!(r.passed.len() >= 14, "{}", r.text());
    assert!(r
        .unchecked
        .iter()
        .any(|u| u.contains("naming master records")));
    // Ids in case order from 0x800: globals, keyword, activator, cell and
    // its references, quest.
    let roles: Vec<&str> = o.ids.iter().map(|i| i.role.as_str()).collect();
    assert_eq!(
        roles,
        ["g_a", "g_b", "kw", "acti", "room", "floor", "marker", "acti_1", "acti_2", "q"]
    );
    assert_eq!(id(&o, "g_a"), 0x800);
    assert_eq!(id(&o, "q"), 0x809);
    // What the scripts must hold.
    let frag = o.scripts.iter().find(|s| s.script == "lab_frag").unwrap();
    assert_eq!(
        frag.functions,
        ["Frag_0", "Frag_10_0", "Frag_10_1", "Frag_10_2", "Frag_20_0"]
    );
    assert!(o
        .scripts
        .iter()
        .any(|s| s.script == "lab_alias" && s.attached == "alias" && s.record == "q#0"));
}

#[test]
fn records_read_back_as_the_case_wrote_them() {
    let o = built(&case());
    let s = store(&o.bytes);
    let b = Budget::new(1 << 24);
    let raw = |role: &str| s.raw(&key(id(&o, role)), &b).unwrap().unwrap();
    let g = Glob::read(&raw("g_b")).unwrap();
    assert_eq!((g.kind, g.value), (None, 2.0));
    assert_ne!(raw("g_b").flags & 0x40, 0);
    assert_eq!(Glob::read(&raw("g_a")).unwrap().kind, Some(b'f'));
    assert_eq!(Kywd::read(&raw("kw")).unwrap().editor_id, b"labKeyword");
    let a = Acti::read(&raw("acti"), false).unwrap();
    let v = Vmad::read(a.vmad.as_ref().unwrap(), *b"ACTI", "t", 0, &b).unwrap();
    assert_eq!(v.scripts[0].properties[0].value, PropertyValue::Int(10));
    let c = Cell::read(&raw("room"), false).unwrap();
    assert_eq!(c.name, Some(Text::Bytes(b"Lab".to_vec())));
    assert_eq!(c.flags, 1);
    let r2 = raw("acti_2");
    assert_eq!(r2.flags, PERSISTENT);
    let r = Refr::read(&r2).unwrap();
    assert_eq!(r.base >> 24, 1);
    assert_eq!(r.base & 0xff_ffff, id(&o, "acti"));
    assert_eq!((r.scale, r.rotation[2]), (Some(2.0), 1.5));
    assert_eq!(raw("floor").flags, 0);
    assert_eq!(Refr::read(&raw("floor")).unwrap().base, 0x000ABC);
    // The quest: stages, entries, conditions, the alias, the VMAD block.
    let qr = raw("q");
    let order = s.order();
    let q = Quest::read(&qr, Context { order, plugin: 1 }, &b).unwrap();
    let g = q.general.unwrap();
    assert_eq!((g.flags, g.priority), (8, 50));
    assert_eq!(q.stage(0).unwrap().flags, 2);
    let st = q.stage(10).unwrap();
    assert_eq!(st.entries.len(), 3);
    assert_eq!(st.entries[0].text, Some(Text::Bytes(b"first".to_vec())));
    let c = fo4_plugin::condition::Ctda::from_bytes(&st.entries[1].conditions[0].data);
    assert!(c.or() && c.function == 74 && c.operator() == 0);
    assert_eq!(c.param1 & 0xff_ffff, id(&o, "g_a"));
    let c = fo4_plugin::condition::Ctda::from_bytes(&st.entries[1].conditions[1].data);
    assert_eq!(
        c.comparison(),
        fo4_plugin::condition::Comparison::Global((1 << 24) | id(&o, "g_b"))
    );
    let c = fo4_plugin::condition::Ctda::from_bytes(
        &q.stage(20).unwrap().entries[0].conditions[0].data,
    );
    assert_eq!((c.run_on, c.param3, c.param1), (5, 0, 0x123));
    assert_eq!(q.next_alias, Some(2));
    let al = q.alias(0).unwrap();
    assert_eq!(
        al.forced_reference().unwrap().raw & 0xff_ffff,
        id(&o, "marker")
    );
    let v = q.vmad.map(|i| qr.data(&qr.subrecords[i])).unwrap();
    let v = Vmad::read(v, *b"QUST", "t", 0, &b).unwrap();
    let blk = v.quest.as_ref().unwrap();
    let frags: Vec<(u16, i32)> = blk
        .fragments
        .iter()
        .map(|f| (f.stage, f.log_entry))
        .collect();
    assert_eq!(frags, [(0, 0), (10, 0), (10, 1), (10, 2), (20, 0)]);
    assert_eq!(blk.aliases.len(), 1);
    assert_eq!(blk.aliases[0].object.alias, 0);
    assert_eq!(blk.aliases[0].object.form_id, qr.form_id);
    match &v.scripts[0].properties[0].value {
        PropertyValue::Object(x) => assert_eq!((x.alias, x.form_id), (0, qr.form_id)),
        other => panic!("{other:?}"),
    }
    // The cell's children as the store reads them.
    let ch = s.children(&key(id(&o, "room")), &b).unwrap();
    let mut got: Vec<(u32, u32)> = ch
        .active
        .iter()
        .map(|c| (c.key.object_id, c.group_kind))
        .collect();
    got.sort_unstable();
    assert_eq!(
        got,
        [
            (id(&o, "floor"), 9),
            (id(&o, "marker"), 8),
            (id(&o, "acti_1"), 8),
            (id(&o, "acti_2"), 8)
        ]
    );
}

#[test]
fn the_same_case_gives_the_same_bytes() {
    let a = built(&case()).bytes;
    let b = built(&case()).bytes;
    assert_eq!(a, b);
    assert_eq!(
        fo4_testplugin::sha256_hex(&a),
        fo4_testplugin::sha256_hex(&b)
    );
    assert_eq!(fo4_testplugin::sha256_hex(b"").len(), 64);
}

/// The offset of the first group whose label and kind are given.
fn group_at(bytes: &[u8], label: [u8; 4], kind: u32) -> usize {
    (0..bytes.len() - 16)
        .find(|&o| {
            &bytes[o..o + 4] == b"GRUP"
                && bytes[o + 8..o + 12] == label
                && bytes[o + 12..o + 16] == kind.to_le_bytes()
        })
        .unwrap()
}
fn record_at(bytes: &[u8], form_id: u32) -> usize {
    (0..bytes.len() - 16)
        .find(|&o| bytes[o + 12..o + 16] == form_id.to_le_bytes() && bytes[o..o + 4] != *b"GRUP")
        .unwrap()
}
fn errors_of(bytes: &[u8]) -> String {
    let r = check_alone("synthetic_lab.esp", bytes);
    assert!(!r.ok(), "a fault passed:\n{}", r.text());
    r.errors.join("\n")
}

#[test]
fn each_structural_fault_is_caught() {
    let o = built(&case());
    let good = o.bytes.clone();
    let own = 1u32 << 24;
    // A group size past its parent.
    let mut b = good.clone();
    let at = group_at(&b, *b"GLOB", 0);
    let size = u32::from_le_bytes(b[at + 4..at + 8].try_into().unwrap());
    b[at + 4..at + 8].copy_from_slice(&(size + 1).to_le_bytes());
    assert!(errors_of(&b).contains("size"));
    // A block label that the cell's id does not give.
    let room = own | id(&o, "room");
    let (blk, _) = interior_block(room);
    let mut b = good.clone();
    let at = group_at(&b, blk.to_le_bytes(), 2);
    b[at + 8..at + 12].copy_from_slice(&((blk + 1) % 10).to_le_bytes());
    assert!(errors_of(&b).contains("block"));
    // A reference in the persistent group without the persistent flag.
    let mut b = good.clone();
    let at = record_at(&b, own | id(&o, "marker"));
    b[at + 8..at + 12].copy_from_slice(&0u32.to_le_bytes());
    assert!(errors_of(&b).contains("persistent flag"));
    // An object id below the first.
    let mut b = good.clone();
    let at = record_at(&b, own | id(&o, "kw"));
    b[at + 12..at + 16].copy_from_slice(&(own | 0x7ff).to_le_bytes());
    assert!(errors_of(&b).contains("outside"));
    // A record of a master's index (an override).
    let mut b = good.clone();
    let at = record_at(&b, own | id(&o, "kw"));
    b[at + 12..at + 16].copy_from_slice(&id(&o, "kw").to_le_bytes());
    assert!(errors_of(&b).contains("not a new record"));
    // Two records of one FormID.
    let mut b = good.clone();
    let at = record_at(&b, own | id(&o, "g_b"));
    b[at + 12..at + 16].copy_from_slice(&(own | id(&o, "g_a")).to_le_bytes());
    assert!(errors_of(&b).contains("twice"));
    // The record count in HEDR.
    let mut b = good.clone();
    let at = 24 + 6 + 4;
    let n = u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    b[at..at + 4].copy_from_slice(&(n + 1).to_le_bytes());
    assert!(errors_of(&b).contains("HEDR"));
    // A FormID word of ours naming nothing (the ALFR of alias 0).
    let mut b = good.clone();
    let alfr = b.windows(4).position(|w| w == b"ALFR").unwrap();
    b[alfr + 6..alfr + 10].copy_from_slice(&(own | 0x7fff).to_le_bytes());
    assert!(errors_of(&b).contains("resolves to no record"));
    // A FormID word naming the wrong type (the global of a condition).
    let mut b = good.clone();
    let c = b.windows(4).position(|w| w == b"CTDA").unwrap();
    // The first CTDA (stage 10 entry 0) names g_a in parameter 1.
    b[c + 6 + 12..c + 6 + 16].copy_from_slice(&(own | id(&o, "kw")).to_le_bytes());
    assert!(errors_of(&b).contains("is a KYWD, not GLOB"));
    // A master name the reader refuses, and no master at all.
    let mut b = good.clone();
    let m = b.windows(8).position(|w| w == b"Base.esm").unwrap();
    b[m + 4] = b'/';
    assert!(errors_of(&b).contains("header"));
    // A top group out of order: QUST written before KYWD.
    let kw = group_at(&good, *b"KYWD", 0);
    let q = group_at(&good, *b"QUST", 0);
    let mut b = good[..kw].to_vec();
    b.extend(&good[q..]);
    b.extend(&good[kw..q]);
    assert!(errors_of(&b).contains("out of order"));
}

#[test]
fn case_faults_are_named_errors() {
    let l = Limits::default();
    let code = |edit: &dyn Fn(&mut Case)| {
        let mut c = case();
        edit(&mut c);
        build(&c, &l, &Budget::new(l.max_memory)).unwrap_err().code
    };
    assert_eq!(
        code(&|c| c.quests[0].aliases[0].forced_reference = Some("ours:nobody".into())),
        "CaseRole"
    );
    assert_eq!(
        code(&|c| c.quests[0].aliases[0].forced_reference = Some("ours:kw".into())),
        "CaseRoleType"
    );
    assert_eq!(
        code(&|c| c.quests[0].aliases[1].forced_reference = Some("Other.esm:000001".into())),
        "CaseMaster"
    );
    assert_eq!(
        code(&|c| c.cells[0].references[0].base = "Base.esm:1000000".into()),
        "CaseLink"
    );
    assert_eq!(
        code(&|c| c.quests[0].fragment_script = None),
        "CaseFragment"
    );
    assert_eq!(code(&|c| c.keywords[0].role = "g_a".into()), "CaseRole");
    assert_eq!(code(&|c| c.quests[0].aliases[1].id = 0), "CaseAlias");
    assert_eq!(
        code(&|c| c.quests[0].stages[1].entries[0].conditions[0].op = 8),
        "CaseCondition"
    );
    assert_eq!(
        code(&|c| c.quests[0].stages[1].entries[0].conditions[0].global = Some("ours:g_b".into())),
        "CaseCondition"
    );
    assert_eq!(code(&|c| c.first_object_id = 0x7ff), "CaseObjectId");
    assert_eq!(code(&|c| c.cells[0].flags = 0), "CaseCell");
    assert_eq!(code(&|c| c.masters.clear()), "CaseMasters");
    // Unknown fields are refused by the case file reader.
    let bad = CASE.replacen("\"author\"", "\"autor\"", 1);
    assert!(serde_json::from_str::<Case>(&bad).is_err());
}

#[test]
fn views_write_back_what_they_read() {
    let l = Lighting {
        ambient: [1, 2, 3, 4],
        directional: [5, 6, 7, 8],
        fog_near_color: [9, 10, 11, 12],
        fog_near: 1.0,
        fog_far: 2.0,
        rotation_xy: -3,
        rotation_z: 4,
        directional_fade: 0.5,
        fog_clip: 3.0,
        fog_power: 4.0,
        directional_ambient: [[1; 4], [2; 4], [3; 4], [4; 4], [5; 4], [6; 4]],
        specular: [7; 4],
        scale: 1.5,
        fog_far_color: [8; 4],
        fog_max: 0.25,
        light_fade_begin: 5.0,
        light_fade_end: 6.0,
        inherits: 0x79f,
    };
    let c = Cell {
        editor_id: None,
        name: Some(Text::Id(7)),
        flags: 0x401,
        lighting: l,
        template: 0x1234,
        water_height: f32::MAX,
    };
    let subs = c.encode(true).unwrap();
    assert_eq!(
        subs.iter()
            .find(|s| &s.signature == b"XCLL")
            .unwrap()
            .data
            .len(),
        92
    );
    let rec = record(b"CELL", &subs);
    assert_eq!(Cell::read(&rec, true).unwrap(), c);
    // A field in a place the view does not read is refused.
    let mut odd = subs.clone();
    odd.swap(1, 2);
    assert_eq!(
        Cell::read(&record(b"CELL", &odd), true).unwrap_err().code,
        "TestViewOrder"
    );
    let mut odd = subs.clone();
    odd[2].data.push(0);
    assert_eq!(
        Cell::read(&record(b"CELL", &odd), true).unwrap_err().code,
        "TestViewSize"
    );
    // Texts of the other kind are refused on both sides.
    assert_eq!(c.encode(false).unwrap_err().code, "TestViewText");
    let r = Refr {
        editor_id: Some(b"x".to_vec()),
        vmad: Some(vec![6, 0, 2, 0, 0, 0]),
        base: 0x14,
        primitive: None,
        layer: None,
        enable_parent: Some(fo4_testplugin::views::EnableParent {
            parent: 0x0100_0801,
            flags: 1,
            reserved: [0; 3],
        }),
        scale: Some(0.5),
        position: [1.0, 2.0, 3.0],
        rotation: [0.1, 0.2, 0.3],
    };
    assert_eq!(
        Refr::read(&record(b"REFR", &r.encode().unwrap())).unwrap(),
        r
    );
    let a = Acti {
        editor_id: b"a".to_vec(),
        vmad: None,
        bounds: [-1, -2, -3, 4, 5, 6],
        name: Some(Text::Bytes(b"n".to_vec())),
        marker_color: [1, 2, 3, 0],
        flags: 0x10,
    };
    assert_eq!(
        Acti::read(&record(b"ACTI", &a.encode(false).unwrap()), false).unwrap(),
        a
    );
    assert_eq!(
        Glob::read(&record(b"KYWD", &[])).unwrap_err().code,
        "RecordTypeMismatch"
    );
}

/// A record of `subs` read back through the plugin reader.
fn record(sig: &[u8; 4], subs: &[fo4_plugin::writer::OwnedSubrecord]) -> fo4_plugin::Record {
    let l = Limits::default();
    let b = Budget::new(1 << 24);
    let borrowed: Vec<_> = subs.iter().map(|s| s.borrow()).collect();
    let bytes = fo4_plugin::writer::encode_record(
        &fo4_plugin::writer::RecordModel {
            signature: *sig,
            flags: 0,
            form_id: 0x0100_0800,
            revision: 0,
            version: 131,
            unknown: 0,
            subrecords: &borrowed,
            compress: false,
        },
        &l,
        &b,
    )
    .unwrap();
    // Read through a one-record plugin with a stand-in master.
    let mut plugin = stand_in_master("t.esp").bytes;
    plugin[8..12].copy_from_slice(&0u32.to_le_bytes());
    let mut group = b"GRUP".to_vec();
    group.extend(((24 + bytes.len()) as u32).to_le_bytes());
    group.extend(sig);
    group.extend([0; 12]);
    group.extend(&bytes);
    plugin.extend(group);
    let src = fo4_core::SliceSource {
        name: "t.esp",
        bytes: &plugin,
    };
    let h = fo4_plugin::Header::read("t.esp", &src, &l, &b).unwrap();
    let mut out = None;
    fo4_plugin::scan(&src, &h, &l, |r, _| {
        out = Some(r);
        Ok(())
    })
    .unwrap();
    out.unwrap()
}

#[test]
fn fixed_object_ids_keep_earlier_ids_and_flags_reach_the_record() {
    let base = built(&case());
    let mut c = case();
    // A later version adds a reference in the middle of the case with an
    // id above every earlier one: no earlier id moves.
    let mut extra = c.cells[0].references[0].clone();
    extra.role = "floor_2".into();
    extra.object_id = Some(0x900);
    extra.disabled = true;
    extra.position = [256.0, 0.0, 0.0];
    c.cells[0].references.insert(1, extra);
    let o = built(&c);
    for e in &base.ids {
        assert_eq!(id(&o, &e.role), id(&base, &e.role), "{}", e.role);
    }
    assert_eq!(id(&o, "floor_2"), 0x900);
    let r = check_alone("synthetic_lab.esp", &o.bytes);
    assert!(r.ok(), "{}", r.text());
    let s = store(&o.bytes);
    let b = Budget::new(1 << 24);
    let rec = s.raw(&key(0x900), &b).unwrap().unwrap();
    assert_eq!(rec.flags, fo4_testplugin::plugin::INITIALLY_DISABLED);
    // The header's next object id is past the highest id.
    assert_eq!(
        u32::from_le_bytes(o.bytes[24 + 6 + 8..24 + 6 + 12].try_into().unwrap()),
        0x901
    );
    // An id used twice, or below the first object id, is refused.
    let l = Limits::default();
    let mut d = c.clone();
    d.cells[0].references[1].object_id = Some(id(&base, "g_a"));
    assert_eq!(
        build(&d, &l, &Budget::new(l.max_memory)).unwrap_err().code,
        "CaseObjectId"
    );
    d.cells[0].references[1].object_id = Some(0x7ff);
    assert_eq!(
        build(&d, &l, &Budget::new(l.max_memory)).unwrap_err().code,
        "CaseObjectId"
    );
}

/// A condition whose alias bit (0x02) is set names an alias index in its
/// parameter, not a FormID (`cond_flag_parameters_v1`): the FormID check
/// leaves it unchecked; without the bit a zero parameter is a FormID zero.
#[test]
fn alias_flagged_parameters_are_not_formids() {
    let with = |flags: u8| -> String {
        let mut v: serde_json::Value = serde_json::from_str(CASE).unwrap();
        let stages = v["quests"][0]["stages"].as_array_mut().unwrap();
        stages.push(serde_json::json!({"stage": 30, "entries": [{"conditions": [
            {"function": 1, "op": 4, "value": 178.0, "param1": 0, "run_on": 2,
             "reference": "ours:marker", "flags": flags}
        ]}]}));
        let c: Case = serde_json::from_value(v).unwrap();
        let o = built(&c);
        let r = check_alone("synthetic_lab.esp", &o.bytes);
        assert_eq!(r.ok(), flags & 0x02 != 0, "{}", r.text());
        r.text()
    };
    assert!(with(0x02).contains("parameters of function 1"));
    assert!(with(0).contains("function 1 parameter 1: FormID zero"));
}
