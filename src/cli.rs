//! Command line entry. See `openspec/changes/project-scaffold-and-tdd-harness`
//! capability `cli-interface`.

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

/// Run the CLI with the given arguments (without the program name).
pub fn run(args: &[String]) -> Outcome {
    let Some(first) = args.first() else {
        return not_implemented("run");
    };
    match first.as_str() {
        "--version" | "-V" => Outcome::ok(version_text()),
        "--help" | "-h" => Outcome::ok(help_text()),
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
}
