//! The CPU render's switches at its measured level (examples/render.rs): each
//! switch it reads is in one list, the shared reading table
//! (`fo4_scene::hypotheses::READING_SWITCHES`), the render's `NOT_MAPPED`, or
//! its own (camera, output and memory switches, the level), and the refusal
//! is the measured preset's.
use std::collections::BTreeSet;

const OWN: &[&str] = &[
    "--around",
    "--at",
    "--collision-overlay",
    "--eye",
    "--eye-height",
    "--instance-ids",
    "--look",
    "--look-at",
    "--look-at-actor",
    "--look-heading",
    "--measured",
    "--strict",
    "--texture-mib",
    "--under-hypotheses",
];

/// A source as this test reads it: every line ending `\n`, whatever the
/// checkout gives (a Windows checkout may hold `\r\n`).
fn unix(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn quoted_switches(text: &str) -> BTreeSet<String> {
    text.split('"')
        .enumerate()
        .filter(|(k, p)| {
            k % 2 == 1
                && p.starts_with("--")
                && p[2..]
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        })
        .map(|(_, p)| p.to_string())
        .collect()
}

#[test]
fn every_switch_of_the_render_is_in_one_list() {
    // A checkout with `\r\n` line ends (Windows) reads the same.
    let crlf = include_str!("../examples/render.rs")
        .replace("\r\n", "\n")
        .replace('\n', "\r\n");
    assert_eq!(unix(&crlf), unix(include_str!("../examples/render.rs")));
    let src = unix(include_str!("../examples/render.rs"));
    let parse = &src[src.find("let mut rest = args[4..].iter();").unwrap()
        ..src.find("let policy = match level_name").unwrap()];
    let not_mapped = &src[src.find("const NOT_MAPPED").unwrap()..];
    let not_mapped = quoted_switches(&not_mapped[..not_mapped.find("];").unwrap()]);
    let mut switches = quoted_switches(parse);
    switches.extend(
        fo4_scene::clock::Switches::FLAGS
            .iter()
            .map(|f| f.to_string()),
    );
    let light = unix(include_str!("../../fo4-scene/src/light.rs"));
    let light = &light[light.find("const FLAGS").unwrap()..];
    switches.extend(quoted_switches(&light[..light.find("];").unwrap()]));
    let pose = unix(include_str!("../../fo4-scene/src/char_graph.rs"));
    let pose = &pose[pose.find("pub fn set_flag").unwrap()..];
    switches.extend(quoted_switches(&pose[..pose.find("_ =>").unwrap()]));
    let table: BTreeSet<&str> = fo4_scene::hypotheses::READING_SWITCHES
        .iter()
        .map(|(f, _)| *f)
        .collect();
    for f in &switches {
        let n = [
            table.contains(f.as_str()),
            not_mapped.contains(f),
            OWN.contains(&f.as_str()),
        ]
        .iter()
        .filter(|x| **x)
        .count();
        assert_eq!(n, 1, "{f}: in READING_SWITCHES, NOT_MAPPED or OWN, once");
    }
    for f in not_mapped
        .iter()
        .map(String::as_str)
        .chain(OWN.iter().copied())
    {
        assert!(switches.contains(f), "{f}: not a switch of the render");
    }
    println!("render, not mapped yet: {}", not_mapped.len());
}

#[test]
fn the_refusal_is_the_measured_presets() {
    use fo4_scene::hypotheses::{reading_refusal, refuted_note, status_word};
    let args = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
    let how = "give --under-hypotheses";
    // Refuted.
    let lying = "timeline_dead_actor_lying_placeholder_v1";
    let note = refuted_note(lying).unwrap();
    assert_eq!(
        reading_refusal(&args("--timeline t --timeline-dead-lying"), how).unwrap(),
        format!("--timeline-dead-lying: --measured turns on measured rules only, and it turns on rules that are not measured ({lying}, {note}) (take it out, or {how})")
    );
    // Pending.
    assert_eq!(status_word("frame_exposure_seen_light_v1"), Some("pending"));
    let e = reading_refusal(&args("--exposure-eye"), how).unwrap();
    assert!(e.contains("(frame_exposure_seen_light_v1, pending)"), "{e}");
    // Supported: taken.
    assert_eq!(
        status_word("xesp_child_flag_agrees_chain_v1"),
        Some("supported")
    );
    assert_eq!(
        reading_refusal(&args("--timeline t --timeline-child-flag-agrees"), how),
        None
    );
}
