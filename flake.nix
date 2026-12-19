{
  description = "Capsule Nexus tests — the tests of Capsule Nexus 1.3.0, apart from its code";

  inputs = {
    base.url = "github:LiGoldragon/build-base";
  };

  # Every crate, third-party or member, is one buildRustCrate derivation.
  # Cargo.nix is generated from Cargo.lock by the build base's crate2nix and
  # committed, so evaluation imports no derivation. After editing a
  # Cargo.toml or Cargo.lock:
  #   nix run github:LiGoldragon/build-base#crate2nix -- generate
  outputs =
    { self, base }:
    let
      lib = base.inputs.nixpkgs.lib;
      cargoNix = ./Cargo.nix;
      # The Capsule package the process scenarios run, built from this
      # workspace's own Cargo.nix, where the capsule crates are git
      # dependencies at the one rev Cargo.toml pins. A git crate is a library
      # whose binaries Cargo.nix does not list, so each is named here, as the
      # capsule's own Cargo.nix names it; the build is the capsule's, its
      # daemon on no feature and its translator crate on `default` and `text`.
      capsules = lib.genAttrs base.lib.systems (
        system:
        let
          context = base.lib.contexts.${system};
          pkgs = context.pkgs;
          composed = base.lib.workspace.${system} { inherit cargoNix; };
          # A git crate built with its binaries, on a feature set.
          crateWith =
            crateName: binaries: features:
            let
              packageId = crateName;
              crates = composed.workspace.internal.builtRustCratesWithFeatures {
                inherit packageId features;
                buildRustCrateForPkgsFunc = composed.buildRustCrateForPkgsFor {
                  inherit packageId features;
                  runTests = false;
                };
                runTests = false;
              };
            in
            crates.crates.${packageId}.override (old: {
              crateOverrides = old.crateOverrides // {
                ${crateName} = attributes: (old.crateOverrides.${crateName} attributes) // { crateBin = binaries; };
              };
            });
          binary = name: path: requiredFeatures: { inherit name path requiredFeatures; };
          daemon = crateWith "capsule-nexus-daemon" [ (binary "capsule-nexus-daemon" "src/main.rs" [ ]) ] [ ];
          built =
            crateWith "capsule-nexus-translator"
              (map (name: binary name "src/bin/${name}.rs" [ "text" ]) [
                "capsule"
                "capsule-configuration"
                "capsule-meta"
                "capsule-pair"
                "capsule-place"
                "capsule-translator"
              ])
              [ "default" "text" ];
          translator = pkgs.runCommand "capsule-translator" { } ''
            mkdir -p "$out/bin"
            cp ${built}/bin/capsule-translator "$out/bin/capsule-translator"
          '';
          cli = pkgs.runCommand "capsule-nexus-cli" { } ''
            mkdir -p "$out/bin" "$out/libexec"
            for executable in capsule capsule-meta capsule-place capsule-configuration; do
              cp ${built}/bin/$executable "$out/bin/$executable"
            done
            cp ${built}/bin/capsule-pair "$out/libexec/capsule-pair-launcher"
          '';
          pair = pkgs.writeShellScriptBin "capsule-pair" ''
            if [[ $# -ne 1 ]]; then
              echo "usage: capsule-pair '<Place>'" >&2
              exit 64
            fi
            exec ${cli}/libexec/capsule-pair-launcher "$1" \
              ${daemon}/bin/capsule-nexus-daemon \
              ${translator}/bin/capsule-translator \
              70000 8388608 25 1048576 64
          '';
        in
        pkgs.symlinkJoin {
          name = "capsule-nexus";
          paths = [ daemon translator cli pair ];
        }
      );
      capsuleOf = pkgs: capsules.${pkgs.stdenv.hostPlatform.system};
      workspace = base.lib.workspaceOutputs {
        inherit cargoNix;
        # The tests are written for every feature on, as `cargo test
        # --all-features` runs them.
        memberChecks =
          { pkgs, workspace, check, ... }:
          lib.mapAttrs (
            name: member:
            let
              packageId = member.packageId;
              features = lib.attrNames (workspace.internal.crates.${packageId}.features or { });
              # The base's own test build, so its dependencies are the base's derivations.
              tests = (check name features).tests;
            in
            pkgs.runCommand "check-${name}" { passthru = { inherit tests; }; } ''
              cp -r ${tests.src} "$NIX_BUILD_TOP/source"
              chmod -R u+w "$NIX_BUILD_TOP/source"
              cd "$NIX_BUILD_TOP/source"
              mkdir -p "$(cat ${tests}/target-tmpdir)"
              export CAPSULE_NEXUS_PACKAGE=${capsuleOf pkgs}
              for binary in ${tests}/tests/*; do
                echo "running $(basename "$binary")"
                "$binary"
              done
              touch $out
            ''
          ) workspace.workspaceMembers;
        extraChecks =
          { pkgs, workspace, toolchain, doc, ... }:
          let
            package = capsuleOf pkgs;
            docChecks = lib.listToAttrs (
              map (member: {
                name = "doc-${member}";
                value = doc member (lib.attrNames (workspace.internal.crates.${workspace.workspaceMembers.${member}.packageId}.features or { })) [ "-D" "warnings" ];
              }) (lib.attrNames workspace.workspaceMembers)
            );
            # A shell scenario runs the Capsule package built from the pinned rev, with the one Latest vector.
            script =
              name:
              pkgs.runCommand "capsule-${name}" { inherit package; script = ./checks/${name}.sh; latest = ./checks/latest.datom; } ''
                ${pkgs.bash}/bin/bash "$script" "$package" "$latest"
                touch "$out"
              '';
          in
          docChecks
          // {
            fmt = pkgs.runCommand "capsule-nexus-tests-fmt" { nativeBuildInputs = [ toolchain ]; } ''
              export HOME="$TMPDIR"
              cd ${./.}
              cargo fmt --all --check
              touch "$out"
            '';
            paired-relaunch = script "paired-relaunch";
            place-preparation = script "place-preparation";
          };
      };
    in
    {
      # The Capsule package the process scenarios run, named here so a run by
      # hand takes its directory from `nix build .#capsule`.
      packages = lib.mapAttrs (
        system: built: built // { capsule = capsules.${system}; }
      ) workspace.packages;
      inherit (workspace) checks devShells;
    };
}
