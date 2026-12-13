//! A synthetic talk stage built, read back and checked: the quest and
//! topic children groups, the views of the talk kinds, scenes written by
//! the engine's scene reader's inverse, and the faults the builder and
//! the checks name. No game data: the master is a stand-in named
//! `Base.esm` and every role is ours.
use fo4_core::{Budget, Limits, ReadAt};
use fo4_plugin::actor::Context;
use fo4_plugin::quest::Text;
use fo4_plugin::scen::Scene;
use fo4_plugin::typed::Store;
use fo4_plugin::vmad::Vmad;
use fo4_testplugin::case::{build, Case, Output};
use fo4_testplugin::check::{check_alone, stand_in_master, Owned};
use fo4_testplugin::plugin::{kind, INITIALLY_DISABLED, PERSISTENT};
use fo4_testplugin::talk::{Achr, Cond, Dial, Dlbr, Info, Npc, Response, Vtyp};

const CASE: &str = r#"{
  "plugin": "synthetic_talk.esp",
  "masters": ["Base.esm"],
  "globals": [{"role": "g_gate", "editor_id": "tsGate", "value": 0.0}],
  "cells": [{
    "role": "room", "editor_id": "tsRoom",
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
      {"role": "marker", "base": "Base.esm:000123", "persistent": true, "position": [256, 256, 0]}
    ],
    "actors": [{"role": "actor", "editor_id": "tsActorRef", "base": "ours:npc", "persistent": true,
                "position": [0, 128, 0], "rotation": [0, 0, 3.0]}]
  }],
  "quests": [{
    "role": "q", "editor_id": "tsQuest", "priority": 90,
    "fragment_script": "ts_frag",
    "fragment_properties": [{"name": "pScene", "value": {"object": "ours:s_timer"}}],
    "stages": [{"stage": 10, "entries": [{"fragment": "Frag_10_0"}]}, {"stage": 20, "entries": [{"fragment": "Frag_20_0"}]}],
    "aliases": [{"id": 0, "name": "Actor", "forced_reference": "ours:actor", "scripts": [{"name": "ts_alias"}]}],
    "branches": [{"role": "br", "editor_id": "tsBranch", "flags": 1, "start": "ours:t_branch"}],
    "topics": [
      {"role": "t_greet", "editor_id": "tsGreet", "data": [0, 7, 116, 0], "subtype": "GREE", "lines": [
        {"role": "l_greet", "stage_fields": [10, 20], "responses": [{"text": "Hello there."}],
         "conditions": [{"function": 72, "op": 0, "value": 1.0, "param1": "ours:npc"},
                        {"function": 72, "op": 0, "value": 1.0, "param1": "Base.esm:000400", "run_on": 1}]},
        {"role": "l_greet_2", "responses": [{"text": "One."}, {"text": "Two."}]}
      ]},
      {"role": "t_hello", "data": [0, 7, 86, 0], "subtype": "HELO", "lines": [
        {"role": "l_hello", "flags": 2, "responses": [{"text": "Hi."}],
         "fragment_script": "ts_info_hello", "begin": "Fragment_Begin", "end": "Fragment_End",
         "conditions": [{"function": 72, "op": 0, "value": 1.0, "param1": "ours:npc"}]}
      ]},
      {"role": "t_branch", "data": [0, 0, 0, 0], "subtype": "CUST", "branch": "ours:br", "lines": [
        {"role": "l_branch", "responses": [{"text": "Branch."}]}
      ]},
      {"role": "t_line", "data": [0, 2, 16, 0], "subtype": "SCEN", "lines": [
        {"role": "l_line", "stage_fields": [-1, 20], "responses": [{"text": "A scene line."}]}]},
      {"role": "t_p1", "data": [0, 2, 15, 0], "subtype": "SCEN", "lines": [{"role": "l_p1", "prompt": "One", "responses": [{"text": "p1"}]}]},
      {"role": "t_p2", "data": [0, 2, 15, 0], "subtype": "SCEN", "lines": [{"role": "l_p2", "prompt": "Two", "responses": [{"text": "p2"}]}]},
      {"role": "t_p3", "data": [0, 2, 15, 0], "subtype": "SCEN", "lines": [{"role": "l_p3", "prompt": "Three", "responses": [{"text": "p3"}]}]},
      {"role": "t_p4", "data": [0, 2, 15, 0], "subtype": "SCEN", "lines": [{"role": "l_p4", "prompt": "Four", "responses": [{"text": "p4"}]}]}
    ],
    "scenes": [
      {"role": "s_timer", "editor_id": "tsTimers", "flags": 5, "vnam": "03000000030000000300000003000000",
       "stage_fields": [10, 20],
       "actors": [{"alias": 0, "lnam": 4, "dnam": 10}],
       "fragment_script": "ts_scene", "begin": "Fragment_Begin", "end": "Fragment_End",
       "phases": [
         {"begin": "Fragment_Phase_00_Begin"},
         {"end": "Fragment_Phase_01_End", "stage_fields": [-1, 10]},
         {"completion": [{"function": 74, "op": 0, "value": 1.0, "param1": "ours:g_gate"}]},
         {"start": [{"function": 550, "op": 0, "value": 1.0, "param1": "ours:s_timer", "param2": 2}]},
         {"completion": [{"function": 1, "op": 4, "value": 350.0, "param1": "ours:marker", "run_on": 2, "reference": "Base.esm:000500"}]}
       ],
       "actions": [
         {"kind": "timer", "alias": 0, "start": 0, "end": 1, "seconds": 2.0},
         {"kind": "line", "alias": 0, "flags": 163840, "start": 2, "end": 2, "topic": "ours:t_line", "dmax": 10.0, "dmin": 1.0},
         {"kind": "timer", "alias": 0, "start": 3, "end": 3, "seconds": 5.0, "tnam": 1.0}
       ]},
      {"role": "s_choice", "editor_id": "tsChoice", "flags": 4, "vnam": "03000000030000000300000003000000",
       "actors": [{"alias": 0, "lnam": 4, "dnam": 10}],
       "phases": [{}, {}],
       "actions": [
         {"kind": "player_dialogue", "alias": 0, "flags": 2261120, "start": 0, "end": 0,
          "choices": ["ours:t_p1", "ours:t_p2", "ours:t_p3", "ours:t_p4"],
          "answers": ["ours:t_p4", "ours:t_p3", "ours:t_p2", "ours:t_p1"], "target": 0},
         {"kind": "npc_response", "alias": 0, "flags": 163840, "start": 1, "end": 1,
          "choices": ["ours:t_line", "ours:t_line", "ours:t_line", "ours:t_line"]}
       ]}
    ]
  }],
  "voice_types": [{"role": "vt", "editor_id": "tsVoice"}],
  "npcs": [{
    "role": "npc", "editor_id": "tsActor", "bounds": [0, 0, 0, 0, 0, 0], "flags": 8,
    "acbs_4": "00000100000000002300", "acbs_16": "00000000",
    "template": "Base.esm:000100", "template_flags": 7070, "voice_type": "ours:vt",
    "race": "Base.esm:000200", "class": "Base.esm:000300",
    "prps": "0102000000000000", "aidt": "000000000000000000000000000000000000000000000000",
    "dnam": "0000000000000000", "nam5": "ff00", "nam6": "0000803f", "nam4": "0000803f",
    "mwgt": "000000000000000000000000", "nam8": "01000000", "qnam": "00000000000000000000000000000000"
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
            "synthetic_talk.esp".into(),
            Box::new(Owned {
                name: "synthetic_talk.esp".into(),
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
        plugin: "synthetic_talk.esp".into(),
        object_id: id,
    }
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
fn errors_of(bytes: &[u8]) -> String {
    let r = check_alone("synthetic_talk.esp", bytes);
    assert!(!r.ok(), "a fault passed:\n{}", r.text());
    r.errors.join("\n")
}

#[test]
fn the_talk_case_builds_and_passes_every_check() {
    let o = built(&case());
    let r = check_alone("synthetic_talk.esp", &o.bytes);
    assert!(r.ok(), "{}", r.text());
    let roles: Vec<&str> = o.ids.iter().map(|i| i.role.as_str()).collect();
    // Cells with their references and actors, quests, then each quest's
    // branches, topics with their lines and scenes, voice types, actor
    // bases.
    assert_eq!(
        &roles[..6],
        ["g_gate", "room", "floor", "marker", "actor", "q"]
    );
    assert_eq!(&roles[6..9], ["br", "t_greet", "l_greet"]);
    assert_eq!(
        &roles[roles.len() - 4..],
        ["s_timer", "s_choice", "vt", "npc"]
    );
    // What the scripts must hold.
    let hello = o
        .scripts
        .iter()
        .find(|s| s.script == "ts_info_hello")
        .unwrap();
    assert_eq!(
        (hello.attached.as_str(), hello.record.as_str()),
        ("info fragments", "l_hello")
    );
    assert_eq!(hello.functions, ["Fragment_Begin", "Fragment_End"]);
    let scene = o.scripts.iter().find(|s| s.script == "ts_scene").unwrap();
    assert_eq!(
        scene.functions,
        [
            "Fragment_Begin",
            "Fragment_End",
            "Fragment_Phase_00_Begin",
            "Fragment_Phase_01_End"
        ]
    );
    let frag = o.scripts.iter().find(|s| s.script == "ts_frag").unwrap();
    assert_eq!(
        frag.properties,
        [("pScene".to_string(), "object".to_string())]
    );
}

#[test]
fn quest_and_topic_children_groups_follow_their_records() {
    let o = built(&case());
    let b = &o.bytes;
    let own = 1u32 << 24;
    let q = own | id(&o, "q");
    let at = group_at(b, q.to_le_bytes(), kind::QUEST_CHILDREN);
    // Right after the quest record.
    let quest = (0..at)
        .rev()
        .find(|&x| &b[x..x + 4] == b"QUST" && b[x + 12..x + 16] == q.to_le_bytes())
        .unwrap();
    let size = u32::from_le_bytes(b[quest + 4..quest + 8].try_into().unwrap()) as usize;
    assert_eq!(quest + 24 + size, at);
    // Inside: the branch first, then the topics each with its lines, then
    // the scenes.
    let end = at + u32::from_le_bytes(b[at + 4..at + 8].try_into().unwrap()) as usize;
    let mut o2 = at + 24;
    let mut seen = Vec::new();
    while o2 < end {
        let sz = u32::from_le_bytes(b[o2 + 4..o2 + 8].try_into().unwrap()) as usize;
        if &b[o2..o2 + 4] == b"GRUP" {
            let k = u32::from_le_bytes(b[o2 + 12..o2 + 16].try_into().unwrap());
            assert_eq!(k, kind::TOPIC_CHILDREN);
            seen.push("G7".to_string());
            o2 += sz;
        } else {
            seen.push(String::from_utf8_lossy(&b[o2..o2 + 4]).into_owned());
            o2 += 24 + sz;
        }
    }
    let want: Vec<String> = ["DLBR"]
        .into_iter()
        .chain(std::iter::repeat_n(["DIAL", "G7"], 8).flatten())
        .chain(["SCEN", "SCEN"])
        .map(String::from)
        .collect();
    assert_eq!(seen, want);
    // The topic group carries the topic's FormID.
    let t = own | id(&o, "t_greet");
    group_at(b, t.to_le_bytes(), kind::TOPIC_CHILDREN);
}

#[test]
fn talk_records_read_back_as_the_case_wrote_them() {
    let o = built(&case());
    let s = store(&o.bytes);
    let b = Budget::new(1 << 24);
    let raw = |role: &str| s.raw(&key(id(&o, role)), &b).unwrap().unwrap();
    let own = 1u32 << 24;
    let d = Dial::read(&raw("t_greet"), false).unwrap();
    assert_eq!((d.subtype, d.info_count, d.priority), (*b"GREE", 2, 50.0));
    assert_eq!(d.quest, own | id(&o, "q"));
    let d = Dial::read(&raw("t_branch"), false).unwrap();
    assert_eq!(d.branch, Some(own | id(&o, "br")));
    let br = Dlbr::read(&raw("br")).unwrap();
    assert_eq!((br.start, br.flags), (own | id(&o, "t_branch"), 1));
    let i = Info::read(&raw("l_greet"), false).unwrap();
    assert_eq!(i.stage_fields, Some([10, 20]));
    assert_eq!(i.conditions.len(), 2);
    assert_eq!(i.responses[0].text, Text::Bytes(b"Hello there.".to_vec()));
    assert_eq!(i.responses[0].trda[4], 1);
    let two = Info::read(&raw("l_greet_2"), false).unwrap();
    assert_eq!(two.responses[1].trda[4], 2);
    assert_eq!(two.responses[1].nam9, None);
    let h = Info::read(&raw("l_hello"), false).unwrap();
    let v = Vmad::read(h.vmad.as_ref().unwrap(), *b"INFO", "t", 0, &b).unwrap();
    let blk = v.info.unwrap();
    assert_eq!(blk.flags, 3);
    assert_eq!(blk.fragments[1].1.function, b"Fragment_End");
    let p = Info::read(&raw("l_p1"), false).unwrap();
    assert_eq!(p.prompt, Some(Text::Bytes(b"One".to_vec())));
    // Scenes, read by the engine's reader.
    let sr = raw("s_timer");
    let order = s.order();
    let sc = Scene::read(&sr, Context { order, plugin: 1 }, &b).unwrap();
    assert_eq!((sc.flags, sc.phases.len(), sc.actions.len()), (5, 5, 3));
    assert_eq!(sc.inam, 3);
    assert_eq!(sc.actions[0].float(b"SNAM"), Some(2.0));
    assert_eq!(sc.actions[0].field(b"TNAM").map(|f| f.data.len()), None);
    assert_eq!(sc.actions[2].float(b"TNAM"), Some(1.0));
    assert_eq!(sc.actions[1].kind, 0);
    assert_eq!(sc.phases[1].scqs.as_deref(), Some(&[0xff, 0xff, 10, 0][..]));
    assert_eq!(sc.phases[3].start[0].ctda.function, 550);
    let c = &sc.phases[4].completion[0].ctda;
    assert_eq!(
        (c.function, c.run_on, c.reference, c.operator()),
        (1, 2, 0x500, 4)
    );
    assert_eq!(
        sc.trailer.iter().map(|k| k.tag).collect::<Vec<_>>(),
        [*b"VNAM", *b"SCQS", *b"XNAM"]
    );
    let v = Vmad::read(
        sr.data(&sr.subrecords[sc.vmad.unwrap()]),
        *b"SCEN",
        "t",
        0,
        &b,
    )
    .unwrap();
    let blk = v.scene.unwrap();
    assert_eq!(
        blk.phases
            .iter()
            .map(|p| (p.phase, p.flags))
            .collect::<Vec<_>>(),
        [(0, 1), (1, 2)]
    );
    let ch = Scene::read(&raw("s_choice"), Context { order, plugin: 1 }, &b).unwrap();
    let tags: Vec<[u8; 4]> = ch.actions[0].fields.iter().map(|f| f.tag).collect();
    assert_eq!(
        tags,
        [
            *b"PTOP", *b"NTOP", *b"NETO", *b"QTOP", *b"NPOT", *b"NNGT", *b"NNUT", *b"NQUT",
            *b"DTGT"
        ]
    );
    assert_eq!(ch.actions[1].kind, 5);
    // The actor base, compressed as the base master stores them.
    let nr = raw("npc");
    assert_ne!(nr.flags & fo4_plugin::COMPRESSED, 0);
    let n = Npc::read(&nr, false).unwrap();
    assert_eq!(n.voice_type, Some(own | id(&o, "vt")));
    let slots = n.template_slots.unwrap();
    for (k, x) in slots.iter().enumerate() {
        assert_eq!(*x != 0, 7070 >> k & 1 != 0);
    }
    assert_eq!(Vtyp::read(&raw("vt")).unwrap().editor_id, b"tsVoice");
    // The placed actor, persistent, read back as the cell's child.
    let ar = raw("actor");
    assert_eq!(ar.flags, PERSISTENT);
    let a = Achr::read(&ar).unwrap();
    assert_eq!(a.base, own | id(&o, "npc"));
    let ch = s.children(&key(id(&o, "room")), &b).unwrap();
    assert!(ch
        .excluded
        .iter()
        .any(|c| c.key.object_id == id(&o, "actor") && c.group_kind == 8));
}

#[test]
fn talk_faults_are_caught() {
    let o = built(&case());
    let good = o.bytes.clone();
    let own = 1u32 << 24;
    // A quest children group whose label names another quest.
    let mut b = good.clone();
    let q = own | id(&o, "q");
    let at = group_at(&b, q.to_le_bytes(), kind::QUEST_CHILDREN);
    b[at + 8..at + 12].copy_from_slice(&(q + 1).to_le_bytes());
    assert!(errors_of(&b).contains("does not follow the quest"));
    // A topic group whose label names another topic.
    let mut b = good.clone();
    let t = own | id(&o, "t_greet");
    let at = group_at(&b, t.to_le_bytes(), kind::TOPIC_CHILDREN);
    b[at + 8..at + 12].copy_from_slice(&(t + 1).to_le_bytes());
    assert!(errors_of(&b).contains("does not follow the topic"));
    // A TIFC that is not the count of the topic's lines.
    let mut b = good.clone();
    let tifc = b.windows(4).position(|w| w == b"TIFC").unwrap();
    b[tifc + 6] += 1;
    assert!(errors_of(&b).contains("TIFC"));
    // A TIQS naming a stage the quest does not hold.
    let mut b = good.clone();
    let tiqs = b.windows(4).position(|w| w == b"TIQS").unwrap();
    b[tiqs + 6..tiqs + 8].copy_from_slice(&30i16.to_le_bytes());
    assert!(errors_of(&b).contains("stage 30 not held"));
    // A scene action topic naming a line.
    let mut b = good.clone();
    let data = b.windows(4).position(|w| w == b"PTOP").unwrap();
    b[data + 6..data + 10].copy_from_slice(&(own | id(&o, "l_p1")).to_le_bytes());
    assert!(errors_of(&b).contains("is a INFO, not DIAL"));
}

#[test]
fn talk_case_faults_are_named_errors() {
    let l = Limits::default();
    let code = |edit: &dyn Fn(&mut Case)| {
        let mut c = case();
        edit(&mut c);
        build(&c, &l, &Budget::new(l.max_memory)).unwrap_err().code
    };
    assert_eq!(
        code(&|c| c.quests[0].topics[0].lines[0].stage_fields = Some([10, 30])),
        "CaseStageField"
    );
    assert_eq!(
        code(&|c| c.quests[0].scenes[0].actors[0].alias = 3),
        "CaseAlias"
    );
    // The ACHR view writes no layer and no primitive.
    assert_eq!(code(&|c| c.cells[0].actors[0].layer = Some(1)), "CaseActor");
    assert_eq!(
        code(&|c| c.quests[0].scenes[0].actions[0].kind = "dance".into()),
        "CaseAction"
    );
    assert_eq!(
        code(&|c| c.quests[0].scenes[1].actions[0].answers.clear()),
        "CaseAction"
    );
    assert_eq!(
        code(&|c| c.quests[0].scenes[0].actions[0].end = 9),
        "CaseAction"
    );
    assert_eq!(
        code(&|c| c.quests[0].scenes[0].actions[1].topic = Some("ours:l_line".into())),
        "CaseRoleType"
    );
    assert_eq!(
        code(&|c| c.npcs[0].template_flags = 1 << 13),
        "CaseTemplate"
    );
    assert_eq!(code(&|c| c.npcs[0].aidt = "00".into()), "CaseHex");
    assert_eq!(
        code(&|c| c.quests[0].topics[0].subtype = "GREET".into()),
        "CaseTopic"
    );
    assert_eq!(
        code(&|c| c.quests[0].branches[0].start = "ours:l_line".into()),
        "CaseRoleType"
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
fn talk_views_write_back_what_they_read() {
    let i = Info {
        editor_id: Some(b"e".to_vec()),
        vmad: Some(vec![6, 0, 2, 0, 0, 0]),
        flags: 0x40,
        shared: Some(0x10),
        group: Some(0x11),
        responses: vec![Response {
            trda: [7; 20],
            text: Text::Id(9),
            nam2: b"n".to_vec(),
            nam3: Vec::new(),
            nam4: Vec::new(),
            nam9: Some([1; 8]),
        }],
        conditions: vec![Cond {
            data: [2; 32],
            cis1: None,
            cis2: Some(b"x".to_vec()),
        }],
        prompt: Some(Text::Id(3)),
        start_scene: Some(0x12),
        stage_fields: Some([-1, 5]),
        nam0: Vec::new(),
        inam: 1,
    };
    let rec = record(b"INFO", &i.encode(true).unwrap());
    assert_eq!(Info::read(&rec, true).unwrap(), i);
    // A field out of the grammar's place is refused.
    let mut odd = i.encode(true).unwrap();
    odd.swap(0, 1);
    assert_eq!(
        Info::read(&record(b"INFO", &odd), true).unwrap_err().code,
        "TestViewOrder"
    );
    let d = Dial {
        editor_id: None,
        name: Some(Text::Id(4)),
        priority: 50.0,
        branch: Some(1),
        quest: 2,
        keyword: Some(3),
        data: [0, 7, 0x74, 0],
        subtype: *b"GREE",
        info_count: 2,
    };
    assert_eq!(
        Dial::read(&record(b"DIAL", &d.encode(true).unwrap()), true).unwrap(),
        d
    );
    let n = Npc {
        editor_id: b"n".to_vec(),
        bounds: [-1, -2, -3, 1, 2, 3],
        flags: 8,
        acbs_4: [1; 10],
        template_flags: 0b101,
        acbs_16: [2; 4],
        voice_type: Some(5),
        template: 6,
        template_slots: Some(std::array::from_fn(
            |k| if k == 0 || k == 2 { 6 } else { 0 },
        )),
        race: 7,
        prps: vec![0; 16],
        inventory: vec![(8, 1), (9, -1)],
        aidt: [3; 24],
        class: 10,
        name: Some(Text::Bytes(b"N".to_vec())),
        dnam: [4; 8],
        nam5: [0xff, 0],
        nam6: [0, 0, 0x80, 0x3f],
        nam4: [0, 0, 0x80, 0x3f],
        mwgt: [5; 12],
        nam8: [1, 0, 0, 0],
        outfit: Some(11),
        qnam: [6; 16],
    };
    assert_eq!(
        Npc::read(&record(b"NPC_", &n.encode(false).unwrap()), false).unwrap(),
        n
    );
    // COCT must count the CNTO entries.
    let mut odd = n.encode(false).unwrap();
    let c = odd.iter().position(|s| &s.signature == b"COCT").unwrap();
    odd[c].data = 3u32.to_le_bytes().to_vec();
    assert_eq!(
        Npc::read(&record(b"NPC_", &odd), false).unwrap_err().code,
        "TestViewCount"
    );
    let a = Achr {
        editor_id: None,
        vmad: None,
        base: 1,
        xlcm: Some(2),
        enable_parent: None,
        scale: Some(1.5),
        position: [1.0, 2.0, 3.0],
        rotation: [0.0, 0.0, 1.0],
    };
    assert_eq!(
        Achr::read(&record(b"ACHR", &a.encode().unwrap())).unwrap(),
        a
    );
    let v = Vtyp {
        editor_id: b"v".to_vec(),
        flags: 2,
    };
    assert_eq!(
        Vtyp::read(&record(b"VTYP", &v.encode().unwrap())).unwrap(),
        v
    );
    let br = Dlbr {
        editor_id: b"b".to_vec(),
        quest: 1,
        tnam: 0,
        flags: 1,
        start: 2,
    };
    assert_eq!(
        Dlbr::read(&record(b"DLBR", &br.encode().unwrap())).unwrap(),
        br
    );
}

#[test]
fn a_disabled_actor_is_written_initially_disabled_and_passes() {
    let mut c = case();
    c.cells[0].actors[0].disabled = true;
    c.quests[0].topics[0].lines[0].object_id = Some(0x900);
    let o = built(&c);
    let r = check_alone("synthetic_talk.esp", &o.bytes);
    assert!(r.ok(), "{}", r.text());
    assert_eq!(id(&o, "l_greet"), 0x900);
    let s = store(&o.bytes);
    let b = Budget::new(1 << 24);
    let a = s.raw(&key(id(&o, "actor")), &b).unwrap().unwrap();
    assert_eq!(a.flags, PERSISTENT | INITIALLY_DISABLED);
}
