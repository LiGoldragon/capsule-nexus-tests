//! Capsule Nexus tests: scenarios of the Capsule Nexus's crates working
//! together, each in a sandbox of its own, through their public surface.
//!
//! Some scenarios run a process of the Capsule package, built from the pinned
//! revision. That package's directory is named by `CAPSULE_NEXUS_PACKAGE`; the
//! flake sets it for each check, and a run by hand sets it from
//! `nix build --no-link --print-out-paths .#capsule`.

use std::path::PathBuf;

/// The environment variable that names the Capsule package's directory.
pub const PACKAGE_VARIABLE: &str = "CAPSULE_NEXUS_PACKAGE";

/// A binary of the Capsule package, `bin/<name>` under the directory the
/// environment names. A test that runs one is refused without that directory.
pub fn capsule_package_binary(name: &str) -> PathBuf {
    let package = std::env::var_os(PACKAGE_VARIABLE).unwrap_or_else(|| {
        panic!("{PACKAGE_VARIABLE} names the directory of the Capsule package built from the pinned revision")
    });
    PathBuf::from(package).join("bin").join(name)
}
