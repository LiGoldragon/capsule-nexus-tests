# Capsule Nexus tests

The tests of the [Capsule Nexus](https://github.com/LiGoldragon/capsule-nexus)
1.1.x, apart from its code. They run through the public surface of its crates
(`capsule-contract`, `capsule-nexus-wire`, `capsule-nexus-daemon`,
`capsule-nexus-translator`, `message`, `loom`), taken by git at the one rev
the workspace pins, and through the Capsule package built from that same rev.

The pin is `192feabc1412932546d79d0e552dd50ca9c16db6`, the last capsule commit
whose behaviour changed (1.1.1). Capsule Nexus 1.1.2 only removes these tests
from its code, so it is tested at that rev.

A new capsule commit is tested by repinning that rev in the workspace
dependencies of `Cargo.toml` and in the `capsule-nexus` input of `flake.nix`,
then `nix flake lock --update-input capsule-nexus`, `cargo update -p
capsule-contract` and `nix run github:LiGoldragon/build-base#crate2nix --
generate`.

## What runs

- `tests/contract.rs`: what each contract's digest covers, and what each
  socket greets and refuses.
- `tests/wire.rs`: the socket names and the configuration file's name.
- `tests/daemon.rs`: the Matrix answering the public and the meta signal over
  an emitter that answers from a script: the daemon's `Capsule` over its public
  `Emitter`.
- `tests/herdr.rs` (feature `text`): the translator's side of the contract,
  against a stub herdr.
- `tests/translating.rs` (feature `text`): text carried to the Nexus and back
  on both text lanes.
- `tests/configuration.rs` (feature `text`): the tool that writes the Nexus's
  configuration file, run from the Capsule package.
- `tests/bootstrap_order.rs`: a bootstrap the daemon refuses leaves the
  filesystem as it was; it runs the Capsule package's daemon.
- `checks/paired-relaunch.sh` and `checks/place-preparation.sh`: the pair
  launcher and the daemon on a place, run by the flake against the Capsule
  package.
- `proof/live-capsule.sh`: the live proof, run by hand on a herdr of its own;
  it starts a real agent and prompts it once, a billed turn.

## Running

```sh
nix build --no-link -L .#checks.x86_64-linux.default      # every test, with every feature
CAPSULE_NEXUS_PACKAGE=$(nix build --no-link --print-out-paths .#capsule) \
  cargo test --locked --all-features                       # by hand
```

The scenarios that run a process of the package need `CAPSULE_NEXUS_PACKAGE`,
its directory; the flake sets it for each check.
