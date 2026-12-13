//! `fo4-testplugin`: build a test plugin from a private case file, check
//! one, or write the game's own records again from the views.
//!
//! ```text
//! fo4-testplugin build CASE.json OUT_DIR
//! fo4-testplugin check PLUGIN [MANIFEST]
//! fo4-testplugin rebuild MANIFEST [CAP]
//! ```
//!
//! `build` checks the plugin (structure, read-back over stand-in masters,
//! round trip) before it writes anything to OUT_DIR: the plugin,
//! `<plugin>.ids.json` (roles and object ids), `<plugin>.scripts.json`
//! (what each named script must hold) and `<plugin>.sha256`. `check` with
//! a manifest whose plugins are the plugin's masters reads the plugin
//! over the game's masters (every FormID resolved, the top group order of
//! the first master). `rebuild` reads the manifest's first plugin.
use fo4_core::{Budget, Limits, Manifest};
use fo4_plugin::typed::Store;
use fo4_testplugin::{case, check, rebuild, sha256_hex};
use std::path::Path;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("fo4-testplugin: {msg}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let l = Limits::default();
    match args.first().map(String::as_str) {
        Some("build") if args.len() == 3 => {
            let text = match std::fs::read(&args[1]) {
                Ok(t) => t,
                Err(e) => return fail(format!("{}: {e}", args[1])),
            };
            let c: case::Case = match serde_json::from_slice(&text) {
                Ok(c) => c,
                Err(e) => return fail(format!("case file: {e}")),
            };
            let out = match case::build(&c, &l, &Budget::new(l.max_memory)) {
                Ok(o) => o,
                Err(e) => return fail(format!("{e:?}")),
            };
            let r = check::check_alone(&c.plugin, &out.bytes);
            print!("{}", r.text());
            if !r.ok() {
                return fail("the plugin fails its checks; nothing written");
            }
            let dir = Path::new(&args[2]);
            let sha = sha256_hex(&out.bytes);
            let case_sha = sha256_hex(&text);
            let ids = serde_json::to_string_pretty(&out.ids).unwrap();
            let scripts = serde_json::to_string_pretty(&out.scripts).unwrap();
            let files = [
                (c.plugin.clone(), out.bytes.clone()),
                (format!("{}.ids.json", c.plugin), ids.into_bytes()),
                (format!("{}.scripts.json", c.plugin), scripts.into_bytes()),
                (
                    format!("{}.sha256", c.plugin),
                    format!(
                        "{sha}  {}\n{case_sha}  {}\n",
                        c.plugin,
                        Path::new(&args[1]).file_name().unwrap().to_string_lossy()
                    )
                    .into_bytes(),
                ),
            ];
            for (name, bytes) in files {
                if let Err(e) = std::fs::write(dir.join(&name), bytes) {
                    return fail(format!("{name}: {e}"));
                }
            }
            println!(
                "built {} ({} bytes, {} records of ours)\nsha256 {sha}\ncase sha256 {case_sha}",
                c.plugin,
                out.bytes.len(),
                out.ids.len()
            );
            ExitCode::SUCCESS
        }
        Some("check") if args.len() == 2 || args.len() == 3 => {
            let path = Path::new(&args[1]);
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let bytes = match std::fs::read(path) {
                Ok(b) => b,
                Err(e) => return fail(format!("{}: {e}", args[1])),
            };
            let r = if args.len() == 2 {
                check::check_alone(&name, &bytes)
            } else {
                match Manifest::load(Path::new(&args[2])) {
                    Ok(m) => check::check_over(&m, path, &bytes),
                    Err(e) => return fail(format!("{e:?}")),
                }
            };
            print!("{}", r.text());
            println!("sha256 {}", sha256_hex(&bytes));
            if r.ok() {
                ExitCode::SUCCESS
            } else {
                fail(format!("{} errors", r.errors.len()))
            }
        }
        Some("rebuild") if args.len() == 2 || args.len() == 3 => {
            let m = match Manifest::load(Path::new(&args[1])) {
                Ok(m) => m,
                Err(e) => return fail(format!("{e:?}")),
            };
            let cap = match args.get(2).map(|c| c.parse::<u64>()) {
                None => None,
                Some(Ok(c)) => Some(c),
                Some(Err(e)) => return fail(format!("cap: {e}")),
            };
            let store = match Store::open(&m, &Budget::new(m.limits.max_memory)) {
                Ok(s) => s,
                Err(e) => return fail(format!("{e:?}")),
            };
            match rebuild::rebuild(&store, 0, cap) {
                Ok(r) => {
                    println!("{}", serde_json::to_string_pretty(&r).unwrap());
                    if r.iter()
                        .any(|k| k.differ > 0 || k.vmad_differ > 0 || k.equal == 0)
                    {
                        return fail("a record written again differs, or a kind has none in view");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format!("{e:?}")),
            }
        }
        _ => fail(
            "usage: build CASE.json OUT_DIR | check PLUGIN [MANIFEST] | rebuild MANIFEST [CAP]",
        ),
    }
}
