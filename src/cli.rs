//! Command line entry. See `openspec/changes/project-scaffold-and-tdd-harness`
//! capability `cli-interface`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::audio::{write_sample_dir, AudioEngine};
use crate::filter::{should_play, KeyEvent, Modifiers};
use crate::input_source::{
    current_input_source_id, map_input_source_id, sound_for_source, SoundSet,
};
use crate::install;
use crate::settings::{default_settings_path, Settings};

/// Version printed by `--version`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// One-line usage text.
pub const USAGE: &str = "usage: kokeyboard <run|watch|play|current|map|explain-filter|settings|plist|gen-samples|install|uninstall> [options]";

/// Exit code for success.
pub const EXIT_OK: i32 = 0;
/// Exit code for write failures.
pub const EXIT_FAILURE: i32 = 1;
/// Exit code for usage errors and unavailable commands.
pub const EXIT_USAGE: i32 = 2;
/// Exit code when the audio output cannot be opened.
pub const EXIT_UNAVAILABLE: i32 = 3;

/// Subcommands and their help text.
const SUBCOMMANDS: [(&str, &str); 11] = [
    ("run", "run the menu bar app (default)"),
    (
        "watch",
        "show key events, filter result, and sound in the terminal",
    ),
    ("play", "play one sound once"),
    ("current", "print the current input source"),
    ("map", "map an input source ID to a sound"),
    ("explain-filter", "print the key filter decision table"),
    ("settings", "show or change mute and volume"),
    ("plist", "print the LaunchAgent plist"),
    ("gen-samples", "write the sample WAV files to a directory"),
    (
        "install",
        "install the LaunchAgent and binary from this executable",
    ),
    (
        "uninstall",
        "remove the LaunchAgent, binary, settings, and log",
    ),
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

    fn failure(stderr: String) -> Self {
        Outcome {
            code: EXIT_FAILURE,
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
    text.push_str(
        "\nOptions:\n  -h, --help       show this help\n  -V, --version    show the version\n",
    );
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
        (
            "letter A, caps lock on",
            plain_event(0, Modifiers::CAPS, false),
        ),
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

/// Parsed options for `play`.
struct PlayOptions {
    sound: SoundSet,
    volume: f32,
    repeat: usize,
    interval_ms: u64,
    stats: bool,
}

fn parse_sound(name: &str) -> Option<SoundSet> {
    match name {
        "english" => Some(SoundSet::English),
        "thai" => Some(SoundSet::Thai),
        "neutral" => Some(SoundSet::Neutral),
        _ => None,
    }
}

/// Parse `play` arguments. Validation happens before any audio is opened.
fn parse_play(args: &[String]) -> Result<PlayOptions, String> {
    let Some(first) = args.first() else {
        return Err("missing sound name (english, thai, neutral)".to_string());
    };
    let Some(sound) = parse_sound(first) else {
        return Err(format!("unknown sound '{first}'"));
    };
    let mut options = PlayOptions {
        sound,
        volume: 0.5,
        repeat: 1,
        interval_ms: 0,
        stats: false,
    };
    let mut i = 1;
    while i < args.len() {
        let arg = args[i].as_str();
        let value = || {
            args.get(i + 1)
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg {
            "--volume" => {
                let raw = value()?;
                let parsed: f32 = raw.parse().map_err(|_| format!("invalid volume '{raw}'"))?;
                if !(0.0..=1.0).contains(&parsed) {
                    return Err(format!("volume '{raw}' is out of range 0.0 to 1.0"));
                }
                options.volume = parsed;
                i += 2;
            }
            "--repeat" => {
                let raw = value()?;
                let parsed: usize = raw.parse().map_err(|_| format!("invalid repeat '{raw}'"))?;
                if parsed < 1 {
                    return Err(format!("--repeat must be at least 1, got '{raw}'"));
                }
                options.repeat = parsed;
                i += 2;
            }
            "--interval-ms" => {
                let raw = value()?;
                let parsed: u64 = raw
                    .parse()
                    .map_err(|_| format!("invalid interval '{raw}'"))?;
                options.interval_ms = parsed;
                i += 2;
            }
            "--stats" => {
                options.stats = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option '{other}'"));
            }
            other => return Err(format!("unexpected argument '{other}'")),
        }
    }
    Ok(options)
}

/// The one-line summary printed at the end of `play`.
fn summary_line(
    sound: SoundSet,
    duration_ms: u32,
    device: &str,
    rate: u32,
    started: u64,
    dropped: u64,
) -> String {
    format!(
        "sound: {}  duration: {duration_ms} ms  device: \"{device}\"  {rate} Hz  voices started: {started}  voices dropped: {dropped}",
        sound.label()
    )
}

/// One `--stats` progress line, printed after start `index` (0-based).
fn progress_line(index: usize, active: u64, started: u64, dropped: u64) -> String {
    format!(
        "start {}: active: {active}  started: {started}  dropped: {dropped}",
        index + 1
    )
}

/// `play <sound> [options]`: play one sample and print a summary line.
fn run_play(args: &[String]) -> Outcome {
    let options = match parse_play(args) {
        Ok(options) => options,
        Err(message) => return Outcome::error(format!("kokeyboard: play: {message}\n")),
    };
    let engine = match AudioEngine::start(options.volume, false) {
        Ok(engine) => engine,
        Err(error) => {
            return Outcome {
                code: EXIT_UNAVAILABLE,
                stdout: String::new(),
                stderr: format!("kokeyboard: play: audio output unavailable: {error}\n"),
            };
        }
    };
    let mut stdout = String::new();
    for index in 0..options.repeat {
        engine.play(options.sound);
        if options.interval_ms > 0 {
            std::thread::sleep(Duration::from_millis(options.interval_ms));
        }
        if options.stats {
            std::thread::sleep(Duration::from_millis(2));
            stdout.push_str(&progress_line(
                index,
                engine.active(),
                engine.started(),
                engine.dropped(),
            ));
            stdout.push('\n');
        }
    }
    let duration_ms = engine.duration_ms(options.sound);
    std::thread::sleep(Duration::from_millis(duration_ms as u64 + 250));
    stdout.push_str(&summary_line(
        options.sound,
        duration_ms,
        engine.device_name(),
        engine.sample_rate(),
        engine.started(),
        engine.dropped(),
    ));
    stdout.push('\n');
    Outcome::ok(stdout)
}

/// `gen-samples <dir>`: write the three sample WAV files to a directory.
fn run_gen_samples(args: &[String]) -> Outcome {
    let Some(dir) = args.first() else {
        return Outcome::error("kokeyboard: gen-samples: missing directory\n".to_string());
    };
    if let Some(extra) = args.get(1) {
        return Outcome::error(format!(
            "kokeyboard: gen-samples: unexpected argument '{extra}'\n"
        ));
    }
    if dir.starts_with('-') {
        return Outcome::error(format!("kokeyboard: gen-samples: unknown option '{dir}'\n"));
    }
    let dir_path = Path::new(dir);
    let mut stdout = String::new();
    for sound in [SoundSet::English, SoundSet::Thai, SoundSet::Neutral] {
        match write_sample_dir(dir_path, sound) {
            Ok(path) => stdout.push_str(&format!("wrote {}\n", path.display())),
            Err(message) => {
                return Outcome {
                    code: EXIT_FAILURE,
                    stdout: String::new(),
                    stderr: format!("kokeyboard: gen-samples: {message}\n"),
                };
            }
        }
    }
    Outcome::ok(stdout)
}

/// `settings show`: print the path and current values.
fn run_settings_show() -> Outcome {
    let path = default_settings_path();
    let settings = Settings::load(&path);
    let mut stdout = String::new();
    stdout.push_str(&format!("path: {}\n", path.display()));
    stdout.push_str(&format!(
        "muted: {}  volume: {:.2}\n",
        settings.muted, settings.volume
    ));
    Outcome::ok(stdout)
}

/// `settings set [options]`: save and print new values.
fn run_settings_set(args: &[String]) -> Outcome {
    let mut muted: Option<bool> = None;
    let mut volume: Option<f32> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--muted" => {
                let raw = match args.get(i + 1) {
                    Some(v) => v.clone(),
                    None => {
                        return Outcome::error(
                            "kokeyboard: settings: --muted needs a value\n".to_string(),
                        )
                    }
                };
                match raw.as_str() {
                    "true" => muted = Some(true),
                    "false" => muted = Some(false),
                    _ => {
                        return Outcome::error(format!(
                            "kokeyboard: settings: invalid muted value '{raw}'\n"
                        ))
                    }
                }
                i += 2;
            }
            "--volume" => {
                let raw = match args.get(i + 1) {
                    Some(v) => v.clone(),
                    None => {
                        return Outcome::error(
                            "kokeyboard: settings: --volume needs a value\n".to_string(),
                        )
                    }
                };
                let parsed: f32 = match raw.parse() {
                    Ok(v) => v,
                    Err(_) => {
                        return Outcome::error(format!(
                            "kokeyboard: settings: invalid volume '{raw}'\n"
                        ))
                    }
                };
                if !(0.0..=1.0).contains(&parsed) {
                    return Outcome::error(format!(
                        "kokeyboard: settings: volume '{raw}' is out of range 0.0 to 1.0\n"
                    ));
                }
                volume = Some(parsed);
                i += 2;
            }
            other if other.starts_with('-') => {
                return Outcome::error(format!("kokeyboard: settings: unknown option '{other}'\n"))
            }
            other => {
                return Outcome::error(format!(
                    "kokeyboard: settings: unexpected argument '{other}'\n"
                ))
            }
        }
    }
    let path = default_settings_path();
    let mut settings = Settings::load(&path);
    if let Some(m) = muted {
        settings.muted = m;
    }
    if let Some(v) = volume {
        settings.volume = v;
    }
    if let Err(e) = settings.save(&path) {
        return Outcome {
            code: EXIT_FAILURE,
            stdout: String::new(),
            stderr: format!("kokeyboard: settings: {e}\n"),
        };
    }
    Outcome::ok(format!(
        "muted: {}  volume: {:.2}\n",
        settings.muted, settings.volume
    ))
}

fn run_settings(args: &[String]) -> Outcome {
    let Some(sub) = args.first() else {
        return Outcome::error(
            "kokeyboard: settings: missing subcommand (show or set)\n".to_string(),
        );
    };
    match sub.as_str() {
        "show" => {
            if args.len() > 2 {
                return Outcome::error(format!(
                    "kokeyboard: settings: unexpected argument '{}'\n",
                    args[2]
                ));
            }
            run_settings_show()
        }
        "set" => run_settings_set(&args[1..]),
        other => Outcome::error(format!(
            "kokeyboard: settings: unknown subcommand '{other}'\n"
        )),
    }
}

/// `plist [--home <path>]`: print the LaunchAgent plist.
fn run_plist(args: &[String]) -> Outcome {
    let mut home: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--home" => {
                let value = match args.get(i + 1) {
                    Some(v) => v.clone(),
                    None => {
                        return Outcome::error(
                            "kokeyboard: plist: --home needs a value\n".to_string(),
                        )
                    }
                };
                home = Some(value);
                i += 2;
            }
            other if other.starts_with('-') => {
                return Outcome::error(format!("kokeyboard: plist: unknown option '{other}'\n"));
            }
            other => {
                return Outcome::error(format!(
                    "kokeyboard: plist: unexpected argument '{other}'\n"
                ));
            }
        }
    }
    let home = home.unwrap_or_else(|| std::env::var("HOME").unwrap_or_else(|_| ".".to_string()));
    Outcome::ok(install::render_plist(&home))
}

/// Run the CLI with the given arguments (without the program name).
pub fn run(args: &[String]) -> Outcome {
    run_with(args, &RealEnvironment)
}

/// System inputs the install and uninstall handlers need. Tests inject a fake.
trait Environment {
    fn home(&self) -> PathBuf;
    fn current_exe(&self) -> Result<PathBuf, String>;
    fn runner(&self) -> &dyn install::Runner;
}

static SYSTEM_RUNNER: install::SystemRunner = install::SystemRunner;

struct RealEnvironment;

impl Environment for RealEnvironment {
    fn home(&self) -> PathBuf {
        resolve_home(
            std::env::var("KOKEYBOARD_HOME").ok(),
            std::env::var("HOME").ok(),
        )
    }

    fn current_exe(&self) -> Result<PathBuf, String> {
        std::env::current_exe().map_err(|e| e.to_string())
    }

    fn runner(&self) -> &dyn install::Runner {
        &SYSTEM_RUNNER
    }
}

/// `KOKEYBOARD_HOME` wins over `$HOME`, matching scripts/install.sh.
fn resolve_home(override_home: Option<String>, home: Option<String>) -> PathBuf {
    if let Some(dir) = override_home.filter(|dir| !dir.is_empty()) {
        return PathBuf::from(dir);
    }
    match home.filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from("."),
    }
}

fn run_install_with(args: &[String], env: &dyn Environment) -> Outcome {
    if let Some(extra) = args.first() {
        return Outcome::error(format!(
            "kokeyboard: install: unexpected argument '{extra}'\n"
        ));
    }
    let exe = match env.current_exe() {
        Ok(path) => path,
        Err(error) => {
            return Outcome::failure(format!(
                "kokeyboard: install: current executable: {error}\n"
            ))
        }
    };
    match install::install(env.home(), &exe, env.runner()) {
        Ok(stdout) => Outcome::ok(stdout),
        Err(message) => Outcome::failure(format!("kokeyboard: install: {message}\n")),
    }
}

fn run_uninstall_with(args: &[String], env: &dyn Environment) -> Outcome {
    if let Some(extra) = args.first() {
        return Outcome::error(format!(
            "kokeyboard: uninstall: unexpected argument '{extra}'\n"
        ));
    }
    match install::uninstall(env.home(), env.runner()) {
        Ok(stdout) => Outcome::ok(stdout),
        Err(message) => Outcome::failure(format!("kokeyboard: uninstall: {message}\n")),
    }
}

fn run_with(args: &[String], env: &dyn Environment) -> Outcome {
    let Some(first) = args.first() else {
        let code = crate::menubar::run_app();
        return Outcome {
            code,
            stdout: String::new(),
            stderr: String::new(),
        };
    };
    match first.as_str() {
        "--version" | "-V" => Outcome::ok(version_text()),
        "--help" | "-h" => Outcome::ok(help_text()),
        "explain-filter" => run_explain_filter(&args[1..]),
        "current" => run_current(),
        "map" => run_map(&args[1..]),
        "play" => run_play(&args[1..]),
        "gen-samples" => run_gen_samples(&args[1..]),
        "settings" => run_settings(&args[1..]),
        "plist" => run_plist(&args[1..]),
        "install" | "--install" => run_install_with(&args[1..], env),
        "uninstall" | "--uninstall" => run_uninstall_with(&args[1..], env),
        "run" => {
            let code = crate::menubar::run_app();
            Outcome {
                code,
                stdout: String::new(),
                stderr: String::new(),
            }
        }
        "watch" => {
            let settings = Settings::load(default_settings_path());
            let engine = match AudioEngine::start(settings.volume, settings.muted) {
                Ok(engine) => engine,
                Err(error) => {
                    return Outcome {
                        code: EXIT_UNAVAILABLE,
                        stdout: String::new(),
                        stderr: format!("kokeyboard: watch: audio output unavailable: {error}\n"),
                    };
                }
            };
            let code = crate::tap::run_watch(engine, Box::new(std::io::stdout()));
            Outcome {
                code,
                stdout: String::new(),
                stderr: String::new(),
            }
        }
        command if is_subcommand(command) => not_implemented(command),
        other => Outcome::error(format!("kokeyboard: unknown command '{other}'\n{USAGE}\n")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn with_env_path<F: FnOnce()>(f: F) {
        let _lock = ENV_LOCK.lock().unwrap();
        let path = std::env::temp_dir().join(format!(
            "kokeyboard-cli-settings-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::env::set_var("KOKEYBOARD_SETTINGS_PATH", &path);
        let _ = std::fs::remove_file(&path);
        f();
        std::env::remove_var("KOKEYBOARD_SETTINGS_PATH");
        let _ = std::fs::remove_file(&path);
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
            "gen-samples",
            "install",
            "uninstall",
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
    fn help_lists_gen_samples() {
        let out = run(&args(&["--help"]));
        assert_eq!(out.code, 0);
        assert!(out.stdout.contains("gen-samples"));
    }

    #[test]
    fn play_missing_sound_is_a_usage_error() {
        let out = run(&args(&["play"]));
        assert_usage_error(&out, "missing sound name");
    }

    #[test]
    fn play_unknown_sound_is_a_usage_error() {
        let out = run(&args(&["play", "klingon"]));
        assert_usage_error(&out, "klingon");
    }

    #[test]
    fn play_volume_out_of_range_is_a_usage_error() {
        let out = run(&args(&["play", "english", "--volume", "1.5"]));
        assert_usage_error(&out, "1.5");
    }

    #[test]
    fn play_volume_not_a_number_is_a_usage_error() {
        let out = run(&args(&["play", "english", "--volume", "abc"]));
        assert_usage_error(&out, "abc");
    }

    #[test]
    fn play_repeat_zero_is_a_usage_error() {
        let out = run(&args(&["play", "english", "--repeat", "0"]));
        assert_usage_error(&out, "--repeat");
    }

    #[test]
    fn play_repeat_not_a_number_is_a_usage_error() {
        let out = run(&args(&["play", "english", "--repeat", "x"]));
        assert_usage_error(&out, "x");
    }

    #[test]
    fn play_interval_negative_is_a_usage_error() {
        let out = run(&args(&["play", "english", "--interval-ms", "-1"]));
        assert_usage_error(&out, "-1");
    }

    #[test]
    fn play_interval_not_a_number_is_a_usage_error() {
        let out = run(&args(&["play", "english", "--interval-ms", "x"]));
        assert_usage_error(&out, "x");
    }

    #[test]
    fn play_unknown_option_is_a_usage_error() {
        let out = run(&args(&["play", "english", "--bogus"]));
        assert_usage_error(&out, "--bogus");
    }

    #[test]
    fn play_option_missing_value_is_a_usage_error() {
        for option in ["--volume", "--repeat", "--interval-ms"] {
            let out = run(&args(&["play", "english", option]));
            assert_usage_error(&out, option);
        }
    }

    #[test]
    fn play_summary_line_format() {
        let line = summary_line(SoundSet::English, 70, "MacBook Pro Speakers", 48000, 1, 0);
        assert_eq!(
            line,
            "sound: english  duration: 70 ms  device: \"MacBook Pro Speakers\"  48000 Hz  voices started: 1  voices dropped: 0"
        );
    }

    #[test]
    fn play_progress_line_format() {
        let line = progress_line(0, 1, 1, 0);
        assert_eq!(line, "start 1: active: 1  started: 1  dropped: 0");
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
        let out = run(&args(&[
            "explain-filter",
            "--keycode",
            "8",
            "--mods",
            "ctrl",
        ]));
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
        let out = run(&args(&[
            "explain-filter",
            "--keycode",
            "8",
            "--mods",
            "hyper",
        ]));
        assert_usage_error(&out, "hyper");
    }

    #[test]
    fn explain_filter_rejects_empty_modifier_item() {
        let out = run(&args(&[
            "explain-filter",
            "--keycode",
            "8",
            "--mods",
            "cmd,,shift",
        ]));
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
    fn gen_samples_missing_directory_is_a_usage_error() {
        let out = run(&args(&["gen-samples"]));
        assert_usage_error(&out, "missing directory");
    }

    #[test]
    fn gen_samples_extra_argument_is_a_usage_error() {
        let out = run(&args(&["gen-samples", "a", "b"]));
        assert_usage_error(&out, "b");
    }

    #[test]
    fn gen_samples_option_like_argument_is_a_usage_error() {
        let out = run(&args(&["gen-samples", "--x"]));
        assert_usage_error(&out, "--x");
    }

    #[test]
    fn gen_samples_writes_three_files_and_prints_paths() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("kokeyboard-cli-{}-{nanos}", std::process::id()));
        let dir_str = dir.to_string_lossy().to_string();
        let out = run(&args(&["gen-samples", &dir_str]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stderr, "");
        let lines: Vec<&str> = out.stdout.lines().collect();
        assert_eq!(lines.len(), 3, "stdout was {:?}", out.stdout);
        for sound in ["english", "thai", "neutral"] {
            let path = dir.join(format!("{sound}.wav"));
            assert!(path.exists(), "{} missing", path.display());
            assert!(
                out.stdout.contains(&path.display().to_string()),
                "stdout {:?} should name {}",
                out.stdout,
                path.display()
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gen_samples_write_error_exits_one() {
        // A path under a regular file cannot be created.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!(
            "kokeyboard-cli-file-{}-{nanos}",
            std::process::id()
        ));
        std::fs::write(&base, b"not a directory").unwrap();
        let target = base.join("sub");
        let out = run(&args(&[
            "gen-samples",
            &target.to_string_lossy().to_string(),
        ]));
        assert_eq!(out.code, 1);
        assert_eq!(out.stdout, "");
        assert!(out.stderr.starts_with("kokeyboard: gen-samples: "));
        assert_eq!(out.stderr.lines().count(), 1);
        let _ = std::fs::remove_file(&base);
    }

    #[test]
    fn settings_show_prints_path_and_defaults() {
        with_env_path(|| {
            let out = run(&args(&["settings", "show"]));
            assert_eq!(out.code, 0);
            assert_eq!(out.stderr, "");
            assert!(out.stdout.contains("path: "));
            assert!(out.stdout.contains("muted: false  volume: 0.50"));
        });
    }

    #[test]
    fn settings_set_volume_updates_and_prints() {
        with_env_path(|| {
            let out = run(&args(&[
                "settings", "set", "--volume", "0.8", "--muted", "false",
            ]));
            assert_eq!(out.code, 0);
            assert_eq!(out.stdout, "muted: false  volume: 0.80\n");
            let out = run(&args(&["settings", "show"]));
            assert!(out.stdout.contains("muted: false  volume: 0.80"));
        });
    }

    #[test]
    fn settings_set_rejects_out_of_range_volume() {
        with_env_path(|| {
            let out = run(&args(&["settings", "set", "--volume", "9"]));
            assert_eq!(out.code, 2);
            assert_eq!(out.stdout, "");
            assert!(out.stderr.contains("9"));
        });
    }

    #[test]
    fn settings_missing_subcommand_is_usage_error() {
        let out = run(&args(&["settings"]));
        assert_eq!(out.code, 2);
        assert_eq!(out.stdout, "");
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

    #[test]
    fn plist_with_home_prints_rendered() {
        let out = run(&args(&["plist", "--home", "/tmp/x"]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stderr, "");
        assert_eq!(out.stdout, crate::install::render_plist("/tmp/x"));
    }

    #[test]
    fn plist_missing_home_value_is_usage_error() {
        let out = run(&args(&["plist", "--home"]));
        assert_eq!(out.code, 2);
        assert_eq!(out.stdout, "");
        assert!(out.stderr.contains("--home"));
    }

    #[test]
    fn plist_no_home_exits_zero() {
        let out = run(&args(&["plist"]));
        assert_eq!(out.code, 0);
        assert_eq!(out.stderr, "");
        assert!(!out.stdout.is_empty());
    }

    use std::cell::RefCell;
    use std::path::PathBuf;

    struct FakeRunner {
        calls: RefCell<Vec<String>>,
        fail_on: Option<&'static str>,
    }

    impl install::Runner for FakeRunner {
        fn run(&self, program: &str, args: &[&str]) -> Result<(), String> {
            let line = format!("{program} {}", args.join(" "));
            self.calls.borrow_mut().push(line.clone());
            if let Some(needle) = self.fail_on {
                if line.contains(needle) {
                    return Err(format!("{program} failed"));
                }
            }
            Ok(())
        }
    }

    struct FakeEnv {
        home: PathBuf,
        exe: PathBuf,
        runner: FakeRunner,
    }

    impl Environment for FakeEnv {
        fn home(&self) -> PathBuf {
            self.home.clone()
        }

        fn current_exe(&self) -> Result<PathBuf, String> {
            Ok(self.exe.clone())
        }

        fn runner(&self) -> &dyn install::Runner {
            &self.runner
        }
    }

    impl FakeEnv {
        fn new(tag: &str, fail_on: Option<&'static str>) -> (Self, PathBuf) {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let home = std::env::temp_dir().join(format!(
                "kokeyboard-cli-install-{tag}-{}-{nanos}",
                std::process::id()
            ));
            std::fs::create_dir_all(&home).unwrap();
            let exe = home.join("source-kokeyboard");
            std::fs::write(&exe, b"fake binary").unwrap();
            let env = FakeEnv {
                home: home.clone(),
                exe,
                runner: FakeRunner {
                    calls: RefCell::new(Vec::new()),
                    fail_on,
                },
            };
            (env, home)
        }

        fn calls(&self) -> Vec<String> {
            self.runner.calls.borrow().clone()
        }
    }

    #[test]
    fn install_by_subcommand_and_flag_both_run_the_flow() {
        for form in ["install", "--install"] {
            let (env, home) = FakeEnv::new("ok", None);
            let out = run_with(&args(&[form]), &env);
            assert_eq!(out.code, 0, "{form}: stderr {:?}", out.stderr);
            assert_eq!(out.stderr, "");
            assert!(out.stdout.contains("PASS build"));
            assert!(out.stdout.contains("PASS bootstrap agent"));
            assert!(install::binary_path(&home).exists());
            assert!(install::plist_path(&home).exists());
            let calls = env.calls();
            assert!(
                calls.iter().any(|c| c.contains("bootstrap")),
                "{form}: {calls:?}"
            );
            assert!(
                calls.iter().any(|c| c.starts_with("open ")),
                "{form}: {calls:?}"
            );
            let _ = std::fs::remove_dir_all(&home);
        }
    }

    #[test]
    fn uninstall_by_subcommand_and_flag_both_run_the_flow() {
        for form in ["uninstall", "--uninstall"] {
            let (env, home) = FakeEnv::new("un", None);
            let installed = run_with(&args(&["install"]), &env);
            assert_eq!(installed.code, 0);
            let out = run_with(&args(&[form]), &env);
            assert_eq!(out.code, 0, "{form}: stderr {:?}", out.stderr);
            assert_eq!(out.stderr, "");
            assert!(out.stdout.contains("PASS bootout agent"));
            assert!(out.stdout.contains("PASS remove log"));
            assert!(out.stdout.contains("Input Monitoring entry"));
            assert!(!install::binary_path(&home).exists());
            assert!(!install::plist_path(&home).exists());
            let _ = std::fs::remove_dir_all(&home);
        }
    }

    #[test]
    fn install_and_uninstall_reject_extra_arguments() {
        for form in ["install", "--install", "uninstall", "--uninstall"] {
            let (env, home) = FakeEnv::new("extra", None);
            let out = run_with(&args(&[form, "extra"]), &env);
            assert_usage_error(&out, "extra");
            assert!(env.calls().is_empty(), "{form} ran commands");
            let _ = std::fs::remove_dir_all(&home);
        }
    }

    #[test]
    fn install_failure_exits_one_with_no_stdout() {
        for form in ["install", "--install"] {
            let (env, home) = FakeEnv::new("fail", Some("bootstrap"));
            let out = run_with(&args(&[form]), &env);
            assert_eq!(out.code, 1);
            assert_eq!(out.stdout, "");
            assert!(
                out.stderr.starts_with("kokeyboard: install: "),
                "{:?}",
                out.stderr
            );
            assert_eq!(out.stderr.lines().count(), 1, "stderr was {:?}", out.stderr);
            assert!(!env.calls().iter().any(|c| c.starts_with("open ")));
            let _ = std::fs::remove_dir_all(&home);
        }
    }

    #[test]
    fn uninstall_failure_exits_one_with_no_stdout() {
        let (env, home) = FakeEnv::new("unfail", None);
        let installed = run_with(&args(&["install"]), &env);
        assert_eq!(installed.code, 0);
        // Make the plist a non-empty directory so removal fails.
        let plist = install::plist_path(&home);
        std::fs::remove_file(&plist).unwrap();
        std::fs::create_dir_all(&plist).unwrap();
        std::fs::write(plist.join("keep"), b"x").unwrap();
        for form in ["uninstall", "--uninstall"] {
            let out = run_with(&args(&[form]), &env);
            assert_eq!(out.code, 1);
            assert_eq!(out.stdout, "");
            assert!(
                out.stderr.starts_with("kokeyboard: uninstall: "),
                "{:?}",
                out.stderr
            );
            assert_eq!(out.stderr.lines().count(), 1, "stderr was {:?}", out.stderr);
        }
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn resolve_home_prefers_override_then_home() {
        assert_eq!(
            resolve_home(
                Some("/tmp/override".to_string()),
                Some("/Users/x".to_string())
            ),
            PathBuf::from("/tmp/override")
        );
        assert_eq!(
            resolve_home(Some(String::new()), Some("/Users/x".to_string())),
            PathBuf::from("/Users/x")
        );
        assert_eq!(
            resolve_home(None, Some("/Users/x".to_string())),
            PathBuf::from("/Users/x")
        );
        assert_eq!(resolve_home(None, None), PathBuf::from("."));
    }
}
