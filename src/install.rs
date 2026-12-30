//! LaunchAgent plist rendering and install helpers (design §4, Q7).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Settings pane URL for the Input Monitoring list.
const INPUT_MONITORING_PANE: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent";

/// Runs an external command. Injected so tests can record calls and fail.
pub trait Runner {
    fn run(&self, program: &str, args: &[&str]) -> Result<(), String>;
}

/// Default runner that runs real commands.
pub struct SystemRunner;

impl Runner for SystemRunner {
    fn run(&self, program: &str, args: &[&str]) -> Result<(), String> {
        let status = Command::new(program)
            .args(args)
            .status()
            .map_err(|e| format!("{program}: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("{program} exited with {status}"))
        }
    }
}

fn uid() -> u32 {
    unsafe { libc::getuid() }
}

fn app_dir(home: &Path) -> PathBuf {
    home.join("Library")
        .join("Application Support")
        .join("KoKeyboard")
}

/// Render the LaunchAgent plist for the given home directory.
pub fn render_plist(home: impl AsRef<Path>) -> String {
    let home = home.as_ref();
    let program = xml_escape(
        &home
            .join("Library")
            .join("Application Support")
            .join("KoKeyboard")
            .join("kokeyboard")
            .to_string_lossy(),
    );
    let log = xml_escape(
        &home
            .join("Library")
            .join("Logs")
            .join("KoKeyboard.log")
            .to_string_lossy(),
    );
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\"\n\
  \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n\
<dict>\n\
  <key>Label</key>              <string>com.korakot.kokeyboard</string>\n\
  <key>ProgramArguments</key>   <array>\n\
                                  <string>{program}</string>\n\
                                </array>\n\
  <key>RunAtLoad</key>          <true/>\n\
  <key>KeepAlive</key>          <true/>\n\
  <key>StandardOutPath</key>    <string>{log}</string>\n\
  <key>StandardErrorPath</key>  <string>{log}</string>\n\
</dict>\n\
</plist>\n",
    )
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

/// Path to the installed binary.
pub fn binary_path(home: impl AsRef<Path>) -> PathBuf {
    home.as_ref()
        .join("Library")
        .join("Application Support")
        .join("KoKeyboard")
        .join("kokeyboard")
}

/// Path to the LaunchAgent plist.
pub fn plist_path(home: impl AsRef<Path>) -> PathBuf {
    home.as_ref()
        .join("Library")
        .join("LaunchAgents")
        .join("com.korakot.kokeyboard.plist")
}

/// Path to the log file.
pub fn log_path(home: impl AsRef<Path>) -> PathBuf {
    home.as_ref()
        .join("Library")
        .join("Logs")
        .join("KoKeyboard.log")
}

/// Path to settings.json.
pub fn settings_path(home: impl AsRef<Path>) -> PathBuf {
    home.as_ref()
        .join("Library")
        .join("Application Support")
        .join("KoKeyboard")
        .join("settings.json")
}

/// Install the app from the running executable. Returns the PASS lines on
/// success, or the first failed step and reason.
pub fn install(home: impl AsRef<Path>, exe: &Path, runner: &dyn Runner) -> Result<String, String> {
    let home = home.as_ref();
    let mut out = String::from("PASS build (skipped, binary already built)\n");

    let binary = binary_path(home);
    fs::create_dir_all(app_dir(home))
        .and_then(|_| {
            let log_dir = log_path(home);
            fs::create_dir_all(log_dir.parent().unwrap_or(home))
        })
        .map_err(|e| format!("copy binary: {e}"))?;
    let tmp_bin = app_dir(home).join(format!(".kokeyboard.tmp.{}", std::process::id()));
    if let Err(e) = fs::copy(exe, &tmp_bin)
        .and_then(|_| fs::set_permissions(&tmp_bin, fs::Permissions::from_mode(0o755)))
        .and_then(|_| fs::rename(&tmp_bin, &binary))
    {
        let _ = fs::remove_file(&tmp_bin);
        return Err(format!("copy binary: {e}"));
    }
    out.push_str(&format!("PASS copy binary to {}\n", binary.display()));

    let plist = plist_path(home);
    if let Some(parent) = plist.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("write plist: {e}"))?;
    }
    let tmp_plist = plist.with_file_name(format!(
        ".com.korakot.kokeyboard.plist.tmp.{}",
        std::process::id()
    ));
    if let Err(e) =
        fs::write(&tmp_plist, render_plist(home)).and_then(|_| fs::rename(&tmp_plist, &plist))
    {
        let _ = fs::remove_file(&tmp_plist);
        return Err(format!("write plist: {e}"));
    }
    out.push_str("PASS write plist\n");

    let domain = format!("gui/{}", uid());
    let plist_str = plist.to_string_lossy().to_string();
    // A not-loaded agent is expected on a fresh install.
    let _ = runner.run("launchctl", &["bootout", &domain, &plist_str]);
    runner
        .run("launchctl", &["bootstrap", &domain, &plist_str])
        .map_err(|e| format!("bootstrap agent: {e}"))?;
    out.push_str("PASS bootstrap agent\n");

    runner
        .run("open", &[INPUT_MONITORING_PANE])
        .map_err(|e| format!("open Input Monitoring settings: {e}"))?;
    out.push_str("PASS open Input Monitoring settings\n");

    Ok(out)
}

/// Uninstall the app: bootout the agent, remove the plist, the Application
/// Support folder, and the log. Returns the PASS lines and the Input
/// Monitoring note, or the first failed step and reason.
pub fn uninstall(home: impl AsRef<Path>, runner: &dyn Runner) -> Result<String, String> {
    let home = home.as_ref();
    let mut out = String::new();
    let plist = plist_path(home);
    let domain = format!("gui/{}", uid());
    let plist_str = plist.to_string_lossy().to_string();
    // A not-loaded agent is tolerated, as in scripts/uninstall.sh.
    let _ = runner.run("launchctl", &["bootout", &domain, &plist_str]);
    out.push_str("PASS bootout agent\n");

    if plist.exists() {
        fs::remove_file(&plist).map_err(|e| format!("remove plist: {e}"))?;
    }
    out.push_str("PASS remove plist\n");

    let dir = app_dir(home);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("remove app support folder: {e}"))?;
    }
    out.push_str("PASS remove app support folder\n");

    let log = log_path(home);
    if log.exists() {
        fs::remove_file(&log).map_err(|e| format!("remove log: {e}"))?;
    }
    out.push_str("PASS remove log\n");
    out.push_str(
        "Note: macOS keeps the Input Monitoring entry until you remove it manually in System Settings.\n",
    );
    Ok(out)
}

/// Validate that the given string is an acceptable plist.
pub fn validate_plist(input: &str) -> Result<(), String> {
    for needle in [
        "<?xml",
        "<!DOCTYPE plist",
        "<plist version=\"1.0\">",
        "</plist>",
        "com.korakot.kokeyboard",
    ] {
        if !input.contains(needle) {
            return Err(format!("missing {needle}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_contains_required() {
        let out = render_plist("/Users/test");
        assert!(out.contains("<string>com.korakot.kokeyboard</string>"));
        assert!(out.contains(
            "<string>/Users/test/Library/Application Support/KoKeyboard/kokeyboard</string>"
        ));
        assert!(out.contains("<key>RunAtLoad</key>"));
        assert!(out.contains("<true/>"));
        assert!(out.contains("<key>KeepAlive</key>"));
        assert!(out.contains("/Users/test/Library/Logs/KoKeyboard.log"));
    }

    #[test]
    fn run_at_load_followed_by_true() {
        let out = render_plist("/Users/test");
        let idx = out.find("<key>RunAtLoad</key>").unwrap();
        let after = &out[idx..];
        assert!(after.contains("<key>RunAtLoad</key>"));
        // ensure <true/> appears after RunAtLoad key
        let pos_key = out.find("<key>RunAtLoad</key>").unwrap();
        let pos_true = out[pos_key..].find("<true/>").unwrap();
        let pos_keep = out.find("<key>KeepAlive</key>").unwrap();
        assert!(pos_key < pos_keep);
        assert!(pos_true < (pos_keep - pos_key));
    }

    #[test]
    fn keepalive_true() {
        let out = render_plist("/Users/test");
        let pos_key = out.find("<key>KeepAlive</key>").unwrap();
        let pos_true = out[pos_key..].find("<true/>").unwrap();
        assert!(pos_true < 40);
    }

    #[test]
    fn xml_escape_special() {
        let out = render_plist("/tmp/a&b c");
        assert!(out.contains("/tmp/a&amp;b c"));
        assert!(validate_plist(&out).is_ok());
    }

    #[test]
    fn deterministic() {
        let a = render_plist("/Users/test");
        let b = render_plist("/Users/test");
        assert_eq!(a, b);
    }

    #[test]
    fn path_helpers() {
        let home = "/Users/test";
        assert_eq!(
            binary_path(home),
            PathBuf::from("/Users/test/Library/Application Support/KoKeyboard/kokeyboard")
        );
        assert_eq!(
            plist_path(home),
            PathBuf::from("/Users/test/Library/LaunchAgents/com.korakot.kokeyboard.plist")
        );
        assert_eq!(
            log_path(home),
            PathBuf::from("/Users/test/Library/Logs/KoKeyboard.log")
        );
        assert_eq!(
            settings_path(home),
            PathBuf::from("/Users/test/Library/Application Support/KoKeyboard/settings.json")
        );
    }

    #[test]
    fn validate_rendered() {
        let out = render_plist("/Users/test");
        assert!(validate_plist(&out).is_ok());
    }

    #[test]
    fn validate_rejects_bad() {
        assert!(validate_plist("garbage").is_err());
    }

    use std::cell::RefCell;

    struct FakeRunner {
        calls: RefCell<Vec<String>>,
        fail_on: Option<&'static str>,
    }

    impl FakeRunner {
        fn new() -> Self {
            FakeRunner {
                calls: RefCell::new(Vec::new()),
                fail_on: None,
            }
        }

        fn failing_on(needle: &'static str) -> Self {
            FakeRunner {
                calls: RefCell::new(Vec::new()),
                fail_on: Some(needle),
            }
        }

        fn calls(&self) -> Vec<String> {
            self.calls.borrow().clone()
        }
    }

    impl Runner for FakeRunner {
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

    struct TempHome {
        dir: PathBuf,
    }

    impl TempHome {
        fn new(tag: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let dir = std::env::temp_dir().join(format!(
                "kokeyboard-install-{tag}-{}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(&dir).unwrap();
            TempHome { dir }
        }

        fn path(&self) -> &Path {
            &self.dir
        }
    }

    impl Drop for TempHome {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn source_exe(home: &Path, content: &str) -> PathBuf {
        let exe = home.join("source-kokeyboard");
        fs::write(&exe, content).unwrap();
        exe
    }

    #[test]
    fn fresh_install_copies_binary_writes_plist_and_runs_steps() {
        let home = TempHome::new("fresh");
        let exe = source_exe(home.path(), "fake binary");
        let runner = FakeRunner::new();
        let out = install(home.path(), &exe, &runner).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(
            lines,
            vec![
                "PASS build (skipped, binary already built)",
                &format!("PASS copy binary to {}", binary_path(home.path()).display()),
                "PASS write plist",
                "PASS bootstrap agent",
                "PASS open Input Monitoring settings",
            ]
        );
        assert_eq!(fs::read(binary_path(home.path())).unwrap(), b"fake binary");
        let plist = fs::read_to_string(plist_path(home.path())).unwrap();
        assert!(validate_plist(&plist).is_ok());
        let calls = runner.calls();
        let uid = uid();
        let plist_str = plist_path(home.path()).to_string_lossy().to_string();
        assert_eq!(calls.len(), 3, "calls were {calls:?}");
        assert_eq!(calls[0], format!("launchctl bootout gui/{uid} {plist_str}"));
        assert_eq!(
            calls[1],
            format!("launchctl bootstrap gui/{uid} {plist_str}")
        );
        assert!(calls[2].starts_with("open x-apple.systempreferences:"));
    }

    #[test]
    fn reinstall_boots_out_old_agent_before_bootstrap_once() {
        let home = TempHome::new("reinstall");
        let exe = source_exe(home.path(), "first");
        let runner = FakeRunner::new();
        install(home.path(), &exe, &runner).unwrap();
        fs::write(&exe, "second").unwrap();
        install(home.path(), &exe, &runner).unwrap();
        assert_eq!(fs::read(binary_path(home.path())).unwrap(), b"second");
        let calls = runner.calls();
        let bootouts = calls.iter().filter(|c| c.contains("bootout")).count();
        let bootstraps = calls.iter().filter(|c| c.contains("bootstrap")).count();
        assert_eq!(bootouts, 2, "calls were {calls:?}");
        assert_eq!(bootstraps, 2, "calls were {calls:?}");
        for pair in calls.chunks(3) {
            assert!(pair[0].contains("bootout"), "calls were {calls:?}");
            assert!(pair[1].contains("bootstrap"), "calls were {calls:?}");
        }
    }

    #[test]
    fn install_failure_stops_before_later_steps() {
        let home = TempHome::new("install-fail");
        let exe = source_exe(home.path(), "fake binary");
        // Make the LaunchAgents path a regular file so plist creation fails.
        fs::create_dir_all(home.path().join("Library")).unwrap();
        fs::write(home.path().join("Library").join("LaunchAgents"), b"x").unwrap();
        let runner = FakeRunner::new();
        let err = install(home.path(), &exe, &runner).unwrap_err();
        assert!(err.starts_with("write plist: "), "err was {err:?}");
        assert!(
            runner.calls().is_empty(),
            "later steps ran: {:?}",
            runner.calls()
        );
        assert!(binary_path(home.path()).exists());
    }

    #[test]
    fn install_bootstrap_failure_is_reported() {
        let home = TempHome::new("bootstrap-fail");
        let exe = source_exe(home.path(), "fake binary");
        let runner = FakeRunner::failing_on("bootstrap");
        let err = install(home.path(), &exe, &runner).unwrap_err();
        assert!(err.starts_with("bootstrap agent: "), "err was {err:?}");
        assert_eq!(runner.calls().len(), 2, "calls were {:?}", runner.calls());
    }

    fn installed_home(tag: &str) -> (TempHome, FakeRunner) {
        let home = TempHome::new(tag);
        let exe = source_exe(home.path(), "fake binary");
        let runner = FakeRunner::new();
        install(home.path(), &exe, &runner).unwrap();
        let _ = fs::remove_file(&exe);
        fs::create_dir_all(log_path(home.path()).parent().unwrap()).unwrap();
        fs::write(log_path(home.path()), b"log").unwrap();
        (home, runner)
    }

    #[test]
    fn uninstall_removes_files_and_prints_note() {
        let (home, runner) = installed_home("uninstall");
        let out = uninstall(home.path(), &runner).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(
            lines,
            vec![
                "PASS bootout agent",
                "PASS remove plist",
                "PASS remove app support folder",
                "PASS remove log",
                "Note: macOS keeps the Input Monitoring entry until you remove it manually in System Settings.",
            ]
        );
        assert!(!plist_path(home.path()).exists());
        assert!(!app_dir(home.path()).exists());
        assert!(!log_path(home.path()).exists());
        assert!(runner
            .calls()
            .iter()
            .any(|c| c.contains("launchctl bootout")));
    }

    #[test]
    fn uninstall_tolerates_agent_not_loaded() {
        let (home, _) = installed_home("uninstall-tolerate");
        let runner = FakeRunner::failing_on("bootout");
        let out = uninstall(home.path(), &runner);
        assert!(out.is_ok(), "err was {out:?}");
        assert!(out.unwrap().contains("PASS bootout agent"));
    }

    #[test]
    fn uninstall_stops_on_first_failed_removal() {
        let (home, runner) = installed_home("uninstall-fail");
        // Replace the plist with a non-empty directory so remove_file fails.
        fs::remove_file(plist_path(home.path())).unwrap();
        fs::create_dir_all(plist_path(home.path())).unwrap();
        fs::write(plist_path(home.path()).join("keep"), b"x").unwrap();
        let err = uninstall(home.path(), &runner).unwrap_err();
        assert!(err.starts_with("remove plist: "), "err was {err:?}");
        assert!(app_dir(home.path()).exists());
        assert!(log_path(home.path()).exists());
    }

    #[test]
    fn uninstall_on_clean_home_succeeds() {
        let home = TempHome::new("clean");
        let runner = FakeRunner::new();
        let out = uninstall(home.path(), &runner).unwrap();
        assert!(out.contains("PASS remove plist"));
        assert!(out.contains("Note: macOS keeps the Input Monitoring entry"));
    }
}
