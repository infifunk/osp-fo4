//! Confirmation batch 4 (osp-f4se-measure docs/cf4-preregistration.md):
//! the engine's answers for the two rules set as predictions before the run,
//! over synthetic records shaped like the batch's points (no game data). No
//! behaviour changes: each test runs the model as it stands.
//!
//! - `damage_dead_at_start_flag_dm1_v1`: seven placed actors with header flag
//!   0x200 read dead at the start, five without it stay open (alive only
//!   under the pending `damage_alive_at_start_v1`).
//! - `effect_addiction_odds_ef1_v1`: a dose raises its odds actor value by
//!   its own flag 0x4 entry's magnitude (15, 20, 25, 35 and 50 here, EF1 read
//!   only 25), doses stack, and a cure's entry without flag 0x4 brings the
//!   odds back to their base from any stacked value; HasSpell of the
//!   addiction spell stays false.
use super::effects::{acbs, alch, avif, entry, mgef, prps, rk, w, MAX};
use super::quest::{group, key, record, sub, Owned};
use crate::{
    avstore::{ActorValues, Holder, Role, Used},
    cond::{Facts, Party, StaticFacts},
    effects::{self, Switches},
    rules,
    world::World,
};
use fo4_core::{Budget, Limits, ReadAt};
use fo4_plugin::{effects as rec, typed::Store};

const HP: u32 = 0xa00;
const STR: u32 = 0xa01;
const END: u32 = 0xa02;
const AGI: u32 = 0xa03;
const COUNT: u32 = 0xa04;
/// Five odds actor values, one per family.
const ODDS: [u32; 5] = [0xa10, 0xa11, 0xa12, 0xa13, 0xa14];
const M_DOSE: [u32; 5] = [0xa20, 0xa21, 0xa22, 0xa23, 0xa24];
const M_CURE: [u32; 5] = [0xa30, 0xa31, 0xa32, 0xa33, 0xa34];
/// Six doses over the five odds values (two share the first), the batch's
/// magnitudes.
const DOSES: [(u32, usize, f32); 6] = [
    (0xa40, 0, 15.0),
    (0xa41, 0, 20.0),
    (0xa42, 1, 25.0),
    (0xa43, 2, 35.0),
    (0xa44, 3, 35.0),
    (0xa45, 4, 50.0),
];
/// A cure: one 9999 entry without flag 0x4 on every odds value.
const CURE: u32 = 0xa50;
const ADDSP: u32 = 0xa60;
const RACE: u32 = 0xa70;
const PB: u32 = 0xa71;
const NPC: u32 = 0xa72;
const CELL: u32 = 0xa80;
/// Seven placed actors with the flag, five without.
const FLAGGED: [u32; 7] = [0xa90, 0xa91, 0xa92, 0xa93, 0xa94, 0xa95, 0xa96];
const PLAIN: [u32; 5] = [0xaa0, 0xaa1, 0xaa2, 0xaa3, 0xaa4];

fn store() -> Store {
    let mut ids = vec![HP, STR, END, AGI, COUNT];
    ids.extend(ODDS);
    let avifs: Vec<u8> = ids.into_iter().flat_map(avif).collect();
    let race = record(b"RACE", RACE, &sub(b"EDID", b"R\0"));
    let npcs = [
        record(
            b"NPC_",
            PB,
            &[
                sub(b"EDID", b"P\0"),
                acbs(),
                sub(b"RNAM", &w(RACE)),
                prps(&[(STR, 5.0), (END, 5.0), (AGI, 5.0)]),
            ]
            .concat(),
        ),
        record(
            b"NPC_",
            NPC,
            &[sub(b"EDID", b"N\0"), acbs(), sub(b"RNAM", &w(RACE))].concat(),
        ),
    ]
    .concat();
    let det = rec::flag::DETRIMENTAL;
    let mut mgefs = Vec::new();
    for k in 0..5 {
        mgefs.extend(mgef(M_DOSE[k], det, 0, ODDS[k], &[]));
        mgefs.extend(mgef(M_CURE[k], 0, 0, ODDS[k], &[]));
    }
    let mut alchs = Vec::new();
    for (id, k, m) in DOSES {
        alchs.extend(alch(id, ADDSP, 0.1, &[entry(M_DOSE[k], m, 0, &[])]));
    }
    let cure: Vec<Vec<u8>> = M_CURE.iter().map(|&m| entry(m, 9999.0, 0, &[])).collect();
    alchs.extend(alch(CURE, 0, 0.0, &cure));
    let mut spit = vec![0u8; 36];
    spit[rec::SPELL_TYPE_AT..rec::SPELL_TYPE_AT + 4]
        .copy_from_slice(&w(rec::spell_type::ADDICTION));
    let spels = record(
        b"SPEL",
        ADDSP,
        &[sub(b"EDID", b"S\0"), sub(b"SPIT", &spit)].concat(),
    );
    let mut refs = Vec::new();
    for (ids, flag) in [(&FLAGGED[..], 0x200u32), (&PLAIN[..], 0)] {
        for &id in ids {
            let mut r = record(b"ACHR", id, &sub(b"NAME", &w(NPC)));
            r[8..12].copy_from_slice(&flag.to_le_bytes());
            refs.extend(r);
        }
    }
    let cell = record(b"CELL", CELL, &sub(b"EDID", b"Room\0"));
    let cells = group(
        2,
        [0; 4],
        &[
            cell,
            group(6, CELL.to_le_bytes(), &group(9, CELL.to_le_bytes(), &refs)),
        ]
        .concat(),
    );
    let mut hedr = 0.95f32.to_le_bytes().to_vec();
    hedr.extend(30u32.to_le_bytes());
    hedr.extend(0xaf0u32.to_le_bytes());
    let mut plugin = {
        let mut r = record(b"TES4", 0, &sub(b"HEDR", &hedr));
        r[8..12].copy_from_slice(&fo4_plugin::MASTER.to_le_bytes());
        r
    };
    for (sig, data) in [
        (*b"AVIF", avifs),
        (*b"RACE", race),
        (*b"NPC_", npcs),
        (*b"MGEF", mgefs),
        (*b"SPEL", spels),
        (*b"ALCH", alchs),
    ] {
        plugin.extend(group(0, sig, &data));
    }
    plugin.extend(group(0, *b"CELL", &cells));
    let sources: Vec<(String, Box<dyn ReadAt>)> =
        vec![("test.esm".into(), Box::new(Owned(plugin)))];
    Store::from_sources(
        fo4_core::Game::Fallout4,
        sources,
        Limits::default(),
        &Budget::new(8 << 20),
    )
    .unwrap()
}

/// The engine names one odds actor value a run (the role): the world of one
/// family.
fn world(s: &Store, odds: u32) -> World {
    let mut a = ActorValues::default();
    a.on = true;
    for (r, id) in [
        (Role::Health, HP),
        (Role::Strength, STR),
        (Role::Endurance, END),
        (Role::Agility, AGI),
        (Role::AddictionOdds, odds),
        (Role::AddictionCount, COUNT),
    ] {
        a.roles.insert(r, rk(id));
    }
    a.player_base = Some(key(PB));
    a.player_level = Some(a.start_level(s, MAX, &mut Used::new()).unwrap());
    let mut w = World::default();
    w.runstate.avs = a;
    w.effects.sw = Switches {
        on: true,
        duration_real: true,
        instant: true,
        stack_add: true,
        addiction_odds: true,
        ..Switches::default()
    };
    w
}

fn odds(s: &Store, w: &mut World, av: u32) -> f32 {
    effects::advance(w);
    w.runstate
        .avs
        .value(s, MAX, &Holder::Player, &rk(av), &mut Used::new())
        .unwrap()
}

fn eat(s: &Store, w: &mut World, item: u32) {
    effects::consume(
        s,
        MAX,
        w,
        &Holder::Player,
        &key(item),
        &mut effects::no_facts,
    );
}

#[test]
fn confirm_batch_4_odds_rise_by_each_magnitude_stack_and_the_cure_resets_fixed_before_the_run() {
    let s = store();
    let p = Holder::Player;
    for (item, k, m) in DOSES {
        let av = ODDS[k];
        let mut w = world(&s, av);
        let rest = -70.0;
        w.runstate.avs.set_base(&p, &rk(av), rest);
        // The batch's calls: fresh (cure, dose, cure, dose), plain (two
        // doses), fresh again (the cure from the stacked value, one dose).
        for _ in 0..2 {
            eat(&s, &mut w, CURE);
            assert!((odds(&s, &mut w, av) - rest).abs() < 1e-3);
            eat(&s, &mut w, item);
            assert!((odds(&s, &mut w, av) - (rest + m)).abs() < 1e-3, "{m}");
        }
        for n in 2..=3 {
            eat(&s, &mut w, item);
            assert!(
                (odds(&s, &mut w, av) - (rest + n as f32 * m)).abs() < 1e-3,
                "{m} x {n}"
            );
        }
        assert_eq!(
            effects::has_spell(&s, MAX, &mut w, &p, &rk(ADDSP)),
            Ok(false)
        );
        eat(&s, &mut w, CURE);
        assert!(
            (odds(&s, &mut w, av) - rest).abs() < 1e-3,
            "cure from {m} x 3"
        );
        eat(&s, &mut w, item);
        assert!((odds(&s, &mut w, av) - (rest + m)).abs() < 1e-3);
        assert!(w
            .effects
            .lines
            .iter()
            .any(|(_, l)| l.contains(rules::EFFECT_ADDICTION_ODDS_EF1)));
    }
}

#[test]
fn confirm_batch_4_the_dead_flag_at_the_start_fixed_before_the_run() {
    let s = store();
    let mut f = StaticFacts::new_game(&s, MAX).with_dead_at_start_flag();
    for id in FLAGGED {
        assert_eq!(f.state_dead(&Party::Record(key(id))), Ok(true));
    }
    // Without the flag: open, or alive under the pending reading.
    for id in PLAIN {
        assert!(f.state_dead(&Party::Record(key(id))).is_err());
    }
    let mut g = StaticFacts::new_game(&s, MAX)
        .with_dead_at_start_flag()
        .with_alive_at_start();
    for id in PLAIN {
        assert_eq!(g.state_dead(&Party::Record(key(id))), Ok(false));
    }
    for id in FLAGGED {
        assert_eq!(g.state_dead(&Party::Record(key(id))), Ok(true));
    }
}
