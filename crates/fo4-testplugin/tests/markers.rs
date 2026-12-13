//! A synthetic markers cell built, read back and checked: references that
//! store a primitive (XPRM) as collision markers of a master base and as
//! triggers of activators of ours with enter and leave scripts, the
//! layer word (XTRI), the initially-disabled flag, and the faults the
//! builder, the view and the checks name. No game data: the master is a
//! stand-in named `Base.esm` and every role is ours.
use fo4_core::{Budget, Limits, ReadAt};
use fo4_plugin::typed::Store;
use fo4_plugin::vmad::{PropertyValue, Vmad};
use fo4_testplugin::case::{build, Case, Output};
use fo4_testplugin::check::{check_alone, stand_in_master, Owned};
use fo4_testplugin::plugin::{INITIALLY_DISABLED, PERSISTENT};
use fo4_testplugin::views::{Acti, Primitive, Refr};

const CASE: &str = r#"{
  "plugin": "synthetic_markers.esp",
  "masters": ["Base.esm"],
  "activators": [
    {"role": "trig_box", "editor_id": "mkTrigBox", "bounds": [0, 0, 0, 0, 0, 0], "marker_color": [204, 76, 51, 0],
     "scripts": [{"name": "mk_trigger", "events": ["OnTriggerEnter", "OnTriggerLeave"],
                  "properties": [{"name": "pTag", "value": {"int": 1}}]}]},
    {"role": "trig_sphere", "editor_id": "mkTrigSphere", "bounds": [0, 0, 0, 0, 0, 0], "marker_color": [204, 76, 51, 0],
     "scripts": [{"name": "mk_trigger", "events": ["OnTriggerEnter", "OnTriggerLeave"],
                  "properties": [{"name": "pTag", "value": {"int": 2}}]}]}
  ],
  "cells": [{
    "role": "room", "editor_id": "mkRoom",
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
      {"role": "m_box", "base": "Base.esm:000D00", "position": [0, 256, 16],
       "primitive": {"kind": 1, "bounds": [128, 128, 16], "color": [1, 1, 0], "word6": 0.3}},
      {"role": "m_wall", "editor_id": "mkWall", "base": "Base.esm:000D00", "persistent": true, "disabled": true,
       "position": [256, 256, 128], "rotation": [1.570796, 0, 0], "layer": 49,
       "primitive": {"kind": 1, "bounds": [128, 128, 16], "color": [1, 1, 0], "word6": 0.3}},
      {"role": "m_sphere", "base": "Base.esm:000D00", "position": [-256, 256, 0],
       "primitive": {"kind": 2, "bounds": [64, 64, 64], "color": [1, 1, 0], "word6": 0.3}},
      {"role": "t_box", "editor_id": "mkTBoxRef", "base": "ours:trig_box", "persistent": true, "position": [0, -256, 30],
       "primitive": {"kind": 1, "bounds": [100, 20, 100], "color": [0.8, 0.298, 0.2], "word6": 0.3}},
      {"role": "t_sphere", "editor_id": "mkTSphereRef", "base": "ours:trig_sphere", "persistent": true,
       "position": [256, -256, 0],
       "primitive": {"kind": 2, "bounds": [100, 100, 100], "color": [0.8, 0.298, 0.2], "word6": 0.3}}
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
            "synthetic_markers.esp".into(),
            Box::new(Owned {
                name: "synthetic_markers.esp".into(),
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
        plugin: "synthetic_markers.esp".into(),
        object_id: id,
    }
}
fn record_at(bytes: &[u8], form_id: u32) -> usize {
    (0..bytes.len() - 16)
        .find(|&o| bytes[o + 12..o + 16] == form_id.to_le_bytes() && bytes[o..o + 4] != *b"GRUP")
        .unwrap()
}
/// The offset of the first `tag` subrecord's data after `from`.
fn sub_at(bytes: &[u8], from: usize, tag: &[u8; 4]) -> usize {
    from + bytes[from..].windows(4).position(|w| w == tag).unwrap() + 6
}

#[test]
fn the_markers_case_builds_and_passes_every_check() {
    let o = built(&case());
    let r = check_alone("synthetic_markers.esp", &o.bytes);
    assert!(r.ok(), "{}", r.text());
    // Both trigger scripts are named with the events they must handle.
    let t: Vec<_> = o
        .scripts
        .iter()
        .filter(|s| s.script == "mk_trigger")
        .collect();
    assert_eq!(t.len(), 2);
    assert!(t.iter().all(|s| s.attached == "object"
        && s.events == ["OnTriggerEnter", "OnTriggerLeave"]
        && s.properties == [("pTag".to_string(), "int".to_string())]));
    // A script without events keeps the contract's earlier shape.
    let json = serde_json::to_string(&o.scripts).unwrap();
    assert_eq!(json.matches("\"events\"").count(), 2);
}

#[test]
fn primitives_layers_and_flags_read_back_as_written() {
    let o = built(&case());
    let s = store(&o.bytes);
    let b = Budget::new(1 << 24);
    let raw = |role: &str| s.raw(&key(id(&o, role)), &b).unwrap().unwrap();
    let m = Refr::read(&raw("m_box")).unwrap();
    assert_eq!(
        m.primitive,
        Some(Primitive {
            bounds: [128.0, 128.0, 16.0],
            color: [1.0, 1.0, 0.0],
            word6: 0.3,
            kind: 1
        })
    );
    assert_eq!((m.base, m.layer), (0x000D00, None));
    let w = raw("m_wall");
    assert_eq!(w.flags, PERSISTENT | INITIALLY_DISABLED);
    let wv = Refr::read(&w).unwrap();
    assert_eq!(wv.layer, Some(49));
    assert_eq!(wv.editor_id.as_deref(), Some(&b"mkWall"[..]));
    // The subrecords stand in the view's order.
    let tags: Vec<[u8; 4]> = w.subrecords.iter().map(|x| x.signature).collect();
    assert_eq!(tags, [*b"EDID", *b"NAME", *b"XPRM", *b"XTRI", *b"DATA"]);
    let sp = Refr::read(&raw("m_sphere")).unwrap().primitive.unwrap();
    assert_eq!((sp.kind, sp.bounds), (2, [64.0; 3]));
    // A trigger names its activator, whose VMAD holds the tag.
    let t = Refr::read(&raw("t_box")).unwrap();
    assert_eq!(t.base, (1 << 24) | id(&o, "trig_box"));
    assert_eq!(t.primitive.unwrap().bounds, [100.0, 20.0, 100.0]);
    assert!(t.vmad.is_none());
    let a = Acti::read(&raw("trig_sphere"), false).unwrap();
    assert_eq!(a.marker_color, [204, 76, 51, 0]);
    let v = Vmad::read(a.vmad.as_ref().unwrap(), *b"ACTI", "t", 0, &b).unwrap();
    assert_eq!(v.scripts[0].properties[0].value, PropertyValue::Int(2));
}

#[test]
fn case_faults_of_primitives_are_named_errors() {
    let l = Limits::default();
    let code = |edit: &dyn Fn(&mut Case)| {
        let mut c = case();
        edit(&mut c);
        build(&c, &l, &Budget::new(l.max_memory)).unwrap_err().code
    };
    let p = |c: &mut Case| c.cells[0].references[1].primitive.as_mut().unwrap().clone();
    let set = |c: &mut Case, f: &dyn Fn(&mut fo4_testplugin::case::PrimitiveCase)| {
        let mut x = p(c);
        f(&mut x);
        c.cells[0].references[1].primitive = Some(x);
    };
    assert_eq!(code(&|c| set(c, &|x| x.kind = 6)), "CasePrimitive");
    assert_eq!(code(&|c| set(c, &|x| x.kind = 0)), "CasePrimitive");
    assert_eq!(code(&|c| set(c, &|x| x.bounds[2] = 0.0)), "CasePrimitive");
    assert_eq!(
        code(&|c| set(c, &|x| x.bounds[0] = f32::INFINITY)),
        "CasePrimitive"
    );
    assert_eq!(code(&|c| set(c, &|x| x.color[1] = 1.5)), "CasePrimitive");
    assert_eq!(
        code(&|c| set(c, &|x| {
            x.kind = 2;
            x.bounds = [64.0, 64.0, 32.0];
        })),
        "CasePrimitive"
    );
    let bad = CASE.replacen("\"word6\": 0.3}", "\"word6\": 0.3, \"shape\": 1}", 1);
    assert!(serde_json::from_str::<Case>(&bad).is_err());
}

#[test]
fn the_view_refuses_other_orders_and_sizes() {
    let r = Refr {
        editor_id: Some(b"x".to_vec()),
        vmad: None,
        base: 0xD00,
        primitive: Some(Primitive {
            bounds: [1.0, 2.0, 3.0],
            color: [0.0, 0.5, 1.0],
            word6: 0.45,
            kind: 3,
        }),
        layer: Some(31),
        enable_parent: Some(fo4_testplugin::views::EnableParent {
            parent: 0x0100_0801,
            flags: 1,
            reserved: [0; 3],
        }),
        scale: Some(2.0),
        position: [1.0, 2.0, 3.0],
        rotation: [0.1, 0.2, 0.3],
    };
    let subs = r.encode().unwrap();
    let tags: Vec<[u8; 4]> = subs.iter().map(|s| s.signature).collect();
    assert_eq!(
        tags,
        [*b"EDID", *b"NAME", *b"XPRM", *b"XTRI", *b"XESP", *b"XSCL", *b"DATA"]
    );
    let rec = record(&subs);
    assert_eq!(Refr::read(&rec).unwrap(), r);
    // XESP before XPRM (29 references of the base master) is outside.
    let mut odd = subs.clone();
    odd.swap(2, 4);
    assert_eq!(Refr::read(&record(&odd)).unwrap_err().code, "TestViewOrder");
    // An XPRM of another size is refused.
    let mut odd = subs.clone();
    odd[2].data.pop();
    assert_eq!(Refr::read(&record(&odd)).unwrap_err().code, "TestViewSize");
    // A subrecord the view does not write (an editor layer) is refused.
    let mut odd = subs.clone();
    odd.insert(
        3,
        fo4_plugin::writer::OwnedSubrecord::new(b"XLYR", vec![0; 4]),
    );
    assert_eq!(Refr::read(&record(&odd)).unwrap_err().code, "TestViewOrder");
}

#[test]
fn the_checks_catch_a_bad_primitive_and_a_wrong_base() {
    let o = built(&case());
    let own = 1u32 << 24;
    let errors = |bytes: &[u8]| {
        let r = check_alone("synthetic_markers.esp", bytes);
        assert!(!r.ok(), "a fault passed:\n{}", r.text());
        r.errors.join("\n")
    };
    // A kind word of 9 in the box marker's XPRM.
    let mut b = o.bytes.clone();
    let x = sub_at(&b, record_at(&b, own | id(&o, "m_box")), b"XPRM");
    b[x + 28..x + 32].copy_from_slice(&9u32.to_le_bytes());
    assert!(errors(&b).contains("XPRM is not a kind word"));
    // A trigger whose base is the cell: not a kind that stores a primitive.
    let mut b = o.bytes.clone();
    let n = sub_at(&b, record_at(&b, own | id(&o, "t_box")), b"NAME");
    b[n..n + 4].copy_from_slice(&(own | id(&o, "room")).to_le_bytes());
    assert!(errors(&b).contains("is a CELL, not ACTI or STAT"));
}

/// A REFR record of `subs` read back through the plugin reader.
fn record(subs: &[fo4_plugin::writer::OwnedSubrecord]) -> fo4_plugin::Record {
    let l = Limits::default();
    let b = Budget::new(1 << 24);
    let borrowed: Vec<_> = subs.iter().map(|s| s.borrow()).collect();
    let bytes = fo4_plugin::writer::encode_record(
        &fo4_plugin::writer::RecordModel {
            signature: *b"REFR",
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
    let mut plugin = stand_in_master("t.esp").bytes;
    plugin[8..12].copy_from_slice(&0u32.to_le_bytes());
    let mut group = b"GRUP".to_vec();
    group.extend(((24 + bytes.len()) as u32).to_le_bytes());
    group.extend(b"REFR");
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
