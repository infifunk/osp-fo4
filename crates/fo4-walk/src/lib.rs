#![forbid(unsafe_code)]
//! A first walking controller over the placed collision of a cell
//! (`fo4_scene::collision`): a vertical capsule with gravity, ground
//! detection, sliding along walls, step-up and a walkable slope limit, run
//! at a fixed time step in f64. Pure and deterministic: no GPU, no clock,
//! no randomness; the same world, start and inputs give the same trace.
//!
//! The controller is this crate's own design from general collide-and-slide
//! geometry; it does not claim to reproduce the game's. Every number that
//! describes how the player moves (capsule size, step height, slope limit,
//! gravity, speeds, eye height) is game behaviour that no source settles:
//! each is a named `pending` rule in `spec/hypotheses.tsv` ([`rules`]) and
//! the values live in one [`Params`] struct whose default,
//! [`Params::PROVISIONAL`], is provisional. See `spec/walk.md`.
pub mod controller;
pub mod geometry;
pub mod motion;
pub mod platform;
pub mod set;
pub mod terrain;
pub mod world;

pub use controller::{Character, Ground, Input, Settings, State, StepClock};
pub use motion::Motion;
pub use set::{Space, TerrainShown, WorldSet};
pub use world::{Contact, Prim, RayHit, Source, World};

use fo4_core::{Error, Result};
use fo4_scene::hypotheses::Status;
use fo4_scene::RuleLevel;
use serde::Serialize;

/// Names of the controller's rules in `spec/hypotheses.tsv`.
pub mod rules {
    pub const CAPSULE_RADIUS: &str = "walk_capsule_radius_v1";
    pub const CAPSULE_HEIGHT: &str = "walk_capsule_height_v1";
    pub const EYE_HEIGHT: &str = "walk_eye_height_v1";
    pub const STEP_HEIGHT: &str = "walk_step_height_v1";
    pub const MAX_SLOPE: &str = "walk_max_slope_v1";
    pub const GRAVITY: &str = "walk_gravity_v1";
    pub const WALK_SPEED: &str = "walk_speed_walk_v1";
    pub const RUN_SPEED: &str = "walk_speed_run_v1";
    pub const AIR_CONTROL: &str = "walk_no_air_control_v1";
    pub const TRIANGLE_SIDES: &str = "walk_triangles_block_both_sides_v1";
    /// The step-up's retry with the tick's own move that does not climb
    /// is held back while retries one radius, half and a quarter of a
    /// radius ahead are tried (`Settings::step_lookahead_unless_climbed`,
    /// off by default).
    pub const STEP_LOOKAHEAD: &str = "walk_step_lookahead_unless_climbed_v1";
    /// The measured walk speed (M1, confirmed by CF3), taken under the
    /// measured preset in place of [`WALK_SPEED`] ([`crate::Params::measured`]).
    pub const WALK_SPEED_MEASURED: &str = "walk_speed_walk_movt_m1_v1";
    /// The measured run speed, in place of [`RUN_SPEED`].
    pub const RUN_SPEED_MEASURED: &str = "walk_speed_run_movt_m1_v1";
    /// The measured eye height, in place of [`EYE_HEIGHT`].
    pub const EYE_HEIGHT_MEASURED: &str = "walk_eye_height_m1_v1";
    /// Sneaking (CF3, confirmed by CF5): the sneaking record's walk and run
    /// words and the eye over the root while sneaking, taken under the
    /// measured preset as [`crate::Params::sneak`]. No placeholder stands
    /// in for it: without it the controller has no sneaking.
    pub const SNEAK_MEASURED: &str = "walk_sneak_speed_cf3_v1";
    /// Two movement keys at one key's speed (CF3, confirmed by CF5): the
    /// controller's combined input is normalised, with or without the
    /// preset ([`crate::controller::Input`]).
    pub const DIAGONAL_MEASURED: &str = "walk_diagonal_one_key_speed_cf3_v1";
    /// Each measured rule with the placeholder rule it stands in for.
    pub const MEASURED: [(&str, &str); 3] = [
        (WALK_SPEED_MEASURED, WALK_SPEED),
        (RUN_SPEED_MEASURED, RUN_SPEED),
        (EYE_HEIGHT_MEASURED, EYE_HEIGHT),
    ];
    /// Every rule of [`crate::Params`] (the triangle rule belongs to the
    /// world, [`crate::World::rules`]).
    pub const PARAMS: [&str; 9] = [
        CAPSULE_RADIUS,
        CAPSULE_HEIGHT,
        EYE_HEIGHT,
        STEP_HEIGHT,
        MAX_SLOPE,
        GRAVITY,
        WALK_SPEED,
        RUN_SPEED,
        AIR_CONTROL,
    ];
}

/// How the player moves. Every field is a registered rule; none is a fact.
/// World units, seconds and degrees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Params {
    /// Radius of the vertical capsule (`walk_capsule_radius_v1`).
    pub radius: f64,
    /// Total height of the capsule, feet to top (`walk_capsule_height_v1`).
    pub height: f64,
    /// Camera height above the feet (`walk_eye_height_v1`).
    pub eye_height: f64,
    /// Highest ledge walked onto without jumping, and the largest drop
    /// followed without leaving the ground (`walk_step_height_v1`).
    pub step_height: f64,
    /// Steepest walkable surface, degrees from horizontal (`walk_max_slope_v1`).
    pub max_slope_degrees: f64,
    /// Downward acceleration, units per second squared (`walk_gravity_v1`).
    pub gravity: f64,
    /// Units per second (`walk_speed_walk_v1`).
    pub walk_speed: f64,
    /// Units per second (`walk_speed_run_v1`).
    pub run_speed: f64,
    /// In the air the horizontal velocity keeps its value from the last
    /// grounded tick (`walk_no_air_control_v1`); `false` lets input steer.
    pub no_air_control: bool,
    /// Sneaking (`walk_sneak_speed_cf3_v1`), only where the registry marks it
    /// supported and the measured preset asks ([`Params::measured`]); `None`:
    /// no sneaking, the input's sneak is ignored.
    pub sneak: Option<Sneak>,
}

/// The speeds and eye height while sneaking (the sneak key toggled on).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Sneak {
    /// Units per second walking (after a Caps Lock tap) while sneaking.
    pub walk_speed: f64,
    /// Units per second running while sneaking.
    pub run_speed: f64,
    /// Camera height above the feet at rest while sneaking.
    pub eye_height: f64,
}

/// Where a parameter value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// A round placeholder chosen for this controller, pending measurement.
    Provisional,
    /// Set by the caller (command line, viewer).
    Caller,
    /// A `supported` rule's measured value ([`Params::measured`]).
    Measured,
}

impl Params {
    /// PROVISIONAL placeholders, not game values: round numbers that make a
    /// human-sized capsule, pending the measurements in `spec/walk.md`.
    /// Gravity is 9.81 m/s^2 times the pending unit rule
    /// `havok_collision_units_69_99125_v1` (69.99125 units per metre).
    pub const PROVISIONAL: Self = Self {
        radius: 16.0,
        height: 128.0,
        eye_height: 120.0,
        step_height: 20.0,
        max_slope_degrees: 45.0,
        gravity: 9.81 * 69.99125,
        walk_speed: 100.0,
        run_speed: 350.0,
        no_air_control: true,
        sneak: None,
    };

    /// The measured walk speed (`walk_speed_walk_movt_m1_v1`): the walk
    /// word of the player's default movement-type record, a 32-bit float,
    /// measured by M1 and confirmed by CF3 (92.488 pooled over four keys).
    pub const MEASURED_WALK_SPEED: f64 = 92.550_003_051_757_81;
    /// The measured run speed (`walk_speed_run_movt_m1_v1`), the record's
    /// run word (CF3: 372.064 pooled).
    pub const MEASURED_RUN_SPEED: f64 = 372.980_010_986_328_1;
    /// The measured eye height over the root at rest
    /// (`walk_eye_height_m1_v1`; CF3: 120.485835 to 120.485942).
    pub const MEASURED_EYE_HEIGHT: f64 = 120.485_94;
    /// Sneaking (`walk_sneak_speed_cf3_v1`): the sneaking movement-type
    /// record's walk and run words, 90 and 205 (CF5: 89.91 and 204.87 pooled
    /// over the four keys), and the eye 80.48597 over the root (CF5: three
    /// dumps at 80.485967 to 80.485971).
    pub const MEASURED_SNEAK: Sneak = Sneak {
        walk_speed: 90.0,
        run_speed: 205.0,
        eye_height: 80.485_97,
    };

    /// These parameters with the measured value of each field whose
    /// measured rule ([`rules::MEASURED`]) `status` marks supported: the
    /// walk and run speeds, the eye height and sneaking. Gravity and every other
    /// field are kept. Taken under the measured preset only (`--measured`,
    /// `fo4_play::options::Play::measured`); the default is unchanged.
    pub fn measured(self, status: impl Fn(&str) -> Option<Status>) -> Self {
        let on = |r: &str| status(r) == Some(Status::Supported);
        let mut p = self;
        if on(rules::WALK_SPEED_MEASURED) {
            p.walk_speed = Self::MEASURED_WALK_SPEED;
        }
        if on(rules::RUN_SPEED_MEASURED) {
            p.run_speed = Self::MEASURED_RUN_SPEED;
        }
        if on(rules::EYE_HEIGHT_MEASURED) {
            p.eye_height = Self::MEASURED_EYE_HEIGHT;
        }
        if on(rules::SNEAK_MEASURED) {
            p.sneak = Some(Self::MEASURED_SNEAK);
        }
        p
    }

    /// Each field with its rule, its value and where the value comes from
    /// (a measured value with its measured rule).
    pub fn provenance(&self) -> Vec<(&'static str, &'static str, f64, Origin)> {
        let p = Self::PROVISIONAL;
        let origin = |a: f64, b: f64| {
            if a.to_bits() == b.to_bits() {
                Origin::Provisional
            } else {
                Origin::Caller
            }
        };
        let measured = |rule: &'static str, v: f64, m: f64, provisional: f64| {
            let measured_rule = rules::MEASURED
                .iter()
                .find(|(_, r)| *r == rule)
                .map(|(x, _)| *x);
            match measured_rule {
                Some(x) if v.to_bits() == m.to_bits() => (x, Origin::Measured),
                _ => (rule, origin(v, provisional)),
            }
        };
        let (eye_rule, eye_origin) = measured(
            rules::EYE_HEIGHT,
            self.eye_height,
            Self::MEASURED_EYE_HEIGHT,
            p.eye_height,
        );
        let (walk_rule, walk_origin) = measured(
            rules::WALK_SPEED,
            self.walk_speed,
            Self::MEASURED_WALK_SPEED,
            p.walk_speed,
        );
        let (run_rule, run_origin) = measured(
            rules::RUN_SPEED,
            self.run_speed,
            Self::MEASURED_RUN_SPEED,
            p.run_speed,
        );
        let flag = |x: bool| f64::from(u8::from(x));
        let sneak_origin = |v: Sneak| {
            if v == Self::MEASURED_SNEAK {
                Origin::Measured
            } else {
                Origin::Caller
            }
        };
        let sneak = self.sneak.map(|v| {
            [
                ("sneak_walk_speed", v.walk_speed),
                ("sneak_run_speed", v.run_speed),
                ("sneak_eye_height", v.eye_height),
            ]
            .map(|(n, x)| (n, rules::SNEAK_MEASURED, x, sneak_origin(v)))
        });
        let mut rows = vec![
            (
                "radius",
                rules::CAPSULE_RADIUS,
                self.radius,
                origin(self.radius, p.radius),
            ),
            (
                "height",
                rules::CAPSULE_HEIGHT,
                self.height,
                origin(self.height, p.height),
            ),
            ("eye_height", eye_rule, self.eye_height, eye_origin),
            (
                "step_height",
                rules::STEP_HEIGHT,
                self.step_height,
                origin(self.step_height, p.step_height),
            ),
            (
                "max_slope_degrees",
                rules::MAX_SLOPE,
                self.max_slope_degrees,
                origin(self.max_slope_degrees, p.max_slope_degrees),
            ),
            (
                "gravity",
                rules::GRAVITY,
                self.gravity,
                origin(self.gravity, p.gravity),
            ),
            ("walk_speed", walk_rule, self.walk_speed, walk_origin),
            ("run_speed", run_rule, self.run_speed, run_origin),
            (
                "no_air_control",
                rules::AIR_CONTROL,
                flag(self.no_air_control),
                origin(flag(self.no_air_control), flag(p.no_air_control)),
            ),
        ];
        rows.extend(sneak.into_iter().flatten());
        rows
    }

    /// Refuses values the controller cannot run with.
    pub fn validate(&self) -> Result<()> {
        let bad = |what: &str, v: f64| {
            Err(Error::new(
                "InvalidWalkParameter",
                "walk parameters",
                0,
                what.to_owned(),
                v,
            ))
        };
        let positive = [
            ("radius > 0", self.radius),
            ("walk_speed > 0", self.walk_speed),
            ("run_speed > 0", self.run_speed),
        ];
        for (what, v) in positive {
            if !(v.is_finite() && v > 0.0) {
                return bad(what, v);
            }
        }
        if !(self.height.is_finite() && self.height >= 2.0 * self.radius) {
            return bad("height >= 2 radius", self.height);
        }
        if !(self.eye_height.is_finite()
            && self.eye_height >= 0.0
            && self.eye_height <= self.height)
        {
            return bad("0 <= eye_height <= height", self.eye_height);
        }
        if !(self.step_height.is_finite()
            && self.step_height >= 0.0
            && self.step_height < self.height - self.radius)
        {
            return bad("0 <= step_height < height - radius", self.step_height);
        }
        if !(self.max_slope_degrees.is_finite()
            && self.max_slope_degrees > 0.0
            && self.max_slope_degrees < 85.0)
        {
            return bad("0 < max_slope_degrees < 85", self.max_slope_degrees);
        }
        if !(self.gravity.is_finite() && self.gravity >= 0.0) {
            return bad("gravity >= 0", self.gravity);
        }
        if let Some(v) = self.sneak {
            for (what, x) in [
                ("sneak walk_speed > 0", v.walk_speed),
                ("sneak run_speed > 0", v.run_speed),
            ] {
                if !(x.is_finite() && x > 0.0) {
                    return bad(what, x);
                }
            }
            if !(v.eye_height.is_finite() && v.eye_height >= 0.0 && v.eye_height <= self.height) {
                return bad("0 <= sneak eye_height <= height", v.eye_height);
            }
        }
        Ok(())
    }
}

impl Default for Params {
    fn default() -> Self {
        Self::PROVISIONAL
    }
}

/// Whether every rule in `rules` is accepted at `level` under `status`; the
/// error names the rules that are not.
pub fn accept(
    rules: &[&'static str],
    level: RuleLevel,
    status: impl Fn(&str) -> Option<Status>,
) -> Result<()> {
    let state = fo4_scene::collision::rules_state(rules, &status);
    if state.ready_at(level) {
        return Ok(());
    }
    let open: Vec<&str> = rules
        .iter()
        .copied()
        .filter(|r| {
            let s = status(r);
            match level {
                RuleLevel::Facts => true,
                RuleLevel::Measured => s != Some(Status::Supported),
                RuleLevel::Hypotheses => !matches!(s, Some(Status::Supported | Status::Pending)),
            }
        })
        .collect();
    Err(Error::new(
        "WalkRuleNotAccepted",
        "walk",
        0,
        format!("every rule accepted at {level:?}"),
        open.join(","),
    ))
}

#[cfg(test)]
mod tests;
