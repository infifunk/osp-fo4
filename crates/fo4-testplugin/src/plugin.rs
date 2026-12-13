//! Writing a plugin from records and groups: the TES4 header (through
//! `fo4_plugin::writer::header`), records (`writer::encode_record`) and
//! groups with their sizes filled in.
use fo4_core::{Budget, Error, Limits, Result};
use fo4_plugin::writer::{self, HeaderModel, Master, OwnedSubrecord, RecordModel, Subrecord};

/// The record header's version word every test record carries: the form
/// version the base master and its add-ons of the 1.10.163 build store in
/// their headers (`docs/test-plugin.md`).
pub const FORM_VERSION: u16 = 131;
/// HEDR version: the one every add-on master of that build stores (they
/// depend on the base master as a test plugin does); the reader takes
/// both 0.95 and 1.0.
pub const HEDR_VERSION: f32 = 0.95;
/// The first object id a test plugin gives: the lowest object id of an
/// add-on master's own records in the census.
pub const FIRST_OBJECT_ID: u32 = 0x800;
/// Record header flag of a reference in a persistent children group
/// (kind 8): carried by all 30,403 interior references of persistent
/// groups in the census and by none of the 534,009 of temporary groups
/// (kind 9).
pub const PERSISTENT: u32 = 0x400;
/// Record header flag of a reference read here as initially disabled: set
/// on 1,111 interior references of the base master (1,057 without an
/// enable parent). The reading is a pending one: a test cell that places
/// a reference with it checks that the game leaves it disabled.
pub const INITIALLY_DISABLED: u32 = 0x800;
/// Record header flag of a constant GLOB (`runstate::CONSTANT_GLOBAL`).
pub const CONSTANT_GLOBAL: u32 = 0x40;
/// Group kinds: top, interior block, interior sub-block, cell children,
/// persistent children, temporary children.
pub mod kind {
    pub const TOP: u32 = 0;
    pub const INTERIOR_BLOCK: u32 = 2;
    pub const INTERIOR_SUB_BLOCK: u32 = 3;
    pub const CELL_CHILDREN: u32 = 6;
    /// A topic's lines, right after the topic (labelled with its FormID).
    pub const TOPIC_CHILDREN: u32 = 7;
    pub const PERSISTENT: u32 = 8;
    pub const TEMPORARY: u32 = 9;
    /// A quest's branches, topics and scenes, right after the quest
    /// (labelled with its FormID).
    pub const QUEST_CHILDREN: u32 = 10;
}
/// The top groups a test plugin may hold, in the order the base master
/// and its add-ons store them (the census's top group order, restricted
/// to these kinds). Topics, lines, branches and scenes have no top group
/// in the base master: each stands in its quest's children group.
pub const TOP_ORDER: [[u8; 4]; 7] = [
    *b"KYWD", *b"GLOB", *b"ACTI", *b"NPC_", *b"CELL", *b"QUST", *b"VTYP",
];
/// Record kinds written compressed: all 3,015 actor bases of the base
/// master are stored compressed, and none of its VTYP, DLBR, DIAL, INFO,
/// SCEN, QUST and ACHR records.
pub const COMPRESSED_KINDS: [[u8; 4]; 1] = [*b"NPC_"];

/// The interior block and sub-block labels of a cell's object id: its
/// last decimal digit and the one before (1,224 of 1,224 interior cells
/// of the census, base master and one add-on).
pub fn interior_block(object_id: u32) -> (i32, i32) {
    let id = (object_id & 0xff_ffff) as i32;
    (id % 10, (id / 10) % 10)
}

/// One record to write.
#[derive(Debug, Clone)]
pub struct Built {
    pub signature: [u8; 4],
    pub form_id: u32,
    pub flags: u32,
    pub subrecords: Vec<OwnedSubrecord>,
}
/// A record or a group of nodes.
#[derive(Debug, Clone)]
pub enum Node {
    Record(Built),
    Group {
        label: [u8; 4],
        kind: u32,
        children: Vec<Node>,
    },
}
impl Node {
    /// (groups, records) below and including this node.
    fn count(&self) -> (u32, u32) {
        match self {
            Node::Record(_) => (0, 1),
            Node::Group { children, .. } => children.iter().fold((1, 0), |(g, r), c| {
                let (a, b) = c.count();
                (g + a, r + b)
            }),
        }
    }
}

/// What the header holds besides the record count, which is counted.
#[derive(Debug, Clone)]
pub struct HeaderSpec {
    pub master_flag: bool,
    pub author: Option<String>,
    pub masters: Vec<String>,
    pub next_object_id: u32,
}

/// The plugin's bytes: the header, then every node in order.
pub fn write(h: &HeaderSpec, nodes: &[Node], l: &Limits, b: &Budget) -> Result<Vec<u8>> {
    let (groups, records) = nodes.iter().fold((0u32, 0u32), |(g, r), n| {
        let (a, c) = n.count();
        (g + a, r + c)
    });
    let masters: Vec<Master<'_>> = h
        .masters
        .iter()
        .map(|m| Master {
            name: m,
            data: [0; 8],
        })
        .collect();
    let author;
    let mut others = Vec::new();
    if let Some(a) = &h.author {
        author = z(a)?;
        others.push((
            1,
            Subrecord {
                signature: *b"CNAM",
                data: &author,
                extended: false,
            },
        ));
    }
    let mut out = writer::header(
        &HeaderModel {
            flags: if h.master_flag { fo4_plugin::MASTER } else { 0 },
            revision: 0,
            version: FORM_VERSION,
            unknown: 0,
            hedr_version: HEDR_VERSION,
            declared_records: groups + records,
            next_object_id: h.next_object_id,
            masters: &masters,
            others: &others,
        },
        l,
        b,
    )?;
    for n in nodes {
        node(n, &mut out, l, b)?;
    }
    Ok(out)
}

fn z(t: &str) -> Result<Vec<u8>> {
    if t.contains('\0') {
        return Err(Error::new(
            "TestViewText",
            "test plugin writer",
            0,
            "text without NUL",
            t,
        ));
    }
    let mut d = t.as_bytes().to_vec();
    d.push(0);
    Ok(d)
}

fn node(n: &Node, out: &mut Vec<u8>, l: &Limits, b: &Budget) -> Result<()> {
    match n {
        Node::Record(r) => {
            let subs: Vec<Subrecord<'_>> =
                r.subrecords.iter().map(OwnedSubrecord::borrow).collect();
            out.extend(writer::encode_record(
                &RecordModel {
                    signature: r.signature,
                    flags: r.flags,
                    form_id: r.form_id,
                    revision: 0,
                    version: FORM_VERSION,
                    unknown: 0,
                    subrecords: &subs,
                    compress: COMPRESSED_KINDS.contains(&r.signature),
                },
                l,
                &b.child(),
            )?);
        }
        Node::Group {
            label,
            kind,
            children,
        } => {
            let at = out.len();
            out.extend(b"GRUP\0\0\0\0");
            out.extend(label);
            out.extend(kind.to_le_bytes());
            out.extend([0u8; 8]);
            for c in children {
                node(c, out, l, b)?;
            }
            let size = u32::try_from(out.len() - at).map_err(|_| {
                Error::new(
                    "WriterSizeOverflow",
                    "test plugin writer",
                    at as u64,
                    "u32 group size",
                    out.len() - at,
                )
            })?;
            out[at + 4..at + 8].copy_from_slice(&size.to_le_bytes());
        }
    }
    Ok(())
}
