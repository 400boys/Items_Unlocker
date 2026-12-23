// Setup build script — reuses the shared pure-Rust PNG → ICO → COFF `.rsrc` pipeline
// from the main app build script (same 8-size icon set, same Fluent header logo asset).
//
// The included script detects `CARGO_PKG_NAME == "Items_Unlocker_Setup"` and therefore
// emits a `requireAdministrator` manifest under the `Items_Unlocker_Setup` identity,
// which is exactly what a per-machine installer writing to `HKLM` requires.
//
// Zero external tools (`rc.exe` / `windres`) and zero external crate dependencies.
include!("../build.rs");
