# Upgrades

## 0.1.1 — one pin, one list of model ids, a green gate

- The capsule is pinned once, in `Cargo.toml`. The flake's `capsule-nexus`
  input is gone: the Capsule package (`packages.capsule`) is built from this
  workspace's own `Cargo.nix`, where the capsule crates are git dependencies,
  with the capsule's own composition of its binaries. Repinning is one step: the
  rev in `Cargo.toml`, then the lock and `Cargo.nix` regenerated.
- The ids of the eight models are written once, in `checks/latest.datom`; the
  two checks and the live proof read it, where each held its own copy.
- `Cargo.nix` is regenerated as crate2nix writes it, its final empty line
  included, so `checks.cargo-nix` and `checks.default` are green.

## 0.1.0 — the tests of Capsule Nexus 1.1.x, in a repository of their own

The tests move here from capsule-nexus (audit 8), which removes them in 1.1.2.
They test Capsule Nexus 1.1.x at 192feab, the last capsule commit whose
behaviour changed; 1.1.2's own commit differs and only removes the tests. A new
capsule commit is tested by repinning that rev (see the README).

- The workspace is on the build base, as capsule-nexus is, and takes the
  capsule crates by git at the pinned rev and the shared libraries at the pins
  the capsule repository uses.
- The old approach is gone: no patch is applied to the capsule source, no
  source copy is made. Every test goes through a crate's public surface or a
  binary of the package built from the pinned rev; the daemon's unit tests run
  over its public `Emitter`, with the scripted emitter a local type.
- The 0.12-era regressions (`tests/daemon.rs` and its patch: readiness
  ordering behind a patched hook, frame-capacity boundary, duplicate peers,
  stale List against uncertain Prompt, revoked peer grants) were written
  against the 0.12 daemon source through that patch. They are replaced, not
  ported: they are not carried here.
- The shell checks `paired-relaunch` and `place-preparation` are this flake's
  checks, and `proof/live-capsule.sh` is the live proof, run by hand.
