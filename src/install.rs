//! LaunchAgent plist rendering and install helpers (design §4, Q7).

use std::path::{Path, PathBuf};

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
}
