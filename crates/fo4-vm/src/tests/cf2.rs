//! Confirmation batch 2's predictions (CF2, fixed before its run; the
//! measuring harness's `docs/cf2-preregistration.md`), from the engine's
//! own inventory model over a synthetic plugin (no game data) shaped like
//! CF2's points: a templated weapon whose ammunition list gives 3 to 7 of
//! one ammo (flags 3), given 1 and 3 units; a use-all list with a maximum
//! count of 4 over six single-form entries, the first always giving and
//! the five others with a chance of none of 50; containers never opened,
//! one with fixed entries only and one with a leveled list too.
use super::it1::{cnto, vw, w};
use super::quest::{group, key, record, sub, Owned};
use crate::{
    avstore::{ActorValues, Holder},
    invstore::{Inventories, Readings, Used},
    rules,
};
use fo4_core::{Budget, Limits, ReadAt};
use fo4_plugin::typed::Store;
use std::collections::BTreeMap;

const AK: u32 = 0xC00;
/// Misc items: X0 to X7 (value 1 + index, weight 0.5 times index).
const X: [u32; 8] = [0xC01, 0xC02, 0xC03, 0xC04, 0xC05, 0xC06, 0xC07, 0xC08];
const L_AMMO: u32 = 0xC10;
const W_T: u32 = 0xC11;
/// A pick-one list of X0 or X1 (always gives); five lists of one of X2 to
/// X6 with LVLD 50; the use-all list, LVLM 4, over the six.
const L_FIRST: u32 = 0xC20;
const L_PIECE: [u32; 5] = [0xC21, 0xC22, 0xC23, 0xC24, 0xC25];
const L_M4: u32 = 0xC26;
/// A pick-one list of X6 or X7 (always gives).
const L_ONE: u32 = 0xC27;
const C_FIXED: u32 = 0xC30;
const C_LISTED: u32 = 0xC31;
const RACE: u32 = 0xC40;
const PB: u32 = 0xC41;
const CELL: u32 = 0xC50;
const R_FIXED: u32 = 0xC51;
const R_LISTED: u32 = 0xC52;
const MAX: u64 = 1 << 24;

fn lvlo(item: u32, count: u16) -> Vec<u8> {
    let mut d = 1u16.to_le_bytes().to_vec();
    d.extend([0, 0]);
    d.extend(w(item));
    d.extend(count.to_le_bytes());
    d.extend([0, 0]);
    sub(b"LVLO", &d)
}

fn lvli(id: u32, none: u8, lvlm: u8, flags: u8, entries: &[Vec<u8>]) -> Vec<u8> {
    let mut d = sub(b"EDID", b"L\0");
    d.extend(sub(b"LVLD", &[none]));
    d.extend(sub(b"LVLM", &[lvlm]));
    d.extend(sub(b"LVLF", &[flags]));
    d.extend(sub(b"LLCT", &[entries.len() as u8]));
    for e in entries {
        d.extend(e);
    }
    record(b"LVLI", id, &d)
}

fn store() -> Store {
    let ammo = record(b"AMMO", AK, &[sub(b"EDID", b"B\0"), vw(1, 0.0, 0)].concat());
    let misc: Vec<u8> = X
        .iter()
        .enumerate()
        .flat_map(|(n, i)| {
            record(
                b"MISC",
                *i,
                &[sub(b"EDID", b"M\0"), vw(1 + n as i32, 0.5 * n as f32, 0)].concat(),
            )
        })
        .collect();
    let mut dnam = w(AK);
    dnam.extend([0u8; 128]);
    let weap = record(
        b"WEAP",
        W_T,
        &[
            sub(b"EDID", b"W\0"),
            sub(b"OBTE", &w(1)),
            sub(b"LNAM", &w(L_AMMO)),
            sub(b"DNAM", &dnam),
        ]
        .concat(),
    );
    let three_to_seven: Vec<Vec<u8>> = (3..=7).map(|n| lvlo(AK, n)).collect();
    let mut lists = [
        lvli(L_AMMO, 0, 0, 3, &three_to_seven),
        lvli(L_FIRST, 0, 0, 0, &[lvlo(X[0], 1), lvlo(X[1], 1)]),
        lvli(L_ONE, 0, 0, 0, &[lvlo(X[6], 1), lvlo(X[7], 1)]),
    ]
    .concat();
    for (n, l) in L_PIECE.iter().enumerate() {
        lists.extend(lvli(*l, 50, 0, 0, &[lvlo(X[2 + n], 1)]));
    }
    let mut m4 = vec![lvlo(L_FIRST, 1)];
    m4.extend(L_PIECE.iter().map(|l| lvlo(*l, 1)));
    lists.extend(lvli(L_M4, 0, 4, 4, &m4));
    let cont = [
        record(
            b"CONT",
            C_FIXED,
            &[
                sub(b"EDID", b"C\0"),
                cnto(X[2], 3),
                cnto(X[5], 2),
                cnto(AK, 7),
            ]
            .concat(),
        ),
        record(
            b"CONT",
            C_LISTED,
            &[sub(b"EDID", b"C\0"), cnto(X[1], 2), cnto(L_ONE, 1)].concat(),
        ),
    ]
    .concat();
    let race = record(b"RACE", RACE, &sub(b"EDID", b"R\0"));
    let mut acbs = 0u32.to_le_bytes().to_vec();
    acbs.extend(0u16.to_le_bytes());
    acbs.extend(1u16.to_le_bytes());
    acbs.extend([0u8; 12]);
    let npc = record(
        b"NPC_",
        PB,
        &[
            sub(b"EDID", b"N\0"),
            sub(b"ACBS", &acbs),
            sub(b"RNAM", &w(RACE)),
        ]
        .concat(),
    );
    let refs = [
        record(b"REFR", R_FIXED, &sub(b"NAME", &w(C_FIXED))),
        record(b"REFR", R_LISTED, &sub(b"NAME", &w(C_LISTED))),
    ]
    .concat();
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
    hedr.extend(0xC90u32.to_le_bytes());
    let mut plugin = {
        let mut r = record(b"TES4", 0, &sub(b"HEDR", &hedr));
        r[8..12].copy_from_slice(&fo4_plugin::MASTER.to_le_bytes());
        r
    };
    for (sig, data) in [
        (*b"MISC", misc),
        (*b"AMMO", ammo),
        (*b"WEAP", weap),
        (*b"LVLI", lists),
        (*b"CONT", cont),
        (*b"RACE", race),
        (*b"NPC_", npc),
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

fn rk(id: u32) -> String {
    crate::bind::record_key(&key(id))
}

fn avs() -> ActorValues {
    let mut a = ActorValues::default();
    a.on = true;
    a.player_base = Some(key(PB));
    a.player_level = Some(1);
    a
}

/// The readings the measured preset turns on, AM1's two with them.
fn measured() -> Readings {
    Readings {
        entry_chance: true,
        list_global: true,
        max_count: true,
        fields_no_effect: true,
        ammo_list: true,
        max_count_first_gave: true,
        ..Readings::default()
    }
}

fn model(seed: Option<u64>) -> Inventories {
    let mut i = Inventories::default();
    i.on = true;
    i.seed = seed;
    i.player_base = Some(key(PB));
    i.max = MAX;
    i.readings = measured();
    i
}

/// Gives `n` of `item` to the player (an empty holder at the start) and
/// returns the counts of `items`.
fn give(s: &Store, seed: u64, item: u32, n: i64, items: &[u32], used: &mut Used) -> Vec<i64> {
    let mut m = model(Some(seed));
    let mut a = avs();
    m.add(s, MAX, &Holder::Player, &key(item), n, Some(&mut a), used);
    items
        .iter()
        .map(|i| {
            let mut a = avs();
            m.count(s, MAX, &Holder::Player, &rk(*i), Some(&mut a), used)
                .unwrap()
        })
        .collect()
}

const SEEDS: u64 = 4000;

/// Within five standard errors of `p` over SEEDS draws.
fn near(got: u64, p: f64) -> bool {
    let f = got as f64 / SEEDS as f64;
    (f - p).abs() <= 5.0 * (p * (1.0 - p) / SEEDS as f64).sqrt() + 1e-9
}

#[test]
fn confirm_batch_2_a_direct_gift_of_three_brings_three_draws_fixed_before_the_run() {
    let s = store();
    let mut used = Used::new();
    // One unit: one draw, 3 to 7 evenly (CF2's k=1 for a gift of 1).
    let mut one: BTreeMap<i64, u64> = BTreeMap::new();
    let mut three: BTreeMap<i64, u64> = BTreeMap::new();
    for seed in 0..SEEDS {
        *one.entry(give(&s, seed, W_T, 1, &[AK], &mut used)[0])
            .or_default() += 1;
        *three
            .entry(give(&s, seed, W_T, 3, &[AK], &mut used)[0])
            .or_default() += 1;
    }
    assert_eq!(
        one.keys().copied().collect::<Vec<_>>(),
        (3..=7).collect::<Vec<_>>()
    );
    for n in 3..=7 {
        assert!(near(one[&n], 0.2), "{n}: {one:?}");
    }
    // Three units: three independent draws, 9 to 21, the sum of three
    // uniform draws (CF2's k=3): 15 with 19/125, 9 and 21 with 1/125 each;
    // never only multiples of 3 (one draw counted three times).
    assert_eq!(
        three.keys().copied().collect::<Vec<_>>(),
        (9..=21).collect::<Vec<_>>()
    );
    let exact = [1, 3, 6, 10, 15, 18, 19, 18, 15, 10, 6, 3, 1];
    for (n, k) in (9..=21).zip(exact) {
        assert!(near(three[&n], f64::from(k) / 125.0), "{n}: {three:?}");
    }
    assert!(used.contains(rules::INVENTORY_WEAPON_AMMO_DIRECT_ONE_DRAW_AM1));
}

#[test]
fn confirm_batch_2_first_gave_over_six_single_form_entries_fixed_before_the_run() {
    let s = store();
    let mut used = Used::new();
    let mut sizes: BTreeMap<i64, u64> = BTreeMap::new();
    let mut present = [0u64; 8];
    for seed in 0..SEEDS {
        let got = give(&s, seed, L_M4, 1, &X, &mut used);
        assert!(got.iter().all(|n| *n == 0 || *n == 1), "{got:?}");
        // The first entry always gives, and is always kept.
        assert_eq!(got[0] + got[1], 1, "{got:?}");
        let pieces: i64 = got[2..7].iter().sum();
        assert!(pieces <= 3, "{got:?}");
        // The fifth piece is kept only when at most two earlier ones gave.
        if got[6] == 1 {
            assert!(got[2..6].iter().sum::<i64>() <= 2, "{got:?}");
        }
        *sizes.entry(1 + pieces).or_default() += 1;
        for (n, c) in got.iter().enumerate() {
            present[n] += *c as u64;
        }
    }
    // Items a draw: 4 with 1/2, 3 with 5/16, 2 with 5/32, 1 with 1/32 (at
    // least three of five pieces gave; exactly two; one; none).
    for (n, p) in [(1, 1.0 / 32.0), (2, 5.0 / 32.0), (3, 5.0 / 16.0), (4, 0.5)] {
        assert!(near(sizes[&n], p), "{n}: {sizes:?}");
    }
    // In record order: the first piece kept whenever it gave (1/2), the
    // fifth with 1/2 times 11/16 (at most two of four gave), 11/32.
    assert!(near(present[2], 0.5), "{present:?}");
    assert!(near(present[6], 11.0 / 32.0), "{present:?}");
    assert!(used.contains(rules::INVENTORY_MAX_COUNT_FIRST_GAVE_AM1));
}

#[test]
fn confirm_batch_2_containers_never_opened_fixed_before_the_run() {
    let s = store();
    let mut used = Used::new();
    // Fixed entries only: 3 of X2 (0.5 x 2 = 1.0, 3), 2 of X5 (2.5, 6), 7
    // of AK (0, 1): weight 3 + 5 = 8.0, value 9 + 12 + 7 = 28.
    let fixed = Holder::Ref(key(R_FIXED));
    let mut m = model(None);
    let mut a = avs();
    assert_eq!(
        m.carried_weight(&s, MAX, &fixed, Some(&mut a), &mut used),
        Ok(8.0)
    );
    assert_eq!(
        m.held_value(&s, MAX, &fixed, Some(&mut a), &mut used),
        Ok(28)
    );
    // Refuted as written by CF2's part A (5 of 19 differed).
    assert_eq!(
        rules::status(rules::INVENTORY_UNOPENED_SUMS),
        Some("refuted")
    );
    // With a leveled list: the engine draws it when the run first asks
    // (`inventory_unopened_container_counts_v1`, pending): the fixed sums
    // (2 of X1: 0.5 x 2 = 1.0, value 4) plus one of X6 (3.0, 7) or X7 (3.5,
    // 8). CF2 pre-registers this reading against the fixed sums alone.
    let listed = Holder::Ref(key(R_LISTED));
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..60 {
        let mut m = model(Some(seed));
        let mut a = avs();
        let w = m
            .carried_weight(&s, MAX, &listed, Some(&mut a), &mut used)
            .unwrap();
        let v = m
            .held_value(&s, MAX, &listed, Some(&mut a), &mut used)
            .unwrap();
        seen.insert(((w * 2.0) as i64, v));
    }
    assert_eq!(seen, [(8, 11), (9, 12)].into());
    // Without a seed the list's draw is open, and so are the sums.
    let mut m = model(None);
    let mut a = avs();
    assert!(m
        .held_value(&s, MAX, &listed, Some(&mut a), &mut used)
        .is_err());
    // confirmed by CF22 since
    assert_eq!(
        rules::status(rules::INVENTORY_UNOPENED_COUNTS),
        Some("supported")
    );
}
