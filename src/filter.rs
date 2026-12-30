//! Pure key filter (design §3.2, Q1 and Q8). Filled in by ticket 002.

use std::fmt;
use std::ops::BitOr;

/// Modifier flags for a key-down event. No CoreGraphics types leak in here.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Modifiers(u8);

impl Modifiers {
    pub const CMD: Modifiers = Modifiers(1 << 0);
    pub const CTRL: Modifiers = Modifiers(1 << 1);
    pub const OPT: Modifiers = Modifiers(1 << 2);
    pub const SHIFT: Modifiers = Modifiers(1 << 3);
    pub const CAPS: Modifiers = Modifiers(1 << 4);

    /// True when all bits of `other` are set.
    pub fn contains(self, other: Modifiers) -> bool {
        self.0 & other.0 == other.0
    }

    /// True when no flag is set.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Convert raw CoreGraphics event flags. Unrelated bits are ignored.
    pub fn from_cg(flags: u64) -> Modifiers {
        const CG_CAPS: u64 = 0x0001_0000;
        const CG_SHIFT: u64 = 0x0002_0000;
        const CG_CTRL: u64 = 0x0004_0000;
        const CG_OPT: u64 = 0x0008_0000;
        const CG_CMD: u64 = 0x0010_0000;

        let mut mods = Modifiers::default();
        if flags & CG_CMD != 0 {
            mods = mods | Modifiers::CMD;
        }
        if flags & CG_CTRL != 0 {
            mods = mods | Modifiers::CTRL;
        }
        if flags & CG_OPT != 0 {
            mods = mods | Modifiers::OPT;
        }
        if flags & CG_SHIFT != 0 {
            mods = mods | Modifiers::SHIFT;
        }
        if flags & CG_CAPS != 0 {
            mods = mods | Modifiers::CAPS;
        }
        mods
    }
}

impl BitOr for Modifiers {
    type Output = Modifiers;

    fn bitor(self, rhs: Modifiers) -> Modifiers {
        Modifiers(self.0 | rhs.0)
    }
}

/// One key-down event as the filter sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyEvent {
    pub keycode: u16,
    pub modifiers: Modifiers,
    pub autorepeat: bool,
}

impl KeyEvent {
    /// Build an event from raw CoreGraphics flags. Ticket 005 uses this.
    pub fn from_cg(keycode: u16, flags: u64, autorepeat: bool) -> KeyEvent {
        KeyEvent {
            keycode,
            modifiers: Modifiers::from_cg(flags),
            autorepeat,
        }
    }
}

/// Why a key-down event is silent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SilentReason {
    ModifierKey,
    Shortcut,
    AutoRepeat,
}

impl fmt::Display for SilentReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SilentReason::ModifierKey => "modifier key",
            SilentReason::Shortcut => "shortcut",
            SilentReason::AutoRepeat => "auto-repeat",
        })
    }
}

/// What the filter decides for a key-down event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    Play,
    Silent(SilentReason),
}

impl fmt::Display for Decision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Decision::Play => f.write_str("PLAY"),
            Decision::Silent(reason) => write!(f, "silent ({reason})"),
        }
    }
}

/// Apple virtual keycodes that are modifier-only keys (ANSI).
const MODIFIER_KEYCODES: [u16; 10] = [55, 54, 56, 60, 58, 61, 59, 62, 57, 63];

/// Decide whether a key-down event plays a sound. Pure and allocation-free.
pub fn should_play(event: &KeyEvent) -> Decision {
    if MODIFIER_KEYCODES.contains(&event.keycode) {
        return Decision::Silent(SilentReason::ModifierKey);
    }
    if event.modifiers.contains(Modifiers::CMD)
        || event.modifiers.contains(Modifiers::CTRL)
        || event.modifiers.contains(Modifiers::OPT)
    {
        return Decision::Silent(SilentReason::Shortcut);
    }
    if event.autorepeat {
        return Decision::Silent(SilentReason::AutoRepeat);
    }
    Decision::Play
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(keycode: u16, modifiers: Modifiers, autorepeat: bool) -> KeyEvent {
        KeyEvent {
            keycode,
            modifiers,
            autorepeat,
        }
    }

    #[test]
    fn plain_letter_plays() {
        assert_eq!(
            should_play(&event(0, Modifiers::default(), false)),
            Decision::Play
        );
    }

    #[test]
    fn every_modifier_keycode_is_silent_even_with_shift() {
        for keycode in [55, 54, 56, 60, 58, 61, 59, 62, 57, 63] {
            assert_eq!(
                should_play(&event(keycode, Modifiers::SHIFT, false)),
                Decision::Silent(SilentReason::ModifierKey),
                "keycode {keycode} should be a modifier key"
            );
        }
    }

    #[test]
    fn shift_key_alone_is_silent() {
        assert_eq!(
            should_play(&event(56, Modifiers::default(), false)),
            Decision::Silent(SilentReason::ModifierKey)
        );
    }

    #[test]
    fn cmd_ctrl_opt_chords_are_shortcuts() {
        for modifiers in [Modifiers::CMD, Modifiers::CTRL, Modifiers::OPT] {
            assert_eq!(
                should_play(&event(8, modifiers, false)),
                Decision::Silent(SilentReason::Shortcut)
            );
        }
    }

    #[test]
    fn cmd_wins_over_shift() {
        assert_eq!(
            should_play(&event(6, Modifiers::CMD | Modifiers::SHIFT, false)),
            Decision::Silent(SilentReason::Shortcut)
        );
    }

    #[test]
    fn shift_and_caps_lock_still_play() {
        for modifiers in [
            Modifiers::SHIFT,
            Modifiers::CAPS,
            Modifiers::SHIFT | Modifiers::CAPS,
        ] {
            assert_eq!(should_play(&event(0, modifiers, false)), Decision::Play);
        }
    }

    #[test]
    fn auto_repeat_is_silent() {
        assert_eq!(
            should_play(&event(0, Modifiers::default(), true)),
            Decision::Silent(SilentReason::AutoRepeat)
        );
    }

    #[test]
    fn modifier_key_with_auto_repeat_is_modifier_key() {
        assert_eq!(
            should_play(&event(56, Modifiers::default(), true)),
            Decision::Silent(SilentReason::ModifierKey)
        );
    }

    #[test]
    fn cmd_and_ctrl_keys_held_are_modifier_keys() {
        assert_eq!(
            should_play(&event(55, Modifiers::CMD, false)),
            Decision::Silent(SilentReason::ModifierKey)
        );
        assert_eq!(
            should_play(&event(59, Modifiers::CTRL, false)),
            Decision::Silent(SilentReason::ModifierKey)
        );
    }

    #[test]
    fn unknown_keycode_plays() {
        assert_eq!(
            should_play(&event(200, Modifiers::default(), false)),
            Decision::Play
        );
    }

    #[test]
    fn from_cg_maps_all_five_flags() {
        let mods = Modifiers::from_cg(0x001F_0000);
        assert!(mods.contains(Modifiers::CMD));
        assert!(mods.contains(Modifiers::CTRL));
        assert!(mods.contains(Modifiers::OPT));
        assert!(mods.contains(Modifiers::SHIFT));
        assert!(mods.contains(Modifiers::CAPS));
    }

    #[test]
    fn from_cg_ignores_unrelated_bits() {
        assert_eq!(Modifiers::from_cg(0x0000_0010), Modifiers::default());
        assert_eq!(Modifiers::from_cg(0x0000_0000), Modifiers::default());
    }

    #[test]
    fn key_event_from_cg_converts_keycode_flags_and_repeat() {
        let event = KeyEvent::from_cg(8, 0x0014_0000, true);
        assert_eq!(
            event,
            KeyEvent {
                keycode: 8,
                modifiers: Modifiers::CMD | Modifiers::CTRL,
                autorepeat: true,
            }
        );
    }

    #[test]
    fn display_texts_match_spec() {
        assert_eq!(SilentReason::ModifierKey.to_string(), "modifier key");
        assert_eq!(SilentReason::Shortcut.to_string(), "shortcut");
        assert_eq!(SilentReason::AutoRepeat.to_string(), "auto-repeat");
        assert_eq!(Decision::Play.to_string(), "PLAY");
        assert_eq!(
            Decision::Silent(SilentReason::Shortcut).to_string(),
            "silent (shortcut)"
        );
    }

    #[test]
    fn modifiers_helpers_work() {
        assert!(Modifiers::default().is_empty());
        assert!(!Modifiers::SHIFT.is_empty());
        assert!((Modifiers::CMD | Modifiers::SHIFT).contains(Modifiers::SHIFT));
        assert!(!Modifiers::CMD.contains(Modifiers::SHIFT));
    }
}
