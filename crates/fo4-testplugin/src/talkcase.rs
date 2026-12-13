//! The talk stage's part of the case file and its builders: voice types,
//! actor bases on a template, placed actors, and a quest's children
//! (dialogue branches, topics with their lines, scenes), written in the
//! quest's children group (`docs/test-plugin.md`).
use crate::case::{
    conditions, err, form, object_vmad, property, record, script, text, uses, CondCase, Names,
    PropCase, QuestCase, RefCase, ScriptCase, ScriptUse,
};
use crate::plugin::{kind, Node};
use crate::talk::{Achr, Cond, Dial, Dlbr, Info, Npc, Response, Vtyp, TEMPLATE_SLOTS};
use fo4_core::Result;
use fo4_plugin::scen::{Action, ActionField, Actor, Kept, Phase, Scene};
use fo4_plugin::vmad::{
    FlaggedFragments, Fragment, PhaseFragment, SceneFragments, Script, Vmad, FRAGMENT_BEGIN,
    FRAGMENT_END, OBJECT_FORMAT, VERSION,
};
use serde::Deserialize;

fn fifty() -> f32 {
    50.0
}
fn one() -> u32 {
    1
}
fn wait() -> u32 {
    350
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VoiceTypeCase {
    pub role: String,
    /// A fixed object id (default: the next in case order).
    #[serde(default)]
    pub object_id: Option<u32>,
    pub editor_id: String,
    /// DNAM, one flag byte as stored.
    #[serde(default)]
    pub flags: u8,
}

/// An actor base on a template. The fields the view keeps as stored are
/// given as hex under their tag's name.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NpcCase {
    pub role: String,
    #[serde(default)]
    pub object_id: Option<u32>,
    pub editor_id: String,
    pub bounds: [i16; 6],
    /// ACBS u32 at 0.
    #[serde(default)]
    pub flags: u32,
    /// ACBS bytes 4 to 14 and 16 to 20, hex.
    pub acbs_4: String,
    pub acbs_16: String,
    /// TPLT: an actor base or leveled actor; written in every TPTA slot
    /// whose template flag bit is set.
    pub template: String,
    pub template_flags: u16,
    #[serde(default)]
    pub voice_type: Option<String>,
    pub race: String,
    pub class: String,
    #[serde(default)]
    pub name: Option<String>,
    pub prps: String,
    pub aidt: String,
    pub dnam: String,
    pub nam5: String,
    pub nam6: String,
    pub nam4: String,
    pub mwgt: String,
    pub nam8: String,
    pub qnam: String,
    #[serde(default)]
    pub inventory: Vec<(String, i32)>,
    #[serde(default)]
    pub outfit: Option<String>,
}

/// A dialogue branch of a quest.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BranchCase {
    pub role: String,
    #[serde(default)]
    pub object_id: Option<u32>,
    pub editor_id: String,
    #[serde(default)]
    pub tnam: u32,
    #[serde(default)]
    pub flags: u32,
    /// The starting topic (a topic of the same quest).
    pub start: String,
}

/// A topic of a quest with its lines, in stored order.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TopicCase {
    pub role: String,
    #[serde(default)]
    pub object_id: Option<u32>,
    #[serde(default)]
    pub editor_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default = "fifty")]
    pub priority: f32,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub keyword: Option<String>,
    /// DATA, four bytes as stored.
    pub data: [u8; 4],
    /// SNAM: four ASCII characters.
    pub subtype: String,
    pub lines: Vec<LineCase>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResponseCase {
    pub text: String,
    /// TRDA as 40 hex digits; by default the census's most frequent TRDA
    /// (`ffffffff`, the response number as a u32, `00010000`, then
    /// `ffffffff` twice).
    #[serde(default)]
    pub trda: Option<String>,
    #[serde(default)]
    pub nam2: String,
    #[serde(default)]
    pub nam3: String,
    #[serde(default)]
    pub nam4: String,
}

/// A line (INFO) of a topic.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineCase {
    pub role: String,
    #[serde(default)]
    pub object_id: Option<u32>,
    /// ENAM, a flag word as stored.
    #[serde(default)]
    pub flags: u32,
    #[serde(default)]
    pub shared: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub responses: Vec<ResponseCase>,
    #[serde(default)]
    pub conditions: Vec<CondCase>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub start_scene: Option<String>,
    /// TIQS: the owning quest's stages set as the line begins and ends
    /// (-1 for none).
    #[serde(default)]
    pub stage_fields: Option<[i16; 2]>,
    #[serde(default)]
    pub nam0: String,
    #[serde(default = "one")]
    pub inam: u32,
    #[serde(default)]
    pub scripts: Vec<ScriptCase>,
    /// The fragment script of the VMAD block and its begin and end
    /// functions.
    #[serde(default)]
    pub fragment_script: Option<String>,
    #[serde(default)]
    pub fragment_properties: Vec<PropCase>,
    #[serde(default)]
    pub begin: Option<String>,
    #[serde(default)]
    pub end: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhaseCase {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub start: Vec<CondCase>,
    #[serde(default)]
    pub completion: Vec<CondCase>,
    /// WNAM as stored (the census's most frequent value is 350).
    #[serde(default = "wait")]
    pub wnam: u32,
    /// SCQS: the owning quest's stages set as the phase begins and
    /// completes (-1 for none).
    #[serde(default)]
    pub stage_fields: Option<[i16; 2]>,
    /// Phase fragment functions of the scene's fragment script.
    #[serde(default)]
    pub begin: Option<String>,
    #[serde(default)]
    pub end: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneActorCase {
    pub alias: i32,
    #[serde(default)]
    pub lnam: u32,
    #[serde(default)]
    pub dnam: u32,
}

/// A scene action: `line` (kind 0: DATA, DMAX, DMIN), `timer` (kind 2:
/// SNAM, TNAM?), `player_dialogue` (kind 3: the four player topics, the
/// four answer topics, DTGT) or `npc_response` (kind 5: four topics), the
/// fields in the census's most frequent order of each kind.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionCase {
    pub kind: String,
    #[serde(default)]
    pub name: String,
    pub alias: i32,
    /// INAM (default: the action's place, from 1).
    #[serde(default)]
    pub index: Option<u32>,
    #[serde(default)]
    pub flags: Option<u32>,
    pub start: u32,
    pub end: u32,
    #[serde(default)]
    pub topic: Option<String>,
    #[serde(default)]
    pub dmax: Option<f32>,
    #[serde(default)]
    pub dmin: Option<f32>,
    #[serde(default)]
    pub seconds: Option<f32>,
    #[serde(default)]
    pub tnam: Option<f32>,
    #[serde(default)]
    pub choices: Vec<String>,
    #[serde(default)]
    pub answers: Vec<String>,
    #[serde(default)]
    pub target: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneCase {
    pub role: String,
    #[serde(default)]
    pub object_id: Option<u32>,
    pub editor_id: String,
    /// FNAM, a flag word as stored.
    #[serde(default)]
    pub flags: u32,
    pub phases: Vec<PhaseCase>,
    #[serde(default)]
    pub actors: Vec<SceneActorCase>,
    #[serde(default)]
    pub actions: Vec<ActionCase>,
    /// The scene's SCQS (-1 for none).
    #[serde(default)]
    pub stage_fields: Option<[i16; 2]>,
    /// VNAM, 16 bytes as hex.
    pub vnam: String,
    #[serde(default)]
    pub xnam: u32,
    #[serde(default)]
    pub fragment_script: Option<String>,
    #[serde(default)]
    pub fragment_properties: Vec<PropCase>,
    #[serde(default)]
    pub begin: Option<String>,
    #[serde(default)]
    pub end: Option<String>,
}

fn hex(s: &str) -> Result<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(err("CaseHex", "an even count of hex digits", s));
    }
    Ok((0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect())
}
fn hex_n<const N: usize>(s: &str, what: &str) -> Result<[u8; N]> {
    let v = hex(s)?;
    v.as_slice()
        .try_into()
        .map_err(|_| err("CaseHex", format!("{what} of {N} bytes"), v.len()))
}
fn pair(p: [i16; 2]) -> Vec<u8> {
    let mut d = p[0].to_le_bytes().to_vec();
    d.extend(p[1].to_le_bytes());
    d
}
fn stages_held(q: &QuestCase, p: Option<[i16; 2]>, what: &str) -> Result<()> {
    for v in p.into_iter().flatten() {
        if v != -1 && !q.stages.iter().any(|s| i32::from(s.stage) == i32::from(v)) {
            return Err(err(
                "CaseStageField",
                format!("{what}: -1 or a stage of {}", q.role),
                v,
            ));
        }
    }
    Ok(())
}

pub(crate) fn voice_type(n: &Names<'_>, v: &VoiceTypeCase) -> Result<Node> {
    let view = Vtyp {
        editor_id: v.editor_id.as_bytes().to_vec(),
        flags: v.flags,
    };
    Ok(record(b"VTYP", n.of(&v.role), 0, view.encode()?))
}

pub(crate) fn npc(n: &Names<'_>, c: &NpcCase) -> Result<Node> {
    if c.template_flags >> TEMPLATE_SLOTS != 0 {
        return Err(err(
            "CaseTemplate",
            "template flags of the 13 slots",
            c.template_flags,
        ));
    }
    let template = n.typed(&c.template, Some(&[*b"NPC_", *b"LVLN"]))?;
    let view = Npc {
        editor_id: c.editor_id.as_bytes().to_vec(),
        bounds: c.bounds,
        flags: c.flags,
        acbs_4: hex_n(&c.acbs_4, "acbs_4")?,
        template_flags: c.template_flags,
        acbs_16: hex_n(&c.acbs_16, "acbs_16")?,
        voice_type: match &c.voice_type {
            Some(v) => Some(n.typed(v, Some(&[*b"VTYP"]))?),
            None => None,
        },
        template,
        template_slots: Some(std::array::from_fn(|k| {
            if c.template_flags >> k & 1 != 0 {
                template
            } else {
                0
            }
        })),
        race: n.link(&c.race)?,
        prps: hex(&c.prps)?,
        inventory: c
            .inventory
            .iter()
            .map(|(l, k)| Ok((n.link(l)?, *k)))
            .collect::<Result<_>>()?,
        aidt: hex_n(&c.aidt, "aidt")?,
        class: n.link(&c.class)?,
        name: text(&c.name),
        dnam: hex_n(&c.dnam, "dnam")?,
        nam5: hex_n(&c.nam5, "nam5")?,
        nam6: hex_n(&c.nam6, "nam6")?,
        nam4: hex_n(&c.nam4, "nam4")?,
        mwgt: hex_n(&c.mwgt, "mwgt")?,
        nam8: hex_n(&c.nam8, "nam8")?,
        outfit: match &c.outfit {
            Some(o) => Some(n.link(o)?),
            None => None,
        },
        qnam: hex_n(&c.qnam, "qnam")?,
    };
    Ok(record(b"NPC_", n.of(&c.role), 0, view.encode(false)?))
}

/// A placed actor: the record and whether it is persistent.
pub(crate) fn actor(n: &Names<'_>, r: &RefCase, out: &mut Vec<ScriptUse>) -> Result<Achr> {
    if r.primitive.is_some() || r.layer.is_some() {
        return Err(err(
            "CaseActor",
            "a placed actor without primitive or layer (the ACHR view writes neither)",
            &r.role,
        ));
    }
    Ok(Achr {
        editor_id: r.editor_id.as_ref().map(|e| e.as_bytes().to_vec()),
        vmad: object_vmad(n, &r.scripts, *b"ACHR", &r.role, out)?,
        base: n.typed(&r.base, Some(&[*b"NPC_"]))?,
        xlcm: None,
        enable_parent: None,
        scale: r.scale,
        position: r.position,
        rotation: r.rotation,
    })
}

fn fragment<'a>(script: &'a str, function: &'a str) -> Fragment<'a> {
    Fragment {
        byte: 1,
        script: script.as_bytes(),
        function: function.as_bytes(),
    }
}
fn fragment_script<'a>(
    n: &Names<'_>,
    name: Option<&'a str>,
    props: &'a [PropCase],
    role: &str,
) -> Result<Script<'a>> {
    let name = name.ok_or_else(|| err("CaseFragment", "a fragment_script for a fragment", role))?;
    Ok(Script {
        name: name.as_bytes(),
        flags: 0,
        properties: props
            .iter()
            .map(|p| property(n, p))
            .collect::<Result<_>>()?,
    })
}
fn fragment_use(
    name: &str,
    attached: &str,
    role: &str,
    functions: Vec<String>,
    props: &[PropCase],
) -> ScriptUse {
    ScriptUse {
        script: name.into(),
        attached: attached.into(),
        record: role.into(),
        functions,
        properties: props
            .iter()
            .map(|p| (p.name.clone(), crate::case::kind_name(&p.value).into()))
            .collect(),
        events: Vec::new(),
    }
}

fn line(n: &Names<'_>, q: &QuestCase, l: &LineCase, out: &mut Vec<ScriptUse>) -> Result<Info> {
    stages_held(q, l.stage_fields, &l.role)?;
    let mut flagged = Vec::new();
    let mut bits = 0;
    let mut functions = Vec::new();
    for (bit, f) in [(FRAGMENT_BEGIN, &l.begin), (FRAGMENT_END, &l.end)] {
        if let Some(f) = f {
            bits |= bit;
            functions.push(f.clone());
            let s = l
                .fragment_script
                .as_deref()
                .ok_or_else(|| err("CaseFragment", "a fragment_script for a fragment", &l.role))?;
            flagged.push((bit, fragment(s, f)));
        }
    }
    let block = if let Some(s) = &l.fragment_script {
        if flagged.is_empty() {
            return Err(err("CaseFragment", "a begin or end fragment", &l.role));
        }
        out.push(fragment_use(
            s,
            "info fragments",
            &l.role,
            functions,
            &l.fragment_properties,
        ));
        Some(FlaggedFragments {
            version: 3,
            flags: bits,
            script: fragment_script(n, Some(s), &l.fragment_properties, &l.role)?,
            fragments: flagged,
        })
    } else {
        None
    };
    out.extend(
        l.scripts
            .iter()
            .map(|s| uses(s, "object", &l.role, Vec::new())),
    );
    let vmad = if block.is_none() && l.scripts.is_empty() {
        None
    } else {
        Some(
            Vmad {
                version: VERSION,
                object_format: OBJECT_FORMAT,
                scripts: l
                    .scripts
                    .iter()
                    .map(|s| script(n, s))
                    .collect::<Result<_>>()?,
                terminal: None,
                quest: None,
                info: block,
                package: None,
                scene: None,
                perk: None,
                tail: &[],
            }
            .encode(*b"INFO")?,
        )
    };
    let responses = l
        .responses
        .iter()
        .enumerate()
        .map(|(k, r)| {
            let trda = match &r.trda {
                Some(h) => hex_n(h, "trda")?,
                None => {
                    let mut t = [0xffu8; 20];
                    t[4..8].copy_from_slice(&(k as u32 + 1).to_le_bytes());
                    t[8..12].copy_from_slice(&[0, 1, 0, 0]);
                    t
                }
            };
            Ok(Response {
                trda,
                text: fo4_plugin::quest::Text::Bytes(r.text.as_bytes().to_vec()),
                nam2: r.nam2.as_bytes().to_vec(),
                nam3: r.nam3.as_bytes().to_vec(),
                nam4: r.nam4.as_bytes().to_vec(),
                nam9: None,
            })
        })
        .collect::<Result<_>>()?;
    Ok(Info {
        editor_id: None,
        vmad,
        flags: l.flags,
        shared: match &l.shared {
            Some(s) => Some(n.typed(s, Some(&[*b"INFO"]))?),
            None => None,
        },
        group: match &l.group {
            Some(s) => Some(n.typed(s, Some(&[*b"INFO"]))?),
            None => None,
        },
        responses,
        conditions: conditions(n, &l.conditions)?
            .into_iter()
            .map(|c| Cond {
                data: c.data,
                cis1: c.cis1,
                cis2: c.cis2,
            })
            .collect(),
        prompt: text(&l.prompt),
        start_scene: match &l.start_scene {
            Some(s) => Some(n.typed(s, Some(&[*b"SCEN"]))?),
            None => None,
        },
        stage_fields: l.stage_fields,
        nam0: l.nam0.as_bytes().to_vec(),
        inam: l.inam,
    })
}

const CHOICES: [[u8; 4]; 4] = [*b"PTOP", *b"NTOP", *b"NETO", *b"QTOP"];
const ANSWERS: [[u8; 4]; 4] = [*b"NPOT", *b"NNGT", *b"NNUT", *b"NQUT"];

fn action(n: &Names<'_>, a: &ActionCase, place: usize, phases: usize) -> Result<Action> {
    let what = format!("action {place}");
    let bad = |m: &str| err("CaseAction", m.to_string(), &what);
    if a.start > a.end || a.end as usize >= phases {
        return Err(bad("start <= end < the scene's phase count"));
    }
    let mut fields = Vec::new();
    let mut field = |tag: &[u8; 4], data: Vec<u8>| {
        fields.push(ActionField {
            index: fields.len(),
            tag: *tag,
            data,
            form: None,
        })
    };
    let topic = |l: &str| n.typed(l, Some(&[*b"DIAL"]));
    let none_of = |given: &[bool]| given.iter().all(|g| !g);
    let kind = match a.kind.as_str() {
        "line" => {
            if !none_of(&[
                a.seconds.is_some(),
                a.tnam.is_some(),
                !a.choices.is_empty(),
                !a.answers.is_empty(),
                a.target.is_some(),
            ]) {
                return Err(bad("a line with topic, dmax and dmin only"));
            }
            let t = a.topic.as_deref().ok_or_else(|| bad("a line's topic"))?;
            field(b"DATA", topic(t)?.to_le_bytes().to_vec());
            let (Some(x), Some(m)) = (a.dmax, a.dmin) else {
                return Err(bad("a line's dmax and dmin"));
            };
            field(b"DMAX", x.to_le_bytes().to_vec());
            field(b"DMIN", m.to_le_bytes().to_vec());
            0
        }
        "timer" => {
            if !none_of(&[
                a.topic.is_some(),
                a.dmax.is_some(),
                a.dmin.is_some(),
                !a.choices.is_empty(),
                !a.answers.is_empty(),
                a.target.is_some(),
            ]) {
                return Err(bad("a timer with seconds and tnam only"));
            }
            let s = a.seconds.ok_or_else(|| bad("a timer's seconds"))?;
            field(b"SNAM", s.to_le_bytes().to_vec());
            if let Some(t) = a.tnam {
                field(b"TNAM", t.to_le_bytes().to_vec());
            }
            2
        }
        "player_dialogue" | "npc_response" => {
            let player = a.kind == "player_dialogue";
            if !none_of(&[
                a.topic.is_some(),
                a.dmax.is_some(),
                a.dmin.is_some(),
                a.seconds.is_some(),
                a.tnam.is_some(),
            ]) || a.choices.len() != 4
                || (player && (a.answers.len() != 4 || a.target.is_none()))
                || (!player && (!a.answers.is_empty() || a.target.is_some()))
            {
                return Err(bad(
                    "four choices; for player dialogue also four answers and a target",
                ));
            }
            for (tag, l) in CHOICES.iter().zip(&a.choices) {
                field(tag, topic(l)?.to_le_bytes().to_vec());
            }
            for (tag, l) in ANSWERS.iter().zip(&a.answers) {
                field(tag, topic(l)?.to_le_bytes().to_vec());
            }
            if let Some(t) = a.target {
                field(b"DTGT", t.to_le_bytes().to_vec());
            }
            if player {
                3
            } else {
                5
            }
        }
        other => {
            return Err(err(
                "CaseAction",
                "line, timer, player_dialogue or npc_response",
                other,
            ))
        }
    };
    Ok(Action {
        kind,
        name: a.name.as_bytes().to_vec(),
        alias: a.alias,
        index: a.index.unwrap_or(place as u32 + 1),
        flags: a.flags,
        start: a.start,
        end: a.end,
        conditions: Vec::new(),
        fields,
    })
}

fn scene(
    n: &Names<'_>,
    q: &QuestCase,
    s: &SceneCase,
    out: &mut Vec<ScriptUse>,
) -> Result<(Scene, Option<Vec<u8>>)> {
    let alias_held = |id: i32| q.aliases.iter().any(|a| i64::from(a.id) == i64::from(id));
    for a in &s.actors {
        if !alias_held(a.alias) {
            return Err(err("CaseAlias", format!("an alias of {}", q.role), a.alias));
        }
    }
    for a in &s.actions {
        if a.alias != -1 && !s.actors.iter().any(|x| x.alias == a.alias) {
            return Err(err("CaseAlias", "-1 or an actor of the scene", a.alias));
        }
        if let Some(t) = a.target {
            if !s.actors.iter().any(|x| x.alias == t) {
                return Err(err("CaseAlias", "a target among the scene's actors", t));
            }
        }
    }
    stages_held(q, s.stage_fields, &s.role)?;
    let actions: Vec<Action> = s
        .actions
        .iter()
        .enumerate()
        .map(|(k, a)| action(n, a, k, s.phases.len()))
        .collect::<Result<_>>()?;
    let mut ids: Vec<u32> = actions.iter().map(|a| a.index).collect();
    ids.sort_unstable();
    if ids.windows(2).any(|w| w[0] == w[1]) {
        return Err(err("CaseAction", "distinct action indices", &s.role));
    }
    let mut phases = Vec::new();
    let mut phase_fragments = Vec::new();
    let mut functions = Vec::new();
    let mut need_script = s.begin.is_some() || s.end.is_some();
    for (k, p) in s.phases.iter().enumerate() {
        stages_held(q, p.stage_fields, &format!("{} phase {k}", s.role))?;
        let cv = |c: &[CondCase]| -> Result<Vec<fo4_plugin::condition::Condition>> {
            Ok(conditions(n, c)?
                .iter()
                .map(fo4_plugin::condition::Condition::from)
                .collect())
        };
        phases.push(Phase {
            name: p.name.as_bytes().to_vec(),
            start: cv(&p.start)?,
            completion: cv(&p.completion)?,
            wnam: p.wnam,
            fnam: None,
            scqs: p.stage_fields.map(pair),
        });
        for (flags, f) in [(1u8, &p.begin), (2u8, &p.end)] {
            if let Some(f) = f {
                need_script = true;
                functions.push(f.clone());
                phase_fragments.push((k as u32, flags, f.as_str()));
            }
        }
    }
    let vmad = match (&s.fragment_script, need_script) {
        (None, false) => None,
        (None, true) => {
            return Err(err(
                "CaseFragment",
                "a fragment_script for a fragment",
                &s.role,
            ))
        }
        (Some(_), false) => return Err(err("CaseFragment", "a scene or phase fragment", &s.role)),
        (Some(name), true) => {
            let mut flagged = Vec::new();
            let mut bits = 0;
            let mut head = Vec::new();
            for (bit, f) in [(FRAGMENT_BEGIN, &s.begin), (FRAGMENT_END, &s.end)] {
                if let Some(f) = f {
                    bits |= bit;
                    head.push(f.clone());
                    flagged.push((bit, fragment(name, f)));
                }
            }
            head.extend(functions);
            out.push(fragment_use(
                name,
                "scene fragments",
                &s.role,
                head,
                &s.fragment_properties,
            ));
            Some(
                Vmad {
                    version: VERSION,
                    object_format: OBJECT_FORMAT,
                    scripts: Vec::new(),
                    terminal: None,
                    quest: None,
                    info: None,
                    package: None,
                    scene: Some(SceneFragments {
                        block: FlaggedFragments {
                            version: 3,
                            flags: bits,
                            script: fragment_script(
                                n,
                                Some(name),
                                &s.fragment_properties,
                                &s.role,
                            )?,
                            fragments: flagged,
                        },
                        phases: phase_fragments
                            .iter()
                            .map(|(phase, flags, f)| PhaseFragment {
                                flags: *flags,
                                phase: *phase,
                                fragment: fragment(name, f),
                            })
                            .collect(),
                    }),
                    perk: None,
                    tail: &[],
                }
                .encode(*b"SCEN")?,
            )
        }
    };
    let mut trailer = vec![Kept {
        index: 0,
        tag: *b"VNAM",
        data: hex_n::<16>(&s.vnam, "vnam")?.to_vec(),
    }];
    if let Some(p) = s.stage_fields {
        trailer.push(Kept {
            index: 1,
            tag: *b"SCQS",
            data: pair(p),
        });
    }
    trailer.push(Kept {
        index: 2,
        tag: *b"XNAM",
        data: s.xnam.to_le_bytes().to_vec(),
    });
    let view = Scene {
        plugin: 0,
        file: String::new(),
        editor_id: Some(s.editor_id.as_bytes().to_vec()),
        vmad: vmad.as_ref().map(|_| 0),
        flags: s.flags,
        phases,
        actors: s
            .actors
            .iter()
            .map(|a| Actor {
                alias: a.alias,
                lnam: a.lnam,
                dnam: a.dnam,
            })
            .collect(),
        inam: ids.last().copied().unwrap_or(0),
        actions,
        quest: form(n.of(&q.role)),
        conditions: Vec::new(),
        trailer,
        fields: Vec::new(),
    };
    Ok((view, vmad))
}

/// The children of a quest: its branches, then each topic followed by
/// the group of its lines, then its scenes, each kind by FormID (the
/// order of 1,000 of the census's 1,001 quest children groups).
pub(crate) fn quest_children(
    n: &Names<'_>,
    q: &QuestCase,
    out: &mut Vec<ScriptUse>,
) -> Result<Vec<Node>> {
    let own = n.of(&q.role);
    let mut branches = Vec::new();
    for b in &q.branches {
        let start = n.typed(&b.start, Some(&[*b"DIAL"]))?;
        if !q.topics.iter().any(|t| n.of(&t.role) == start) {
            return Err(err("CaseBranch", "a topic of the same quest", &b.start));
        }
        let v = Dlbr {
            editor_id: b.editor_id.as_bytes().to_vec(),
            quest: own,
            tnam: b.tnam,
            flags: b.flags,
            start,
        };
        branches.push((
            n.of(&b.role),
            record(b"DLBR", n.of(&b.role), 0, v.encode()?),
        ));
    }
    let mut topics = Vec::new();
    for t in &q.topics {
        let subtype: [u8; 4] = t
            .subtype
            .as_bytes()
            .try_into()
            .ok()
            .filter(|s: &[u8; 4]| s.iter().all(u8::is_ascii_graphic))
            .ok_or_else(|| {
                err(
                    "CaseTopic",
                    "a subtype of four ASCII characters",
                    &t.subtype,
                )
            })?;
        let id = n.of(&t.role);
        let v = Dial {
            editor_id: t.editor_id.as_ref().map(|e| e.as_bytes().to_vec()),
            name: text(&t.name),
            priority: t.priority,
            branch: match &t.branch {
                Some(b) => Some(n.typed(b, Some(&[*b"DLBR"]))?),
                None => None,
            },
            quest: own,
            keyword: match &t.keyword {
                Some(k) => Some(n.typed(k, Some(&[*b"KYWD"]))?),
                None => None,
            },
            data: t.data,
            subtype,
            info_count: t.lines.len() as u32,
        };
        let mut nodes = vec![record(b"DIAL", id, 0, v.encode(false)?)];
        let mut lines = Vec::new();
        for l in &t.lines {
            let info = line(n, q, l, out)?;
            lines.push(record(b"INFO", n.of(&l.role), 0, info.encode(false)?));
        }
        if !lines.is_empty() {
            nodes.push(Node::Group {
                label: id.to_le_bytes(),
                kind: kind::TOPIC_CHILDREN,
                children: lines,
            });
        }
        topics.push((id, nodes));
    }
    let mut scenes = Vec::new();
    for s in &q.scenes {
        let (view, vmad) = scene(n, q, s, out)?;
        scenes.push((
            n.of(&s.role),
            record(b"SCEN", n.of(&s.role), 0, view.encode(vmad.as_deref())?),
        ));
    }
    branches.sort_by_key(|x| x.0);
    topics.sort_by_key(|x| x.0);
    scenes.sort_by_key(|x| x.0);
    let mut children: Vec<Node> = branches.into_iter().map(|x| x.1).collect();
    children.extend(topics.into_iter().flat_map(|x| x.1));
    children.extend(scenes.into_iter().map(|x| x.1));
    Ok(children)
}
