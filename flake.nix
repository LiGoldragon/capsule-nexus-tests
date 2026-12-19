{
  description = "Capsule Nexus tests — the tests of Capsule Nexus 1.1.x, apart from its code";

  inputs = {
    base.url = "github:LiGoldragon/build-base";
    # The Capsule Nexus at the last commit whose behaviour changed: the
    # package its process scenarios run is built from this rev, and the
    # workspace takes its crates by git at the same rev. A new capsule commit
    # is tested by repinning this rev and the one in Cargo.toml.
    capsule-nexus.url = "github:LiGoldragon/capsule-nexus/192feabc1412932546d79d0e552dd50ca9c16db6";
  };

  # Every crate, third-party or member, is one buildRustCrate derivation.
  # Cargo.nix is generated from Cargo.lock by the build base's crate2nix and
  # committed, so evaluation imports no derivation. After editing a
  # Cargo.toml or Cargo.lock:
  #   nix run github:LiGoldragon/build-base#crate2nix -- generate
  outputs =
    { self, base, capsule-nexus }:
    let
      lib = base.inputs.nixpkgs.lib;
      cargoNix = ./Cargo.nix;
      capsuleOf = pkgs: capsule-nexus.packages.${pkgs.stdenv.hostPlatform.system}.default;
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
            # A shell scenario runs the Capsule package built from the pinned rev.
            script =
              name:
              pkgs.runCommand "capsule-${name}" { inherit package; script = ./checks/${name}.sh; } ''
                ${pkgs.bash}/bin/bash "$script" "$package"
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
        system: built: built // { capsule = capsule-nexus.packages.${system}.default; }
      ) workspace.packages;
      inherit (workspace) checks devShells;
    };
}
