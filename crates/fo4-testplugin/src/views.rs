//! Views of the record kinds a test plugin writes beside QUST: each reads
//! exactly the subrecords it can write again, in one fixed order, and
//! refuses anything else with a named error (`TestViewOrder`,
//! `TestViewSize`, `TestViewText`). `encode` is the inverse of `read`.
//!
//! The orders and sizes are the ones the census over the base master of
//! one installation found for these kinds (`docs/test-plugin.md`); a
//! vanilla record that holds other subrecords is outside the view and is
//! not rebuilt. What a field does in the running game is not read here.
use fo4_core::{Error, Result};
use fo4_plugin::{quest::Text, writer::OwnedSubrecord, Record};
use serde::{Deserialize, Serialize};

/// The subrecords of `r` taken in order against a grammar.
pub(crate) struct Fields<'a> {
    r: &'a Record,
    i: usize,
    grammar: &'static str,
}
impl<'a> Fields<'a> {
    pub(crate) fn new(r: &'a Record, signature: &[u8; 4], grammar: &'static str) -> Result<Self> {
        if r.signature != *signature {
            return Err(Error::new(
                "RecordTypeMismatch",
                &r.source.file,
                r.source.offset,
                String::from_utf8_lossy(signature),
                String::from_utf8_lossy(&r.signature),
            ));
        }
        Ok(Self { r, i: 0, grammar })
    }
    pub(crate) fn offset(&self) -> u64 {
        self.r
            .subrecords
            .get(self.i)
            .map_or(self.r.source.offset, |s| s.offset)
    }
    pub(crate) fn at(&self, tag: &[u8; 4]) -> bool {
        self.r.subrecords.get(self.i).map(|s| s.signature) == Some(*tag)
    }
    pub(crate) fn order(&self) -> Error {
        let found = self.r.subrecords.get(self.i).map_or_else(
            || "the end of the record".to_string(),
            |s| String::from_utf8_lossy(&s.signature).into_owned(),
        );
        Error::new(
            "TestViewOrder",
            &self.r.source.file,
            self.offset(),
            self.grammar,
            found,
        )
    }
    pub(crate) fn take(&mut self, tag: &[u8; 4]) -> Result<&'a [u8]> {
        if !self.at(tag) {
            return Err(self.order());
        }
        let r: &'a Record = self.r;
        let d = r.data(&r.subrecords[self.i]);
        self.i += 1;
        Ok(d)
    }
    pub(crate) fn opt(&mut self, tag: &[u8; 4]) -> Option<&'a [u8]> {
        if self.at(tag) {
            let r: &'a Record = self.r;
            let d = r.data(&r.subrecords[self.i]);
            self.i += 1;
            Some(d)
        } else {
            None
        }
    }
    pub(crate) fn sized<const N: usize>(&self, tag: &[u8; 4], d: &[u8]) -> Result<[u8; N]> {
        d.try_into().map_err(|_| {
            Error::new(
                "TestViewSize",
                &self.r.source.file,
                self.offset(),
                format!(
                    "{}.{} of {N} bytes",
                    tag_text(&self.r.signature),
                    tag_text(tag)
                ),
                d.len(),
            )
        })
    }
    pub(crate) fn fixed<const N: usize>(&mut self, tag: &[u8; 4]) -> Result<[u8; N]> {
        let d = self.take(tag)?;
        self.sized(tag, d)
    }
    pub(crate) fn zstring(&self, d: &[u8]) -> Result<Vec<u8>> {
        match d.split_last() {
            Some((0, t)) if !t.contains(&0) => Ok(t.to_vec()),
            _ => Err(Error::new(
                "TestViewText",
                &self.r.source.file,
                self.offset(),
                "bytes ending with one NUL",
                d.len(),
            )),
        }
    }
    pub(crate) fn text(&mut self, tag: &[u8; 4], localized: bool) -> Result<Text> {
        let d = self.take(tag)?;
        if localized {
            Ok(Text::Id(u32::from_le_bytes(self.sized(tag, d)?)))
        } else {
            Ok(Text::Bytes(self.zstring(d)?))
        }
    }
    pub(crate) fn end(&self) -> Result<()> {
        if self.i == self.r.subrecords.len() {
            Ok(())
        } else {
            Err(self.order())
        }
    }
}

pub(crate) fn tag_text(t: &[u8; 4]) -> String {
    String::from_utf8_lossy(t).into_owned()
}
pub(crate) fn z(t: &[u8]) -> Result<Vec<u8>> {
    if t.contains(&0) {
        return Err(Error::new(
            "TestViewText",
            "test plugin writer",
            0,
            "text without NUL",
            String::from_utf8_lossy(t),
        ));
    }
    let mut d = t.to_vec();
    d.push(0);
    Ok(d)
}
pub(crate) fn text(t: &Text, localized: bool) -> Result<Vec<u8>> {
    match (t, localized) {
        (Text::Id(id), true) => Ok(id.to_le_bytes().to_vec()),
        (Text::Bytes(b), false) => z(b),
        _ => Err(Error::new(
            "TestViewText",
            "test plugin writer",
            0,
            if localized {
                "a string id"
            } else {
                "text bytes"
            },
            "the other kind",
        )),
    }
}
pub(crate) fn word(v: u32) -> Vec<u8> {
    v.to_le_bytes().to_vec()
}
pub(crate) fn floats(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_le_bytes()).collect()
}
pub(crate) fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
pub(crate) fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn color_at(d: &[u8], o: usize) -> [u8; 4] {
    [d[o], d[o + 1], d[o + 2], d[o + 3]]
}

/// A global variable (GLOB): `EDID FNAM? FLTV`. The value is always
/// stored as an f32 (`vm_host_global_fltv_v1`); FNAM is one type byte,
/// kept as stored. The constant flag is in the record header.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Glob {
    pub editor_id: Vec<u8>,
    pub kind: Option<u8>,
    pub value: f32,
}
pub const GLOB_ORDER: &str = "GLOB: EDID FNAM? FLTV";
impl Glob {
    pub fn read(r: &Record) -> Result<Self> {
        let mut f = Fields::new(r, b"GLOB", GLOB_ORDER)?;
        let d = f.take(b"EDID")?;
        let editor_id = f.zstring(d)?;
        let kind = match f.opt(b"FNAM") {
            Some(d) => Some(f.sized::<1>(b"FNAM", d)?[0]),
            None => None,
        };
        let value = f32::from_le_bytes(f.fixed(b"FLTV")?);
        f.end()?;
        Ok(Self {
            editor_id,
            kind,
            value,
        })
    }
    pub fn encode(&self) -> Result<Vec<OwnedSubrecord>> {
        let mut v = vec![OwnedSubrecord::new(b"EDID", z(&self.editor_id)?)];
        if let Some(k) = self.kind {
            v.push(OwnedSubrecord::new(b"FNAM", vec![k]));
        }
        v.push(OwnedSubrecord::new(b"FLTV", floats(&[self.value])));
        Ok(v)
    }
}

/// A keyword (KYWD): `EDID CNAM TNAM`, a four-byte colour and a word,
/// both kept as stored.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kywd {
    pub editor_id: Vec<u8>,
    pub color: [u8; 4],
    pub kind: u32,
}
pub const KYWD_ORDER: &str = "KYWD: EDID CNAM TNAM";
impl Kywd {
    pub fn read(r: &Record) -> Result<Self> {
        let mut f = Fields::new(r, b"KYWD", KYWD_ORDER)?;
        let d = f.take(b"EDID")?;
        let editor_id = f.zstring(d)?;
        let color = f.fixed(b"CNAM")?;
        let kind = u32::from_le_bytes(f.fixed(b"TNAM")?);
        f.end()?;
        Ok(Self {
            editor_id,
            color,
            kind,
        })
    }
    pub fn encode(&self) -> Result<Vec<OwnedSubrecord>> {
        Ok(vec![
            OwnedSubrecord::new(b"EDID", z(&self.editor_id)?),
            OwnedSubrecord::new(b"CNAM", self.color.to_vec()),
            OwnedSubrecord::new(b"TNAM", word(self.kind)),
        ])
    }
}

/// An activator without a model (ACTI): `EDID VMAD? OBND FULL? PNAM
/// FNAM`. VMAD is kept as its bytes (read by `fo4_plugin::vmad`), OBND
/// is six i16, PNAM four bytes and FNAM a u16, both kept as stored.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Acti {
    pub editor_id: Vec<u8>,
    pub vmad: Option<Vec<u8>>,
    pub bounds: [i16; 6],
    pub name: Option<Text>,
    pub marker_color: [u8; 4],
    pub flags: u16,
}
pub const ACTI_ORDER: &str = "ACTI: EDID VMAD? OBND FULL? PNAM FNAM";
impl Acti {
    pub fn read(r: &Record, localized: bool) -> Result<Self> {
        let mut f = Fields::new(r, b"ACTI", ACTI_ORDER)?;
        let d = f.take(b"EDID")?;
        let editor_id = f.zstring(d)?;
        let vmad = f.opt(b"VMAD").map(<[u8]>::to_vec);
        let b: [u8; 12] = f.fixed(b"OBND")?;
        let bounds = std::array::from_fn(|i| i16::from_le_bytes([b[2 * i], b[2 * i + 1]]));
        let name = if f.at(b"FULL") {
            Some(f.text(b"FULL", localized)?)
        } else {
            None
        };
        let marker_color = f.fixed(b"PNAM")?;
        let flags = u16::from_le_bytes(f.fixed(b"FNAM")?);
        f.end()?;
        Ok(Self {
            editor_id,
            vmad,
            bounds,
            name,
            marker_color,
            flags,
        })
    }
    pub fn encode(&self, localized: bool) -> Result<Vec<OwnedSubrecord>> {
        let mut v = vec![OwnedSubrecord::new(b"EDID", z(&self.editor_id)?)];
        if let Some(m) = &self.vmad {
            v.push(OwnedSubrecord::new(b"VMAD", m.clone()));
        }
        v.push(OwnedSubrecord::new(
            b"OBND",
            self.bounds.iter().flat_map(|x| x.to_le_bytes()).collect(),
        ));
        if let Some(t) = &self.name {
            v.push(OwnedSubrecord::new(b"FULL", text(t, localized)?));
        }
        v.push(OwnedSubrecord::new(b"PNAM", self.marker_color.to_vec()));
        v.push(OwnedSubrecord::new(
            b"FNAM",
            self.flags.to_le_bytes().to_vec(),
        ));
        Ok(v)
    }
}

/// The 92-byte form of an interior cell's lighting (XCLL), field by field
/// at the offsets of the `CELL.XCLL` layout table (`fo4_plugin::layout`).
/// The 128- and 136-byte forms are outside the view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lighting {
    pub ambient: [u8; 4],
    pub directional: [u8; 4],
    pub fog_near_color: [u8; 4],
    pub fog_near: f32,
    pub fog_far: f32,
    pub rotation_xy: i32,
    pub rotation_z: i32,
    pub directional_fade: f32,
    pub fog_clip: f32,
    pub fog_power: f32,
    /// X+, X-, Y+, Y-, Z+, Z-.
    pub directional_ambient: [[u8; 4]; 6],
    pub specular: [u8; 4],
    pub scale: f32,
    pub fog_far_color: [u8; 4],
    pub fog_max: f32,
    pub light_fade_begin: f32,
    pub light_fade_end: f32,
    pub inherits: u32,
}
impl Lighting {
    pub const SIZE: usize = 92;
    fn from_bytes(d: &[u8; Self::SIZE]) -> Self {
        Self {
            ambient: color_at(d, 0),
            directional: color_at(d, 4),
            fog_near_color: color_at(d, 8),
            fog_near: f32_at(d, 12),
            fog_far: f32_at(d, 16),
            rotation_xy: u32_at(d, 20) as i32,
            rotation_z: u32_at(d, 24) as i32,
            directional_fade: f32_at(d, 28),
            fog_clip: f32_at(d, 32),
            fog_power: f32_at(d, 36),
            directional_ambient: std::array::from_fn(|i| color_at(d, 40 + 4 * i)),
            specular: color_at(d, 64),
            scale: f32_at(d, 68),
            fog_far_color: color_at(d, 72),
            fog_max: f32_at(d, 76),
            light_fade_begin: f32_at(d, 80),
            light_fade_end: f32_at(d, 84),
            inherits: u32_at(d, 88),
        }
    }
    fn to_bytes(&self) -> Vec<u8> {
        let mut d = Vec::with_capacity(Self::SIZE);
        d.extend(self.ambient);
        d.extend(self.directional);
        d.extend(self.fog_near_color);
        d.extend(floats(&[self.fog_near, self.fog_far]));
        d.extend(self.rotation_xy.to_le_bytes());
        d.extend(self.rotation_z.to_le_bytes());
        d.extend(floats(&[
            self.directional_fade,
            self.fog_clip,
            self.fog_power,
        ]));
        for c in &self.directional_ambient {
            d.extend(c);
        }
        d.extend(self.specular);
        d.extend(floats(&[self.scale]));
        d.extend(self.fog_far_color);
        d.extend(floats(&[
            self.fog_max,
            self.light_fade_begin,
            self.light_fade_end,
        ]));
        d.extend(self.inherits.to_le_bytes());
        d
    }
}

/// An interior cell (CELL): `EDID? FULL? DATA XCLL LTMP XCLW`. DATA is a
/// u16 of flag bits kept as stored (bit 0 is set on every interior cell
/// of the census); LTMP a FormID (0 for none); XCLW an f32.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cell {
    pub editor_id: Option<Vec<u8>>,
    pub name: Option<Text>,
    pub flags: u16,
    pub lighting: Lighting,
    pub template: u32,
    pub water_height: f32,
}
pub const CELL_ORDER: &str = "CELL: EDID? FULL? DATA XCLL(92) LTMP XCLW";
impl Cell {
    pub fn read(r: &Record, localized: bool) -> Result<Self> {
        let mut f = Fields::new(r, b"CELL", CELL_ORDER)?;
        let editor_id = match f.opt(b"EDID") {
            Some(d) => Some(f.zstring(d)?),
            None => None,
        };
        let name = if f.at(b"FULL") {
            Some(f.text(b"FULL", localized)?)
        } else {
            None
        };
        let flags = u16::from_le_bytes(f.fixed(b"DATA")?);
        let lighting = Lighting::from_bytes(&f.fixed(b"XCLL")?);
        let template = u32::from_le_bytes(f.fixed(b"LTMP")?);
        let water_height = f32::from_le_bytes(f.fixed(b"XCLW")?);
        f.end()?;
        Ok(Self {
            editor_id,
            name,
            flags,
            lighting,
            template,
            water_height,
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
        v.push(OwnedSubrecord::new(
            b"DATA",
            self.flags.to_le_bytes().to_vec(),
        ));
        v.push(OwnedSubrecord::new(b"XCLL", self.lighting.to_bytes()));
        v.push(OwnedSubrecord::new(b"LTMP", word(self.template)));
        v.push(OwnedSubrecord::new(b"XCLW", floats(&[self.water_height])));
        Ok(v)
    }
}

/// An enable parent (XESP): a FormID, a flag byte and three bytes, all
/// kept as stored (`fo4_plugin::enable`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EnableParent {
    pub parent: u32,
    pub flags: u8,
    pub reserved: [u8; 3],
}

/// A reference's primitive (XPRM): 32 bytes, eight words kept as stored.
/// Words 0 to 2 are bound words, 3 to 5 colour words, 6 a float whose
/// meaning is not read (every stored value lies in 0 to 1), 7 the kind
/// word (`REFR.XPRM` in `fo4_plugin::layout`). What a kind and the bounds
/// mean for collision or a trigger is a pending rule's matter
/// (`walk_collision_marker_box_v1`, `world_trigger_box_v1`,
/// `world_trigger_sphere_v1`), never this view's.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Primitive {
    pub bounds: [f32; 3],
    pub color: [f32; 3],
    pub word6: f32,
    pub kind: u32,
}
impl Primitive {
    pub const SIZE: usize = 32;
    pub fn from_bytes(d: &[u8; Self::SIZE]) -> Self {
        Self {
            bounds: std::array::from_fn(|i| f32_at(d, 4 * i)),
            color: std::array::from_fn(|i| f32_at(d, 12 + 4 * i)),
            word6: f32_at(d, 24),
            kind: u32_at(d, 28),
        }
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut d = floats(&self.bounds);
        d.extend(floats(&self.color));
        d.extend(floats(&[self.word6]));
        d.extend(self.kind.to_le_bytes());
        d
    }
}

/// A placed reference (REFR): `EDID? VMAD? NAME XPRM? XTRI? XESP? XSCL?
/// DATA`. NAME is the base FormID, XPRM a [`Primitive`], XTRI one word
/// kept as stored (the walk model reads it as a marker box's layer), XSCL
/// an f32 scale, DATA six f32 (position, then rotation as the existing
/// `Refr` view reads them). Each pair of these subrecords stands in the
/// order most references of the base master store it (XPRM before XESP
/// 1,187 to 29, XTRI before XESP 494 to 60, XPRM before XTRI 1,181 to 1).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Refr {
    pub editor_id: Option<Vec<u8>>,
    pub vmad: Option<Vec<u8>>,
    pub base: u32,
    pub primitive: Option<Primitive>,
    pub layer: Option<u32>,
    pub enable_parent: Option<EnableParent>,
    pub scale: Option<f32>,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
}
pub const REFR_ORDER: &str = "REFR: EDID? VMAD? NAME XPRM? XTRI? XESP? XSCL? DATA";
impl Refr {
    pub fn read(r: &Record) -> Result<Self> {
        let mut f = Fields::new(r, b"REFR", REFR_ORDER)?;
        let editor_id = match f.opt(b"EDID") {
            Some(d) => Some(f.zstring(d)?),
            None => None,
        };
        let vmad = f.opt(b"VMAD").map(<[u8]>::to_vec);
        let base = u32::from_le_bytes(f.fixed(b"NAME")?);
        let primitive = if f.at(b"XPRM") {
            Some(Primitive::from_bytes(&f.fixed(b"XPRM")?))
        } else {
            None
        };
        let layer = if f.at(b"XTRI") {
            Some(u32::from_le_bytes(f.fixed(b"XTRI")?))
        } else {
            None
        };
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
            primitive,
            layer,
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
        if let Some(p) = &self.primitive {
            v.push(OwnedSubrecord::new(b"XPRM", p.to_bytes()));
        }
        if let Some(l) = self.layer {
            v.push(OwnedSubrecord::new(b"XTRI", word(l)));
        }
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
