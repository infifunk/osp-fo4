//! The measured preset (`--measured`, `spec/play.md`, The measured preset):
//! one switch of `quest_run new-game` that turns on every rule the registry
//! (`spec/hypotheses.tsv`) marks `supported` and that has a switch, and the
//! switches those rules need. It never turns a `pending` or an `observed`
//! rule on (`observed`: seen in the running game, its model written after
//! the data, awaiting a confirmation run): a switch it turns on because a
//! measured rule needs it (the actor-value store, the inventory model, the
//! damage model, …) runs with its pending and observed parts **held**: an
//! answer, a change or a read-out that would rest on a held rule is left
//! undetermined, as it is with the switch off.
//!
//! The set is derived from the registry when the run starts
//! ([`rules::status`]), not written by hand: [`ENTRIES`] says which rules
//! each switch turns on and which switches it needs; whether each rule is
//! measured is the registry's. A rule that becomes `supported` turns its
//! switch on in the next build without an edit here.
//!
//! Why a switch and not an argument file: an argument file is a hand list
//! that drifts from the registry; the switch reads the registry, refuses
//! the switches of pending rules given beside it, and names itself in every
//! output.
use crate::rules;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

/// The switch.
pub const FLAG: &str = "--measured";

/// Why an answer that rests on a held rule is left undetermined.
pub const HELD: &str =
    "it rests on a pending or observed rule the measured preset holds (--measured)";

/// One switch the preset reads: the rules it turns on, the switches it
/// needs, and what only the caller can give it.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    /// The switch (a word of `quest_run`'s command line).
    pub flag: &'static str,
    /// The model the switch belongs to (for the census's counts).
    pub model: &'static str,
    /// The rules the switch turns on.
    pub rules: &'static [&'static str],
    /// The switches it needs on (`quest_run` refuses it without them, or it
    /// reads nothing without them).
    pub needs: &'static [&'static str],
    /// What the caller's own switches must give: values that name records
    /// of the person's game (`--player-base EDITOR_ID`, the store's six
    /// `--actor-value-role` lines, `--damage-resist-av PLUGIN:OBJECTID`) or
    /// the player's path as the person walks it (`--track FILE`).
    /// The preset never makes them up: without them the switch stays off.
    pub local: &'static [&'static str],
    /// A reading of the run's state the caller's own switches commonly
    /// carry (the opening's run switches give `--player-base-object` and
    /// `--keywords-records`). Since CF15 it is treated as every other
    /// entry: given beside the preset it is refused unless the preset
    /// chooses it, and its rules that are not measured are held whoever
    /// gave it.
    pub base: bool,
    /// The switch takes values (refused by its presence alone). The preset
    /// never turns it on, since its values are the caller's; once its rules
    /// are measured the caller may give it beside the preset
    /// ([`caller_valued`]).
    pub valued: bool,
}

const fn e(
    flag: &'static str,
    model: &'static str,
    rules: &'static [&'static str],
    needs: &'static [&'static str],
) -> Entry {
    Entry {
        flag,
        model,
        rules,
        needs,
        local: &[],
        base: false,
        valued: false,
    }
}

const AV: &str = "actor values";
const ITEMS: &str = "inventories";
const DAMAGE: &str = "damage";
const STATE: &str = "conditions state step";
const C1: &str = "C1 readings";
const BASES: &str = "base readings";
const SEARCH: &str = "alias search";
const ALIASES: &str = "quest aliases";
const QUESTS: &str = "quest starts and globals";
const STAGES: &str = "quest stages and records";
const WORLD: &str = "world model";
const EFFECTS: &str = "effects";
const PERKS: &str = "perks";

/// Every switch the preset reads. A test keeps it whole against the
/// models' own tables (`invstore`, `damage`, `cond`).
pub const ENTRIES: &[Entry] = &[
    // The actor-value store (`crate::avstore`).
    Entry {
        local: &["--player-base", "--actor-value-role"],
        ..e(
            "--actor-values",
            AV,
            &[
                rules::AV_BASE_RECORDS,
                rules::AV_BASE_AVIF_DEFAULT,
                rules::AV_LEVEL_RECORD,
                rules::AV_LEVEL_RELATIVE,
                rules::AV_LEVEL_RELATIVE_ZERO,
                rules::AV_DERIVED_OUTSIDE_E1,
                rules::AV_PLAYER_HEALTH_E1,
                rules::AV_PLAYER_ACTION_POINTS_E1,
                rules::AV_PLAYER_CARRY_WEIGHT_E1,
                rules::AV_VALUE_LAYERS,
                rules::AV_XP_LEVEL_CURVE,
                rules::AV_REWARD_XP,
                rules::AV_NATIVES,
                rules::COND_FN_14,
                rules::COND_FN_80,
            ],
            &[],
        )
    },
    e(
        "--av-npc-attributes-plus-four",
        AV,
        &[rules::AV_NPC_ATTRIBUTES_PLUS_FOUR],
        &["--actor-values"],
    ),
    e(
        "--av-npc-derived-dm1",
        AV,
        &[
            rules::AV_NPC_ACTION_POINTS_DM1,
            rules::AV_NPC_CARRY_WEIGHT_DM1,
        ],
        &["--actor-values"],
    ),
    e(
        "--av-level-relative-floor",
        AV,
        &[rules::AV_LEVEL_RELATIVE_FLOOR],
        &["--actor-values"],
    ),
    Entry {
        valued: true,
        ..e(
            "--player-level",
            AV,
            &[rules::AV_SET_BY_CALLER],
            &["--actor-values"],
        )
    },
    Entry {
        valued: true,
        ..e(
            "--set-actor-value",
            AV,
            &[rules::AV_SET_BY_CALLER],
            &["--actor-values"],
        )
    },
    // The inventory model (`crate::invstore`).
    Entry {
        local: &["--player-base"],
        ..e(
            "--inventories",
            ITEMS,
            &[
                rules::INVENTORY_START,
                rules::INVENTORY_START_CONTAINER,
                rules::INVENTORY_OUTFIT,
                rules::INVENTORY_LEVELED,
                rules::INVENTORY_NATIVES,
                rules::INVENTORY_EQUIP,
                rules::INVENTORY_WEIGHT,
                rules::INVENTORY_UNOPENED_COUNTS,
                rules::COND_FN_47,
            ],
            &[],
        )
    },
    Entry {
        valued: true,
        ..e(
            "--item-leveled-seed",
            ITEMS,
            &[rules::INVENTORY_DRAW_SEEDED],
            &["--inventories"],
        )
    },
    Entry {
        valued: true,
        ..e(
            "--set-item-count",
            ITEMS,
            &[rules::INVENTORY_SET_BY_CALLER],
            &["--inventories"],
        )
    },
    e(
        "--item-entry-chance",
        ITEMS,
        &[rules::INVENTORY_ENTRY_CHANCE],
        &["--inventories"],
    ),
    e(
        "--item-list-global",
        ITEMS,
        &[rules::INVENTORY_LIST_GLOBAL],
        &["--inventories"],
    ),
    e(
        "--item-list-max-count",
        ITEMS,
        &[rules::INVENTORY_MAX_COUNT_FIRST],
        &["--inventories"],
    ),
    Entry {
        valued: true,
        ..e(
            "--item-list-max-count-open",
            ITEMS,
            &[
                rules::INVENTORY_MAX_COUNT_PICK_FIRST,
                rules::INVENTORY_MAX_COUNT_CAP_AFTER,
                rules::INVENTORY_MAX_COUNT_FIRST_GAVE,
            ],
            &["--item-list-max-count"],
        )
    },
    e(
        "--item-list-max-count-first-gave",
        ITEMS,
        &[rules::INVENTORY_MAX_COUNT_FIRST_GAVE_AM1],
        &["--item-list-max-count"],
    ),
    e(
        "--item-list-max-count-first-forms",
        ITEMS,
        &[rules::INVENTORY_MAX_COUNT_FIRST_FORMS],
        &["--item-list-max-count"],
    ),
    e(
        "--item-list-fields-no-effect",
        ITEMS,
        &[rules::INVENTORY_FIELDS_NO_EFFECT],
        &["--inventories"],
    ),
    e(
        "--item-listed-weapon-ammo",
        ITEMS,
        &[rules::INVENTORY_LISTED_WEAPON_AMMO],
        &["--inventories"],
    ),
    e(
        "--item-template-own",
        ITEMS,
        &[rules::INVENTORY_TEMPLATE_OWN],
        &["--inventories"],
    ),
    e(
        "--item-equip-settle",
        ITEMS,
        &[rules::INVENTORY_EQUIP_SETTLE],
        &["--inventories"],
    ),
    e(
        "--item-over-encumbered",
        ITEMS,
        &[rules::INVENTORY_OVER_ENCUMBERED],
        &["--inventories", "--actor-values"],
    ),
    e(
        "--item-weapon-own-ammo",
        ITEMS,
        &[rules::INVENTORY_WEAPON_OWN_AMMO_C1],
        &["--inventories"],
    ),
    e(
        "--item-template-inventory-own",
        ITEMS,
        &[rules::INVENTORY_TEMPLATE_INVENTORY_OWN_C1],
        &["--inventories"],
    ),
    e(
        "--item-weapon-ammo-list",
        ITEMS,
        &[
            rules::INVENTORY_WEAPON_AMMO_LIST_AM1,
            rules::INVENTORY_WEAPON_AMMO_DIRECT_ONE_DRAW_AM1,
            rules::INVENTORY_WEAPON_AMMO_LISTED_TWO_DRAWS_AM1,
            rules::INVENTORY_WEAPON_AMMO_ACTOR_OWN,
            rules::INVENTORY_WEAPON_AMMO_USE_ALL_UNTEMPLATED,
        ],
        &["--inventories"],
    ),
    // The damage model (`crate::damage`).
    Entry {
        local: &["--damage-resist-av"],
        ..e(
            "--damage-model",
            DAMAGE,
            &[rules::DAMAGE_PHYSICAL_E2, rules::DAMAGE_HIT_HEALTH],
            &["--actor-values", "--inventories"],
        )
    },
    e(
        "--damage-outside-e2",
        DAMAGE,
        &[
            rules::DAMAGE_PHYSICAL_OUTSIDE,
            rules::DAMAGE_REDUCTION_BOUNDS,
        ],
        &["--damage-model"],
    ),
    e(
        "--damage-melee-weapon",
        DAMAGE,
        &[rules::DAMAGE_MELEE_WEAPON_DM1],
        &["--damage-model"],
    ),
    Entry {
        local: &["--damage-settings"],
        ..e(
            "--damage-formula-dm1",
            DAMAGE,
            &[rules::DAMAGE_PHYSICAL_FORMULA_DM1],
            &["--damage-model"],
        )
    },
    e(
        "--damage-armour-rating",
        DAMAGE,
        &[rules::DAMAGE_ARMOUR_RATING_DM1],
        &["--damage-model"],
    ),
    e(
        "--damage-armour",
        DAMAGE,
        &[rules::DAMAGE_ARMOUR_SUM],
        &["--damage-model"],
    ),
    e(
        "--damage-death-at-zero",
        DAMAGE,
        &[rules::DAMAGE_DEATH_AT_ZERO, rules::DAMAGE_DEATH_AT_ZERO_DM1],
        &["--damage-model"],
    ),
    e(
        "--damage-kill-native",
        DAMAGE,
        &[rules::DAMAGE_KILL_DM1],
        &["--damage-model"],
    ),
    e(
        "--damage-dead-at-start-flag",
        DAMAGE,
        &[rules::DAMAGE_DEAD_AT_START_FLAG_DM1],
        &["--damage-model"],
    ),
    e(
        "--damage-death-by-hit",
        DAMAGE,
        &[rules::DAMAGE_DEATH_BY_HIT],
        &["--damage-death-at-zero"],
    ),
    e(
        "--damage-player-shot-factor-two",
        DAMAGE,
        &[rules::DAMAGE_PLAYER_SHOT_FACTOR_TWO],
        &["--damage-model"],
    ),
    e(
        "--damage-alive-at-start",
        DAMAGE,
        &[rules::DAMAGE_ALIVE_AT_START],
        &["--damage-model"],
    ),
    e(
        "--damage-events",
        DAMAGE,
        &[rules::DAMAGE_MODEL_EVENTS],
        &["--damage-model"],
    ),
    Entry {
        valued: true,
        ..e(
            "--damage-type",
            DAMAGE,
            &[rules::DAMAGE_TYPED_FORMULA],
            &["--damage-model"],
        )
    },
    // The conditions state step (`cond::STATE`), one switch a function.
    e("--cond-fn-45", STATE, &[rules::COND_FN_45_DETECTION], &[]),
    e(
        "--cond-fn-46",
        STATE,
        &[rules::COND_FN_46_RUN_DEAD],
        &["--dead-state"],
    ),
    e("--cond-fn-67", STATE, &[rules::COND_FN_67_CELL], &[]),
    e("--cond-fn-70", STATE, &[rules::COND_FN_70_BASE_SEX], &[]),
    e(
        "--cond-fn-71",
        STATE,
        &[rules::COND_FN_71_FACTION_BASE],
        &["--factions-base"],
    ),
    e(
        "--cond-fn-73",
        STATE,
        &[rules::COND_FN_73_FACTION_RANK],
        &["--factions-base"],
    ),
    e(
        "--cond-fn-74",
        STATE,
        &[rules::COND_FN_74_RUN_VALUE],
        &["--global-values"],
    ),
    e("--cond-fn-359", STATE, &[rules::COND_FN_359_LOCATION], &[]),
    e(
        "--cond-fn-448",
        STATE,
        &[rules::COND_FN_448_PERK_BASE],
        &["--perks-base"],
    ),
    e(
        "--cond-fn-560",
        STATE,
        &[rules::COND_FN_560_KEYWORD_RECORDS],
        &["--keywords-records"],
    ),
    e(
        "--cond-fn-214",
        STATE,
        &[rules::COND_FN_214_MAGIC_EFFECT],
        &["--effects"],
    ),
    e(
        "--cond-fn-264",
        STATE,
        &[rules::COND_FN_264_SPELL],
        &["--effects"],
    ),
    e(
        "--cond-fn-391",
        STATE,
        &[rules::COND_FN_391_FIRST_PERSON],
        &[],
    ),
    e(
        "--cond-fn-277",
        STATE,
        &[rules::COND_FN_277_BASE_ACTOR_VALUE],
        &["--actor-values"],
    ),
    // C1's readings (`cond::C1`).
    e(
        "--faction-rank-not-member",
        C1,
        &[rules::FACTION_RANK_NOT_MEMBER_C1],
        &["--faction-ranks", "--cond-fn-73"],
    ),
    e(
        "--cond-place-current",
        C1,
        &[rules::PLACE_CURRENT_C1],
        &["--cond-fn-67", "--cond-fn-359"],
    ),
    e(
        "--cond-fn-359-parents",
        C1,
        &[rules::LOCATION_PARENTS_C1],
        &["--cond-fn-359"],
    ),
    e(
        "--keywords-base-form",
        C1,
        &[rules::KEYWORD_BASE_FORM_C1],
        &["--keywords-records"],
    ),
    // The base readings of the run state (`crate::runstate`).
    e("--factions-base", BASES, &[rules::FACTION_BASE_LIST], &[]),
    e(
        "--faction-ranks",
        BASES,
        &[rules::FACTION_RANK_NATIVE],
        &["--factions-base"],
    ),
    e("--base-sex", BASES, &[rules::BASE_SEX_NATIVE], &[]),
    e(
        "--perks-base",
        BASES,
        &[rules::PERK_BASE_LIST],
        &["--player-base-object"],
    ),
    e(
        "--perks-actors",
        BASES,
        &[rules::PERK_ACTOR_BASE_LIST],
        &["--perks-base"],
    ),
    Entry {
        local: &["--player-base"],
        base: true,
        ..e(
            "--player-base-object",
            BASES,
            &[rules::PLAYER_BASE_OBJECT],
            &[],
        )
    },
    Entry {
        base: true,
        ..e("--keywords-records", BASES, &[rules::KEYWORD_RECORDS], &[])
    },
    Entry {
        base: true,
        ..e(
            "--global-values",
            BASES,
            &[rules::GLOBAL_RUNTIME_VALUE],
            &[],
        )
    },
    Entry {
        base: true,
        ..e("--dead-state", BASES, &[rules::DEAD_STATE], &[])
    },
    // Quest aliases filled from their records (`crate::quest`), CF15's.
    Entry {
        local: &["--player-base"],
        ..e(
            "--alias-unique-actors",
            ALIASES,
            &[rules::ALIAS_UNIQUE_ACTOR],
            &[],
        )
    },
    e(
        "--alias-external",
        ALIASES,
        &[rules::ALIAS_EXTERNAL_LIVE],
        &[],
    ),
    // CF17: a created alias holds a run-time reference and keeps it; the
    // rule waits (`WAITING`) for the statement's other parts.
    e(
        "--alias-created-refs",
        ALIASES,
        &[rules::ALIAS_CREATED_REFERENCE],
        &[],
    ),
    // The one-row reading (`quest_alias_location_ref_v2`, its first
    // statement refuted by CF17): confirmed by CF19's version 2, on and
    // answering.
    e(
        "--alias-location-refs",
        ALIASES,
        &[rules::ALIAS_LOCATION_REF],
        &[],
    ),
    e(
        "--alias-location-placed-refs",
        ALIASES,
        &[rules::ALIAS_LOCATION_PLACED],
        &["--alias-location-refs"],
    ),
    // The alias search (`crate::matchfill`) and AL1's readings of it.
    e(
        "--alias-match-conditions",
        SEARCH,
        &[
            rules::ALIAS_MATCH_CONDITIONS,
            rules::COND_FN_561,
            rules::COND_FN_562,
            rules::COLLECTION_SEARCH_ORDER_AL1,
        ],
        &[],
    ),
    e(
        "--alias-match-order",
        SEARCH,
        &[rules::ALIAS_MATCH_ORDER],
        &["--alias-match-conditions"],
    ),
    e(
        "--alias-match-loaded",
        SEARCH,
        &[rules::ALIAS_LOADED_AREA_AL1, rules::ALIAS_CLOSEST_AL1],
        &["--alias-match-conditions"],
    ),
    e(
        "--alias-match-allow-disabled",
        SEARCH,
        &[rules::ALIAS_ALLOW_DISABLED],
        &["--alias-match-conditions"],
    ),
    // EF1's effect model (`crate::effects`). Its switches not listed here
    // (the caller-named layers, the list's
    // order, the other source's stacking, the ability's AddSpell, the
    // addiction fit and the refuted forms) stay refused beside the preset.
    e(
        "--effects",
        EFFECTS,
        &[rules::EFFECT_MODEL, rules::EFFECT_OTHER_ACTORS],
        &["--actor-values"],
    ),
    e(
        "--effect-duration-real",
        EFFECTS,
        &[rules::EFFECT_DURATION_REAL],
        &["--effects"],
    ),
    e(
        "--effect-recover-modifier",
        EFFECTS,
        &[rules::EFFECT_RECOVER_MODIFIER],
        &["--effects"],
    ),
    e(
        "--effect-rate-per-second",
        EFFECTS,
        &[rules::EFFECT_RATE],
        &["--effects"],
    ),
    e(
        "--effect-instant",
        EFFECTS,
        &[rules::EFFECT_INSTANT],
        &["--effects"],
    ),
    e(
        "--effect-layer-ef1",
        EFFECTS,
        &[
            rules::EFFECT_LAYER_DAMAGE_EF1,
            rules::EFFECT_LAYER_RADS_EF1,
            rules::EFFECT_SIGN_HEALTH_EF1,
        ],
        &["--effects"],
    ),
    e(
        "--effect-sign-detrimental",
        EFFECTS,
        &[rules::EFFECT_SIGN_DETRIMENTAL],
        &["--effects"],
    ),
    e(
        "--effect-stack-add",
        EFFECTS,
        &[rules::EFFECT_STACK_ADD],
        &["--effects"],
    ),
    // CF13 part E: two instances of one magic effect from two items add.
    e(
        "--effect-stack-other-source",
        EFFECTS,
        &[rules::EFFECT_STACK_OTHER_SOURCE],
        &["--effect-stack-add"],
    ),
    e(
        "--effect-conditions-continuous",
        EFFECTS,
        &[rules::EFFECT_CONDITIONS_CONTINUOUS_EF1],
        &["--effects"],
    ),
    Entry {
        local: &["--actor-value-role rads"],
        ..e(
            "--effect-rads-cut-health",
            EFFECTS,
            &[rules::EFFECT_RADS_CUT],
            &["--effects"],
        )
    },
    Entry {
        local: &["--actor-value-role addiction-odds"],
        ..e(
            "--effect-addiction-odds",
            EFFECTS,
            &[rules::EFFECT_ADDICTION_ODDS_EF1],
            &["--effects", "--effect-instant"],
        )
    },
    e(
        "--effect-natives",
        EFFECTS,
        &[rules::EFFECT_NATIVES],
        &["--effects"],
    ),
    e(
        "--effect-addspell-types",
        EFFECTS,
        &[rules::EFFECT_ADDSPELL_NONE_EF1],
        &["--effect-natives"],
    ),
    // CF13 part E: an ability added applies its entries until removed.
    e(
        "--effect-addspell-ability",
        EFFECTS,
        &[rules::EFFECT_ADDSPELL_ABILITY],
        &["--effect-addspell-types"],
    ),
    e(
        "--effect-start-spell-lists",
        EFFECTS,
        &[rules::EFFECT_START_SPELL_LISTS, rules::EFFECT_START_EFFECTS],
        &["--effects"],
    ),
    // PK1's perk model (`crate::perks`), with the rank rule CF6 confirmed.
    // Its switches not listed here (tabs run on 0, functions 2, 5, 12 and
    // 14, the consumed magnitude and duration, the refuted readings and
    // `--set-perk`) stay refused beside the preset. The entry point roles are the caller's
    // (`--perk-entry-point ROLE N`, with `--perk-entry-points-unnamed-other`,
    // [`CALLER`]): without them the model stays off.
    Entry {
        local: &["--perk-entry-point"],
        ..e(
            "--perks",
            PERKS,
            &[rules::PERK_MODEL, rules::PERK_POINTS_CALLER],
            &["--actor-values", "--perks-base"],
        )
    },
    e(
        "--perk-requirements",
        PERKS,
        &[rules::PERK_REQUIREMENTS],
        &["--perks"],
    ),
    e(
        "--perk-abilities",
        PERKS,
        &[rules::PERK_ABILITIES],
        &["--perks", "--effects"],
    ),
    e(
        "--perk-ability-archetype-34",
        PERKS,
        &[rules::PERK_ABILITY_ARCHETYPE_34],
        &["--perk-abilities"],
    ),
    e(
        "--perk-run-actors",
        PERKS,
        &[rules::PERK_RUN_ACTORS],
        &["--perks"],
    ),
    e("--perk-fn-set", PERKS, &[rules::PERK_FN_SET], &["--perks"]),
    e(
        "--perk-fn-multiply",
        PERKS,
        &[rules::PERK_FN_MULTIPLY],
        &["--perks"],
    ),
    e(
        "--perk-fn-multiply-av-mult",
        PERKS,
        &[rules::PERK_FN_MULTIPLY_AV_MULT],
        &["--perks"],
    ),
    e(
        "--perk-entry-order-descending",
        PERKS,
        &[
            rules::PERK_ENTRY_ORDER_DESCENDING_PK1,
            rules::PERK_ORDER_OUTSIDE_PK1,
        ],
        &["--perks"],
    ),
    e(
        "--perk-damage-dealt",
        PERKS,
        &[rules::PERK_DAMAGE_DEALT, rules::PERK_DAMAGE_OUTSIDE_PK1],
        &["--perks", "--damage-model"],
    ),
    e(
        "--perk-damage-taken-pre",
        PERKS,
        &[
            rules::PERK_DAMAGE_TAKEN_BEFORE_RESISTANCE_PK1,
            rules::PERK_DAMAGE_OUTSIDE_PK1,
        ],
        &["--perks", "--damage-model"],
    ),
    e(
        "--perk-xp-gain-not-direct",
        PERKS,
        &[rules::PERK_XP_GAIN_NOT_DIRECT_PK1],
        &["--perks"],
    ),
    e(
        "--perk-entry-rank",
        PERKS,
        &[rules::PERK_ENTRY_RANK],
        &["--perks"],
    ),
    // AL1's quest starts and globals (`crate::quest`, `crate::runstate`).
    e(
        "--quest-start-event-refused",
        QUESTS,
        &[rules::QUEST_START_EVENT_REFUSED_AL1],
        &[],
    ),
    e(
        "--global-constant-refused",
        QUESTS,
        &[rules::GLOBAL_CONSTANT_REFUSED_AL1],
        &[],
    ),
    // CF16's quest readings (`crate::quest`, `crate::chain`).
    e(
        "--stage-current-highest",
        STAGES,
        &[rules::QUEST_CURRENT_HIGHEST],
        &[],
    ),
    e(
        "--quest-partial-previous",
        STAGES,
        &[rules::QUEST_PARTIAL_PREVIOUS],
        &[],
    ),
    // The absent stage, written after CF19's data (observed; CF16's
    // reading without the story event refuted by CF19): off under the
    // preset and refused beside it until a confirmation run.
    e(
        "--stage-absent-state",
        STAGES,
        &[rules::QUEST_STAGE_ABSENT_STATE],
        &[],
    ),
    // CF16's world readings (`crate::chain`, `crate::track`): the location
    // change is delivered for the caller's changes only, and a trigger's
    // enable state needs the caller's track.
    e(
        "--location-change-events",
        WORLD,
        &[rules::LOCATION_CHANGE_EVENT],
        &[],
    ),
    Entry {
        local: &["--track"],
        ..e(
            "--trigger-enabled",
            WORLD,
            &[rules::WORLD_TRIGGER_ENABLED],
            &[],
        )
    },
    // CF19's boxes (scale 1, turned about z): the box is read; a trigger
    // event still needs the hold reading (point or body) and the timing
    // (instant), both pending, so none is raised under the preset.
    Entry {
        local: &["--track"],
        ..e("--trigger-box", WORLD, &[rules::WORLD_TRIGGER_BOX], &[])
    },
];

/// Switch families refused beside the preset unless [`ENTRIES`] lists the
/// switch or [`CALLER`] names it: the effect model's (`crate::effects`; EF1
/// measured some, listed above) and the perk model's (`crate::perks`; PK1
/// measured some, listed above). A test checks that every switch of the
/// families without an entry turns on pending or refuted rules only.
pub const PENDING_FAMILIES: [&str; 4] = ["--effect", "--perk-", "--perks", "--set-perk"];

/// Switches of a [`PENDING_FAMILIES`] family that turn on a refuted reading,
/// kept for old runs, with the rules they turn on: the census and the
/// measured preset's refusal name each with the batch that refuted it
/// ([`switch_status`], `fo4_scene::hypotheses::refuted_note`). A test
/// fails for a switch named beside a refuted rule in `rules.rs` that
/// neither this table, [`ENTRIES`] nor [`OTHER`] maps to it.
pub const FAMILY_REFUTED: &[(&str, &[&str])] = &[
    (
        "--perk-entry-order-priority",
        &[rules::PERK_ENTRY_ORDER_PRIORITY],
    ),
    ("--perk-damage-taken", &[rules::PERK_DAMAGE_TAKEN]),
    ("--perk-xp-gain", &[rules::PERK_XP_GAIN]),
    // `--effect-stack add|refresh`: the value refresh.
    ("--effect-stack", &[rules::EFFECT_STACK_REFRESH]),
    (
        "--effect-conditions-at-start",
        &[rules::EFFECT_CONDITIONS_AT_START],
    ),
    ("--effect-addiction-seed", &[rules::EFFECT_ADDICTION_CHANCE]),
    (
        "--effect-addiction-odds-fit",
        &[rules::EFFECT_ADDICTION_ODDS_FIT],
    ),
    // `--effect-change-layer damage|modifier` and its per actor value form:
    // the damage layer measured (EF1, CF13), the modifier layer refuted.
    (
        "--effect-change-layer",
        &[rules::EFFECT_LAYER_DAMAGE, rules::EFFECT_LAYER_MODIFIER],
    ),
    (
        "--effect-change-layer-for",
        &[rules::EFFECT_LAYER_DAMAGE, rules::EFFECT_LAYER_MODIFIER],
    ),
    (
        "--effect-addspell-constant",
        &[rules::EFFECT_ADDSPELL_CONSTANT],
    ),
];

/// The caller's words inside a refused family that the preset takes as the
/// caller's own: the perk model's entry point roles
/// (`perk_entry_point_roles_caller_v1`, measured by PK1 as the caller's).
pub const CALLER: [&str; 2] = ["--perk-entry-point", "--perk-entry-points-unnamed-other"];

/// What a switch of `quest_run` that [`ENTRIES`] does not list (as a switch
/// or as a caller's value an entry needs) does, for the preset. Every
/// switch the run accepts is in [`ENTRIES`], here, in [`PREFIXES`], in a
/// family of [`PENDING_FAMILIES`] or in [`CALLER`]: a test walks the run's
/// switches and fails for one with no declared status, and the preset
/// refuses a switch it does not know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Turns these rules on: taken beside the preset only when every one is
    /// measured (`supported`) and none waits ([`WAITING`]).
    Reading(&'static [&'static str]),
    /// Answers with measured rules and with more that no run read (named):
    /// refused.
    Wider(&'static [&'static str], &'static str),
    /// Stands for what the running game decides (the caller's assumption,
    /// a convention of ours): refused.
    Assumption,
    /// Takes a part of the game out of the run: refused.
    Cut,
    /// The caller's own (named): a record or a fact of the person's game, a
    /// command given as at the console, the player's path, an output.
    /// Taken.
    Caller(&'static str),
}

impl Kind {
    /// Whether the preset takes the switch beside it.
    pub fn taken(&self) -> bool {
        match self {
            Kind::Reading(rs) => rs.iter().all(|r| supported(r) && !WAITING.contains(r)),
            Kind::Caller(_) => true,
            Kind::Wider(..) | Kind::Assumption | Kind::Cut => false,
        }
    }
    /// Why the preset refuses the switch `x`.
    fn refusal(&self, x: &str) -> String {
        let why = match self {
            Kind::Reading(rs) => fo4_scene::hypotheses::not_measured_reason(
                &fo4_scene::hypotheses::not_measured(rs, &WAITING),
            ),
            Kind::Wider(_, more) => format!("it also answers {more}"),
            Kind::Assumption => "it stands for what the running game decides".to_string(),
            Kind::Cut => "it takes a part of the game out of the run".to_string(),
            Kind::Caller(_) => String::new(),
        };
        fo4_scene::hypotheses::measured_refusal(x, &why, "run without --measured")
    }
}

/// The switches [`Kind`] describes, one each (`preset::Kind`).
pub const OTHER: &[(&str, Kind)] = &[
    ("--action-after", Kind::Assumption),
    (
        "--action-after-actor-moves",
        Kind::Reading(&["caller_actor_move_after_v1"]),
    ),
    ("--action-after-offset", Kind::Assumption),
    (
        "--activate-actors",
        Kind::Reading(&["vm_event_activate_actor_v1"]),
    ),
    (
        "--activate-furniture-events",
        Kind::Reading(&["vm_furniture_activate_events_sits_v1"]),
    ),
    (
        "--activate-furniture-events-deliver",
        Kind::Reading(&["vm_furniture_activate_events_delivered_v1"]),
    ),
    (
        "--activate-furniture-get-up",
        Kind::Reading(&["vm_furniture_activate_get_up_v1"]),
    ),
    (
        "--activate-furniture-sits",
        Kind::Reading(&["vm_furniture_activate_sits_v1"]),
    ),
    (
        "--activation-state",
        Kind::Reading(&["vm_activation_blocked_state_v1"]),
    ),
    (
        "--actor-positions",
        Kind::Reading(&["world_actor_placed_position_v1"]),
    ),
    (
        "--actor-triggers",
        Kind::Reading(&["world_actor_trigger_v1"]),
    ),
    (
        "--anim-event-case",
        Kind::Reading(&["anim_event_name_case_v1"]),
    ),
    (
        "--anim-events",
        Kind::Reading(&["vm_anim_event_registration_v1"]),
    ),
    (
        "--anim-graph-keys",
        Kind::Reading(&["anim_graph_sequence_keys_v1"]),
    ),
    (
        "--anim-graph-start-settled",
        Kind::Reading(&["anim_graph_start_settled_v1"]),
    ),
    (
        "--anim-graphs",
        Kind::Reading(&["anim_graph_model_transition_v1"]),
    ),
    (
        "--anim-sequence-case",
        Kind::Reading(&["anim_graph_sequence_name_case_v1"]),
    ),
    ("--assume-actor-at", Kind::Caller("an actor the caller places, as the console's moveto places it (a situation's actor line)")),
    ("--assume-actor-value", Kind::Assumption),
    ("--assume-anim-event", Kind::Assumption),
    ("--assume-anim-registration", Kind::Assumption),
    ("--assume-attack", Kind::Assumption),
    ("--assume-combat-state", Kind::Assumption),
    ("--assume-cond", Kind::Assumption),
    ("--assume-cond-for", Kind::Assumption),
    ("--assume-container-change", Kind::Assumption),
    ("--assume-death", Kind::Assumption),
    ("--assume-first-line", Kind::Assumption),
    ("--assume-first-line-for", Kind::Assumption),
    ("--assume-get-up", Kind::Assumption),
    ("--assume-graph-event", Kind::Assumption),
    ("--assume-hit", Kind::Assumption),
    ("--assume-item-added", Kind::Assumption),
    ("--assume-item-count", Kind::Assumption),
    ("--assume-line", Kind::Assumption),
    ("--assume-line-seconds", Kind::Assumption),
    (
        "--assume-location-change",
        Kind::Caller("a location change the person made, as --track states the path walked"),
    ),
    ("--assume-looks-menu-event", Kind::Assumption),
    ("--assume-los", Kind::Assumption),
    ("--assume-menu", Kind::Assumption),
    ("--assume-menu-mode", Kind::Assumption),
    ("--assume-message-button", Kind::Assumption),
    ("--assume-packages-complete", Kind::Assumption),
    ("--assume-player-choice", Kind::Assumption),
    ("--assume-player-choice-for", Kind::Assumption),
    ("--assume-player-in-combat", Kind::Assumption),
    (
        "--assume-player-sex",
        Kind::Caller("the sex of the person's player, a fact of the save"),
    ),
    ("--assume-sit", Kind::Assumption),
    ("--assume-start-scene-actions", Kind::Assumption),
    ("--assume-talk", Kind::Assumption),
    ("--assume-terminal-item", Kind::Assumption),
    ("--assume-unlock", Kind::Assumption),
    (
        "--auto-state-inherited",
        Kind::Reading(&["pex_auto_state_inherited_v1"]),
    ),
    (
        "--cast-none-not-of-type",
        Kind::Reading(&["pex_cast_not_of_type_none_v1"]),
    ),
    (
        "--cell-natives",
        Kind::Wider(
            &["world_cell_natives_v1"],
            "GetWorldSpace and Cell.IsInterior, which no run read",
        ),
    ),
    ("--census-run-state", Kind::Caller("an output")),
    (
        "--collection-location-refs",
        Kind::Reading(&["quest_collection_alias_location_refs_v1"]),
    ),
    (
        "--collection-unfilled-empty",
        Kind::Reading(&["quest_collection_alias_unfilled_empty_v1"]),
    ),
    (
        "--combat-state-events",
        Kind::Reading(&["fight_combat_state_events_v1"]),
    ),
    (
        "--combat-state-natives",
        Kind::Reading(&["fight_combat_state_natives_v1"]),
    ),
    (
        "--cond-1-distance",
        Kind::Reading(&["cond_fn_1_track_distance_v1"]),
    ),
    (
        "--cond-131-clock",
        Kind::Reading(&["cond_fn_131_action_percent_v1"]),
    ),
    (
        "--cond-550-clock",
        Kind::Reading(&["cond_fn_550_clock_actions_v1"]),
    ),
    (
        "--cond-70-player-sex",
        Kind::Reading(&["cond_fn_70_player_sex_v1"]),
    ),
    (
        "--cond-70-player-sex-for",
        Kind::Reading(&["cond_fn_70_player_sex_v1"]),
    ),
    (
        "--cond-player-word",
        Kind::Reading(&["cond_player_reference_word_v1"]),
    ),
    (
        "--container-change-events",
        Kind::Reading(&[
            "inventory_model_events_v1",
            "inventory_container_changed_event_v1",
        ]),
    ),
    (
        "--custom-nested",
        Kind::Reading(&["vm_custom_event_order_v1"]),
    ),
    (
        "--damage-limb-condition",
        Kind::Caller("records of the person's game whose values a hit leaves open"),
    ),
    (
        "--death-events",
        Kind::Reading(&[
            "fight_death_events_v1",
            "damage_model_events_v1",
            "damage_death_events_dm1_v1",
        ]),
    ),
    (
        "--dialogue-priority",
        Kind::Reading(&["dialogue_line_priority_v1"]),
    ),
    (
        "--distance-events",
        Kind::Reading(&["world_distance_events_v1"]),
    ),
    (
        "--distance-once",
        Kind::Reading(&["world_distance_once_v1"]),
    ),
    (
        "--enable-child-flag-ignored",
        Kind::Wider(
            &["xesp_child_own_flag_ignored_v1"],
            "the dialogue model's enable checks on actors, which no run read",
        ),
    ),
    (
        "--furniture-graph-events",
        Kind::Reading(&["anim_furniture_sit_graph_events_v1"]),
    ),
    (
        "--furniture-in-use",
        Kind::Reading(&["vm_furniture_in_use_v1"]),
    ),
    (
        "--global-value-undetermined",
        Kind::Reading(&["vm_global_runtime_value_undetermined_v1"]),
    ),
    (
        "--greeting-on-talk",
        Kind::Reading(&["dialogue_greeting_on_talk_v1"]),
    ),
    ("--hello-distance-setting", Kind::Assumption),
    (
        "--hello-lines",
        Kind::Reading(&["dialogue_hello_proximity_v1"]),
    ),
    ("--hello-owed", Kind::Reading(&["dialogue_hello_owed_v1"])),
    (
        "--hit-events",
        Kind::Reading(&[
            "fight_hit_registrations_v1",
            "fight_hit_init_registration_v1",
            "damage_model_events_v1",
        ]),
    ),
    (
        "--hit-init-registrations",
        Kind::Reading(&["fight_hit_init_registration_v1"]),
    ),
    (
        "--info-groups",
        Kind::Reading(&["dialogue_info_group_conditions_v1"]),
    ),
    ("--input-action-at", Kind::Assumption),
    (
        "--inventory-filter-init",
        Kind::Reading(&["inventory_filter_init_registration_v1"]),
    ),
    (
        "--item-added-counts",
        Kind::Reading(&["inventory_item_added_count_v1"]),
    ),
    (
        "--item-added-events",
        Kind::Reading(&[
            "inventory_model_events_v1",
            "inventory_item_added_event_v1",
            "inventory_filter_init_registration_v1",
        ]),
    ),
    (
        "--keywords-runtime",
        Kind::Reading(&["vm_keyword_runtime_v1"]),
    ),
    (
        "--line-fragments",
        Kind::Reading(&["dialogue_line_fragments_v1"]),
    ),
    (
        "--line-script-events",
        Kind::Reading(&["dialogue_line_script_events_v1"]),
    ),
    (
        "--line-stage-fields",
        Kind::Reading(&["dialogue_line_stage_fields_v1"]),
    ),
    (
        "--line-start-scene",
        Kind::Reading(&["dialogue_line_start_scene_v1"]),
    ),
    ("--load-doors", Kind::Reading(&["world_load_door_xtel_v1"])),
    ("--load-grid", Kind::Assumption),
    (
        "--load-in-cell",
        Kind::Reading(&["world_load_reference_enters_v1"]),
    ),
    (
        "--load-on-arrival",
        Kind::Reading(&["world_load_player_arrives_v1"]),
    ),
    (
        "--location-native",
        Kind::Reading(&["world_location_native_v1"]),
    ),
    (
        "--location-parents",
        Kind::Reading(&["world_location_is_child_parent_chain_v1"]),
    ),
    (
        "--location-refs-distinct",
        Kind::Reading(&["quest_alias_location_ref_distinct_v1"]),
    ),
    (
        "--location-refs-shared",
        Kind::Reading(&["quest_alias_location_ref_shared_v1"]),
    ),
    ("--lock-events", Kind::Reading(&["vm_lock_state_event_v1"])),
    (
        "--lock-events-script",
        Kind::Reading(&["vm_lock_state_event_script_v1"]),
    ),
    (
        "--lock-state",
        Kind::Reading(&["vm_lock_state_v1", "vm_lock_state_event_script_v1"]),
    ),
    ("--menu-events", Kind::Reading(&["vm_menu_events_v1"])),
    (
        "--moveto-target",
        Kind::Reading(&["world_moveto_target_v1"]),
    ),
    ("--next-blockers", Kind::Caller("an output")),
    ("--no-cond-fn-", Kind::Cut),
    ("--no-cond-run-on", Kind::Cut),
    ("--no-conditions", Kind::Cut),
    ("--no-custom", Kind::Cut),
    ("--no-enable-chain", Kind::Cut),
    ("--no-line-audio", Kind::Cut),
    (
        "--no-line-holds-ends",
        Kind::Reading(&["scene_dialogue_no_line_holds_ends_v1"]),
    ),
    ("--no-remote", Kind::Cut),
    ("--no-scenes", Kind::Cut),
    ("--no-scenes-with-quest", Kind::Cut),
    ("--no-stage-event", Kind::Cut),
    ("--no-story", Kind::Cut),
    ("--no-timer-actions", Kind::Cut),
    (
        "--none-array-change",
        Kind::Reading(&["pex_array_none_change_v1"]),
    ),
    (
        "--none-array-find",
        Kind::Reading(&["pex_array_none_find_v1"]),
    ),
    (
        "--none-array-length",
        Kind::Reading(&["pex_array_none_length_v1"]),
    ),
    (
        "--none-array-read",
        Kind::Reading(&["pex_array_none_read_v1"]),
    ),
    (
        "--npc-response-lines",
        Kind::Reading(&["scene_npc_response_choice_v1"]),
    ),
    (
        "--package-destinations",
        Kind::Reading(&["pack_location_destination_v1"]),
    ),
    (
        "--package-moves-outlive-scene",
        Kind::Reading(&["pack_destination_outlives_scene_v1"]),
    ),
    (
        "--phase-conditions-end",
        Kind::Reading(&["scene_phase_conditions_end_v1"]),
    ),
    (
        "--placed-positions",
        Kind::Wider(
            &["world_placed_position_v1"],
            "the facing, which no run read",
        ),
    ),
    (
        "--player-no-record",
        Kind::Reading(&["vm_player_no_record_v1"]),
    ),
    (
        "--position-natives",
        Kind::Wider(
            &["world_position_natives_v1"],
            "GetDistance, GetAngleZ and the player, which no run read",
        ),
    ),
    (
        "--property-implicit-instance",
        Kind::Reading(&["pex_property_implicit_instance_v1"]),
    ),
    ("--queued", Kind::Assumption),
    (
        "--scene-actions-skipped-start",
        Kind::Reading(&["scene_action_skipped_start_v1"]),
    ),
    ("--scene-clock", Kind::Reading(&["scene_clock_v1"])),
    (
        "--scene-recheck",
        Kind::Reading(&["scene_condition_recheck_v1"]),
    ),
    (
        "--scene-recheck-variables",
        Kind::Reading(&["scene_condition_recheck_variable_v1"]),
    ),
    (
        "--scene-subject-player",
        Kind::Reading(&["cond_scene_subject_player_v1"]),
    ),
    (
        "--setters-outer-calls",
        Kind::Reading(&["setter_outer_call_entry_v1"]),
    ),
    (
        "--sit-end-other-activation",
        Kind::Reading(&["vm_sit_events_activation_ended_by_other_activation_v1"]),
    ),
    (
        "--sit-end-walk",
        Kind::Reading(&["vm_sit_ended_by_track_v1"]),
    ),
    (
        "--sit-end-walk-events",
        Kind::Reading(&["vm_sit_events_activation_ended_by_track_v1"]),
    ),
    ("--sit-events", Kind::Reading(&["vm_event_sit_v1"])),
    ("--sit-state", Kind::Reading(&["vm_sit_state_v1"])),
    (
        "--stage-fields",
        Kind::Reading(&["record_set_stage_fields_v1"]),
    ),
    (
        "--terminal-fragments",
        Kind::Reading(&["terminal_menu_item_fragment_v1"]),
    ),
    (
        "--text-equal-ignore-case",
        Kind::Reading(&["pex_text_equal_ignore_case_v1"]),
    ),
    (
        "--then",
        Kind::Caller("a stage the caller sets, as the console's setstage"),
    ),
    (
        "--time-scale-global",
        Kind::Reading(&["vm_timer_time_scale_v1"]),
    ),
    ("--timeline", Kind::Caller("an output file")),
    ("--timeline-deaths", Kind::Caller("an output")),
    ("--timeline-sequences", Kind::Caller("an output")),
    ("--timeline-sits", Kind::Caller("an output")),
    ("--timers", Kind::Assumption),
    ("--timers-per-timer", Kind::Assumption),
    ("--trigger-body", Kind::Reading(&["world_trigger_body_v1"])),
    (
        "--trigger-instant",
        Kind::Reading(&["world_trigger_instant_v1"]),
    ),
    (
        "--trigger-order",
        Kind::Reading(&["world_trigger_order_v1"]),
    ),
    (
        "--trigger-point",
        Kind::Reading(&["world_trigger_point_v1", "world_trigger_body_v1"]),
    ),
    (
        "--trigger-sphere",
        Kind::Reading(&["world_trigger_sphere_v1"]),
    ),
];

/// Switches named by a prefix and a number: a condition function's own
/// switch turned off (`--no-cond-fn-N`). (`--cond-fn-N` turns a pending
/// evaluation on and is refused with [`PENDING_FAMILIES`].)
pub const PREFIXES: &[(&str, Kind)] = &[("--no-cond-fn-", Kind::Cut)];

/// The [`Kind`] of a switch outside [`ENTRIES`].
pub fn other(x: &str) -> Option<Kind> {
    OTHER
        .iter()
        .find(|(f, _)| *f == x)
        .map(|(_, k)| *k)
        .or_else(|| {
            PREFIXES
                .iter()
                .find(|(p, _)| x.strip_prefix(p).is_some_and(|n| n.parse::<u16>().is_ok()))
                .map(|(_, k)| *k)
        })
}

/// What a switch of the run rests on, as the census names it: each rule it
/// turns on with the registry's status (a rule that is not measured is an
/// assumption of ours), or its kind (an assumption, a cut, the caller's
/// own). `None` for a word that is no switch the preset knows.
pub fn switch_status(x: &str) -> Option<String> {
    let rules_text = |rs: &[&str]| {
        rs.iter()
            .map(|r| {
                if supported(r) && !WAITING.contains(r) {
                    format!("measured rule {r} (supported)")
                } else if let Some(n) = fo4_scene::hypotheses::refuted_note(r) {
                    format!("rule {r} ({n}): not the game's")
                } else {
                    let s = if WAITING.contains(r) {
                        "supported, waiting"
                    } else {
                        rules::status(r).unwrap_or("unregistered")
                    };
                    format!("rule {r} ({s}): an assumption of ours, not measured")
                }
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    if let Some(e) = entry(x) {
        return Some(rules_text(e.rules));
    }
    if let Some(k) = other(x) {
        return Some(match k {
            Kind::Reading(rs) => rules_text(rs),
            Kind::Wider(rs, more) => format!(
                "{}; it also answers {more}: an assumption of ours, not measured",
                rules_text(rs)
            ),
            Kind::Assumption => {
                "an assumption of ours standing for what the game decides, not measured".to_string()
            }
            Kind::Cut => "a part of the game taken out of the run, not measured".to_string(),
            Kind::Caller(why) => format!("the caller's own: {why}"),
        });
    }
    if CALLER.contains(&x) {
        return Some("the caller's own (PK1 measured these roles as the caller's)".to_string());
    }
    if let Some((_, rs)) = FAMILY_REFUTED.iter().find(|(f, _)| *f == x) {
        return Some(rules_text(rs));
    }
    let family = PENDING_FAMILIES.iter().any(|p| x.starts_with(p))
        || x.strip_prefix("--cond-fn-")
            .is_some_and(|n| n.parse::<u16>().is_ok());
    family.then(|| {
        "a switch of a pending model's family: an assumption of ours, not measured".to_string()
    })
}

/// Whether `x` is a caller's value some entry needs (`Entry::local`).
fn local(x: &str) -> bool {
    ENTRIES.iter().any(|e| e.local.contains(&x))
}

/// Whether `r` is a rule a switch of the run turns on (a reading), so that
/// a run under the preset that relied on it while it is not measured fails
/// the preset's own check.
pub fn reading(r: &str) -> bool {
    ENTRIES.iter().any(|e| e.rules.contains(&r))
        || OTHER.iter().any(|(_, k)| match k {
            Kind::Reading(rs) | Kind::Wider(rs, _) => rs.contains(&r),
            _ => false,
        })
}

/// The preset's own check at the end of a run: a line for each rule the run
/// relied on that is held, or that is a reading and not measured (pending,
/// observed, refuted, a convention, or measured and waiting); none when the
/// run relied on measured readings only.
pub fn unmeasured_relied<'a>(
    held: &Held,
    relied: impl IntoIterator<Item = &'a &'static str>,
) -> Vec<String> {
    let mut out = Vec::new();
    for r in relied {
        if held.holds(r) {
            out.push(format!(
                "preset\tcheck FAILED: a held rule was relied on: {r}"
            ));
        } else if reading(r) && !(supported(r) && !WAITING.contains(r)) {
            let s = if WAITING.contains(r) {
                "waiting"
            } else {
                rules::status(r).unwrap_or("unregistered")
            };
            out.push(format!(
                "preset\tcheck FAILED: a reading that is not measured was relied on: {r} ({s})"
            ));
        }
    }
    out
}

/// The registry's `supported` rules no switch turns on: the drawing side's
/// rules (always on in the window), DM1's energy reading (confirmed by CF1;
/// the engine does not know which damage type is energy: the caller's
/// `--damage-type` names it, and its loss at 0 rests on the pending
/// `damage_player_shot_factor_two_v1`) and DM1's death events
/// (`--damage-events` needs the fight step's `--hit-events` and
/// `--death-events`, whose rules are pending, and carries the pending
/// `OnHit`). IT1's sums of a container never opened had no switch either;
/// CF2 refuted them. M1's walk and run speeds, eye height and camera
/// frustum, confirmed by CF3, have no switch of the run: the walker is the
/// play mode's, which takes the first three under the preset
/// (`fo4_play::options::Play::walker_params`), and the frustum's numbers
/// are the reference frame's already. CF3's diagonal and sneaking speeds
/// (with the sneaking eye), confirmed by CF5, have no switch of the run
/// either: they are the walker's. CF4's two container readings, confirmed
/// by CF5, have none: the inventory model does not answer by them
/// (`inventory_unopened_container_counts_v1` and the start rule it rests on
/// stayed pending until CF22 confirmed both for placed containers, which
/// `--inventories` then answers unheld; an actor's and the player's start
/// stays held). CF7's eight: the initial-disabled flag, the enable-parent
/// chain and a global's stored value answer in every run already (the
/// chain unless `--no-enable-chain`); the placed positions and position
/// natives have switches of the run (`--placed-positions`,
/// `--position-natives`, both with the caller's `--track`) that read more
/// than CF7 read (the facing, GetDistance, GetAngleZ, the player), so the
/// preset leaves them to the caller. CF8's two: the cell natives' switch
/// (`--cell-natives`, with the caller's `--track`) also answers
/// GetWorldSpace and Cell.IsInterior, not read, so it stays the caller's;
/// a plain base's copies at the record's sums is not a reading of the
/// inventory model. CF9's own-flag reading: its switch
/// (`--enable-child-flag-ignored`) also answers the dialogue model's enable
/// checks on actors, not read, so it stays the caller's; its toggle
/// propagation answers with the enable chain in every run. CF10's two
/// drawing-side readings (an actor's default outfit worn, the leveled
/// chance-none reading of `render` and `fo4-view`) are not `quest_run`'s
/// switches. CF12's condition functions 72 and 74 and the
/// base object native answer in every run; function 70's switch takes the
/// caller's assumed sex of the player (`--assume-player-sex`), which the
/// preset never makes up; functions 71, 359 and 560 as the registry words
/// them are not evaluated (the run's own readings of them have their own
/// rows and switches). CF13 part E's damage layer: its switch
/// (`--effect-change-layer damage`, or per actor value) applies it to every
/// actor value the caller names, rads included, which EF1 measured on the
/// modifier layer; the preset keeps EF1's per value layers instead.
/// CF16's: setting a stage the record holds, objectives, enable children
/// with bit 1 and condition functions 56, 58 and 59 answer in every run;
/// Disable hiding a placed reference and children's own flags agreeing with
/// their chain are the drawing side's (`render`, `fo4-view`; the switches
/// `--timeline-child-flag-agrees`, `--draw-child-flag-agrees` and
/// `--play-collision-child-flag-agrees` are not `quest_run`'s); function 1's
/// meaning is not evaluated (the track's reading,
/// `cond_fn_1_track_distance_v1`, stays pending).
/// CF17's created reference's base: the run's created reference has no
/// base, and nothing reads one.
/// CF20's two draws for a listed weapon and one for a direct one: its
/// model is AM1's two rows of `--item-weapon-ammo-list`, which the preset
/// turns on.
/// A test fails when the registry gains a `supported` rule that is neither
/// here nor in [`ENTRIES`].
pub const NO_SWITCH: [&str; 57] = [
    "modt_not_in_frame_v1",
    "editor_marker_hidden_v1",
    "refr_absent_xscl_identity_v1",
    "asset_path_data_prefix_strip_v1",
    "asset_path_missing_root_v1",
    "nif_editor_marker_export_suffix_v1",
    "refr_rotation_zyx_v2",
    "asset_path_data_relative_strip_v1",
    "nif_editor_marker_named_hidden_v1",
    "nif_visibility_editor_marker_hidden_v1",
    rules::DAMAGE_TYPED_ENERGY_DM1,
    rules::DAMAGE_DEATH_EVENTS_DM1,
    "walk_speed_walk_movt_m1_v1",
    "walk_speed_run_movt_m1_v1",
    "walk_eye_height_m1_v1",
    "camera_frustum_near_far_m1_v1",
    "walk_diagonal_one_key_speed_cf3_v1",
    "walk_sneak_speed_cf3_v1",
    "inventory_unopened_container_units_off_cf4_v1",
    "inventory_loaded_container_listing_sums_cf4_v1",
    rules::IS_DISABLED,
    rules::GLOBAL_VALUE,
    rules::IS_DISABLED_CHAIN,
    rules::XESP_FOLLOWS,
    rules::XESP_INITIAL,
    rules::XESP_OPPOSITE,
    rules::WORLD_PLACED_POSITION,
    rules::WORLD_POSITION_NATIVES,
    rules::WORLD_CELL_NATIVES,
    "inventory_container_fixed_only_copies_cf6_v1",
    // CF8's land row accumulation: the drawing side's height decode, no
    // switch of the run.
    "land_vhgt_row_accumulation_v1",
    rules::XESP_CHILD_FLAG_IGNORED,
    rules::XESP_PROPAGATES,
    // CF10's drawing-side readings (`fo4_scene::hypotheses`).
    "npc_default_outfit_worn_v1",
    "npc_leveled_item_chance_none_seeded_v1",
    // CF12's.
    rules::COND_FN_72,
    rules::COND_FN_74,
    rules::BASE_OBJECT,
    rules::COND_FN_70_PLAYER_SEX,
    "cond_fn_71_in_faction_v1",
    "cond_fn_359_in_location_v1",
    "cond_fn_560_keyword_v1",
    // CF15's: forced references answer in every run; the run does not
    // evaluate function 426.
    rules::QUEST_ALIAS_FORCED,
    rules::COND_FN_426,
    // CF13 part E's damage layer (above).
    rules::EFFECT_LAYER_DAMAGE,
    // CF16's (above).
    rules::QUEST_SET_STAGE,
    rules::QUEST_OBJECTIVES,
    rules::XESP_BIT1,
    rules::COND_FN_56,
    rules::COND_FN_58,
    rules::COND_FN_59,
    rules::DISABLE_HIDES,
    "xesp_child_flag_agrees_chain_v1",
    "cond_fn_1_distance_v1",
    // CF17's (above).
    rules::ALIAS_CREATED_BASE,
    // CF19's: the added special reference rows are read in every run.
    rules::LOCATION_SPECIAL_ADDED,
    // CF20's (above).
    rules::INVENTORY_WEAPON_AMMO_TWO_DRAWS,
];

/// Measured rules the preset still holds until the owner decides: a rule
/// here does not turn its switch on (its switch stays as the other rules
/// make it), and an answer that rests on one is left undetermined as if it
/// were pending. CF9's global set through the script interface (confirmed
/// 2026-12-13 UTC) left the list when the owner let the preset answer with
/// it. CF10's attributes at the listed sum plus 4 were confirmed on bases
/// with ACBS bit 0x10 set; the switch answers plus 4 on every base, and
/// EX1 (an exploration) read one base with the bit clear at 1 for each
/// attribute listed 0, not 4. CF12's function 67 was confirmed for the player and placed
/// references other than actors; the switch also answers actors from their
/// record's place, which C1 saw differ once the game's AI had moved one.
/// CF13's AVIF default was confirmed at 8 actor values of the player; the
/// player's two resistances read 5 and 10 (AV1, and CF13 again with the
/// inventory emptied) where the rule answers their default 0.
/// CF17's created reference was confirmed for the reference only (made at
/// run time, kept while the quest runs); its statement also gives the
/// engine's choices CF17 did not read (no scripts of its own, type Actor,
/// IsDead false until a death, its events), so the switch waits
/// (coordinator's decision).
/// CF14's version 3 confirmed the formula outside DM1 at another D on the
/// player only; its statement also gives a target other than the player
/// and the player's hits at resistance 0, which no hit read, so
/// `--damage-outside-e2` waits.
/// CF18 confirmed a caller's set count by the console's additem; CF20's
/// part W read the removeitem half (9 of 9 at each of three removals), so
/// `--set-item-count` waits no longer.
pub const WAITING: [&str; 5] = [
    rules::AV_NPC_ATTRIBUTES_PLUS_FOUR,
    rules::COND_FN_67_CELL,
    rules::AV_BASE_AVIF_DEFAULT,
    rules::ALIAS_CREATED_REFERENCE,
    rules::DAMAGE_PHYSICAL_OUTSIDE,
];

/// Whether the registry marks a rule measured (`supported`; an `observed`
/// rule is not, until a confirmation run).
pub fn supported(rule: &str) -> bool {
    rules::status(rule) == Some("supported")
}

fn entry(flag: &str) -> Option<&'static Entry> {
    ENTRIES.iter().find(|e| e.flag == flag)
}

/// A switch that takes the caller's values and whose rules are all
/// measured and not [`WAITING`] (CF13's `--player-level` and
/// `--set-actor-value`): never turned on by the preset, never refused beside
/// it.
pub fn caller_valued(e: &Entry) -> bool {
    e.valued && e.rules.iter().all(|r| supported(r) && !WAITING.contains(r))
}

/// The switches the registry selects: every entry with a measured rule
/// not [`WAITING`], and the switches those need, closed (in [`ENTRIES`]
/// order).
pub fn selected() -> Vec<&'static Entry> {
    let mut on: BTreeSet<&str> = ENTRIES
        .iter()
        .filter(|e| !e.valued)
        .filter(|e| e.rules.iter().any(|r| supported(r) && !WAITING.contains(r)))
        .map(|e| e.flag)
        .collect();
    loop {
        let more: Vec<&str> = on
            .iter()
            .filter_map(|f| entry(f))
            .flat_map(|e| e.needs.iter().copied())
            .filter(|n| !on.contains(n))
            .collect();
        if more.is_empty() {
            break;
        }
        on.extend(more);
    }
    ENTRIES.iter().filter(|e| on.contains(e.flag)).collect()
}

/// The rules held: the pending and observed rules of every selected switch,
/// and the measured ones still [`WAITING`].
pub fn held_of(entries: &[&Entry]) -> BTreeSet<&'static str> {
    entries
        .iter()
        .flat_map(|e| e.rules.iter().copied())
        .filter(|r| !supported(r) || WAITING.contains(r))
        .collect()
}

/// The rules held while the run goes: a run without the preset holds none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Held {
    pub rules: BTreeSet<&'static str>,
}

impl Held {
    /// Whether `rule` is held.
    pub fn holds(&self, rule: &str) -> bool {
        self.rules.contains(rule)
    }
    /// The first held rule among `used`.
    pub fn among<'a>(
        &self,
        used: impl IntoIterator<Item = &'a &'static str>,
    ) -> Option<&'static str> {
        used.into_iter().copied().find(|r| self.rules.contains(r))
    }
}

/// A switch the preset left off, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Off {
    pub flag: &'static str,
    pub why: String,
}

/// What the preset did to one command line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Measured {
    /// The switches on under the preset (added or the caller's), in
    /// [`ENTRIES`] order.
    pub on: Vec<&'static str>,
    /// The switches the preset added to the command line.
    pub added: Vec<&'static str>,
    /// Selected switches left off: what the caller's switches lack.
    pub off: Vec<Off>,
    /// The measured rules on, each with its model, in [`ENTRIES`] order.
    pub rules_on: Vec<(&'static str, &'static str)>,
    /// The pending and observed rules held.
    pub held: Held,
}

fn roles_given(a: &[String]) -> bool {
    let roles: Vec<&str> = a
        .windows(2)
        .filter(|w| w[0] == "--actor-value-role")
        .map(|w| w[1].as_str())
        .collect();
    crate::avstore::Role::ALL
        .iter()
        .all(|r| roles.contains(&r.word()))
}

fn local_given(a: &[String], what: &str) -> bool {
    if what == "--actor-value-role" {
        roles_given(a)
    } else if let Some(role) = what.strip_prefix("--actor-value-role ") {
        a.windows(2)
            .any(|w| w[0] == "--actor-value-role" && w[1] == role)
    } else {
        a.iter().any(|x| x == what)
    }
}

impl Measured {
    /// Takes `--measured` out of `a` and, when it was there, puts in the
    /// switches it turns on (after refusing the switches of pending rules
    /// given beside it). `None` without the switch: `a` is unchanged.
    pub fn expand(a: &mut Vec<String>) -> Result<Option<Measured>, String> {
        if !a.iter().any(|x| x == FLAG) {
            return Ok(None);
        }
        a.retain(|x| x != FLAG);
        let selected = selected();
        let chosen: BTreeSet<&str> = selected.iter().map(|e| e.flag).collect();
        for x in a.iter() {
            if !x.starts_with("--") {
                continue;
            }
            let pending = || {
                format!(
                    "{x}: --measured turns on measured rules only, and {x} turns on pending ones (take it out, or run without --measured)"
                )
            };
            // Whatever gives it (the caller, the opening's lines), a switch
            // the preset does not take is refused: an entry's switch the
            // preset does not choose (a base reading included), a switch of
            // a pending family, and every other switch by its [`Kind`]; a
            // switch with no declared status is refused too.
            let refused = match entry(x) {
                Some(e) => (!chosen.contains(e.flag) && !caller_valued(e)).then(|| {
                    // A refuted reading says so (kept for old runs).
                    match e.rules.iter().find_map(|r| {
                        fo4_scene::hypotheses::refuted_note(r).map(|n| format!("{r}, {n}"))
                    }) {
                        Some(w) => format!(
                            "{x}: --measured turns on measured rules only, and {x} turns on a refuted reading ({w}) (take it out, or run without --measured)"
                        ),
                        None => pending(),
                    }
                }),
                None if local(x) || CALLER.contains(&x.as_str()) => None,
                None if FAMILY_REFUTED.iter().any(|(f, _)| f == x) => {
                    let (_, rs) = FAMILY_REFUTED.iter().find(|(f, _)| f == x).unwrap();
                    Some(Kind::Reading(rs).refusal(x))
                }
                None if PENDING_FAMILIES
                    .iter()
                    .any(|p| x.starts_with(p) && !x.starts_with("--perks-"))
                    || x.starts_with("--cond-fn-")
                        && x["--cond-fn-".len()..].parse::<u16>().is_ok() =>
                {
                    Some(pending())
                }
                None => match other(x) {
                    Some(k) if k.taken() => None,
                    Some(k) => Some(k.refusal(x)),
                    None => Some(format!(
                        "{x}: the measured preset knows no status for this switch (preset::OTHER), so it refuses it"
                    )),
                },
            };
            if let Some(why) = refused {
                return Err(why);
            }
        }
        let mut m = Measured::default();
        let mut on: BTreeSet<&str> = BTreeSet::new();
        // In ENTRIES order a switch's needs may come later: settle the
        // locals first, then drop what needs a switch left off.
        let mut off: BTreeSet<&str> = BTreeSet::new();
        for e in &selected {
            if let Some(l) = e.local.iter().find(|l| !local_given(a, l)) {
                off.insert(e.flag);
                let what = if CALLER.contains(l) {
                    "the caller's entry point roles, perk_entry_point_roles_caller_v1"
                } else if *l == "--track" {
                    "the player's path, as the person walks it"
                } else {
                    "a value naming the person's own records"
                };
                m.off.push(Off {
                    flag: e.flag,
                    why: format!(
                        "the caller's switches lack {l} ({what}; the preset never makes it up)"
                    ),
                });
            }
        }
        loop {
            let more: Vec<&Entry> = selected
                .iter()
                .filter(|e| !off.contains(e.flag))
                .filter(|e| e.needs.iter().any(|n| off.contains(n)))
                .copied()
                .collect();
            if more.is_empty() {
                break;
            }
            for e in more {
                let n = e
                    .needs
                    .iter()
                    .find(|n| off.contains(*n))
                    .copied()
                    .unwrap_or("");
                off.insert(e.flag);
                m.off.push(Off {
                    flag: e.flag,
                    why: format!("it needs {n}, which is off"),
                });
            }
        }
        let mut held = BTreeSet::new();
        for e in &selected {
            if off.contains(e.flag) {
                continue;
            }
            on.insert(e.flag);
            m.on.push(e.flag);
            let given = a.iter().any(|x| x == e.flag);
            if !given {
                a.push(e.flag.to_string());
                m.added.push(e.flag);
            }
            for r in e.rules {
                if supported(r) && !WAITING.contains(r) {
                    m.rules_on.push((e.model, r));
                } else {
                    held.insert(*r);
                }
            }
        }
        m.held = Held { rules: held };
        Ok(Some(m))
    }

    /// What the preset does when it reads `switches` (a copy: the run's
    /// own reading is [`Measured::expand`]); `None` without `--measured`.
    pub fn of(switches: &[String]) -> Option<Measured> {
        let mut a = switches.to_vec();
        Measured::expand(&mut a).ok().flatten()
    }

    /// The measured rules on, counted by model, in [`ENTRIES`] order.
    pub fn by_model(&self) -> Vec<(&'static str, usize)> {
        let mut out: Vec<(&str, usize)> = Vec::new();
        for (m, _) in &self.rules_on {
            match out.iter_mut().find(|(x, _)| x == m) {
                Some((_, n)) => *n += 1,
                None => out.push((m, 1)),
            }
        }
        out
    }

    /// One plain line for a person (the window's title and hello line).
    pub fn plain(&self) -> String {
        format!(
            "measured preset: {} measured rules on, {} pending or observed rules held (left undetermined)",
            self.rules_on.len(),
            self.held.rules.len()
        )
    }

    /// The `MEASURED` lines every output of the run starts with: the
    /// preset, its rules on by model, each rule on, the switches left off.
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![format!(
            "MEASURED preset (--measured): every rule the registry marks supported that has a switch, nothing pending or observed; {} rules on, {} pending or observed rules held, {} switches on",
            self.rules_on.len(),
            self.held.rules.len(),
            self.on.len()
        )];
        let models: Vec<String> = self
            .by_model()
            .iter()
            .map(|(m, n)| format!("{m} {n}"))
            .collect();
        out.push(format!("MEASURED rules on by model: {}", models.join(", ")));
        out.push(format!(
            "MEASURED rules on: {}",
            self.rules_on
                .iter()
                .map(|(_, r)| *r)
                .collect::<Vec<_>>()
                .join(" ")
        ));
        for o in &self.off {
            out.push(format!("MEASURED switch off: {} ({})", o.flag, o.why));
        }
        out
    }

    /// The census lines: the preset, each switch on, each measured rule on,
    /// each held rule, each switch left off.
    pub fn census_lines(&self) -> Vec<String> {
        let mut out = vec![format!("preset\t{}", self.plain())];
        for (m, n) in self.by_model() {
            out.push(format!("preset\tmeasured rules on: {m}: {n}"));
        }
        for f in &self.on {
            let whole =
                entry(f).is_some_and(|e| e.base && e.rules.iter().all(|r| self.held.holds(r)));
            let how = if whole {
                "needed, every rule of it pending and held: the run reads as with it off"
            } else if self.added.contains(f) {
                "added by the preset"
            } else {
                "the caller's, kept"
            };
            out.push(format!("preset\tswitch on: {f} ({how})"));
        }
        for (m, r) in &self.rules_on {
            out.push(format!("preset\trule on: {r} ({m})"));
        }
        for r in &self.held.rules {
            out.push(format!(
                "preset\trule held (pending or observed; what rests on it is left undetermined): {r}"
            ));
        }
        for o in &self.off {
            out.push(format!("preset\tswitch off: {} ({})", o.flag, o.why));
        }
        out
    }
}

/// The outputs of a run the `MEASURED` lines head, when they exist.
pub const STAMPED: [&str; 6] = [
    "play.txt",
    "play-track.txt",
    "quest-run-census.txt",
    "quest-run-names.txt",
    "quest-run-next-blockers.txt",
    "quest-run-next-blockers-names.txt",
];

/// Puts `lines` at the head of the outputs in `out_dir` [`STAMPED`] names
/// (a track file with `# ` before each, as its comments) and of the
/// timeline right after its first line, as its comments. An output already
/// stamped is left as it is.
pub fn stamp(out_dir: &Path, timeline: Option<&Path>, lines: &[String]) -> Result<(), String> {
    let plain: String = lines.iter().map(|l| format!("{l}\n")).collect();
    let hashed: String = lines.iter().map(|l| format!("# {l}\n")).collect();
    let marked = |body: &str| {
        body.lines()
            .take(64)
            .any(|l| l.trim_start_matches("# ").starts_with("MEASURED "))
    };
    for name in STAMPED {
        let p = out_dir.join(name);
        if !p.is_file() {
            continue;
        }
        let body = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        if marked(&body) {
            continue;
        }
        let head = if name == "play-track.txt" {
            &hashed
        } else {
            &plain
        };
        std::fs::write(&p, format!("{head}{body}")).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    if let Some(t) = timeline.filter(|t| t.is_file()) {
        let body = std::fs::read_to_string(t).map_err(|e| format!("{}: {e}", t.display()))?;
        if !marked(&body) {
            let (first, rest) = match body.split_once('\n') {
                Some((f, r)) => (f, r),
                None => (body.as_str(), ""),
            };
            let mut s = String::new();
            let _ = write!(s, "{first}\n{hashed}{rest}");
            std::fs::write(t, s).map_err(|e| format!("{}: {e}", t.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every switch the preset maps to rules, with them: [`ENTRIES`],
    /// [`OTHER`]'s readings and [`FAMILY_REFUTED`].
    fn switch_rules() -> Vec<(&'static str, &'static [&'static str])> {
        let mut out: Vec<(&str, &[&str])> = ENTRIES.iter().map(|e| (e.flag, e.rules)).collect();
        for (f, k) in OTHER {
            if let Kind::Reading(rs) | Kind::Wider(rs, _) = k {
                out.push((f, rs));
            }
        }
        out.extend(FAMILY_REFUTED.iter().copied());
        out
    }

    #[test]
    fn cf13s_part_e_takes_two_effect_switches_and_labels_two_refuted_readings() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for f in ["--effect-addspell-ability", "--effect-stack-other-source"] {
            assert!(m.added.contains(&f), "{f}");
        }
        assert!(
            !m.held.holds(rules::EFFECT_OTHER_ACTORS) || !supported(rules::EFFECT_OTHER_ACTORS)
        );
        for (f, r) in [
            ("--effect-change-layer", rules::EFFECT_LAYER_MODIFIER),
            (
                "--effect-addiction-odds-fit",
                rules::EFFECT_ADDICTION_ODDS_FIT,
            ),
        ] {
            let s = switch_status(f).unwrap();
            assert!(s.contains(&format!("rule {r} (refuted by CF13")), "{s}");
            let mut a = locals();
            a.extend([FLAG.to_string(), f.to_string()]);
            assert!(Measured::expand(&mut a)
                .unwrap_err()
                .contains("refuted by CF13"));
        }
        assert!(switch_status("--effect-change-layer")
            .unwrap()
            .contains(&format!(
                "measured rule {} (supported)",
                rules::EFFECT_LAYER_DAMAGE
            )));
    }

    #[test]
    fn a_refuted_readings_switch_says_so_in_the_census_and_the_refusal() {
        use fo4_scene::hypotheses::refuted_note;
        let pairs = switch_rules();
        let mut seen = 0;
        for (f, rs) in &pairs {
            for r in rs.iter() {
                let Some(note) = refuted_note(r) else {
                    continue;
                };
                seen += 1;
                let status = switch_status(f).unwrap();
                assert!(
                    status.contains(&format!("rule {r} ({note})")),
                    "{f}: {status}"
                );
                // The measured preset refuses it, naming why, or takes it
                // for its measured rules and holds the refuted one.
                let mut a = locals();
                a.extend([FLAG.to_string(), f.to_string()]);
                match Measured::expand(&mut a) {
                    Err(why) => assert!(why.contains(&note), "{f}: {why}"),
                    Ok(m) => assert!(m.unwrap().held.holds(r), "{f} {r}"),
                }
            }
        }
        assert!(seen >= 14, "{seen}");
        // Each switch `rules.rs` names beside a refuted rule is mapped to it.
        let mut doc: Vec<&str> = Vec::new();
        for line in include_str!("rules.rs").lines().map(str::trim) {
            if let Some(d) = line.strip_prefix("///") {
                doc.push(d);
                continue;
            }
            if let Some(rest) = line.strip_prefix("pub const ") {
                let rule = rest.split('"').nth(1).unwrap_or("");
                if refuted_note(rule).is_some() {
                    let text = doc.join(" ");
                    for piece in text.split('`').skip(1).step_by(2) {
                        let Some(f) = piece.split(' ').next().filter(|w| w.starts_with("--"))
                        else {
                            continue;
                        };
                        assert!(
                            pairs.iter().any(|(g, rs)| *g == f && rs.contains(&rule)),
                            "{f} is named beside the refuted {rule} and no table maps it"
                        );
                    }
                }
            }
            if !line.starts_with("#[") {
                doc.clear();
            }
        }
    }

    /// Every switch word the run's parsers name (`run/cli.rs` and the
    /// damage, effect and perk models' `Switches::take`).
    fn run_switches() -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for src in [
            include_str!("run/cli.rs"),
            include_str!("damage.rs"),
            include_str!("effects.rs"),
            include_str!("perks.rs"),
        ] {
            for piece in src.split('"').skip(1).step_by(2) {
                let ok = piece.len() > 2
                    && piece.starts_with("--")
                    && piece[2..]
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                if ok {
                    out.insert(piece.to_string());
                }
            }
        }
        out
    }

    /// Whether the preset declares a status for `x`.
    fn declared(x: &str) -> bool {
        x == FLAG
            || entry(x).is_some()
            || local(x)
            || CALLER.contains(&x)
            || other(x).is_some()
            || PENDING_FAMILIES.iter().any(|p| x.starts_with(p))
            || x == "--cond-fn-"
            || PREFIXES.iter().any(|(p, _)| x == *p)
    }

    #[test]
    fn every_switch_the_run_accepts_has_a_declared_status() {
        let all = run_switches();
        assert!(all.len() > 200, "{}", all.len());
        let missing: Vec<&String> = all.iter().filter(|x| !declared(x)).collect();
        assert!(
            missing.is_empty(),
            "switches with no status for the preset (add them to ENTRIES or preset::OTHER): {missing:?}"
        );
        // Each declared switch is one of the run's, and each rule it names
        // is in the registry.
        for (f, k) in OTHER {
            assert!(all.contains(*f), "{f} is not a switch of the run");
            if let Kind::Reading(rs) | Kind::Wider(rs, _) = k {
                assert!(!rs.is_empty(), "{f}");
                for r in *rs {
                    assert!(
                        rules::status(r).is_some(),
                        "{f}: {r} is not in the registry"
                    );
                }
            }
        }
        let mut seen = BTreeSet::new();
        for (f, _) in OTHER {
            assert!(seen.insert(*f), "{f} twice");
            assert!(entry(f).is_none() && !local(f), "{f} is in ENTRIES too");
        }
    }

    #[test]
    fn the_preset_refuses_every_switch_it_does_not_take_whoever_gives_it() {
        for (f, k) in OTHER {
            let mut a = vec![FLAG.to_string(), f.to_string()];
            let r = Measured::expand(&mut a);
            assert_eq!(r.is_ok(), k.taken(), "{f}: {:?}", r.err());
        }
        // CF15 refuted the collection reading play_setup's opening lines
        // gave, and the shared reading; an unknown switch has no status.
        for x in [
            "--collection-location-refs",
            "--location-refs-shared",
            "--no-story",
            "--assume-los",
            "--cell-natives",
            "--no-cond-fn-46",
            "--not-a-switch",
        ] {
            let mut a = vec![FLAG.to_string(), x.to_string()];
            assert!(Measured::expand(&mut a).is_err(), "{x}");
        }
        // A reading the preset adds and holds (the formula outside DM1,
        // waiting) is held when the caller gives it too: it reads as off.
        let mut a = locals();
        a.extend([FLAG.to_string(), "--damage-outside-e2".to_string()]);
        let m = Measured::expand(&mut a).unwrap().unwrap();
        assert!(m.held.holds(rules::DAMAGE_PHYSICAL_OUTSIDE));
        // The caller's own words stay taken.
        let mut a = vec![FLAG.to_string()];
        a.extend(locals());
        a.extend(["--track".to_string(), "t.tsv".to_string()]);
        assert!(Measured::expand(&mut a).is_ok());
    }

    #[test]
    fn the_end_check_names_every_unmeasured_reading_relied_on() {
        let held = Held::default();
        let relied = [
            rules::COLLECTION_LOCATION,
            rules::AV_BASE_AVIF_DEFAULT,
            rules::AV_SET_BY_CALLER,
        ];
        let out = unmeasured_relied(&held, relied.iter());
        assert_eq!(out.len(), 2, "{out:?}");
        assert!(out[0].contains(rules::COLLECTION_LOCATION), "{out:?}");
        assert!(out[1].contains("waiting"), "{out:?}");
        // A rule no switch turns on (the interpreter's own) is not a reading.
        let plain = rules::ALL.iter().find(|r| !reading(r)).unwrap();
        assert!(unmeasured_relied(&held, [*plain].iter()).is_empty());
    }

    fn registry() -> Vec<(&'static str, &'static str)> {
        rules::REGISTRY
            .lines()
            .skip(1)
            .filter_map(|row| {
                let c: Vec<&str> = row.split('\t').collect();
                (c.len() >= 6).then(|| (c[0], c[5]))
            })
            .collect()
    }

    /// The caller's locals: the player's base, the six roles, the
    /// resistance actor value and the formula's four game settings
    /// (synthetic records).
    fn locals() -> Vec<String> {
        let mut a: Vec<String> = vec!["--player-base".into(), "PlayerBase".into()];
        for r in crate::avstore::Role::ALL.into_iter().chain([
            crate::avstore::Role::Rads,
            crate::avstore::Role::AddictionOdds,
        ]) {
            a.push("--actor-value-role".into());
            a.push(r.word().into());
            a.push("test.esm:00000A01".into());
        }
        a.push("--damage-resist-av".into());
        a.push("test.esm:00000A02".into());
        a.push("--damage-settings".into());
        for w in ["SettingF", "SettingE", "SettingMin", "SettingMax"] {
            a.push(w.into());
        }
        // The caller's entry point roles (made-up indexes).
        for (r, n) in [
            ("damage-dealt", "201"),
            ("damage-taken", "202"),
            ("xp", "203"),
        ] {
            a.extend(["--perk-entry-point".to_string(), r.into(), n.into()]);
        }
        // The player's path (the trigger reading needs it).
        a.extend(["--track".to_string(), "t.tsv".into()]);
        a
    }

    #[test]
    fn the_preset_turns_on_no_pending_rule() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        assert!(m.off.is_empty(), "{:?}", m.off);
        for (_, r) in &m.rules_on {
            assert_eq!(
                rules::status(r),
                Some("supported"),
                "{r} is on and not measured"
            );
        }
        // Every pending rule of a switch on is held.
        for f in &m.on {
            for r in entry(f).unwrap().rules {
                assert!(
                    supported(r) || m.held.holds(r),
                    "{r} of {f} is neither measured nor held"
                );
            }
        }
    }

    #[test]
    fn the_preset_misses_no_measured_rule_with_a_switch() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        let on: BTreeSet<&str> = m.rules_on.iter().map(|(_, r)| *r).collect();
        for e in ENTRIES.iter().filter(|e| !caller_valued(e)) {
            for r in e
                .rules
                .iter()
                .filter(|r| supported(r) && !WAITING.contains(r))
            {
                assert!(on.contains(r), "{r} ({}) is measured and not on", e.flag);
                assert!(
                    a.iter().any(|x| x == e.flag),
                    "{} not on the command line",
                    e.flag
                );
            }
        }
        // Every measured rule of the registry has a switch here or is
        // named as having none.
        for (r, s) in registry() {
            if s == "supported" {
                let callers = ENTRIES
                    .iter()
                    .any(|e| caller_valued(e) && e.rules.contains(&r));
                assert!(
                    on.contains(r) || NO_SWITCH.contains(&r) || WAITING.contains(&r) || callers,
                    "{r} is measured: give it its switch in ENTRIES, or name it in NO_SWITCH"
                );
            }
        }
        for r in NO_SWITCH {
            assert_eq!(rules::status(r), Some("supported"), "{r}");
        }
    }

    /// The rules whose model was written after the data (`observed`), each
    /// with the switch that turns it on (`None`: no switch).
    const OBSERVED: [(&str, Option<&str>); 11] = [
        (
            rules::EFFECT_CONDITIONS_CONTINUOUS_EF1,
            Some("--effect-conditions-continuous"),
        ),
        (rules::PLACE_CURRENT_C1, Some("--cond-place-current")),
        // CF3's measured part: the walker's, no switch of the run.
        ("walk_gravity_drop_cf3_v1", None),
        ("walk_jump_standing_cf3_v1", None),
        ("walk_start_of_hold_cf3_v1", None),
        // CF5's reading of the current location, written after its data: no
        // switch, the models answer as before.
        ("world_current_location_parent_radius_no_lcsr_cf5_v1", None),
        // CF6's first judged readings: one RemovePerk takes every rank (the
        // perk model's RemovePerk already does), and a never-opened
        // container's totals stay the same within a run.
        ("perk_remove_one_takes_all_cf6_v1", None),
        ("inventory_container_draw_kept_in_run_cf6_v1", None),
        // CF8's container readings written after its data: CF7's per-copy
        // draw narrowed to templates with a combination without a keyword
        // that includes a modification, and copies at the record's sums
        // when that combination includes none (CF7's plain-base reading,
        // confirmed by CF8, is in NO_SWITCH).
        (
            "inventory_container_template_unkeyed_modification_drawn_cf8_v1",
            None,
        ),
        (
            "inventory_container_template_unkeyed_unmodified_sums_cf8_v1",
            None,
        ),
        // The absent stage, written after CF19's data: its switch is off by
        // default and refused beside the preset.
        (
            rules::QUEST_STAGE_ABSENT_STATE,
            Some("--stage-absent-state"),
        ),
    ];

    /// CF1 (2026-12-12), a confirmation run with its predictions fixed
    /// before it, brought four observed rules back to supported and the
    /// floor of relative levels to supported: the preset turns them on.
    /// Function 359's own reading (`cond_fn_359_location_v1`, the cell's
    /// location as the current one) is refuted and held, so the parent
    /// reading never answers alone under the preset. DM1's energy reading,
    /// confirmed too, has no switch.
    #[test]
    fn the_preset_turns_on_the_rules_cf1_confirmed() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for (r, flag) in [
            (rules::LOCATION_PARENTS_C1, "--cond-fn-359-parents"),
            (
                rules::FACTION_RANK_NOT_MEMBER_C1,
                "--faction-rank-not-member",
            ),
            (rules::KEYWORD_BASE_FORM_C1, "--keywords-base-form"),
            (rules::AV_LEVEL_RELATIVE_ZERO, "--actor-values"),
            (rules::AV_LEVEL_RELATIVE_FLOOR, "--av-level-relative-floor"),
        ] {
            assert!(supported(r), "{r}");
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r} is off");
            assert!(m.on.contains(&flag), "{flag} is off");
            assert!(!m.held.holds(r), "{r} is held");
        }
        assert!(m.on.contains(&"--cond-fn-359"));
        assert!(m.held.holds(rules::COND_FN_359_LOCATION));
        assert_eq!(rules::status(rules::COND_FN_359_LOCATION), Some("refuted"));
        assert!(supported(rules::DAMAGE_TYPED_ENERGY_DM1));
        assert!(NO_SWITCH.contains(&rules::DAMAGE_TYPED_ENERGY_DM1));
        assert!(!supported(rules::PLACE_CURRENT_C1));
    }

    /// CF2 (2026-12-12), the second confirmation run, brought AM1's one
    /// draw of ammunition a unit given directly and its first-gave reading
    /// of a maximum count back to supported: the preset turns them on, and
    /// with them the ammunition switch's rule it held before. IT1's sums of
    /// a container never opened are refuted and stay off.
    #[test]
    fn the_preset_turns_on_the_rules_cf2_confirmed() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for (r, flag) in [
            (
                rules::INVENTORY_WEAPON_AMMO_DIRECT_ONE_DRAW_AM1,
                "--item-weapon-ammo-list",
            ),
            (
                rules::INVENTORY_MAX_COUNT_FIRST_GAVE_AM1,
                "--item-list-max-count-first-gave",
            ),
            // CF20's part W
            (
                rules::INVENTORY_MAX_COUNT_FIRST_FORMS,
                "--item-list-max-count-first-forms",
            ),
        ] {
            assert!(supported(r), "{r}");
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r} is off");
            assert!(m.on.contains(&flag), "{flag} is off");
            assert!(!m.held.holds(r), "{r} is held");
        }
        assert_eq!(
            rules::status(rules::INVENTORY_UNOPENED_SUMS),
            Some("refuted")
        );
        assert!(!rules::MEASURED.contains(&rules::INVENTORY_UNOPENED_SUMS));
        assert!(!rules::ALL.contains(&rules::INVENTORY_UNOPENED_SUMS));
        assert!(!m
            .rules_on
            .iter()
            .any(|(_, x)| *x == rules::INVENTORY_UNOPENED_SUMS));
    }

    /// CF4 (2026-12-13 UTC), the fourth confirmation run, brought DM1's
    /// dead-at-start flag and EF1's addiction odds back to supported: the
    /// preset turns them on with the odds role given. Its first
    /// measurements (the current location, containers with leveled lists)
    /// are observed rows without a switch; the rules they stand against stay
    /// pending.
    #[test]
    fn the_preset_turns_on_the_rules_cf4_confirmed() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for (r, flag) in [
            (
                rules::DAMAGE_DEAD_AT_START_FLAG_DM1,
                "--damage-dead-at-start-flag",
            ),
            (rules::EFFECT_ADDICTION_ODDS_EF1, "--effect-addiction-odds"),
        ] {
            assert!(supported(r), "{r}");
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r} is off");
            assert!(m.on.contains(&flag), "{flag} is off");
            assert!(!m.held.holds(r), "{r} is held");
        }
        let r = "world_location_native_v1";
        assert_eq!(rules::status(r), Some("pending"), "{r}");
        assert!(!m.rules_on.iter().any(|(_, x)| *x == r), "{r} is on");
        // the unopened counts stood pending until CF22 confirmed them
        assert!(supported("inventory_unopened_container_counts_v1"));
    }

    /// CF5 (2026-12-13 UTC), the fifth confirmation run, brought CF3's
    /// diagonal and sneaking speeds and CF4's two container readings to
    /// supported, none with a switch of the run, and refuted CF4's
    /// radius_parent reading of the current location, which no switch ever
    /// carried. The rules those stood against stay pending.
    #[test]
    fn the_preset_takes_cf5s_results_without_a_switch() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for r in [
            "walk_diagonal_one_key_speed_cf3_v1",
            "walk_sneak_speed_cf3_v1",
            "inventory_unopened_container_units_off_cf4_v1",
            "inventory_loaded_container_listing_sums_cf4_v1",
        ] {
            assert!(supported(r), "{r}");
            assert!(NO_SWITCH.contains(&r), "{r}");
            assert!(!ENTRIES.iter().any(|e| e.rules.contains(&r)), "{r}");
        }
        let r = "world_current_location_radius_parent_cf4_v1";
        assert_eq!(rules::status(r), Some("refuted"));
        assert!(!ENTRIES.iter().any(|e| e.rules.contains(&r)), "{r}");
        let r = "world_location_native_v1";
        assert_eq!(rules::status(r), Some("pending"), "{r}");
        assert!(!m.rules_on.iter().any(|(_, x)| *x == r), "{r} is on");
        // the unopened counts stood pending until CF22 confirmed them
        assert!(supported("inventory_unopened_container_counts_v1"));
    }

    /// CF7 (2026-12-13 UTC) confirmed eight of the interpreter's pending
    /// rules: none gets a switch of the preset (the first six answer in
    /// every run; the positions' switches read more than CF7 read). Its
    /// own-flag reading read no child that carries the flag (CF9 did).
    #[test]
    fn the_preset_takes_cf7s_rules_without_a_switch() {
        for r in rules::MEASURED_CF7 {
            assert!(supported(r), "{r}");
            assert!(NO_SWITCH.contains(&r), "{r}");
            assert!(!ENTRIES.iter().any(|e| e.rules.contains(&r)), "{r}");
        }
    }

    /// CF9 (2026-12-13 UTC) confirmed three: the own-flag reading and the
    /// toggle propagation get no switch of the preset (the first's switch
    /// also answers actors' enable checks, not read; the second answers with
    /// the chain in every run); a global set through the script interface
    /// has its switch, already on through `--cond-fn-74`'s need, and the
    /// preset now answers with it. The alias reading stays pending and off.
    #[test]
    fn the_preset_takes_cf9s_rules() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for r in [rules::XESP_CHILD_FLAG_IGNORED, rules::XESP_PROPAGATES] {
            assert!(supported(r), "{r}");
            assert!(NO_SWITCH.contains(&r), "{r}");
            assert!(!ENTRIES.iter().any(|e| e.rules.contains(&r)), "{r}");
        }
        assert!(supported(rules::GLOBAL_RUNTIME_VALUE));
        assert!(!WAITING.contains(&rules::GLOBAL_RUNTIME_VALUE));
        assert!(m
            .rules_on
            .iter()
            .any(|(_, x)| *x == rules::GLOBAL_RUNTIME_VALUE));
        assert!(!m.held.holds(rules::GLOBAL_RUNTIME_VALUE));
        for r in WAITING {
            assert!(supported(r), "{r}");
        }
        // CF19 confirmed the one-row reading: on and answering.
        assert_eq!(rules::status(rules::ALIAS_LOCATION_REF), Some("supported"));
        assert!(m
            .rules_on
            .iter()
            .any(|(_, x)| *x == rules::ALIAS_LOCATION_REF));
        assert!(!m.held.holds(rules::ALIAS_LOCATION_REF));
    }

    /// CF8 (2026-12-13 UTC) confirmed the cell natives at exterior borders,
    /// a plain base's copies at the record's sums and the land heights' row
    /// accumulation: none gets a switch of the preset.
    #[test]
    fn the_preset_takes_cf8s_rules_without_a_switch() {
        for r in rules::MEASURED_CF8.into_iter().chain([
            "inventory_container_fixed_only_copies_cf6_v1",
            "land_vhgt_row_accumulation_v1",
        ]) {
            assert!(supported(r), "{r}");
            assert!(NO_SWITCH.contains(&r), "{r}");
            assert!(!ENTRIES.iter().any(|e| e.rules.contains(&r)), "{r}");
        }
    }

    /// CF10 and CF12 (2026-12-13 UTC), predictions fixed before the runs:
    /// the stored level, the outfit held and worn, function 14, the keyword
    /// records and the player's base object are on through switches already
    /// on; the attributes plus 4 and function 67 wait (their switches stay
    /// off and are refused beside the preset); the rest have no switch.
    #[test]
    fn the_preset_takes_cf10s_and_cf12s_rules() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for r in rules::MEASURED_CF10.into_iter().chain(rules::MEASURED_CF12) {
            assert!(supported(r), "{r}");
            assert!(
                rules::MEASURED.contains(&r) && !rules::ALL.contains(&r),
                "{r}"
            );
        }
        for r in [
            rules::AV_LEVEL_RECORD,
            rules::INVENTORY_OUTFIT,
            rules::COND_FN_14,
            rules::KEYWORD_RECORDS,
            rules::PLAYER_BASE_OBJECT,
        ] {
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r} is not on");
            assert!(!m.held.holds(r), "{r}");
        }
        for (r, f) in [
            (
                rules::AV_NPC_ATTRIBUTES_PLUS_FOUR,
                "--av-npc-attributes-plus-four",
            ),
            (rules::COND_FN_67_CELL, "--cond-fn-67"),
        ] {
            assert!(WAITING.contains(&r), "{r}");
            assert!(!m.rules_on.iter().any(|(_, x)| *x == r), "{r}");
            assert!(!m.on.contains(&f), "{f}");
            let mut b = locals();
            b.extend([FLAG.to_string(), f.to_string()]);
            assert!(Measured::expand(&mut b).is_err(), "{f} was not refused");
        }
        for r in [
            "npc_default_outfit_worn_v1",
            "npc_leveled_item_chance_none_seeded_v1",
            rules::COND_FN_72,
            rules::COND_FN_74,
            rules::BASE_OBJECT,
            rules::COND_FN_70_PLAYER_SEX,
            "cond_fn_71_in_faction_v1",
            "cond_fn_359_in_location_v1",
            "cond_fn_560_keyword_v1",
        ] {
            assert!(supported(r), "{r}");
            assert!(NO_SWITCH.contains(&r), "{r}");
            assert!(!ENTRIES.iter().any(|e| e.rules.contains(&r)), "{r}");
        }
        // CF10 confirmed one entry per load, but the game gave the first
        // entry in every read where the seeded pick gives others: pending.
        assert_eq!(
            rules::status("npc_leveled_entry_seeded_pick_v1"),
            Some("pending")
        );
    }

    /// CF13 part V (2026-12-13 UTC), predictions fixed before the run: the
    /// relative level, the natives, the derived values outside E1 and what
    /// a caller sets are measured; the first two are on through the
    /// actor-value store, the caller's switches stay the caller's. The AVIF
    /// default waits: the store keeps holding what rests on it.
    /// CF15 (2026-12-13 UTC), predictions fixed before the run: unique
    /// actors and borrowed aliases are on through their switches (the
    /// unique actors with the caller's `--player-base`); forced references
    /// answer in every run, function 426 is not evaluated, and the placed
    /// reference's switch needs the pending one-row reading, which the
    /// preset turns on held.
    #[test]
    fn the_preset_takes_cf15s_rules() {
        for r in rules::MEASURED_CF15 {
            assert!(supported(r), "{r}");
            assert!(
                rules::MEASURED.contains(&r) && !rules::ALL.contains(&r),
                "{r}"
            );
        }
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for (f, r) in [
            ("--alias-unique-actors", rules::ALIAS_UNIQUE_ACTOR),
            ("--alias-external", rules::ALIAS_EXTERNAL_LIVE),
        ] {
            assert!(a.iter().any(|x| x == f), "{f} is not on");
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r} is not on");
        }
        for r in [rules::QUEST_ALIAS_FORCED, rules::COND_FN_426] {
            assert!(NO_SWITCH.contains(&r), "{r}");
        }
        // The placed reference is on, with the one-row reading it needs
        // (confirmed by CF19, so not held).
        assert!(a.iter().any(|x| x == "--alias-location-placed-refs"));
        assert!(a.iter().any(|x| x == "--alias-location-refs"));
        assert!(m
            .rules_on
            .iter()
            .any(|(_, x)| *x == rules::ALIAS_LOCATION_PLACED));
        assert!(!m.held.holds(rules::ALIAS_LOCATION_REF));
        // Without the player's base the unique actors stay off.
        let mut b = vec![FLAG.to_string()];
        Measured::expand(&mut b).unwrap().unwrap();
        assert!(!b.iter().any(|x| x == "--alias-unique-actors"));
        assert!(b.iter().any(|x| x == "--alias-external"));
    }

    #[test]
    fn the_preset_takes_cf13s_rules() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for r in rules::MEASURED_CF13 {
            assert!(supported(r), "{r}");
            assert!(
                rules::MEASURED.contains(&r) && !rules::ALL.contains(&r),
                "{r}"
            );
        }
        for r in [
            rules::AV_LEVEL_RELATIVE,
            rules::AV_NATIVES,
            rules::AV_DERIVED_OUTSIDE_E1,
        ] {
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r} is not on");
            assert!(!m.held.holds(r), "{r}");
        }
        assert!(WAITING.contains(&rules::AV_BASE_AVIF_DEFAULT));
        assert!(m.held.holds(rules::AV_BASE_AVIF_DEFAULT));
        assert!(!m
            .rules_on
            .iter()
            .any(|(_, x)| *x == rules::AV_BASE_AVIF_DEFAULT));
        // What a caller sets: the switches take the caller's values, so the
        // preset turns neither on and refuses neither beside it.
        for f in ["--player-level", "--set-actor-value"] {
            assert!(!m.on.contains(&f), "{f}");
            assert!(caller_valued(entry(f).unwrap()), "{f}");
        }
        let mut b = locals();
        b.extend([FLAG.to_string(), "--player-level".into(), "20".into()]);
        let m = Measured::expand(&mut b).unwrap().unwrap();
        assert!(!m.held.holds(rules::AV_SET_BY_CALLER));
        assert!(b
            .windows(2)
            .any(|w| w[0] == "--player-level" && w[1] == "20"));
    }

    /// CF16 (2026-12-13 UTC), predictions fixed before the run: the higher
    /// current stage, the partial quest record, the location change event
    /// and the enabled triggers are on through their switches (the triggers
    /// with the caller's `--track`); the other nine answer in every run, are
    /// the drawing side's or are not evaluated. The refuted absent-stage
    /// default has no switch: nothing to take out; the observed reading of
    /// what the run read instead stays off and is refused beside it.
    #[test]
    fn the_preset_takes_cf16s_rules() {
        for r in rules::MEASURED_CF16 {
            assert!(supported(r), "{r}");
            assert!(
                rules::MEASURED.contains(&r) && !rules::ALL.contains(&r),
                "{r}"
            );
        }
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for (f, r) in [
            ("--stage-current-highest", rules::QUEST_CURRENT_HIGHEST),
            ("--quest-partial-previous", rules::QUEST_PARTIAL_PREVIOUS),
            ("--location-change-events", rules::LOCATION_CHANGE_EVENT),
            ("--trigger-enabled", rules::WORLD_TRIGGER_ENABLED),
        ] {
            assert!(a.iter().any(|x| x == f), "{f} is not on");
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r} is not on");
            assert!(!m.held.holds(r), "{r}");
        }
        for r in [
            rules::QUEST_SET_STAGE,
            rules::QUEST_OBJECTIVES,
            rules::XESP_BIT1,
            rules::COND_FN_56,
            rules::COND_FN_58,
            rules::COND_FN_59,
            rules::DISABLE_HIDES,
            "xesp_child_flag_agrees_chain_v1",
            "cond_fn_1_distance_v1",
        ] {
            assert!(supported(r), "{r}");
            assert!(NO_SWITCH.contains(&r), "{r}");
        }
        assert_eq!(
            rules::status(rules::QUEST_STAGE_ABSENT_OPEN),
            Some("refuted")
        );
        assert!(!reading(rules::QUEST_STAGE_ABSENT_OPEN));
        assert!(!a.iter().any(|x| x == "--stage-absent-state"));
        let mut b = locals();
        b.extend([FLAG.to_string(), "--stage-absent-state".to_string()]);
        assert!(Measured::expand(&mut b).is_err());
        // The track's distance reading stays refused beside the preset; the
        // caller's location change is the caller's, as the track is, so the
        // location change event answers for it.
        let mut b = locals();
        b.extend([FLAG.to_string(), "--cond-1-distance".to_string()]);
        assert!(Measured::expand(&mut b).is_err());
        let mut b = locals();
        b.extend([
            FLAG.to_string(),
            "--assume-location-change".to_string(),
            "player".to_string(),
            "none".to_string(),
            "test.esm:00000A03".to_string(),
        ]);
        let m = Measured::expand(&mut b).unwrap().unwrap();
        assert!(m
            .rules_on
            .iter()
            .any(|(_, x)| *x == rules::LOCATION_CHANGE_EVENT));
        assert_eq!(
            other("--assume-location-change").map(|k| k.taken()),
            Some(true)
        );
        // Without the caller's track the trigger reading stays off.
        let mut b = vec![FLAG.to_string()];
        let m = Measured::expand(&mut b).unwrap().unwrap();
        assert!(!b.iter().any(|x| x == "--trigger-enabled"));
        assert!(m.off.iter().any(|o| o.flag == "--trigger-enabled"));
        assert!(b.iter().any(|x| x == "--stage-current-highest"));
    }

    /// CF19's version 2 (2026-12-13), predictions fixed before the run,
    /// confirmed boxes turned about z, the one-row location fill and the
    /// added special reference rows, and refuted CF16's absent stage: the
    /// box and the one-row fill are on and answering (the box with the
    /// caller's `--track`), the added rows are read in every run, and the
    /// absent stage's switch reads the observed CF19 reading, still off and
    /// refused beside the preset. A trigger event still waits for the hold
    /// reading and the timing.
    #[test]
    fn the_preset_takes_cf19s_rules() {
        for r in rules::MEASURED_CF19 {
            assert!(supported(r), "{r}");
            assert!(
                rules::MEASURED.contains(&r) && !rules::ALL.contains(&r),
                "{r}"
            );
        }
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for (f, r) in [
            ("--trigger-box", rules::WORLD_TRIGGER_BOX),
            ("--alias-location-refs", rules::ALIAS_LOCATION_REF),
        ] {
            assert!(a.iter().any(|x| x == f), "{f} is not on");
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r} is not on");
            assert!(!m.held.holds(r), "{r}");
        }
        assert!(NO_SWITCH.contains(&rules::LOCATION_SPECIAL_ADDED));
        for f in ["--trigger-point", "--trigger-instant", "--trigger-sphere"] {
            assert!(!a.iter().any(|x| x == f), "{f}");
        }
        for f in ["--trigger-point", "--trigger-instant", "--trigger-sphere"] {
            let mut b = locals();
            b.extend([FLAG.to_string(), f.to_string()]);
            assert!(Measured::expand(&mut b).is_err(), "{f}");
        }
        assert_eq!(
            rules::status(rules::QUEST_STAGE_ABSENT_STATE_CF16),
            Some("refuted")
        );
        assert_eq!(
            rules::status(rules::QUEST_STAGE_ABSENT_STATE),
            Some("observed")
        );
        assert!(!a.iter().any(|x| x == "--stage-absent-state"));
        let mut b = locals();
        b.extend([FLAG.to_string(), "--stage-absent-state".to_string()]);
        assert!(Measured::expand(&mut b).is_err());
        // Without the caller's track the box stays off.
        let mut b = vec![FLAG.to_string()];
        let m = Measured::expand(&mut b).unwrap().unwrap();
        assert!(!b.iter().any(|x| x == "--trigger-box"));
        assert!(m.off.iter().any(|o| o.flag == "--trigger-box"));
    }

    /// CF17 (2026-12-13), predictions fixed before the run, confirmed the
    /// created reference alias, its base and actors alive at the start: the
    /// preset turns the alive switch on, lists the base with no switch and
    /// holds the created reference (`WAITING`: its statement also gives
    /// choices CF17 did not read).
    /// It refuted the one-row location reading as first stated; the switch
    /// reads its narrowed statement, pending, on only as the placed
    /// reference's need and held.
    #[test]
    fn the_preset_takes_cf17s_rules() {
        for r in rules::MEASURED_CF17 {
            assert!(supported(r), "{r}");
            assert!(
                rules::MEASURED.contains(&r) && !rules::ALL.contains(&r),
                "{r}"
            );
        }
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        assert!(a.iter().any(|x| x == "--damage-alive-at-start"));
        assert!(m
            .rules_on
            .iter()
            .any(|(_, x)| *x == rules::DAMAGE_ALIVE_AT_START));
        assert!(!m.held.holds(rules::DAMAGE_ALIVE_AT_START));
        assert!(WAITING.contains(&rules::ALIAS_CREATED_REFERENCE));
        assert!(!a.iter().any(|x| x == "--alias-created-refs"));
        assert!(!m
            .rules_on
            .iter()
            .any(|(_, x)| *x == rules::ALIAS_CREATED_REFERENCE));
        assert!(NO_SWITCH.contains(&rules::ALIAS_CREATED_BASE));
        assert_eq!(rules::status(rules::ALIAS_LOCATION_REF_V1), Some("refuted"));
        assert!(a.iter().any(|x| x == "--alias-location-refs"));
        for r in [
            rules::COLLECTION_LOCATION_PLACED,
            rules::LOCATION_SPECIAL_ADDED,
            rules::COLLECTION_LOCATION_ROWS,
        ] {
            assert!(!m.rules_on.iter().any(|(_, x)| *x == r), "{r}");
            assert!(!ENTRIES.iter().any(|e| e.rules.contains(&r)), "{r}");
        }
    }

    /// CF14's version 3 (2026-12-13), predictions fixed before the run,
    /// confirmed health taken as damage, the reduction's bounds and the
    /// formula at another D (on the player), the dead state after Kill and
    /// an effect list on another actor's health: the preset, which already
    /// turned `--damage-model`, `--damage-outside-e2`, `--dead-state` and
    /// `--effects` on with these rules held, holds them no more. The formula
    /// on a target other than the player was not read, so it stays held
    /// (`WAITING`). The refuted lying placeholder is the drawing
    /// side's and not a switch here.
    #[test]
    fn the_preset_takes_cf14s_rules() {
        for r in rules::MEASURED_CF14 {
            assert!(supported(r), "{r}");
            assert!(
                rules::MEASURED.contains(&r) && !rules::ALL.contains(&r),
                "{r}"
            );
        }
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for (flag, r) in [
            ("--damage-model", rules::DAMAGE_HIT_HEALTH),
            ("--dead-state", rules::DEAD_STATE),
            ("--effects", rules::EFFECT_OTHER_ACTORS),
        ] {
            assert!(a.iter().any(|x| x == flag), "{flag}");
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r}");
            assert!(!m.held.holds(r), "{r}");
        }
        assert!(WAITING.contains(&rules::DAMAGE_PHYSICAL_OUTSIDE));
        assert!(a.iter().any(|x| x == "--damage-outside-e2"));
        assert!(m.held.holds(rules::DAMAGE_PHYSICAL_OUTSIDE));
        assert!(!m.held.holds(rules::DAMAGE_REDUCTION_BOUNDS));
        for r in [rules::DAMAGE_ARMOUR_SUM, rules::PERK_DAMAGE_OUTSIDE_PK1] {
            assert_eq!(rules::status(r), Some("pending"), "{r}");
            assert!(!m.rules_on.iter().any(|(_, x)| *x == r), "{r}");
        }
        // CF14's version 5 confirmed the hit event and death by a hit since:
        // their switches answer unheld under the measured preset.
        for (flag, r) in [
            ("--damage-events", rules::DAMAGE_MODEL_EVENTS),
            ("--damage-death-by-hit", rules::DAMAGE_DEATH_BY_HIT),
        ] {
            assert!(supported(r), "{r}");
            assert!(rules::MEASURED_CF14V5.contains(&r), "{r}");
            assert!(a.iter().any(|x| x == flag), "{flag}");
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r}");
            assert!(!m.held.holds(r), "{r}");
        }
    }

    /// CF18 (2026-12-13): five inventory rules confirmed. `--inventories`
    /// was already on with its pending rules held: four are held no more,
    /// three stay held; the caller's set count waits (additem half only).
    #[test]
    fn the_preset_takes_cf18s_rules() {
        for r in rules::MEASURED_CF18 {
            assert!(supported(r), "{r}");
            assert!(
                rules::MEASURED.contains(&r) && !rules::ALL.contains(&r),
                "{r}"
            );
        }
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        // `--inventories` was already on, its pending rules held; four of
        // them are held no more
        assert!(a.iter().any(|x| x == "--inventories"));
        for r in [
            rules::INVENTORY_NATIVES,
            rules::INVENTORY_EQUIP,
            rules::INVENTORY_WEIGHT,
            rules::INVENTORY_LEVELED,
            // confirmed by CF22 since
            rules::INVENTORY_START_CONTAINER,
            rules::INVENTORY_UNOPENED_COUNTS,
        ] {
            assert!(!m.held.holds(r), "{r}");
        }
        // the actors' and the player's start (not read by CF22) stays held
        assert!(m.held.holds(rules::INVENTORY_START));
        assert!(m.held.holds(rules::COND_FN_47));
        // the caller's set count: CF20's part W read its removeitem half, so
        // it waits no longer; the caller's values are never turned on by the
        // preset, and taken beside it
        let set = ENTRIES
            .iter()
            .find(|e| e.flag == "--set-item-count")
            .unwrap();
        assert!(caller_valued(set));
        assert!(!a.iter().any(|x| x == "--set-item-count"));
        assert!(!WAITING.contains(&rules::INVENTORY_SET_BY_CALLER));
        let mut given: Vec<String> = ["--measured", "--set-item-count", "player", "0x1", "3"]
            .iter()
            .map(|x| x.to_string())
            .collect();
        assert!(Measured::expand(&mut given).is_ok(), "{given:?}");
        for r in [
            rules::INVENTORY_START,
            rules::COND_FN_47,
            rules::QUEST_START_GAME,
        ] {
            assert_eq!(rules::status(r), Some("pending"), "{r}");
        }
        for r in rules::MEASURED_CF22 {
            assert!(supported(r), "{r}");
        }
    }

    /// CF6 (2026-12-13), predictions fixed before the run, confirmed the
    /// perk rank rule PK1 left unjudged: the preset turns it on. Its
    /// removal reading and the containers' kept totals enter as `observed`
    /// with no switch (the models already answer so, or read nothing new).
    #[test]
    fn the_preset_turns_on_the_rank_rule_cf6_confirmed() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        assert!(supported(rules::PERK_ENTRY_RANK));
        assert!(m.rules_on.iter().any(|(_, x)| *x == rules::PERK_ENTRY_RANK));
        assert!(m.on.contains(&"--perk-entry-rank"));
        assert!(!m.held.holds(rules::PERK_ENTRY_RANK));
    }

    #[test]
    fn the_preset_turns_on_no_observed_rule() {
        let observed: Vec<&str> = registry()
            .into_iter()
            .filter(|(_, s)| *s == "observed")
            .map(|(r, _)| r)
            .collect();
        assert_eq!(observed.len(), OBSERVED.len());
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for (r, flag) in OBSERVED {
            assert_eq!(rules::status(r), Some("observed"), "{r}");
            assert!(!supported(r), "{r}");
            assert!(!m.rules_on.iter().any(|(_, x)| *x == r), "{r} is on");
            assert!(!NO_SWITCH.contains(&r), "{r}");
            let Some(flag) = flag else {
                assert!(!ENTRIES.iter().any(|e| e.rules.contains(&r)), "{r}");
                continue;
            };
            assert!(entry(flag).unwrap().rules.contains(&r), "{r} {flag}");
            if m.on.contains(&flag) {
                // On for its measured rules: the observed one is held.
                assert!(m.held.holds(r), "{r} of {flag} is not held");
            } else {
                // Its only rule is observed: off, and refused beside the
                // preset as a pending switch is.
                assert!(!a.iter().any(|x| x == flag), "{flag} was added");
                let mut b = locals();
                b.extend([FLAG.to_string(), flag.to_string()]);
                let refused = Measured::expand(&mut b).unwrap_err();
                assert!(refused.contains("turns on pending ones"), "{refused}");
            }
        }
    }

    #[test]
    fn the_entries_follow_the_models_tables() {
        for (f, r) in crate::cond::STATE {
            let flag = format!("--cond-fn-{f}");
            let e = entry(&flag).unwrap_or_else(|| panic!("{flag} has no entry"));
            assert_eq!(e.rules, &[r], "{flag}");
        }
        for f in crate::invstore::READING_SWITCHES.iter().map(|(f, _)| f) {
            assert!(entry(f).is_some(), "{f} has no entry");
        }
        for f in crate::damage::FLAGS.iter().map(|(f, _)| f) {
            assert!(entry(f).is_some(), "{f} has no entry");
        }
        for f in crate::cond::C1_SWITCHES.iter().map(|(f, _)| f) {
            assert!(entry(f).is_some(), "{f} has no entry");
        }
        for e in ENTRIES {
            for r in e.rules {
                assert!(
                    rules::status(r).is_some(),
                    "{r} of {} is not in the registry",
                    e.flag
                );
            }
            for n in e.needs {
                assert!(
                    entry(n).is_some(),
                    "{n}, needed by {}, has no entry",
                    e.flag
                );
            }
        }
        // The perk family: every measured perk rule has its entry (PK1),
        // and every switch of the family without one turns on only pending
        // or refuted rules; the effect family's measured rules all have
        // their entry (the test above), and every switch of the family
        // without one turns on only pending or refuted rules.
        let entered: BTreeSet<&str> = ENTRIES
            .iter()
            .flat_map(|e| e.rules.iter().copied())
            .collect();
        for (r, s) in registry() {
            if r.starts_with("perk_") && s == "supported" {
                assert!(
                    entered.contains(r),
                    "{r} is measured: give its switch an entry"
                );
            }
        }
        for (_, flag, rule, _) in crate::perks::FUNCTIONS {
            if entry(flag).is_none() {
                assert!(
                    !supported(rule),
                    "{flag} ({rule}) is measured and has no entry"
                );
            }
        }
        for (flag, rule) in [
            (
                "--perk-entry-order-priority",
                rules::PERK_ENTRY_ORDER_PRIORITY,
            ),
            ("--perk-damage-taken", rules::PERK_DAMAGE_TAKEN),
            ("--perk-xp-gain", rules::PERK_XP_GAIN),
            ("--perk-tab-owner", rules::PERK_TAB_OWNER),
            ("--perk-effect-magnitude", rules::PERK_EFFECT_MAGNITUDE),
            ("--perk-effect-duration", rules::PERK_EFFECT_DURATION),
        ] {
            assert!(entry(flag).is_none(), "{flag}");
            assert!(!supported(rule), "{rule}");
        }
        for f in crate::effects::SWITCHES {
            if entry(f).is_none() {
                assert!(
                    f.starts_with("--effect"),
                    "{f} is outside the refused family"
                );
            }
        }
    }

    #[test]
    fn without_the_switch_nothing_changes() {
        let mut a = locals();
        let before = a.clone();
        assert_eq!(Measured::expand(&mut a).unwrap(), None);
        assert_eq!(a, before);
    }

    #[test]
    fn pending_switches_beside_the_preset_are_refused() {
        for x in [
            "--item-equip-settle",
            "--damage-armour",
            "--cond-fn-45",
            "--effect-order-record",
            "--effect-conditions-at-start",
            "--effect-addiction-odds-fit",
            "--perk-xp-gain",
            "--perk-entry-order-priority",
            "--perk-damage-taken",
            "--perk-tab-owner",
            "--perk-fn-add",
            "--perk-fn-multiply-one-plus-av-mult",
            "--perk-effect-magnitude",
            "--set-perk",
            "--av-npc-attributes-plus-four",
        ] {
            let mut a = locals();
            a.push(FLAG.into());
            a.push(x.into());
            assert!(Measured::expand(&mut a).is_err(), "{x} was not refused");
        }
        // The caller's base readings stay the caller's, unheld.
        let mut a = locals();
        a.extend([FLAG.to_string(), "--keywords-records".into()]);
        let m = Measured::expand(&mut a).unwrap().unwrap();
        assert!(!m.held.holds(rules::KEYWORD_RECORDS));
        // CF12 confirmed the player's base object: on, not held.
        assert!(!m.held.holds(rules::PLAYER_BASE_OBJECT));
        assert!(!m.added.contains(&"--keywords-records"));
        // `--perks-base` and `--perks-actors` are base readings, not the
        // perk model.
        let mut a = locals();
        a.extend([FLAG.to_string(), "--perks-base".into()]);
        assert!(Measured::expand(&mut a).is_ok());
    }

    #[test]
    fn a_switch_whose_locals_are_missing_stays_off_with_its_dependants() {
        let mut a = vec![FLAG.to_string()];
        let m = Measured::expand(&mut a).unwrap().unwrap();
        let off: Vec<&str> = m.off.iter().map(|o| o.flag).collect();
        for f in [
            "--actor-values",
            "--inventories",
            "--damage-model",
            "--item-entry-chance",
            "--player-base-object",
            "--perks-base",
            "--perks-actors",
            "--cond-fn-448",
        ] {
            assert!(off.contains(&f), "{f} should be off: {off:?}");
            assert!(!a.iter().any(|x| x == f), "{f} was added");
        }
        assert!(a.iter().any(|x| x == "--factions-base"));
        for (_, r) in &m.rules_on {
            assert!(supported(r));
        }
        assert!(m.lines()[0].starts_with("MEASURED preset"));
    }

    #[test]
    fn ef1s_effect_switches_are_on_and_their_untested_parts_held() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for f in [
            "--effects",
            "--effect-duration-real",
            "--effect-recover-modifier",
            "--effect-rate-per-second",
            "--effect-instant",
            "--effect-layer-ef1",
            "--effect-sign-detrimental",
            "--effect-stack-add",
            "--effect-rads-cut-health",
            "--effect-natives",
            "--effect-addspell-types",
            "--effect-start-spell-lists",
            "--cond-fn-214",
            "--cond-fn-264",
        ] {
            assert!(a.iter().any(|x| x == f), "{f} not on");
        }
        for r in rules::MEASURED_EF1 {
            let on = m.rules_on.iter().any(|(_, x)| *x == r);
            assert_eq!(on, supported(r), "{r}");
        }
        // EF1's observed reading stays off, its switch with it; the odds
        // reading, confirmed by CF4, is on with the odds role given.
        assert!(!a.iter().any(|x| x == "--effect-conditions-continuous"));
        assert!(a.iter().any(|x| x == "--effect-addiction-odds"));
        assert!(!m.held.holds(rules::EFFECT_OTHER_ACTORS));
        assert!(m.held.holds(rules::EFFECT_START_EFFECTS));
        // The effect switches parse as the run reads them.
        let mut b = a.clone();
        let sw = crate::effects::Switches::take(&mut b).unwrap();
        assert!(sw.layer_ef1 && sw.stack_add);
        assert!(!sw.conditions_continuous && sw.addiction_odds);
        // CF13 part E: the ability and the second instance from another
        // source are measured; the odds fit is refuted and stays off.
        assert!(sw.addspell_ability && sw.addiction_fit.is_none() && sw.stack_other_source);
        // Without the rads and odds roles their switches stay off.
        let mut a = vec!["--player-base".to_string(), "PlayerBase".into()];
        for r in crate::avstore::Role::ALL {
            a.extend([
                "--actor-value-role".to_string(),
                r.word().into(),
                "test.esm:00000A01".into(),
            ]);
        }
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        let off: Vec<&str> = m.off.iter().map(|o| o.flag).collect();
        assert!(off.contains(&"--effect-rads-cut-health"), "{off:?}");
        assert!(off.contains(&"--effect-addiction-odds"), "{off:?}");
        assert!(!a.iter().any(|x| x == "--effect-addiction-odds"));
        assert!(a.iter().any(|x| x == "--effect-layer-ef1"));
    }

    #[test]
    fn pk1s_perk_switches_are_on_with_the_callers_roles_and_their_untested_parts_held() {
        let mut a = locals();
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        for f in [
            "--perks",
            "--perk-requirements",
            "--perk-abilities",
            "--perk-ability-archetype-34",
            "--perk-run-actors",
            "--perk-fn-set",
            "--perk-fn-multiply",
            "--perk-fn-multiply-av-mult",
            "--perk-entry-order-descending",
            "--perk-damage-dealt",
            "--perk-damage-taken-pre",
            "--perk-xp-gain-not-direct",
            "--perk-entry-rank",
            "--cond-fn-277",
        ] {
            assert!(a.iter().any(|x| x == f), "{f} not on");
        }
        for r in rules::MEASURED_PK1 {
            assert!(m.rules_on.iter().any(|(_, x)| *x == r), "{r} not on");
        }
        assert!(m.held.holds(rules::PERK_ORDER_OUTSIDE_PK1));
        assert!(m.held.holds(rules::PERK_DAMAGE_OUTSIDE_PK1));
        // The perk switches parse as the run reads them: the pending and
        // refuted readings stay off.
        let mut b = a.clone();
        let sw = crate::perks::Switches::take(&mut b).unwrap();
        assert!(sw.on && sw.order_descending && sw.damage_taken_pre && sw.xp_not_direct);
        assert!(!sw.order_priority && !sw.damage_taken && !sw.xp_gain);
        // CF6 confirmed the rank rule: on.
        assert!(sw.entry_rank);
        assert!(!sw.tab_owner && !sw.effect_magnitude && !sw.effect_duration);
        assert_eq!(
            sw.functions.iter().copied().collect::<Vec<u8>>(),
            vec![1, 3, 13]
        );
        assert_eq!(sw.points.len(), 3);
        // Without the caller's roles the model stays off, with its
        // dependants, and the reason names the roles.
        let mut a: Vec<String> = locals().chunks(1).map(|x| x[0].clone()).collect();
        while let Some(i) = a.iter().position(|x| x == "--perk-entry-point") {
            a.drain(i..i + 3);
        }
        a.push(FLAG.into());
        let m = Measured::expand(&mut a).unwrap().unwrap();
        let off: Vec<&Off> = m.off.iter().collect();
        assert!(off
            .iter()
            .any(|o| o.flag == "--perks" && o.why.contains("perk_entry_point_roles_caller_v1")));
        assert!(off.iter().any(|o| o.flag == "--perk-damage-taken-pre"));
        assert!(!a.iter().any(|x| x == "--perks"));
        // Function 277 needs no role.
        assert!(a.iter().any(|x| x == "--cond-fn-277"));
        // The caller's own `--perks` and roles beside the preset are kept.
        let mut a = locals();
        a.extend([
            FLAG.to_string(),
            "--perks".into(),
            "--perk-entry-points-unnamed-other".into(),
        ]);
        let m = Measured::expand(&mut a).unwrap().unwrap();
        assert!(!m.added.contains(&"--perks"));
    }
}
