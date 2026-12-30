//! KoKeyboard library: pure logic plus macOS adapters, split so tests can run
//! without permissions or audio devices. See `docs/kokeyboard-design.md` §5.

pub mod audio;
pub mod cli;
pub mod filter;
pub mod input_source;
pub mod install;
pub mod menubar;
pub mod settings;
pub mod tap;
