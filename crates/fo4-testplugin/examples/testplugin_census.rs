//! Census of the plugin structure the test-plugin writer follows, over
//! the plugin files named on the command line (read with seeks, one
//! record at a time). Prints counts only: no names, ids or texts.
//!
//! `cargo run -p fo4-testplugin --example testplugin_census -- FILE...`
use fo4_core::{Budget, FileSource, Limits, ReadAt};
use fo4_plugin::{scan_bounded, Header};
use std::collections::BTreeMap;

fn tag(t: &[u8; 4]) -> String {
    String::from_utf8_lossy(t).into_owned()
}
fn bump(m: &mut BTreeMap<String, u64>, k: String) {
    *m.entry(k).or_default() += 1;
}

fn main() {
    let files: Vec<String> = std::env::args().skip(1).collect();
    let l = Limits {
        max_records: 20_000_000,
        max_subrecords: 100_000_000,
        ..Limits::default()
    };
    for (n, f) in files.iter().enumerate() {
        let s = FileSource::open(std::path::Path::new(f)).expect("open");
        let b = Budget::new(l.max_memory);
        let name = std::path::Path::new(f)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let h = Header::read(&name, &s, &l, &b).expect("header");
        println!("== file {n}: {} bytes", s.len());
        println!(
            "header: flags {:#x} form version {} hedr {} masters {} others {}",
            h.flags,
            h.form_version,
            h.hedr_version,
            h.masters.len(),
            h.raw_subrecords.len()
        );
        println!("master DATA words: {:?}", h.master_data);
        let own = h.masters.len() as u32;
        let mut c: BTreeMap<String, u64> = BTreeMap::new();
        let mut top: Vec<String> = Vec::new();
        let mut min_own: Option<u32> = None;
        let watch: [&[u8; 4]; 7] = [
            b"GLOB", b"KYWD", b"ACTI", b"CELL", b"REFR", b"STAT", b"QUST",
        ];
        let stats = scan_bounded(&s, &h, &l, &b, |r, groups, _| {
            if r.form_id >> 24 == own {
                let id = r.form_id & 0xff_ffff;
                min_own = Some(min_own.map_or(id, |m: u32| m.min(id)));
            }
            if let Some(g) = groups.first() {
                let t = tag(&g.label);
                if top.last() != Some(&t) {
                    top.push(t);
                }
                if g.label != r.signature && groups.len() == 1 {
                    bump(
                        &mut c,
                        format!("top group label differs from record {}", tag(&r.signature)),
                    );
                }
            }
            let kinds: Vec<u32> = groups.iter().map(|g| g.kind).collect();
            for g in groups {
                bump(
                    &mut c,
                    format!("group kind {} raw tail {:02x?}", g.kind, g.raw_tail),
                );
            }
            if !watch.contains(&&r.signature) {
                return Ok(());
            }
            let sig = tag(&r.signature);
            let interior = kinds.starts_with(&[0, 2, 3]);
            let place = match (r.signature == *b"CELL", interior, kinds.last()) {
                (true, true, _) => "interior",
                (true, false, _) => "exterior",
                (false, true, Some(8)) => "interior persistent",
                (false, true, Some(9)) => "interior temporary",
                (false, true, _) => "interior other",
                (false, false, _) => "-",
            };
            if r.signature == *b"REFR" && !interior {
                return Ok(());
            }
            bump(&mut c, format!("{sig} {place} records"));
            bump(
                &mut c,
                format!(
                    "{sig} {place} header version {} unknown {}",
                    r.version, r.unknown
                ),
            );
            bump(&mut c, format!("{sig} {place} flags {:#x}", r.flags));
            let mut seq: Vec<String> = Vec::new();
            for sr in &r.subrecords {
                let t = tag(&sr.signature);
                bump(&mut c, format!("{sig} {place} {t} size {}", sr.data.len()));
                if seq.last() != Some(&t) {
                    seq.push(t);
                }
            }
            if r.signature != *b"QUST" {
                bump(&mut c, format!("{sig} {place} order {}", seq.join(" ")));
            }
            if r.signature == *b"CELL" && interior && groups.len() >= 3 {
                let block = i32::from_le_bytes(groups[1].label);
                let sub = i32::from_le_bytes(groups[2].label);
                let id = (r.form_id & 0xff_ffff) as i32;
                bump(
                    &mut c,
                    format!(
                        "CELL interior block == id % 10: {}, sub-block == (id / 10) % 10: {}",
                        block == id % 10,
                        sub == (id / 10) % 10
                    ),
                );
            }
            if place.starts_with("interior p") || place.starts_with("interior t") {
                let cell = u32::from_le_bytes(groups[groups.len() - 1].label);
                let parent = u32::from_le_bytes(groups[groups.len() - 2].label);
                bump(
                    &mut c,
                    format!(
                        "{sig} {place}: children group label == parent's label {}",
                        cell == parent
                    ),
                );
            }
            Ok(())
        })
        .expect("scan");
        println!(
            "groups {} records {} count matches HEDR {} compressed {}",
            stats.groups, stats.records, stats.count_matches, stats.compressed
        );
        println!(
            "lowest own object id: {min_own:?}; next object id {}",
            h.next_object_id
        );
        println!("top group order: {}", top.join(" "));
        for (k, v) in &c {
            println!("{v}\t{k}");
        }
    }
}
