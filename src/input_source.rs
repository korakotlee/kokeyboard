//! Input source lookup and input source ID to sound map (design §3.3, Q2 and Q6). Filled in by ticket 003.

/// The sound set that plays for an input source.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SoundSet {
    English,
    Thai,
    Neutral,
}

impl SoundSet {
    /// Short lowercase label used in CLI output.
    pub fn label(self) -> &'static str {
        match self {
            SoundSet::English => "english",
            SoundSet::Thai => "thai",
            SoundSet::Neutral => "neutral",
        }
    }
}

/// Map an input source ID to its sound set. Exact, case-sensitive match.
pub fn map_input_source_id(id: &str) -> SoundSet {
    match id {
        "com.apple.keylayout.ABC" | "com.apple.keylayout.US" => SoundSet::English,
        "com.apple.keylayout.Thai" | "com.apple.keylayout.Thai-Puthai" => SoundSet::Thai,
        _ => SoundSet::Neutral,
    }
}

/// Map an optional live input source ID. A missing ID maps to Neutral.
pub fn sound_for_source(id: Option<&str>) -> SoundSet {
    id.map(map_input_source_id).unwrap_or(SoundSet::Neutral)
}

/// Platform lookup for the live input source ID.
mod sys {
    use std::ffi::c_void;

    use core_foundation::base::TCFType;
    use core_foundation::string::{CFString, CFStringRef};

    #[link(name = "Carbon", kind = "framework")]
    extern "C" {
        fn TISCopyCurrentKeyboardInputSource() -> *mut c_void;
        fn TISGetInputSourceProperty(source: *mut c_void, key: *const c_void) -> *mut c_void;
        static kTISPropertyInputSourceID: *const c_void;
    }

    pub fn current_input_source_id() -> Option<String> {
        // SAFETY: pointers returned by the TIS API are checked for null before use.
        // The copied source is owned by us (create rule); the property value is owned
        // by the source (get rule). Both CFString wrappers release correctly on drop.
        unsafe {
            let source_ptr = TISCopyCurrentKeyboardInputSource();
            if source_ptr.is_null() {
                return None;
            }
            let _source = CFString::wrap_under_create_rule(source_ptr as CFStringRef);
            let property_ptr = TISGetInputSourceProperty(source_ptr, kTISPropertyInputSourceID);
            if property_ptr.is_null() {
                return None;
            }
            let id = CFString::wrap_under_get_rule(property_ptr as CFStringRef);
            Some(id.to_string())
        }
    }
}

/// Read the current macOS input source ID. Returns `None` on any failure.
pub fn current_input_source_id() -> Option<String> {
    sys::current_input_source_id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_set_labels() {
        assert_eq!(SoundSet::English.label(), "english");
        assert_eq!(SoundSet::Thai.label(), "thai");
        assert_eq!(SoundSet::Neutral.label(), "neutral");
    }

    #[test]
    fn english_ids_map_to_english() {
        assert_eq!(
            map_input_source_id("com.apple.keylayout.ABC"),
            SoundSet::English
        );
        assert_eq!(
            map_input_source_id("com.apple.keylayout.US"),
            SoundSet::English
        );
    }

    #[test]
    fn thai_ids_map_to_thai() {
        assert_eq!(
            map_input_source_id("com.apple.keylayout.Thai"),
            SoundSet::Thai
        );
        assert_eq!(
            map_input_source_id("com.apple.keylayout.Thai-Puthai"),
            SoundSet::Thai
        );
    }

    #[test]
    fn other_ids_map_to_neutral() {
        for id in [
            "com.apple.keylayout.British",
            "com.apple.inputmethod.Korean.2SetKorean",
            "com.apple.PressAndHold",
        ] {
            assert_eq!(map_input_source_id(id), SoundSet::Neutral, "id {id}");
        }
    }

    #[test]
    fn empty_id_maps_to_neutral() {
        assert_eq!(map_input_source_id(""), SoundSet::Neutral);
    }

    #[test]
    fn matching_is_case_sensitive() {
        assert_eq!(
            map_input_source_id("COM.APPLE.KEYLAYOUT.THAI"),
            SoundSet::Neutral
        );
    }

    #[test]
    fn matching_has_no_prefix_logic() {
        assert_eq!(
            map_input_source_id("com.apple.keylayout.ThaiExtra"),
            SoundSet::Neutral
        );
    }

    #[test]
    fn sound_for_source_handles_none_and_some() {
        assert_eq!(sound_for_source(None), SoundSet::Neutral);
        assert_eq!(
            sound_for_source(Some("com.apple.keylayout.US")),
            SoundSet::English
        );
    }

    #[test]
    fn map_code_is_isolated_from_ffi() {
        let source = include_str!("input_source.rs");
        let (map_code, _rest) = source
            .split_once("mod sys")
            .expect("src/input_source.rs must have a `mod sys` section");
        assert!(!map_code.contains("TIS"), "map code must not mention TIS");
        assert!(!map_code.contains("extern"), "map code must not use extern");
        assert!(!map_code.contains("unsafe"), "map code must not use unsafe");
    }
}
