//! Views of the record kinds of a talk stage (`docs/test-plugin.md`):
//! voice types, dialogue branches, topics, lines, actor bases and placed
//! actors. As in [`crate::views`], each reads exactly the subrecords it
//! can write again in one fixed grammar (a `?` field may be missing, a
//! `*` group repeats) and refuses anything else with a named error;
//! `encode` is the inverse of `read`. Scenes (SCEN) are read and written
//! by the engine's own reader (`fo4_plugin::scen::Scene::read` and
//! `encode`).
//!
//! The grammars are the stored orders the census over the base master of
//! one installation found for these kinds; fields whose role is not read
//! are kept as stored under the tag's name. What a field does in the
//! running game is not read here.
use crate::views::{f32_at, floats, text, u32_at, word, z, EnableParent, Fields};
use fo4_core::{Error, Result};
use fo4_plugin::{quest::Text, writer::OwnedSubrecord, Record};
use serde::Serialize;

fn count_error(r: &Record, what: &str, want: usize, got: usize) -> Error {
    Error::new(
        "TestViewCount",
        &r.source.file,
        r.source.offset,
        format!("{what}: {want}"),
        got,
    )
}
fn opt_word(f: &mut Fields<'_>, tag: &[u8; 4]) -> Result<Option<u32>> {
    if f.at(tag) {
        Ok(Some(u32::from_le_bytes(f.fixed(tag)?)))
    } else {
        Ok(None)
    }
}
fn take_word(f: &mut Fields<'_>, tag: &[u8; 4]) -> Result<u32> {
    Ok(u32::from_le_bytes(f.fixed(tag)?))
}
fn ztext(f: &mut Fields<'_>, tag: &[u8; 4]) -> Result<Vec<u8>> {
    let d = f.take(tag)?;
    f.zstring(d)
}
fn opt_text(f: &mut Fields<'_>, tag: &[u8; 4], localized: bool) -> Result<Option<Text>> {
    if f.at(tag) {
        Ok(Some(f.text(tag, localized)?))
    } else {
        Ok(None)
    }
}
fn push_word(v: &mut Vec<OwnedSubrecord>, tag: &[u8; 4], w: Option<u32>) {
    if let Some(w) = w {
        v.push(OwnedSubrecord::new(tag, word(w)));
    }
}

/// A voice type (VTYP): `EDID DNAM(1)`, one flag byte kept as stored
/// (531 of 531 records of the census).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vtyp {
    pub editor_id: Vec<u8>,
    pub flags: u8,
}
pub const VTYP_ORDER: &str = "VTYP: EDID DNAM(1)";
impl Vtyp {
    pub fn read(r: &Record) -> Result<Self> {
        let mut f = Fields::new(r, b"VTYP", VTYP_ORDER)?;
        let editor_id = ztext(&mut f, b"EDID")?;
        let flags = f.fixed::<1>(b"DNAM")?[0];
        f.end()?;
        Ok(Self { editor_id, flags })
    }
    pub fn encode(&self) -> Result<Vec<OwnedSubrecord>> {
        Ok(vec![
            OwnedSubrecord::new(b"EDID", z(&self.editor_id)?),
            OwnedSubrecord::new(b"DNAM", vec![self.flags]),
        ])
    }
}

/// A dialogue branch (DLBR): `EDID QNAM TNAM DNAM SNAM`, four words (132
/// of 132): the quest, a word kept as stored, a flag word kept as stored
/// and the starting topic.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dlbr {
    pub editor_id: Vec<u8>,
    pub quest: u32,
    pub tnam: u32,
    pub flags: u32,
    pub start: u32,
}
pub const DLBR_ORDER: &str = "DLBR: EDID QNAM TNAM DNAM SNAM";
impl Dlbr {
    pub fn read(r: &Record) -> Result<Self> {
        let mut f = Fields::new(r, b"DLBR", DLBR_ORDER)?;
        let editor_id = ztext(&mut f, b"EDID")?;
        let quest = take_word(&mut f, b"QNAM")?;
        let tnam = take_word(&mut f, b"TNAM")?;
        let flags = take_word(&mut f, b"DNAM")?;
        let start = take_word(&mut f, b"SNAM")?;
        f.end()?;
        Ok(Self {
            editor_id,
            quest,
            tnam,
            flags,
            start,
        })
    }
    pub fn encode(&self) -> Result<Vec<OwnedSubrecord>> {
        Ok(vec![
            OwnedSubrecord::new(b"EDID", z(&self.editor_id)?),
            OwnedSubrecord::new(b"QNAM", word(self.quest)),
            OwnedSubrecord::new(b"TNAM", word(self.tnam)),
            OwnedSubrecord::new(b"DNAM", word(self.flags)),
            OwnedSubrecord::new(b"SNAM", word(self.start)),
        ])
    }
}

/// A topic (DIAL): `EDID? FULL? PNAM BNAM? QNAM KNAM? DATA SNAM TIFC`,
/// the grammar of all eleven stored orders of the census (35,443
/// records; `PNAM QNAM DATA SNAM TIFC` 33,945). PNAM is an f32 (the
/// topic's priority as `fo4_plugin::dial` reads it), BNAM, QNAM and KNAM
/// FormIDs, DATA four bytes and SNAM the four-letter subtype code, both
/// kept as stored, TIFC the count of the topic's lines.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dial {
    pub editor_id: Option<Vec<u8>>,
    pub name: Option<Text>,
    pub priority: f32,
    pub branch: Option<u32>,
    pub quest: u32,
    pub keyword: Option<u32>,
    pub data: [u8; 4],
    pub subtype: [u8; 4],
    pub info_count: u32,
}
pub const DIAL_ORDER: &str = "DIAL: EDID? FULL? PNAM BNAM? QNAM KNAM? DATA SNAM TIFC";
impl Dial {
    pub fn read(r: &Record, localized: bool) -> Result<Self> {
        let mut f = Fields::new(r, b"DIAL", DIAL_ORDER)?;
        let editor_id = match f.opt(b"EDID") {
            Some(d) => Some(f.zstring(d)?),
            None => None,
        };
        let name = opt_text(&mut f, b"FULL", localized)?;
        let priority = f32::from_le_bytes(f.fixed(b"PNAM")?);
        let branch = opt_word(&mut f, b"BNAM")?;
        let quest = take_word(&mut f, b"QNAM")?;
        let keyword = opt_word(&mut f, b"KNAM")?;
        let data = f.fixed(b"DATA")?;
        let subtype = f.fixed(b"SNAM")?;
        let info_count = take_word(&mut f, b"TIFC")?;
        f.end()?;
        Ok(Self {
            editor_id,
            name,
            priority,
            branch,
            quest,
            keyword,
            data,
            subtype,
            info_count,
        })
    }
    pub fn encode(&self, localized: bool) -> Result<Vec<OwnedSubrecord>> {
        let mut v = Vec::new();
        if let Some(e) = &self.editor_id {
            v.push(OwnedSubrecord::new(b"EDID", z(e)?));
        }
        if let Some(t) = &self.name {
            v.push(OwnedSubrecord::new(b"FULL", text(t, localized)?));
        }
        v.push(OwnedSubrecord::new(b"PNAM", floats(&[self.priority])));
        push_word(&mut v, b"BNAM", self.branch);
        v.push(OwnedSubrecord::new(b"QNAM", word(self.quest)));
        push_word(&mut v, b"KNAM", self.keyword);
        v.push(OwnedSubrecord::new(b"DATA", self.data.to_vec()));
        v.push(OwnedSubrecord::new(b"SNAM", self.subtype.to_vec()));
        v.push(OwnedSubrecord::new(b"TIFC", word(self.info_count)));
        Ok(v)
    }
}

/// One response of a line: `TRDA(20) NAM1 NAM2 NAM3 NAM4 NAM9(8)?`. TRDA
/// is kept as stored (its byte 4 is the response number,
/// `fo4_plugin::info`), NAM1 is the spoken text, NAM2 to NAM4 texts kept
/// inline as stored, NAM9 eight bytes kept as stored.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Response {
    pub trda: [u8; 20],
    pub text: Text,
    pub nam2: Vec<u8>,
    pub nam3: Vec<u8>,
    pub nam4: Vec<u8>,
    pub nam9: Option<[u8; 8]>,
}
/// A condition as stored: CTDA with its texts.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cond {
    pub data: [u8; 32],
    pub cis1: Option<Vec<u8>>,
    pub cis2: Option<Vec<u8>>,
}
fn conditions(f: &mut Fields<'_>) -> Result<Vec<Cond>> {
    let mut v = Vec::new();
    while f.at(b"CTDA") {
        let data = f.fixed(b"CTDA")?;
        let cis1 = match f.opt(b"CIS1") {
            Some(d) => Some(f.zstring(d)?),
            None => None,
        };
        let cis2 = match f.opt(b"CIS2") {
            Some(d) => Some(f.zstring(d)?),
            None => None,
        };
        v.push(Cond { data, cis1, cis2 });
    }
    Ok(v)
}
fn encode_conditions(v: &mut Vec<OwnedSubrecord>, c: &[Cond]) -> Result<()> {
    for c in c {
        v.push(OwnedSubrecord::new(b"CTDA", c.data.to_vec()));
        if let Some(t) = &c.cis1 {
            v.push(OwnedSubrecord::new(b"CIS1", z(t)?));
        }
        if let Some(t) = &c.cis2 {
            v.push(OwnedSubrecord::new(b"CIS2", z(t)?));
        }
    }
    Ok(())
}

/// A line (INFO): `EDID? VMAD? ENAM DNAM? GNAM? response* condition*
/// RNAM? TSCE? TIQS? NAM0 INAM`, the grammar that holds 69,086 of the
/// census's 78,089 lines (the rest hold other fields). ENAM is a flag
/// word kept as stored, DNAM a shared line, GNAM a line group, RNAM the
/// prompt text, TSCE a scene, TIQS two i16 (the stages set as the line
/// begins and ends, -1 for none, `record_set_stage_fields_v1`), NAM0 a
/// text and INAM a word, both kept as stored. VMAD is kept as its bytes
/// (read by `fo4_plugin::vmad`, with the INFO fragment block).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Info {
    pub editor_id: Option<Vec<u8>>,
    pub vmad: Option<Vec<u8>>,
    pub flags: u32,
    pub shared: Option<u32>,
    pub group: Option<u32>,
    pub responses: Vec<Response>,
    pub conditions: Vec<Cond>,
    pub prompt: Option<Text>,
    pub start_scene: Option<u32>,
    pub stage_fields: Option<[i16; 2]>,
    pub nam0: Vec<u8>,
    pub inam: u32,
}
pub const INFO_ORDER: &str = "INFO: EDID? VMAD? ENAM DNAM? GNAM? (TRDA(20) NAM1 NAM2 NAM3 NAM4 NAM9(8)?)* (CTDA CIS1? CIS2?)* RNAM? TSCE? TIQS(4)? NAM0 INAM";
impl Info {
    pub fn read(r: &Record, localized: bool) -> Result<Self> {
        let mut f = Fields::new(r, b"INFO", INFO_ORDER)?;
        let editor_id = match f.opt(b"EDID") {
            Some(d) => Some(f.zstring(d)?),
            None => None,
        };
        let vmad = f.opt(b"VMAD").map(<[u8]>::to_vec);
        let flags = take_word(&mut f, b"ENAM")?;
        let shared = opt_word(&mut f, b"DNAM")?;
        let group = opt_word(&mut f, b"GNAM")?;
        let mut responses = Vec::new();
        while f.at(b"TRDA") {
            let trda = f.fixed(b"TRDA")?;
            let text = f.text(b"NAM1", localized)?;
            let nam2 = ztext(&mut f, b"NAM2")?;
            let nam3 = ztext(&mut f, b"NAM3")?;
            let nam4 = ztext(&mut f, b"NAM4")?;
            let nam9 = if f.at(b"NAM9") {
                Some(f.fixed(b"NAM9")?)
            } else {
                None
            };
            responses.push(Response {
                trda,
                text,
                nam2,
                nam3,
                nam4,
                nam9,
            });
        }
        let conditions = conditions(&mut f)?;
        let prompt = opt_text(&mut f, b"RNAM", localized)?;
        let start_scene = opt_word(&mut f, b"TSCE")?;
        let stage_fields = if f.at(b"TIQS") {
            let d: [u8; 4] = f.fixed(b"TIQS")?;
            Some([
                i16::from_le_bytes([d[0], d[1]]),
                i16::from_le_bytes([d[2], d[3]]),
            ])
        } else {
            None
        };
        let nam0 = ztext(&mut f, b"NAM0")?;
        let inam = take_word(&mut f, b"INAM")?;
        f.end()?;
        Ok(Self {
            editor_id,
            vmad,
            flags,
            shared,
            group,
            responses,
            conditions,
            prompt,
            start_scene,
            stage_fields,
            nam0,
            inam,
        })
    }
    pub fn encode(&self, localized: bool) -> Result<Vec<OwnedSubrecord>> {
        let mut v = Vec::new();
        if let Some(e) = &self.editor_id {
            v.push(OwnedSubrecord::new(b"EDID", z(e)?));
        }
        if let Some(m) = &self.vmad {
            v.push(OwnedSubrecord::new(b"VMAD", m.clone()));
        }
        v.push(OwnedSubrecord::new(b"ENAM", word(self.flags)));
        push_word(&mut v, b"DNAM", self.shared);
        push_word(&mut v, b"GNAM", self.group);
        for r in &self.responses {
            v.push(OwnedSubrecord::new(b"TRDA", r.trda.to_vec()));
            v.push(OwnedSubrecord::new(b"NAM1", text(&r.text, localized)?));
            v.push(OwnedSubrecord::new(b"NAM2", z(&r.nam2)?));
            v.push(OwnedSubrecord::new(b"NAM3", z(&r.nam3)?));
            v.push(OwnedSubrecord::new(b"NAM4", z(&r.nam4)?));
            if let Some(d) = r.nam9 {
                v.push(OwnedSubrecord::new(b"NAM9", d.to_vec()));
            }
        }
        encode_conditions(&mut v, &self.conditions)?;
        if let Some(t) = &self.prompt {
            v.push(OwnedSubrecord::new(b"RNAM", text(t, localized)?));
        }
        push_word(&mut v, b"TSCE", self.start_scene);
        if let Some([a, b]) = self.stage_fields {
            let mut d = a.to_le_bytes().to_vec();
            d.extend(b.to_le_bytes());
            v.push(OwnedSubrecord::new(b"TIQS", d));
        }
        v.push(OwnedSubrecord::new(b"NAM0", z(&self.nam0)?));
        v.push(OwnedSubrecord::new(b"INAM", word(self.inam)));
        Ok(v)
    }
}

/// Number of template slots in TPTA (`fo4_plugin::actor::TEMPLATE_SLOTS`).
pub const TEMPLATE_SLOTS: usize = fo4_plugin::actor::TEMPLATE_SLOTS;

/// An actor base built on a template (NPC_): `EDID OBND ACBS VTCK? TPLT
/// TPTA? RNAM PRPS (COCT CNTO+)? AIDT CNAM FULL? DATA(0) DNAM NAM5 NAM6
/// NAM4 MWGT NAM8 DOFT? QNAM`. The grammar holds the shortest stored
/// order of the census's 2,289 templated actor bases (20 subrecords, with
/// COCT, CNTO and DOFT) and keeps each tag in the place every stored
/// order gives it. ACBS is read as `fo4_plugin::actor::Npc` reads it (a
/// flag word at 0, the template flags at 14; bit k is set exactly when
/// TPTA slot k is not zero), its other bytes kept as stored; VTCK, TPLT,
/// RNAM, CNAM and DOFT are FormIDs, COCT the count of the CNTO entries
/// (a FormID and an i32 each). Every other field is kept as stored under
/// its tag.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Npc {
    pub editor_id: Vec<u8>,
    pub bounds: [i16; 6],
    pub flags: u32,
    pub acbs_4: [u8; 10],
    pub template_flags: u16,
    pub acbs_16: [u8; 4],
    pub voice_type: Option<u32>,
    pub template: u32,
    pub template_slots: Option<[u32; TEMPLATE_SLOTS]>,
    pub race: u32,
    pub prps: Vec<u8>,
    pub inventory: Vec<(u32, i32)>,
    pub aidt: [u8; 24],
    pub class: u32,
    pub name: Option<Text>,
    pub dnam: [u8; 8],
    pub nam5: [u8; 2],
    pub nam6: [u8; 4],
    pub nam4: [u8; 4],
    pub mwgt: [u8; 12],
    pub nam8: [u8; 4],
    pub outfit: Option<u32>,
    pub qnam: [u8; 16],
}
pub const NPC_ORDER: &str = "NPC_: EDID OBND ACBS(20) VTCK? TPLT TPTA(52)? RNAM PRPS (COCT CNTO(8)+)? AIDT(24) CNAM FULL? DATA(0) DNAM(8) NAM5(2) NAM6 NAM4 MWGT(12) NAM8 DOFT? QNAM(16)";
impl Npc {
    pub fn read(r: &Record, localized: bool) -> Result<Self> {
        let mut f = Fields::new(r, b"NPC_", NPC_ORDER)?;
        let editor_id = ztext(&mut f, b"EDID")?;
        let b: [u8; 12] = f.fixed(b"OBND")?;
        let bounds = std::array::from_fn(|i| i16::from_le_bytes([b[2 * i], b[2 * i + 1]]));
        let a: [u8; 20] = f.fixed(b"ACBS")?;
        let voice_type = opt_word(&mut f, b"VTCK")?;
        let template = take_word(&mut f, b"TPLT")?;
        let template_slots = if f.at(b"TPTA") {
            let d: [u8; 4 * TEMPLATE_SLOTS] = f.fixed(b"TPTA")?;
            Some(std::array::from_fn(|k| u32_at(&d, 4 * k)))
        } else {
            None
        };
        let race = take_word(&mut f, b"RNAM")?;
        let prps = f.take(b"PRPS")?.to_vec();
        let mut inventory = Vec::new();
        if f.at(b"COCT") {
            let n = take_word(&mut f, b"COCT")? as usize;
            while f.at(b"CNTO") {
                let d: [u8; 8] = f.fixed(b"CNTO")?;
                inventory.push((u32_at(&d, 0), u32_at(&d, 4) as i32));
            }
            if n != inventory.len() || n == 0 {
                return Err(count_error(r, "COCT against CNTO", n, inventory.len()));
            }
        }
        let aidt = f.fixed(b"AIDT")?;
        let class = take_word(&mut f, b"CNAM")?;
        let name = opt_text(&mut f, b"FULL", localized)?;
        let _: [u8; 0] = f.fixed(b"DATA")?;
        let dnam = f.fixed(b"DNAM")?;
        let nam5 = f.fixed(b"NAM5")?;
        let nam6 = f.fixed(b"NAM6")?;
        let nam4 = f.fixed(b"NAM4")?;
        let mwgt = f.fixed(b"MWGT")?;
        let nam8 = f.fixed(b"NAM8")?;
        let outfit = opt_word(&mut f, b"DOFT")?;
        let qnam = f.fixed(b"QNAM")?;
        f.end()?;
        Ok(Self {
            editor_id,
            bounds,
            flags: u32_at(&a, 0),
            acbs_4: std::array::from_fn(|i| a[4 + i]),
            template_flags: u16::from_le_bytes([a[14], a[15]]),
            acbs_16: [a[16], a[17], a[18], a[19]],
            voice_type,
            template,
            template_slots,
            race,
            prps,
            inventory,
            aidt,
            class,
            name,
            dnam,
            nam5,
            nam6,
            nam4,
            mwgt,
            nam8,
            outfit,
            qnam,
        })
    }
    pub fn encode(&self, localized: bool) -> Result<Vec<OwnedSubrecord>> {
        let mut v = vec![
            OwnedSubrecord::new(b"EDID", z(&self.editor_id)?),
            OwnedSubrecord::new(
                b"OBND",
                self.bounds.iter().flat_map(|x| x.to_le_bytes()).collect(),
            ),
        ];
        let mut a = word(self.flags);
        a.extend(self.acbs_4);
        a.extend(self.template_flags.to_le_bytes());
        a.extend(self.acbs_16);
        v.push(OwnedSubrecord::new(b"ACBS", a));
        push_word(&mut v, b"VTCK", self.voice_type);
        v.push(OwnedSubrecord::new(b"TPLT", word(self.template)));
        if let Some(s) = &self.template_slots {
            v.push(OwnedSubrecord::new(
                b"TPTA",
                s.iter().flat_map(|w| w.to_le_bytes()).collect(),
            ));
        }
        v.push(OwnedSubrecord::new(b"RNAM", word(self.race)));
        v.push(OwnedSubrecord::new(b"PRPS", self.prps.clone()));
        if !self.inventory.is_empty() {
            v.push(OwnedSubrecord::new(
                b"COCT",
                word(self.inventory.len() as u32),
            ));
            for (item, n) in &self.inventory {
                let mut d = word(*item);
                d.extend(n.to_le_bytes());
                v.push(OwnedSubrecord::new(b"CNTO", d));
            }
        }
        v.push(OwnedSubrecord::new(b"AIDT", self.aidt.to_vec()));
        v.push(OwnedSubrecord::new(b"CNAM", word(self.class)));
        if let Some(t) = &self.name {
            v.push(OwnedSubrecord::new(b"FULL", text(t, localized)?));
        }
        v.push(OwnedSubrecord::new(b"DATA", Vec::new()));
        v.push(OwnedSubrecord::new(b"DNAM", self.dnam.to_vec()));
        v.push(OwnedSubrecord::new(b"NAM5", self.nam5.to_vec()));
        v.push(OwnedSubrecord::new(b"NAM6", self.nam6.to_vec()));
        v.push(OwnedSubrecord::new(b"NAM4", self.nam4.to_vec()));
        v.push(OwnedSubrecord::new(b"MWGT", self.mwgt.to_vec()));
        v.push(OwnedSubrecord::new(b"NAM8", self.nam8.to_vec()));
        push_word(&mut v, b"DOFT", self.outfit);
        v.push(OwnedSubrecord::new(b"QNAM", self.qnam.to_vec()));
        Ok(v)
    }
}

/// A placed actor (ACHR): `EDID? VMAD? NAME XLCM? XESP? XSCL? DATA`, the
/// placed reference's grammar (`crate::views::Refr`) with the u32 XLCM
/// kept as stored. NAME is the actor base.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Achr {
    pub editor_id: Option<Vec<u8>>,
    pub vmad: Option<Vec<u8>>,
    pub base: u32,
    pub xlcm: Option<u32>,
    pub enable_parent: Option<EnableParent>,
    pub scale: Option<f32>,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
}
pub const ACHR_ORDER: &str = "ACHR: EDID? VMAD? NAME XLCM? XESP? XSCL? DATA";
impl Achr {
    pub fn read(r: &Record) -> Result<Self> {
        let mut f = Fields::new(r, b"ACHR", ACHR_ORDER)?;
        let editor_id = match f.opt(b"EDID") {
            Some(d) => Some(f.zstring(d)?),
            None => None,
        };
        let vmad = f.opt(b"VMAD").map(<[u8]>::to_vec);
        let base = take_word(&mut f, b"NAME")?;
        let xlcm = opt_word(&mut f, b"XLCM")?;
        let enable_parent = if f.at(b"XESP") {
            let d: [u8; 8] = f.fixed(b"XESP")?;
            Some(EnableParent {
                parent: u32_at(&d, 0),
                flags: d[4],
                reserved: [d[5], d[6], d[7]],
            })
        } else {
            None
        };
        let scale = if f.at(b"XSCL") {
            Some(f32::from_le_bytes(f.fixed(b"XSCL")?))
        } else {
            None
        };
        let d: [u8; 24] = f.fixed(b"DATA")?;
        f.end()?;
        Ok(Self {
            editor_id,
            vmad,
            base,
            xlcm,
            enable_parent,
            scale,
            position: std::array::from_fn(|i| f32_at(&d, 4 * i)),
            rotation: std::array::from_fn(|i| f32_at(&d, 12 + 4 * i)),
        })
    }
    pub fn encode(&self) -> Result<Vec<OwnedSubrecord>> {
        let mut v = Vec::new();
        if let Some(e) = &self.editor_id {
            v.push(OwnedSubrecord::new(b"EDID", z(e)?));
        }
        if let Some(m) = &self.vmad {
            v.push(OwnedSubrecord::new(b"VMAD", m.clone()));
        }
        v.push(OwnedSubrecord::new(b"NAME", word(self.base)));
        push_word(&mut v, b"XLCM", self.xlcm);
        if let Some(e) = &self.enable_parent {
            let mut d = word(e.parent);
            d.push(e.flags);
            d.extend(e.reserved);
            v.push(OwnedSubrecord::new(b"XESP", d));
        }
        if let Some(s) = self.scale {
            v.push(OwnedSubrecord::new(b"XSCL", floats(&[s])));
        }
        let mut d = floats(&self.position);
        d.extend(floats(&self.rotation));
        v.push(OwnedSubrecord::new(b"DATA", d));
        Ok(v)
    }
}
