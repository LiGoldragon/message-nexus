{
  description = "Message Nexus 0.1.0 — the contracts the Capsule and the Codex Harness Nexus import";

  inputs = {
    base.url = "github:LiGoldragon/build-base";
    # The generator that regenerates each committed contract for its check.
    ethos-zero = {
      url = "github:LiGoldragon/ethos-zero";
      inputs.base.follows = "base";
    };
  };

  # Every crate, third-party or member, is one buildRustCrate derivation.
  # Cargo.nix is generated from Cargo.lock by the build base's crate2nix and
  # committed, so evaluation imports no derivation. After editing a
  # Cargo.toml or Cargo.lock:
  #   nix run github:LiGoldragon/build-base#crate2nix -- generate
  outputs =
    { self, base, ethos-zero }:
    let
      lib = base.inputs.nixpkgs.lib;
      cargoNix = ./Cargo.nix;
      workspace = base.lib.workspaceOutputs {
        inherit cargoNix;
        # The tests live in a test repository. Each member's check is the
        # base's lint build of it under every feature it has.
        memberChecks =
          { workspace, check, ... }:
          lib.mapAttrs (
            name: member:
            check name (lib.attrNames (workspace.internal.crates.${member.packageId}.features or { }))
          ) workspace.workspaceMembers;
        extraChecks =
          { pkgs, workspace, toolchain, doc, ... }:
          let
            lintChecks = lib.listToAttrs (
              lib.concatMap (member: [
                { name = "doc-${member}"; value = doc member (lib.attrNames (workspace.internal.crates.${workspace.workspaceMembers.${member}.packageId}.features or { })) [ "-D" "warnings" ]; }
              ]) (lib.attrNames workspace.workspaceMembers)
            );
            generator = ethos-zero.packages.${pkgs.stdenv.hostPlatform.system}.default;
            # Local imports are resolved across the declarations of one crate.
            # Keep each filename: Ethos maps its stem to its Rust namespace.
            contractGroups = {
              message = [
                { declaration = ./crates/message/ethos/signal.ethos; committed = ./crates/message/src/generated/signal.rs; }
              ];
              loom = [
                { declaration = ./crates/loom/ethos/library.ethos; committed = ./crates/loom/src/generated/library.rs; }
              ];
            };
            checkGroup = crate: declarations:
              let
                fileName = c: baseNameOf (toString c.declaration);
                roots = pkgs.linkFarm "${crate}-declarations" (map (c: {
                  name = fileName c;
                  path = c.declaration;
                }) declarations);
                generated = pkgs.runCommand "${crate}-contracts" {
                  inherit generator roots;
                  configuration = ./checks/configuration;
                } (builtins.readFile ./checks/generated-contract.sh);
                comparison = c:
                  let name = lib.removeSuffix ".ethos" (fileName c);
                  in lib.nameValuePair "${crate}-${name}-generated" (pkgs.runCommand "${crate}-${name}-generated" { } ''
                    cmp ${generated}/${name}.rs ${c.committed}
                    touch "$out"
                  '');
              in map comparison declarations;
            checked = lib.listToAttrs (lib.concatLists (lib.mapAttrsToList checkGroup contractGroups));
          in
          checked
          // lintChecks
          // {
            fmt = pkgs.runCommand "message-nexus-fmt" { nativeBuildInputs = [ toolchain ]; } ''
              export HOME="$TMPDIR"
              cd ${./.}
              cargo fmt --all --check
              touch "$out"
            '';
            generated = pkgs.runCommand "message-nexus-generated-contracts" {
              contracts = lib.attrValues checked;
            } ''
              for contract in $contracts; do test -e "$contract"; done
              touch "$out"
            '';
          };
      };
    in
    {
      inherit (workspace) packages checks devShells;
    };
}
