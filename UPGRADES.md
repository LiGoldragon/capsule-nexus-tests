# Upgrades

## 0.2.1 — Capsule Nexus 1.3.1, translator `ff0629a`

**A revision: the greetings do not move.** Public `1933157206963538476` and
meta `-1905296531735238087`, as for 1.3.0.

- **Pins.** Capsule Nexus 1.3.1 (`f779ba5`) in place of 1.3.0 (`519029f`);
  translator-client 0.10.0, translator-contract 0.7.0 and translator-serving
  0.15.2 together at `ff0629a` in place of `a889e54` (Direction's oorq), the
  root still at `6c878ba`.

## 0.2.0 — the repin of 82n3: Capsule Nexus 1.3.0

**The pins move the wire; move all peers together.** The tests take Capsule Nexus
1.3.0 (`519029f`), which greets differently from 1.2.5 (the file's format
does not move, so no upgrade of a Matrix file is involved).

- **Greetings.** Public `3201765465725208255` becomes `1933157206963538476`;
  meta `-5205579676146819623` becomes `-1905296531735238087` (each the
  `<Input as Greeting>::GREETING` of the 1.3.0 contract). The 1.2.5 pair joins
  the predecessors the test refuses.
- **Pins.** ethos-zero 52.0.1 (E, `ffd49c2`) is taken through the Capsule's own
  build; signal 18.0.0 (S, `1ba7c85`); nexus 0.18.0, nexus-exchange 0.12.0 and
  nexus-serving 0.13.0 (N, `b066d9d`); translator-client 0.10.0,
  translator-contract 0.7.0 and translator-serving 0.15.1 at `a889e54`, the
  translator root (`translator` 0.14.0) at `6c878ba`, the revision they name;
  tokio 1.54.2; harness-nexus-library 1.1.0 (`66a018e`); `message` 0.2.0 and
  `loom` 1.3.0 from signal-message-nexus `865d0e4`, in place of message-nexus
  `78a777c`.
- **The tests follow the rules.** `tests/contract.rs` reads
  `<X as Greeting>::GREETING` and `<X as Contracted>::CONTRACT_DIGEST` in place
  of the per-file `DIGEST` constants, which are gone: the first test now
  recomputes each `Input`'s and `Output`'s digest from its declaration digest
  and the digests of the types it imports, and the greeting from the two, and a
  new test pins the Matrix `Configuration`'s own digest
  (`5748657824762717695`). The meta contract no longer composes the public
  one, only its `Set`. `tests/translating.rs` bounds its stub Nexus's call by
  `Greeting` in place of `Contracted`. `tests/herdr.rs` and `tests/daemon.rs`
  name the emission structs `WorkspaceCreate`, `PaneReport`, `AgentStart`,
  `AgentPrompt`, `SendKeys`, `PaneClose` and `AgentList`, in place of `…_Data`.

## 0.1.5 — ready for Capsule Nexus 1.2.5

The tests are made ready for Capsule Nexus 1.2.5, a revision of 1.2.4 that
moves only its message-nexus pin. `message` and `loom` are repinned to
message-nexus `78a777cc4d7981faf47106f9f1096bc22d6ca41f` (`78a777c`), in place
of `2192306`; the crates have the same text at both revs.

- **Pins.** Capsule Nexus `e536d5da838f36237e008fcb1711781c2ae73c99`
  (`e536d5d`, 1.2.5), in place of `e2edf14` (1.2.4); message-nexus `78a777c`;
  the other shared libraries as the capsule holds them.
- **Greetings.** Unchanged: public `3201765465725208255`, meta
  `-5205579676146819623`.

## 0.1.4 — the herdr fixture is written by a process of its own

`tests/herdr.rs` was intermittent (about one run in twenty, any test that ran
the stub herdr, as `Err(Rejected(Unadmitted))`, herdr could not be run). The
cause was in the test, not in the code under test: the fixture wrote its script
through a file the test binary itself held open for writing, and another test
thread that forked a call in that moment inherited the descriptor until its
`exec`, so the script, executed meanwhile, was "text file busy" (`ETXTBSY`). The
earlier close-then-rename did not help, for the inode stayed open for writing
in the forked child.

- **The fixture.** `Fixture::new` has a `/bin/sh` child write the script and
  make it executable, and waits for it: no thread of the test binary ever holds
  the script open for writing. No pin, dependency, Capsule Nexus behaviour or
  greeting moves.
- **Pins.** Unchanged: Capsule Nexus 1.2.4 at
  `e2edf143424337cc974f2da8ff99a016830988f7`, message-nexus `2192306`.
- **Greetings.** Unchanged: public `3201765465725208255`, meta
  `-5205579676146819623`.

## 0.1.3 — the tests of Capsule Nexus 1.2.4

The tests move to Capsule Nexus 1.2.4 (through 1.2.1 to 1.2.3), pinned by git
at its commit `e2edf143424337cc974f2da8ff99a016830988f7` (branch
`notion-capsule`), the four capsule crates at that rev. `message` and
`loom` come from message-nexus at `2192306ef1e1ab3716307fce382aa509b62f86fa`
(Notion message-nexus 0.1.0), as the capsule takes them, in place of the
capsule's stand-ins; harness-nexus-library is at 1.0.2 (`1baa0d9`), the
capsule's pin.

- **1.2.1, `Latests`.** The `Configuration` holds `latests: Latests(..)` in
  place of `latest_vector`. New `tests/latests.rs`: a Model's id by its
  variant, its effort not read, and a Latest replacing the one of its variant,
  the others retained and the new one pushed.
- **1.2.2, the effort words.** New `tests/effort.rs`: each effort's word and
  its reading back (`SextupleEffort::word`, `of_word`, `QuintupleEffort::word`),
  `Model::effort` and `effort_word`, and `CODEX_EFFORT_CONFIGURATION_KEY`.
- **1.2.4, the real `Message`.** A Prompt carries `Notice.{ Sender RequestId
  String }`; the daemon hands it to `AgentPrompt` whole (now asserted); the
  translator writes it to herdr as its canonical datom, which spans lines, so
  the stub herdr records its arguments ended by NUL in place of a newline;
  each of the six kinds is checked. The text lane reads
  `Prompt.{ { main 3 } Notice.{ { Loom Spiritual.Higher } k7Ph «The fix is landed.» } }`,
  and the live proof prompts with an `Order` of a real letter.
- **Greetings.** The public socket greets with `3201765465725208255` and the
  meta socket with `-5205579676146819623`; the 1.2.0 greetings
  (`3492370245616432822`, `4982095968807819833`) and the 1.2.1 to 1.2.3 ones
  (`-3614506294519479433`, `7445254433655848084`) are refused with the new
  digest. The signal's own digest is `4416176199254173908` (since 1.2.1).

## 0.1.2 — the tests of Capsule Nexus 1.2.0

The tests move to Capsule Nexus 1.2.0, commit `82094365edacc2d2b1371163200d562028c14734`,
and the translator libraries to the rev it pins (`1c5c8f1`, translator-contract
0.6.0).

- `Latest` is `{ Model ModelId }`, looked up by the model's variant whatever
  its effort. The tests build it as a struct; `CompleteConfiguration`,
  `EVERY_MODEL` and the completeness test are gone, and `ConfigurationFile`
  reads and writes the `Configuration` itself. `checks/latest.datom` and the
  shell checks write each Latest as `{ Model.Medium id }`.
- New: a Start whose model has no Latest answers `Unlaunchable`, with nothing
  emitted; a configuration holding one Latest, or none, is written by
  `capsule-configuration` and held by the Nexus.
- A Codex `AgentStart` that carries `Begin` is `Rejected(Unadmitted)` and runs
  no herdr (it wrote no words before).
- The greetings are `3492370245616432822` (public) and `4982095968807819833`
  (meta); the 1.1.1 greetings are refused with the new digest.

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
