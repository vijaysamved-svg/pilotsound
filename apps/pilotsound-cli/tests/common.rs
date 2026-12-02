//! Test helpers shared by the `pilotsound-cli` integration test binaries.

use std::ffi::OsString;

/// Nextest archives relocate binaries; plain Cargo keeps the compile-time path valid.
pub fn pilotsound_cli_binary() -> OsString {
    std::env::var_os("NEXTEST_BIN_EXE_pilotsound_cli")
        .or_else(|| std::env::var_os("NEXTEST_BIN_EXE_pilotsound-cli"))
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_pilotsound-cli").into())
}
