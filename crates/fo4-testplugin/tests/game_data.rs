//! Checks that need the game's masters (ignored by default; game data is
//! not distributed). Run explicitly:
//!
//! - `FO4_MANIFEST`: a manifest whose plugins are the base master alone
//!   (read with seeks, record by record);
//! - `FO4_TESTPLUGIN`: a built test plugin whose masters are that
//!   manifest's plugins.
use fo4_core::{Budget, Manifest};
use fo4_plugin::typed::Store;
use std::path::PathBuf;

fn var(name: &str) -> PathBuf {
    PathBuf::from(
        std::env::var(name).unwrap_or_else(|_| panic!("RequiredInstallation: set {name}")),
    )
}

#[test]
#[ignore = "requires FO4_MANIFEST for a user's own installation; game data is not distributed"]
fn the_masters_records_are_written_again_byte_for_byte() {
    let m = Manifest::load(&var("FO4_MANIFEST")).unwrap();
    let store = Store::open(&m, &Budget::new(m.limits.max_memory)).unwrap();
    let r = fo4_testplugin::rebuild::rebuild(&store, 0, None).unwrap();
    for k in &r {
        println!(
            "{}\trecords {}\tin view {}\tequal {}\tvmad {}\toutside {:?}",
            k.kind, k.records, k.in_view, k.equal, k.vmad_equal, k.outside
        );
        assert_eq!((k.differ, k.vmad_differ), (0, 0), "{}", k.kind);
        assert!(k.equal > 0, "{}: no record in the view", k.kind);
    }
}

#[test]
#[ignore = "requires FO4_MANIFEST and FO4_TESTPLUGIN (a private build); game data is not distributed"]
fn the_test_plugin_reads_back_over_the_masters() {
    let m = Manifest::load(&var("FO4_MANIFEST")).unwrap();
    let path = var("FO4_TESTPLUGIN");
    let bytes = std::fs::read(&path).unwrap();
    let r = fo4_testplugin::check::check_over(&m, &path, &bytes);
    print!("{}", r.text());
    assert!(r.ok());
    assert!(r
        .unchecked
        .iter()
        .all(|u| !u.contains("naming master records")));
}
