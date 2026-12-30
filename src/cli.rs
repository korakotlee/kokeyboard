//! Command line entry. See `openspec/changes/project-scaffold-and-tdd-harness`
//! capability `cli-interface`.

use crate::filter::{should_play, KeyEvent, Modifiers};
use crate::input_source::{current_input_source_id, map_input_source_id, sound_for_source};

/// Version printed by `--version`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// One-line usage text.
pub const USAGE: &str =
    "usage: kokeyboard <run|watch|play|current|map|explain-filter|settings|plist> [options]";

/// Exit code for success.
pub const EXIT_OK: i32 = 0;
/// Exit code for usage errors and unavailable commands.
pub const EXIT_USAGE: i32 = 2;

/// Subcommands and their help text.
const SUBCOMMANDS: [(&str, &str); 8] = [
    ("run", "run the menu bar app (default)"),
    ("watch", "show key events, filter result, and sound in the terminal"),
    ("play", "play one sound once"),
    ("current", "print the current input source"),
    ("map", "map an input source ID to a sound"),
    ("explain-filter", "print the key filter decision table"),
    ("settings", "show or change mute and volume"),
    ("plist", "print the LaunchAgent plist"),
];

/// Result of one command line call: exit code plus what to print where.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Outcome {
    fn ok(stdout: String) -> Self {
        Outcome {
            code: EXIT_OK,
            stdout,
            stderr: String::new(),
        }
    }

    fn error(stderr: String) -> Self {
        Outcome {
            code: EXIT_USAGE,
            stdout: String::new(),
            stderr,
        }
    }
}

fn version_text() -> String {
    format!("kokeyboard {VERSION}\n")
}

fn help_text() -> String {
    let mut text = format!("{USAGE}\n\nCommands:\n");
    for (name, about) in SUBCOMMANDS {
        text.push_str(&format!("  {name:<15}{about}\n"));
    }
    text.push_str("\nOptions:\n  -h, --help       show this help\n  -V, --version    show the version\n");
    text
}

fn not_implemented(command: &str) -> Outcome {
    Outcome::error(format!("kokeyboard: {command}: not implemented yet\n"))
}

fn is_subcommand(name: &str) -> bool {
    SUBCOMMANDS.iter().any(|(known, _)| *known == name)
}

/// Width of the `case` column in `explain-filter` output.
const EXPLAIN_CASE_WIDTH: usize = 25;
/// Width of the `flags` column in `explain-filter` output.
const EXPLAIN_FLAGS_WIDTH: usize = 17;

/// Format the flags cell: modifiers in fixed order, then REPEAT, or `-`.
fn flags_cell(event: &KeyEvent) -> String {
    let mut flags: Vec<&str> = Vec::new();
    if event.modifiers.contains(Modifiers::CMD) {
        flags.push("CMD");
    }
    if event.modifiers.contains(Modifiers::CTRL) {
        flags.push("CTRL");
    }
    if event.modifiers.contains(Modifiers::OPT) {
        flags.push("OPT");
    }
    if event.modifiers.contains(Modifiers::SHIFT) {
        flags.push("SHIFT");
    }
    if event.modifiers.contains(Modifiers::CAPS) {
        flags.push("CAPS");
    }
    if event.autorepeat {
        flags.push("REPEAT");
    }
    if flags.is_empty() {
        "-".to_string()
    } else {
        flags.join(",")
    }
}

/// Render one three-column decision line. Shared by table and custom mode.
fn render_decision_row(case: &str, event: &KeyEvent) -> String {
    format!(
        "{case:<EXPLAIN_CASE_WIDTH$}{flags:<EXPLAIN_FLAGS_WIDTH$}{result}\n",
        flags = flags_cell(event),
        result = should_play(event),
    )
}

fn plain_event(keycode: u16, modifiers: Modifiers, autorepeat: bool) -> KeyEvent {
    KeyEvent {
        keycode,
        modifiers,
        autorepeat,
    }
}

/// The fixed QA table from ticket 002 §11.
fn explain_table_text() -> String {
    let none = Modifiers::default();
    let rows: [(&str, KeyEvent); 10] = [
        ("letter A", plain_event(0, none, false)),
        ("shift + A", plain_event(0, Modifiers::SHIFT, false)),
        ("cmd + C", plain_event(8, Modifiers::CMD, false)),
        ("ctrl + C", plain_event(8, Modifiers::CTRL, false)),
        ("option + E", plain_event(14, Modifiers::OPT, false)),
        (
            "cmd + shift + Z",
            plain_event(6, Modifiers::CMD | Modifiers::SHIFT, false),
        ),
        ("shift key alone", plain_event(56, none, false)),
        ("caps lock key alone", plain_event(57, none, false)),
        ("letter A, hold (repeat)", plain_event(0, none, true)),
        ("letter A, caps lock on", plain_event(0, Modifiers::CAPS, false)),
    ];
    let mut text = format!(
        "{:<EXPLAIN_CASE_WIDTH$}{:<EXPLAIN_FLAGS_WIDTH$}{}\n",
        "case", "flags", "result"
    );
    for (case, event) in rows {
        text.push_str(&render_decision_row(case, &event));
    }
    text
}

fn parse_mods(list: &str) -> Result<Modifiers, String> {
    let mut mods = Modifiers::default();
    for item in list.split(',') {
        let flag = match item {
            "cmd" => Modifiers::CMD,
            "ctrl" => Modifiers::CTRL,
            "opt" => Modifiers::OPT,
            "shift" => Modifiers::SHIFT,
            "caps" => Modifiers::CAPS,
            other => return Err(format!("unknown modifier '{other}'")),
        };
        mods = mods | flag;
    }
    Ok(mods)
}

/// Parse `explain-filter` options. `Ok(None)` means table mode.
fn parse_explain_filter(args: &[String]) -> Result<Option<KeyEvent>, String> {
    let mut keycode: Option<u16> = None;
    let mut modifiers = Modifiers::default();
    let mut saw_mods = false;
    let mut repeat = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--keycode" => {
                let value = args
                    .get(i + 1)
                    .ok_or_else(|| "--keycode needs a keycode value".to_string())?;
                let parsed: u16 = value
                    .parse()
                    .map_err(|_| format!("invalid keycode '{value}'"))?;
                keycode = Some(parsed);
                i += 2;
            }
            "--mods" => {
                let value = args
                    .get(i + 1)
                    .ok_or_else(|| "--mods needs a list of modifier names".to_string())?;
                modifiers = modifiers | parse_mods(value)?;
                saw_mods = true;
                i += 2;
            }
            "--repeat" => {
                repeat = true;
                i += 1;
            }
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    match keycode {
        Some(keycode) => Ok(Some(KeyEvent {
            keycode,
            modifiers,
            autorepeat: repeat,
        })),
        None if saw_mods => Err("--mods needs --keycode".to_string()),
        None if repeat => Err("--repeat needs --keycode".to_string()),
        None => Ok(None),
    }
}

fn run_explain_filter(args: &[String]) -> Outcome {
    match parse_explain_filter(args) {
        Ok(None) => Outcome::ok(explain_table_text()),
        Ok(Some(event)) => Outcome::ok(render_decision_row(
            &format!("keycode {}", event.keycode),
            &event,
        )),
        Err(message) => Outcome::error(format!("kokeyboard: explain-filter: {message}\n")),
    }
}

/// Two-line text for `current`. `None` means the live lookup failed.
fn current_text(id: Option<&str>) -> String {
    let shown = id.unwrap_or("(unknown)");
    format!(
        "input source: {shown}\nsound: {}\n",
        sound_for_source(id).label()
    )
}

fn run_current() -> Outcome {
    Outcome::ok(current_text(current_input_source_id().as_deref()))
}

/// One-line text for `map <id>`, or a usage error for bad arguments.
fn run_map(args: &[String]) -> Outcome {
    let Some(id) = args.first() else {
        return Outcome::error("kokeyboard: map: missing input source ID\n".to_string());
    };
    if let Some(extra) = args.get(1) {
        return Outcome::error(format!("kokeyboard: map: unexpected argument '{extra}'\n"));
    }
    Outcome::ok(format!("{id} -> {}\n", map_input_source_id(id).label()))
}

/// Run the CLI with the given arguments (without the program name).
pub fn run(args: &[String]) -> Outcome {
    let Some(first) = args.first() else {
        return not_implemented("run");
    };
    match first.as_str() {
        "--version" | "-V" => Outcome::ok(version_text()),
        "--help" | "-h" => Outcome::ok(help_text()),
        "explain-filter" => run_explain_filter(&args[1..]),
        "current" => run_current(),
        "map" => run_map(&args[1..]),
        command if is_subcommand(command) => not_implemented(command),
        other => Outcome::error(format!(
            "kokeyboard: unknown command '{other}'\n{USAGE}\n"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn version_prints_name_and_version() {
        let out = run(&args(&["--version"]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stdout, "kokeyboard 0.1.0\n");
        assert_eq!(out.stderr, "");
    }

    #[test]
    fn short_version_flag_works() {
        let out = run(&args(&["-V"]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stdout, "kokeyboard 0.1.0\n");
    }

    #[test]
    fn help_lists_every_subcommand() {
        let out = run(&args(&["--help"]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stderr, "");
        assert!(out.stdout.contains("usage: kokeyboard"));
        for name in [
            "run",
            "watch",
            "play",
            "current",
            "map",
            "explain-filter",
            "settings",
            "plist",
        ] {
            assert!(out.stdout.contains(name), "help is missing {name}");
        }
    }

    #[test]
    fn short_help_flag_works() {
        let out = run(&args(&["-h"]));
        assert_eq!(out.code, 0);
        assert!(out.stdout.contains("usage: kokeyboard"));
    }

    #[test]
    fn unknown_command_prints_usage_to_stderr() {
        let out = run(&args(&["bogus"]));
        assert_eq!(out.code, 2);
        assert_eq!(out.stdout, "");
        assert!(out.stderr.contains("usage: kokeyboard"));
    }

    #[test]
    fn stubbed_subcommand_is_not_implemented() {
        let out = run(&args(&["play"]));
        assert_eq!(out.code, 2);
        assert_eq!(out.stdout, "");
        assert!(out.stderr.contains("play"));
        assert!(out.stderr.contains("not implemented yet"));
    }

    #[test]
    fn no_arguments_behaves_like_run() {
        assert_eq!(run(&args(&[])), run(&args(&["run"])));
        let out = run(&args(&[]));
        assert_eq!(out.code, 2);
        assert_eq!(out.stdout, "");
        assert!(out.stderr.contains("run"));
        assert!(out.stderr.contains("not implemented yet"));
    }

    /// Split a rendered line into its three columns (widths 25 and 17).
    fn columns(line: &str) -> (String, String, String) {
        assert!(line.len() >= 42, "line too short: {line:?}");
        let case = line[..25].trim_end().to_string();
        let flags = line[25..42].trim_end().to_string();
        let result = line[42..].trim_end().to_string();
        assert!(!flags.is_empty(), "flags column is empty: {line:?}");
        assert!(!result.is_empty(), "result column is empty: {line:?}");
        (case, flags, result)
    }

    fn rows(out: &Outcome) -> Vec<(String, String, String)> {
        out.stdout.lines().map(columns).collect()
    }

    fn row(case: &str, flags: &str, result: &str) -> (String, String, String) {
        (case.to_string(), flags.to_string(), result.to_string())
    }

    #[test]
    fn explain_filter_prints_header_and_ten_rows() {
        let out = run(&args(&["explain-filter"]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stderr, "");
        assert_eq!(out.stdout.lines().count(), 11);
        assert_eq!(
            rows(&out),
            vec![
                row("case", "flags", "result"),
                row("letter A", "-", "PLAY"),
                row("shift + A", "SHIFT", "PLAY"),
                row("cmd + C", "CMD", "silent (shortcut)"),
                row("ctrl + C", "CTRL", "silent (shortcut)"),
                row("option + E", "OPT", "silent (shortcut)"),
                row("cmd + shift + Z", "CMD,SHIFT", "silent (shortcut)"),
                row("shift key alone", "-", "silent (modifier key)"),
                row("caps lock key alone", "-", "silent (modifier key)"),
                row("letter A, hold (repeat)", "REPEAT", "silent (auto-repeat)"),
                row("letter A, caps lock on", "CAPS", "PLAY"),
            ]
        );
    }

    #[test]
    fn explain_filter_custom_ctrl() {
        let out = run(&args(&["explain-filter", "--keycode", "8", "--mods", "ctrl"]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stderr, "");
        assert_eq!(
            rows(&out),
            vec![row("keycode 8", "CTRL", "silent (shortcut)")]
        );
    }

    #[test]
    fn explain_filter_custom_cmd_shift() {
        let out = run(&args(&[
            "explain-filter",
            "--keycode",
            "8",
            "--mods",
            "cmd,shift",
        ]));
        assert_eq!(out.code, 0);
        assert_eq!(
            rows(&out),
            vec![row("keycode 8", "CMD,SHIFT", "silent (shortcut)")]
        );
    }

    #[test]
    fn explain_filter_flags_use_fixed_order() {
        let out = run(&args(&[
            "explain-filter",
            "--keycode",
            "8",
            "--mods",
            "shift,cmd",
        ]));
        assert_eq!(out.code, 0);
        assert_eq!(
            rows(&out),
            vec![row("keycode 8", "CMD,SHIFT", "silent (shortcut)")]
        );
    }

    #[test]
    fn explain_filter_plain_keycode() {
        let out = run(&args(&["explain-filter", "--keycode", "8"]));
        assert_eq!(out.code, 0);
        assert_eq!(rows(&out), vec![row("keycode 8", "-", "PLAY")]);
    }

    #[test]
    fn explain_filter_repeat_flag() {
        let out = run(&args(&["explain-filter", "--keycode", "0", "--repeat"]));
        assert_eq!(out.code, 0);
        assert_eq!(
            rows(&out),
            vec![row("keycode 0", "REPEAT", "silent (auto-repeat)")]
        );
    }

    fn assert_usage_error(out: &Outcome, needle: &str) {
        assert_eq!(out.code, 2);
        assert_eq!(out.stdout, "");
        assert!(
            out.stderr.contains(needle),
            "stderr {:?} should contain {needle:?}",
            out.stderr
        );
        assert_eq!(out.stderr.lines().count(), 1, "stderr should be one line");
    }

    #[test]
    fn explain_filter_rejects_non_numeric_keycode() {
        let out = run(&args(&["explain-filter", "--keycode", "abc"]));
        assert_usage_error(&out, "abc");
    }

    #[test]
    fn explain_filter_rejects_out_of_range_keycode() {
        let out = run(&args(&["explain-filter", "--keycode", "70000"]));
        assert_usage_error(&out, "70000");
    }

    #[test]
    fn explain_filter_rejects_unknown_modifier() {
        let out = run(&args(&["explain-filter", "--keycode", "8", "--mods", "hyper"]));
        assert_usage_error(&out, "hyper");
    }

    #[test]
    fn explain_filter_rejects_empty_modifier_item() {
        let out = run(&args(&["explain-filter", "--keycode", "8", "--mods", "cmd,,shift"]));
        assert_usage_error(&out, "unknown modifier");
    }

    #[test]
    fn explain_filter_rejects_missing_keycode_value() {
        let out = run(&args(&["explain-filter", "--keycode"]));
        assert_usage_error(&out, "--keycode");
    }

    #[test]
    fn explain_filter_rejects_missing_mods_value() {
        let out = run(&args(&["explain-filter", "--keycode", "8", "--mods"]));
        assert_usage_error(&out, "--mods");
    }

    #[test]
    fn explain_filter_rejects_unknown_option() {
        let out = run(&args(&["explain-filter", "--bogus"]));
        assert_usage_error(&out, "--bogus");
    }

    #[test]
    fn explain_filter_rejects_mods_without_keycode() {
        let out = run(&args(&["explain-filter", "--mods", "ctrl"]));
        assert_usage_error(&out, "--keycode");
    }

    #[test]
    fn explain_filter_rejects_repeat_without_keycode() {
        let out = run(&args(&["explain-filter", "--repeat"]));
        assert_usage_error(&out, "--keycode");
    }

    #[test]
    fn map_known_id_prints_english() {
        let out = run(&args(&["map", "com.apple.keylayout.US"]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stdout, "com.apple.keylayout.US -> english\n");
        assert_eq!(out.stderr, "");
    }

    #[test]
    fn map_unknown_id_prints_neutral() {
        let out = run(&args(&[
            "map",
            "com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese",
        ]));
        assert_eq!(out.code, 0);
        assert_eq!(
            out.stdout,
            "com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese -> neutral\n"
        );
        assert_eq!(out.stderr, "");
    }

    #[test]
    fn map_missing_id_is_a_usage_error() {
        let out = run(&args(&["map"]));
        assert_usage_error(&out, "missing input source ID");
    }

    #[test]
    fn map_extra_argument_is_a_usage_error() {
        let out = run(&args(&["map", "com.apple.keylayout.US", "extra"]));
        assert_usage_error(&out, "extra");
    }

    #[test]
    fn current_text_without_id_shows_unknown_and_neutral() {
        assert_eq!(
            current_text(None),
            "input source: (unknown)\nsound: neutral\n"
        );
    }

    #[test]
    fn current_text_with_thai_id_shows_thai() {
        assert_eq!(
            current_text(Some("com.apple.keylayout.Thai")),
            "input source: com.apple.keylayout.Thai\nsound: thai\n"
        );
    }

    #[test]
    fn current_command_prints_two_lines_and_exits_zero() {
        let out = run(&args(&["current"]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stderr, "");
        let lines: Vec<&str> = out.stdout.lines().collect();
        assert_eq!(lines.len(), 2, "stdout was {:?}", out.stdout);
        assert!(
            lines[0].starts_with("input source: "),
            "line 1 was {:?}",
            lines[0]
        );
        assert!(
            ["sound: english", "sound: thai", "sound: neutral"].contains(&lines[1]),
            "line 2 was {:?}",
            lines[1]
        );
    }
}
