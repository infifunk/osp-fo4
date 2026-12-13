//! The case file: a private JSON text that names every record of a test
//! plugin by a role of ours, and the builder that turns it into the
//! plugin. Master records are named only by FormID
//! (`"Fallout4.esm:00ABCD"`, the object id in hex); records of the case by
//! role (`"ours:role"`). Nothing else of a master reaches the plugin.
use crate::plugin::{
    self, interior_block, kind, Built, HeaderSpec, Node, CONSTANT_GLOBAL, FIRST_OBJECT_ID,
    PERSISTENT,
};
use crate::talkcase::{self, BranchCase, NpcCase, SceneCase, TopicCase, VoiceTypeCase};
use crate::views::{Acti, Cell, Glob, Kywd, Lighting, Primitive, Refr};
use fo4_core::{Budget, Error, Limits, Result};
use fo4_plugin::condition::{flag, Ctda};
use fo4_plugin::quest::{
    Alias, AliasKind, AliasValue, Condition, General, LogEntry, Objective, Quest, Stage, Target,
    Text,
};
use fo4_plugin::typed::FormRef;
use fo4_plugin::vmad::{
    ObjectRef, Property, PropertyValue, QuestAlias, QuestBlock, QuestFragment, Script, Vmad,
    OBJECT_FORMAT, VERSION,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    /// The plugin's file name.
    pub plugin: String,
    /// The master flag in the header (the extension stays as given).
    #[serde(default)]
    pub master_flag: bool,
    /// Written as the header's author (CNAM) when given.
    #[serde(default)]
    pub author: Option<String>,
    pub masters: Vec<String>,
    #[serde(default = "first_object_id")]
    pub first_object_id: u32,
    #[serde(default)]
    pub globals: Vec<GlobalCase>,
    #[serde(default)]
    pub keywords: Vec<KeywordCase>,
    #[serde(default)]
    pub activators: Vec<ActivatorCase>,
    #[serde(default)]
    pub cells: Vec<CellCase>,
    #[serde(default)]
    pub quests: Vec<QuestCase>,
    #[serde(default)]
    pub voice_types: Vec<VoiceTypeCase>,
    #[serde(default)]
    pub npcs: Vec<NpcCase>,
}
fn first_object_id() -> u32 {
    FIRST_OBJECT_ID
}
fn one() -> u8 {
    1
}
fn minus_one() -> i32 {
    -1
}
fn interior() -> u16 {
    1
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalCase {
    pub role: String,
    /// A fixed object id (default: the next in case order). New records of
    /// a later version take ids above the earlier version's, so every id
    /// the bench already knows stays the same.
    #[serde(default)]
    pub object_id: Option<u32>,
    pub editor_id: String,
    /// The FNAM type byte as one ASCII letter, when written.
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
    pub value: f32,
    #[serde(default)]
    pub constant: bool,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeywordCase {
    pub role: String,
    /// A fixed object id (default: the next in case order). New records of
    /// a later version take ids above the earlier version's, so every id
    /// the bench already knows stays the same.
    #[serde(default)]
    pub object_id: Option<u32>,
    pub editor_id: String,
    #[serde(default)]
    pub color: [u8; 4],
    #[serde(default, rename = "type")]
    pub kind: u32,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivatorCase {
    pub role: String,
    /// A fixed object id (default: the next in case order). New records of
    /// a later version take ids above the earlier version's, so every id
    /// the bench already knows stays the same.
    #[serde(default)]
    pub object_id: Option<u32>,
    pub editor_id: String,
    pub bounds: [i16; 6],
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub marker_color: [u8; 4],
    #[serde(default)]
    pub flags: u16,
    #[serde(default)]
    pub scripts: Vec<ScriptCase>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CellCase {
    pub role: String,
    /// A fixed object id (default: the next in case order). New records of
    /// a later version take ids above the earlier version's, so every id
    /// the bench already knows stays the same.
    #[serde(default)]
    pub object_id: Option<u32>,
    #[serde(default)]
    pub editor_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    /// DATA flag bits; bit 0 is set on every interior cell of the census.
    #[serde(default = "interior")]
    pub flags: u16,
    pub lighting: Lighting,
    /// A lighting template (LTMP), when not none.
    #[serde(default)]
    pub template: Option<String>,
    pub water_height: f32,
    #[serde(default)]
    pub references: Vec<RefCase>,
    /// Placed actors (ACHR), each of an actor base.
    #[serde(default)]
    pub actors: Vec<RefCase>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefCase {
    pub role: String,
    /// A fixed object id (default: the next in case order). New records of
    /// a later version take ids above the earlier version's, so every id
    /// the bench already knows stays the same.
    #[serde(default)]
    pub object_id: Option<u32>,
    #[serde(default)]
    pub editor_id: Option<String>,
    pub base: String,
    #[serde(default)]
    pub persistent: bool,
    /// Sets [`plugin::INITIALLY_DISABLED`] on the reference.
    #[serde(default)]
    pub disabled: bool,
    pub position: [f32; 3],
    #[serde(default)]
    pub rotation: [f32; 3],
    #[serde(default)]
    pub scale: Option<f32>,
    /// The reference's primitive (XPRM), for a collision marker or a
    /// trigger. References only; a placed actor refuses it.
    #[serde(default)]
    pub primitive: Option<PrimitiveCase>,
    /// The XTRI word as stored, when written. References only.
    #[serde(default)]
    pub layer: Option<u32>,
    #[serde(default)]
    pub scripts: Vec<ScriptCase>,
}
/// A primitive's eight words as stored (`views::Primitive`). The builder
/// refuses a kind word outside 1 to 5 (the kinds the census holds), a bound
/// that is not finite and positive, and a kind 2 whose three bounds differ
/// (all 220 kind-2 primitives of the base master and its add-ons store
/// three equal bounds).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrimitiveCase {
    pub kind: u32,
    pub bounds: [f32; 3],
    pub color: [f32; 3],
    pub word6: f32,
}
impl PrimitiveCase {
    pub(crate) fn primitive(&self, role: &str) -> Result<Primitive> {
        let p = Primitive {
            bounds: self.bounds,
            color: self.color,
            word6: self.word6,
            kind: self.kind,
        };
        match primitive_fault(&p) {
            None => Ok(p),
            Some(why) => Err(err("CasePrimitive", why, role)),
        }
    }
}
/// What is wrong with a primitive a test plugin writes, if anything.
pub fn primitive_fault(p: &Primitive) -> Option<&'static str> {
    if !(1..=5).contains(&p.kind) {
        Some("a kind word of 1 to 5")
    } else if p.bounds.iter().any(|b| !b.is_finite() || *b <= 0.0) {
        Some("three finite positive bound words")
    } else if p.kind == 2 && (p.bounds[0] != p.bounds[1] || p.bounds[0] != p.bounds[2]) {
        Some("three equal bound words for kind 2")
    } else if p
        .color
        .iter()
        .chain([&p.word6])
        .any(|v| !(0.0..=1.0).contains(v))
    {
        Some("colour words and word 6 in 0 to 1")
    } else {
        None
    }
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestCase {
    pub role: String,
    /// A fixed object id (default: the next in case order). New records of
    /// a later version take ids above the earlier version's, so every id
    /// the bench already knows stays the same.
    #[serde(default)]
    pub object_id: Option<u32>,
    pub editor_id: String,
    #[serde(default)]
    pub name: Option<String>,
    /// DNAM u16 flag bits, as stored.
    #[serde(default)]
    pub flags: u16,
    #[serde(default)]
    pub priority: u8,
    /// DNAM u32 at 8, as stored.
    #[serde(default, rename = "type")]
    pub kind: u32,
    #[serde(default)]
    pub conditions: Vec<CondCase>,
    #[serde(default)]
    pub scripts: Vec<ScriptCase>,
    /// The fragment script of the VMAD block, when the quest has one.
    #[serde(default)]
    pub fragment_script: Option<String>,
    #[serde(default)]
    pub fragment_properties: Vec<PropCase>,
    #[serde(default)]
    pub stages: Vec<StageCase>,
    #[serde(default)]
    pub objectives: Vec<ObjectiveCase>,
    #[serde(default)]
    pub aliases: Vec<AliasCase>,
    /// The quest's children: dialogue branches, topics and scenes.
    #[serde(default)]
    pub branches: Vec<BranchCase>,
    #[serde(default)]
    pub topics: Vec<TopicCase>,
    #[serde(default)]
    pub scenes: Vec<SceneCase>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageCase {
    pub stage: u16,
    /// INDX flag bits, as stored.
    #[serde(default)]
    pub flags: u8,
    #[serde(default)]
    pub entries: Vec<EntryCase>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryCase {
    /// QSDT flag bits, as stored.
    #[serde(default)]
    pub flags: u8,
    #[serde(default)]
    pub conditions: Vec<CondCase>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    /// The function of the fragment script this entry names.
    #[serde(default)]
    pub fragment: Option<String>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectiveCase {
    pub objective: u16,
    #[serde(default)]
    pub flags: u32,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub targets: Vec<TargetCase>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetCase {
    pub alias: i32,
    #[serde(default)]
    pub flags: u32,
    #[serde(default)]
    pub keyword: Option<String>,
    #[serde(default)]
    pub conditions: Vec<CondCase>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AliasCase {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub flags: u32,
    #[serde(default)]
    pub forced_reference: Option<String>,
    #[serde(default)]
    pub conditions: Vec<CondCase>,
    #[serde(default)]
    pub scripts: Vec<ScriptCase>,
}
/// A word of a condition: a number as stored, or a FormID by link.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Word {
    Number(i64),
    Link(String),
}
impl Default for Word {
    fn default() -> Self {
        Word::Number(0)
    }
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CondCase {
    pub function: u16,
    /// The operator code (bits 5 to 7 of byte 0), 0 to 7, as stored; what
    /// each code compares is `cond_compare_ops_v1`.
    pub op: u8,
    /// Joins this condition to the next with the OR bit.
    #[serde(default)]
    pub or: bool,
    /// Other flag bits of byte 0 (not OR, not the global bit), as stored.
    #[serde(default)]
    pub flags: u8,
    /// The comparison value, or `global` (which sets the global bit).
    #[serde(default)]
    pub value: Option<f32>,
    #[serde(default)]
    pub global: Option<String>,
    #[serde(default)]
    pub param1: Word,
    #[serde(default)]
    pub param2: Word,
    #[serde(default)]
    pub run_on: u32,
    #[serde(default)]
    pub reference: Word,
    #[serde(default = "minus_one")]
    pub param3: i32,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptCase {
    pub name: String,
    #[serde(default)]
    pub flags: u8,
    #[serde(default)]
    pub properties: Vec<PropCase>,
    /// The events the compiled script must handle, for the bench's
    /// contract only (`.scripts.json`); nothing of them is written.
    #[serde(default)]
    pub events: Vec<String>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropCase {
    pub name: String,
    #[serde(default = "one")]
    pub flags: u8,
    pub value: PropValue,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum PropValue {
    None,
    Int(i32),
    Float(f32),
    Bool(bool),
    String(String),
    /// A record by link.
    Object(String),
    /// An alias of a quest: the quest by link and the alias index.
    Alias {
        quest: String,
        id: i16,
    },
}

/// One record of the built plugin, for the harness (`<plugin>.ids.json`).
#[derive(Debug, Clone, Serialize)]
pub struct Id {
    pub role: String,
    pub signature: String,
    /// The object id `GetFormFromFile` takes (hex).
    pub object_id: String,
    pub editor_id: Option<String>,
}
/// One script a record of the plugin names, with what the compiled
/// script must hold (`<plugin>.scripts.json`).
#[derive(Debug, Clone, Serialize)]
pub struct ScriptUse {
    pub script: String,
    /// `object` (a record's script list), `quest fragments`, `alias`.
    pub attached: String,
    pub record: String,
    pub functions: Vec<String>,
    /// (property name, VMAD kind name).
    pub properties: Vec<(String, String)>,
    /// Events the script must handle, when the case names any.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<String>,
}
#[derive(Debug)]
pub struct Output {
    pub bytes: Vec<u8>,
    pub ids: Vec<Id>,
    pub scripts: Vec<ScriptUse>,
}

pub(crate) fn err(code: &str, expected: impl ToString, found: impl ToString) -> Error {
    Error::new(code, "test case", 0, expected, found)
}

/// Roles to FormIDs and signatures, assigned in case order.
pub(crate) struct Names<'a> {
    case: &'a Case,
    ids: BTreeMap<String, (u32, [u8; 4])>,
}
impl Names<'_> {
    pub(crate) fn link(&self, s: &str) -> Result<u32> {
        self.typed(s, None)
    }
    /// A link resolved; when it names a role of ours and `want` is given,
    /// that role's record must be of one of those types.
    pub(crate) fn typed(&self, s: &str, want: Option<&[[u8; 4]]>) -> Result<u32> {
        let (file, rest) = s
            .split_once(':')
            .ok_or_else(|| err("CaseLink", "ours:ROLE or MASTER:HEXID", s))?;
        if file == "ours" {
            let (id, sig) = self
                .ids
                .get(rest)
                .ok_or_else(|| err("CaseRole", "a role of the case", rest))?;
            if let Some(w) = want {
                if !w.contains(sig) {
                    return Err(err(
                        "CaseRoleType",
                        format!(
                            "{s} of type {}",
                            w.iter()
                                .map(crate::views::tag_text)
                                .collect::<Vec<_>>()
                                .join(" or ")
                        ),
                        crate::views::tag_text(sig),
                    ));
                }
            }
            return Ok(*id);
        }
        let index = self
            .case
            .masters
            .iter()
            .position(|m| m.eq_ignore_ascii_case(file))
            .ok_or_else(|| err("CaseMaster", "a master of the case", file))?;
        let id = u32::from_str_radix(rest, 16)
            .ok()
            .filter(|v| *v <= 0xff_ffff)
            .ok_or_else(|| err("CaseLink", "an object id of at most six hex digits", rest))?;
        Ok(((index as u32) << 24) | id)
    }
    pub(crate) fn word(&self, w: &Word) -> Result<u32> {
        match w {
            Word::Number(n) => u32::try_from(*n)
                .or_else(|_| i32::try_from(*n).map(|v| v as u32))
                .map_err(|_| err("CaseWord", "a 32-bit word", n)),
            Word::Link(s) => self.link(s),
        }
    }
    pub(crate) fn of(&self, role: &str) -> u32 {
        self.ids[role].0
    }
}

pub(crate) fn form(raw: u32) -> FormRef {
    FormRef {
        raw,
        key: None,
        subrecord: 0,
    }
}

pub(crate) fn condition(n: &Names<'_>, c: &CondCase) -> Result<Condition> {
    if c.op > 7 || c.flags & (flag::OR | flag::GLOBAL | 0xe0) != 0 {
        return Err(err(
            "CaseCondition",
            "op 0 to 7; flags without the OR and global bits",
            format!("op {} flags {:#x}", c.op, c.flags),
        ));
    }
    let (value, global) = match (&c.value, &c.global) {
        (Some(v), None) => (v.to_bits(), 0),
        (None, Some(g)) => (n.typed(g, Some(&[*b"GLOB"]))?, flag::GLOBAL),
        _ => {
            return Err(err(
                "CaseCondition",
                "exactly one of value and global",
                c.function,
            ))
        }
    };
    let ctda = Ctda {
        byte0: (c.op << 5) | c.flags | global | if c.or { flag::OR } else { 0 },
        unused: [0; 3],
        value,
        function: c.function,
        pad: [0; 2],
        param1: n.word(&c.param1)?,
        param2: n.word(&c.param2)?,
        run_on: c.run_on,
        reference: n.word(&c.reference)?,
        param3: c.param3,
    };
    Ok(Condition {
        index: 0,
        data: ctda.to_bytes(),
        cis1: None,
        cis2: None,
    })
}
pub(crate) fn conditions(n: &Names<'_>, c: &[CondCase]) -> Result<Vec<Condition>> {
    c.iter().map(|c| condition(n, c)).collect()
}

pub(crate) fn kind_name(v: &PropValue) -> &'static str {
    match v {
        PropValue::None => "none",
        PropValue::Int(_) => "int",
        PropValue::Float(_) => "float",
        PropValue::Bool(_) => "bool",
        PropValue::String(_) => "string",
        PropValue::Object(_) => "object",
        PropValue::Alias { .. } => "object (alias)",
    }
}
pub(crate) fn property<'a>(n: &Names<'_>, p: &'a PropCase) -> Result<Property<'a>> {
    let (kind, value) = match &p.value {
        PropValue::None => (0, PropertyValue::None),
        PropValue::Int(i) => (3, PropertyValue::Int(*i)),
        PropValue::Float(f) => (4, PropertyValue::Float(*f)),
        PropValue::Bool(b) => (5, PropertyValue::Bool(*b)),
        PropValue::String(s) => (2, PropertyValue::String(s.as_bytes())),
        PropValue::Object(l) => (
            1,
            PropertyValue::Object(ObjectRef {
                zero: 0,
                alias: -1,
                form_id: n.link(l)?,
            }),
        ),
        PropValue::Alias { quest, id } => {
            if *id < 0 {
                return Err(err("CaseAlias", "an alias index of 0 or more", id));
            }
            (
                1,
                PropertyValue::Object(ObjectRef {
                    zero: 0,
                    alias: *id,
                    form_id: n.typed(quest, Some(&[*b"QUST"]))?,
                }),
            )
        }
    };
    Ok(Property {
        name: p.name.as_bytes(),
        kind,
        flags: p.flags,
        value,
    })
}
pub(crate) fn script<'a>(n: &Names<'_>, s: &'a ScriptCase) -> Result<Script<'a>> {
    Ok(Script {
        name: s.name.as_bytes(),
        flags: s.flags,
        properties: s
            .properties
            .iter()
            .map(|p| property(n, p))
            .collect::<Result<_>>()?,
    })
}
pub(crate) fn uses(
    s: &ScriptCase,
    attached: &str,
    record: &str,
    functions: Vec<String>,
) -> ScriptUse {
    ScriptUse {
        script: s.name.clone(),
        attached: attached.into(),
        record: record.into(),
        functions,
        properties: s
            .properties
            .iter()
            .map(|p| (p.name.clone(), kind_name(&p.value).into()))
            .collect(),
        events: s.events.clone(),
    }
}
pub(crate) fn object_vmad(
    n: &Names<'_>,
    scripts: &[ScriptCase],
    signature: [u8; 4],
    role: &str,
    out: &mut Vec<ScriptUse>,
) -> Result<Option<Vec<u8>>> {
    if scripts.is_empty() {
        return Ok(None);
    }
    out.extend(scripts.iter().map(|s| uses(s, "object", role, Vec::new())));
    let v = Vmad {
        version: VERSION,
        object_format: OBJECT_FORMAT,
        scripts: scripts
            .iter()
            .map(|s| script(n, s))
            .collect::<Result<_>>()?,
        terminal: None,
        quest: None,
        info: None,
        package: None,
        scene: None,
        perk: None,
        tail: &[],
    };
    Ok(Some(v.encode(signature)?))
}

pub(crate) fn text(s: &Option<String>) -> Option<Text> {
    s.as_ref().map(|t| Text::Bytes(t.as_bytes().to_vec()))
}

fn quest(n: &Names<'_>, q: &QuestCase, out: &mut Vec<ScriptUse>) -> Result<Built> {
    let own = n.of(&q.role);
    // The VMAD: the quest's scripts, then the block of fragments and alias
    // scripts when there is either.
    let mut fragments = Vec::new();
    let mut functions = Vec::new();
    for s in &q.stages {
        for (k, e) in s.entries.iter().enumerate() {
            if let Some(f) = &e.fragment {
                let script = q.fragment_script.as_deref().ok_or_else(|| {
                    err("CaseFragment", "a fragment_script for a fragment", &q.role)
                })?;
                fragments.push(QuestFragment {
                    stage: s.stage,
                    word: 0,
                    log_entry: k as i32,
                    byte: 1,
                    script: script.as_bytes(),
                    function: f.as_bytes(),
                });
                functions.push(f.clone());
            }
        }
    }
    let alias_scripts: Vec<&AliasCase> =
        q.aliases.iter().filter(|a| !a.scripts.is_empty()).collect();
    let block = if q.fragment_script.is_some() || !alias_scripts.is_empty() {
        let fragment_script = match &q.fragment_script {
            Some(name) => {
                out.push(ScriptUse {
                    script: name.clone(),
                    attached: "quest fragments".into(),
                    record: q.role.clone(),
                    functions,
                    properties: q
                        .fragment_properties
                        .iter()
                        .map(|p| (p.name.clone(), kind_name(&p.value).into()))
                        .collect(),
                    events: Vec::new(),
                });
                Script {
                    name: name.as_bytes(),
                    flags: 0,
                    properties: q
                        .fragment_properties
                        .iter()
                        .map(|p| property(n, p))
                        .collect::<Result<_>>()?,
                }
            }
            None => Script {
                name: b"",
                flags: 0,
                properties: Vec::new(),
            },
        };
        let mut aliases = Vec::new();
        for a in &alias_scripts {
            let id = i16::try_from(a.id)
                .map_err(|_| err("CaseAlias", "an alias index below 32768", a.id))?;
            out.extend(
                a.scripts
                    .iter()
                    .map(|s| uses(s, "alias", &format!("{}#{}", q.role, a.id), Vec::new())),
            );
            aliases.push(QuestAlias {
                object: ObjectRef {
                    zero: 0,
                    alias: id,
                    form_id: own,
                },
                version: VERSION,
                object_format: OBJECT_FORMAT,
                scripts: a
                    .scripts
                    .iter()
                    .map(|s| script(n, s))
                    .collect::<Result<_>>()?,
            });
        }
        Some(QuestBlock {
            version: 3,
            script: fragment_script,
            fragments,
            aliases,
        })
    } else {
        None
    };
    out.extend(
        q.scripts
            .iter()
            .map(|s| uses(s, "object", &q.role, Vec::new())),
    );
    let vmad = if q.scripts.is_empty() && block.is_none() {
        None
    } else {
        Some(
            Vmad {
                version: VERSION,
                object_format: OBJECT_FORMAT,
                scripts: q
                    .scripts
                    .iter()
                    .map(|s| script(n, s))
                    .collect::<Result<_>>()?,
                terminal: None,
                quest: block,
                info: None,
                package: None,
                scene: None,
                perk: None,
                tail: &[],
            }
            .encode(*b"QUST")?,
        )
    };
    let mut ids: Vec<u32> = q.aliases.iter().map(|a| a.id).collect();
    ids.sort_unstable();
    if ids.windows(2).any(|w| w[0] == w[1]) {
        return Err(err("CaseAlias", "distinct alias indices", &q.role));
    }
    let view = Quest {
        editor_id: Some(q.editor_id.as_bytes().to_vec()),
        vmad: vmad.as_ref().map(|_| 0),
        name: text(&q.name),
        general: Some(General {
            flags: q.flags,
            priority: q.priority,
            byte3: 0,
            word: 0,
            kind: q.kind,
        }),
        event: None,
        location: None,
        xnam: None,
        text_globals: Vec::new(),
        filter: None,
        conditions: conditions(n, &q.conditions)?,
        next: None,
        event_conditions: Vec::new(),
        stages: q
            .stages
            .iter()
            .map(|s| {
                Ok(Stage {
                    index: 0,
                    stage: s.stage,
                    flags: s.flags,
                    byte3: 0,
                    entries: s
                        .entries
                        .iter()
                        .map(|e| {
                            Ok(LogEntry {
                                index: 0,
                                flags: e.flags,
                                conditions: conditions(n, &e.conditions)?,
                                note: e.note.as_ref().map(|t| t.as_bytes().to_vec()),
                                text: text(&e.text),
                            })
                        })
                        .collect::<Result<_>>()?,
                })
            })
            .collect::<Result<_>>()?,
        objectives: q
            .objectives
            .iter()
            .map(|o| {
                Ok(Objective {
                    index: 0,
                    objective: o.objective,
                    flags: o.flags,
                    text: text(&o.text),
                    targets: o
                        .targets
                        .iter()
                        .map(|t| {
                            Ok(Target {
                                index: 0,
                                alias: t.alias,
                                flags: t.flags,
                                keyword: form(match &t.keyword {
                                    Some(k) => n.typed(k, Some(&[*b"KYWD"]))?,
                                    None => 0,
                                }),
                                conditions: conditions(n, &t.conditions)?,
                            })
                        })
                        .collect::<Result<_>>()?,
                })
            })
            .collect::<Result<_>>()?,
        next_alias: Some(ids.last().map_or(0, |m| m + 1)),
        aliases: q
            .aliases
            .iter()
            .map(|a| {
                let mut values = Vec::new();
                if let Some(r) = &a.forced_reference {
                    values.push(AliasValue::ForcedReference(form(
                        n.typed(r, Some(&[*b"REFR", *b"ACHR"]))?,
                    )));
                }
                for c in conditions(n, &a.conditions)? {
                    values.push(AliasValue::Condition(c));
                }
                Ok(Alias {
                    index: 0,
                    kind: AliasKind::Reference,
                    id: a.id,
                    name: a.name.as_bytes().to_vec(),
                    flags: a.flags,
                    values,
                })
            })
            .collect::<Result<_>>()?,
        gnam: None,
        snam: None,
        fields: Vec::new(),
    };
    Ok(Built {
        signature: *b"QUST",
        form_id: own,
        flags: 0,
        subrecords: view.encode(vmad.as_deref(), false)?,
    })
}

pub(crate) fn record(
    signature: &[u8; 4],
    form_id: u32,
    flags: u32,
    subrecords: Vec<fo4_plugin::writer::OwnedSubrecord>,
) -> Node {
    Node::Record(Built {
        signature: *signature,
        form_id,
        flags,
        subrecords,
    })
}

/// Builds the plugin a case describes.
pub fn build(case: &Case, l: &Limits, b: &Budget) -> Result<Output> {
    if case.masters.is_empty() {
        return Err(err("CaseMasters", "at least one master", 0));
    }
    if case.first_object_id < FIRST_OBJECT_ID {
        return Err(err(
            "CaseObjectId",
            format!("a first object id of at least {FIRST_OBJECT_ID:#x}"),
            case.first_object_id,
        ));
    }
    let own = case.masters.len() as u32;
    let mut n = Names {
        case,
        ids: BTreeMap::new(),
    };
    let mut next = case.first_object_id;
    let mut end = case.first_object_id;
    let mut used = std::collections::BTreeSet::new();
    let mut ids_out = Vec::new();
    {
        let mut assign =
            |role: &str, sig: &[u8; 4], editor: Option<&str>, fixed: Option<u32>| -> Result<()> {
                if role.is_empty() || role.contains(':') {
                    return Err(err("CaseRole", "a nonempty role without ':'", role));
                }
                let id = match fixed {
                    Some(id) => id,
                    None => {
                        next += 1;
                        next - 1
                    }
                };
                if !(case.first_object_id..=0xff_ffff).contains(&id) {
                    return Err(err(
                        "CaseObjectId",
                        "object ids from the first object id below 0x1000000",
                        id,
                    ));
                }
                if !used.insert(id) {
                    return Err(err("CaseObjectId", "object ids used once", id));
                }
                end = end.max(id + 1);
                if n.ids
                    .insert(role.to_string(), ((own << 24) | id, *sig))
                    .is_some()
                {
                    return Err(err("CaseRole", "roles used once", role));
                }
                ids_out.push(Id {
                    role: role.into(),
                    signature: crate::views::tag_text(sig),
                    object_id: format!("{id:06X}"),
                    editor_id: editor.map(String::from),
                });
                Ok(())
            };
        for g in &case.globals {
            assign(&g.role, b"GLOB", Some(&g.editor_id), g.object_id)?;
        }
        for k in &case.keywords {
            assign(&k.role, b"KYWD", Some(&k.editor_id), k.object_id)?;
        }
        for a in &case.activators {
            assign(&a.role, b"ACTI", Some(&a.editor_id), a.object_id)?;
        }
        for c in &case.cells {
            assign(&c.role, b"CELL", c.editor_id.as_deref(), c.object_id)?;
            for r in &c.references {
                assign(&r.role, b"REFR", r.editor_id.as_deref(), r.object_id)?;
            }
            for r in &c.actors {
                assign(&r.role, b"ACHR", r.editor_id.as_deref(), r.object_id)?;
            }
        }
        for q in &case.quests {
            assign(&q.role, b"QUST", Some(&q.editor_id), q.object_id)?;
        }
        for q in &case.quests {
            for b in &q.branches {
                assign(&b.role, b"DLBR", Some(&b.editor_id), b.object_id)?;
            }
            for t in &q.topics {
                assign(&t.role, b"DIAL", t.editor_id.as_deref(), t.object_id)?;
                for l in &t.lines {
                    assign(&l.role, b"INFO", None, l.object_id)?;
                }
            }
            for s in &q.scenes {
                assign(&s.role, b"SCEN", Some(&s.editor_id), s.object_id)?;
            }
        }
        for v in &case.voice_types {
            assign(&v.role, b"VTYP", Some(&v.editor_id), v.object_id)?;
        }
        for c in &case.npcs {
            assign(&c.role, b"NPC_", Some(&c.editor_id), c.object_id)?;
        }
    }
    let mut scripts = Vec::new();
    let mut top: Vec<([u8; 4], Vec<Node>)> = Vec::new();
    let mut group = |sig: &[u8; 4], nodes: Vec<Node>| {
        if !nodes.is_empty() {
            top.push((*sig, nodes));
        }
    };
    let mut nodes = Vec::new();
    for k in &case.keywords {
        let v = Kywd {
            editor_id: k.editor_id.as_bytes().to_vec(),
            color: k.color,
            kind: k.kind,
        };
        nodes.push(record(b"KYWD", n.of(&k.role), 0, v.encode()?));
    }
    group(b"KYWD", std::mem::take(&mut nodes));
    for g in &case.globals {
        let kind = match g.kind.as_deref() {
            None => None,
            Some(t) if t.len() == 1 && t.is_ascii() => Some(t.as_bytes()[0]),
            Some(t) => return Err(err("CaseGlobal", "a type of one ASCII letter", t)),
        };
        let v = Glob {
            editor_id: g.editor_id.as_bytes().to_vec(),
            kind,
            value: g.value,
        };
        let flags = if g.constant { CONSTANT_GLOBAL } else { 0 };
        nodes.push(record(b"GLOB", n.of(&g.role), flags, v.encode()?));
    }
    group(b"GLOB", std::mem::take(&mut nodes));
    for a in &case.activators {
        let v = Acti {
            editor_id: a.editor_id.as_bytes().to_vec(),
            vmad: object_vmad(&n, &a.scripts, *b"ACTI", &a.role, &mut scripts)?,
            bounds: a.bounds,
            name: text(&a.name),
            marker_color: a.marker_color,
            flags: a.flags,
        };
        nodes.push(record(b"ACTI", n.of(&a.role), 0, v.encode(false)?));
    }
    group(b"ACTI", std::mem::take(&mut nodes));
    for c in &case.npcs {
        nodes.push(talkcase::npc(&n, c)?);
    }
    group(b"NPC_", std::mem::take(&mut nodes));
    // Interior cells by block and sub-block, each followed by its children.
    let mut blocks: BTreeMap<i32, BTreeMap<i32, Vec<Node>>> = BTreeMap::new();
    for c in &case.cells {
        if c.flags & 1 == 0 {
            return Err(err("CaseCell", "an interior cell (DATA bit 0)", &c.role));
        }
        let id = n.of(&c.role);
        let v = Cell {
            editor_id: c.editor_id.as_ref().map(|e| e.as_bytes().to_vec()),
            name: text(&c.name),
            flags: c.flags,
            lighting: c.lighting.clone(),
            template: match &c.template {
                Some(t) => n.link(t)?,
                None => 0,
            },
            water_height: c.water_height,
        };
        let mut persistent = Vec::new();
        let mut temporary = Vec::new();
        for r in &c.references {
            let v = Refr {
                editor_id: r.editor_id.as_ref().map(|e| e.as_bytes().to_vec()),
                vmad: object_vmad(&n, &r.scripts, *b"REFR", &r.role, &mut scripts)?,
                base: n.link(&r.base)?,
                primitive: match &r.primitive {
                    Some(p) => Some(p.primitive(&r.role)?),
                    None => None,
                },
                layer: r.layer,
                enable_parent: None,
                scale: r.scale,
                position: r.position,
                rotation: r.rotation,
            };
            let (list, flags) = if r.persistent {
                (&mut persistent, PERSISTENT)
            } else {
                (&mut temporary, 0)
            };
            let flags = if r.disabled {
                flags | plugin::INITIALLY_DISABLED
            } else {
                flags
            };
            list.push(record(b"REFR", n.of(&r.role), flags, v.encode()?));
        }
        for r in &c.actors {
            let v = talkcase::actor(&n, r, &mut scripts)?;
            let (list, flags) = if r.persistent {
                (&mut persistent, PERSISTENT)
            } else {
                (&mut temporary, 0)
            };
            let flags = if r.disabled {
                flags | plugin::INITIALLY_DISABLED
            } else {
                flags
            };
            list.push(record(b"ACHR", n.of(&r.role), flags, v.encode()?));
        }
        let label = id.to_le_bytes();
        let mut children = Vec::new();
        for (k, list) in [(kind::PERSISTENT, persistent), (kind::TEMPORARY, temporary)] {
            if !list.is_empty() {
                children.push(Node::Group {
                    label,
                    kind: k,
                    children: list,
                });
            }
        }
        let (block, sub) = interior_block(id);
        let at = blocks.entry(block).or_default().entry(sub).or_default();
        at.push(record(b"CELL", id, 0, v.encode(false)?));
        if !children.is_empty() {
            at.push(Node::Group {
                label,
                kind: kind::CELL_CHILDREN,
                children,
            });
        }
    }
    for (block, subs) in blocks {
        nodes.push(Node::Group {
            label: block.to_le_bytes(),
            kind: kind::INTERIOR_BLOCK,
            children: subs
                .into_iter()
                .map(|(sub, children)| Node::Group {
                    label: sub.to_le_bytes(),
                    kind: kind::INTERIOR_SUB_BLOCK,
                    children,
                })
                .collect(),
        });
    }
    group(b"CELL", std::mem::take(&mut nodes));
    for q in &case.quests {
        nodes.push(Node::Record(quest(&n, q, &mut scripts)?));
        let children = talkcase::quest_children(&n, q, &mut scripts)?;
        if !children.is_empty() {
            nodes.push(Node::Group {
                label: n.of(&q.role).to_le_bytes(),
                kind: kind::QUEST_CHILDREN,
                children,
            });
        }
    }
    group(b"QUST", std::mem::take(&mut nodes));
    for v in &case.voice_types {
        nodes.push(talkcase::voice_type(&n, v)?);
    }
    group(b"VTYP", std::mem::take(&mut nodes));
    let top: Vec<Node> = top
        .into_iter()
        .map(|(sig, children)| Node::Group {
            label: sig,
            kind: kind::TOP,
            children,
        })
        .collect();
    let bytes = plugin::write(
        &HeaderSpec {
            master_flag: case.master_flag,
            author: case.author.clone(),
            masters: case.masters.clone(),
            next_object_id: end,
        },
        &top,
        l,
        b,
    )?;
    Ok(Output {
        bytes,
        ids: ids_out,
        scripts,
    })
}
