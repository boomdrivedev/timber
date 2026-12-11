# nix:typecheck: everything the flake gives evaluates, each system's
# package and its WebAssembly module
# (booms-flake-gives-booms-webassembly-judge-as-a-package), each module
# in a system of its platform
# (timbers-flake-gives-a-module-for-the-bindings-file), and each git
# crate the package fetches is fetched by its tree's hash
# (a-tools-flake-takes-each-git-dependency-from-its-lock).
t:
let
  inherit (t) lib outputs systems;

  # A system's package `name`: a derivation whose path evaluates.
  evaluates =
    name: system:
    let
      package = outputs.packages.${system}.${name} or null;
      drvPath = builtins.tryEval (builtins.seq package.drvPath true);
    in
    if !lib.isDerivation package then
      [ "packages.${system}.${name} is not a derivation" ]
    else
      t.expect drvPath.success "packages.${system}.${name} does not evaluate to a derivation";
in
{
  "Every system's package" =
    t.expect (
      builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
    ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}"
    ++ lib.concatMap (
      system:
      if outputs.packages ? ${system} then
        evaluates "default" system ++ evaluates "timber-verify-wasm" system
      else
        [ "packages gives no ${system}" ]
    ) systems;

  # sluice's check: each git package of Cargo.lock has the hash
  # nix/git-crates.nix holds for it, taken at the revision Cargo.lock
  # names, and the hash is its tree's there. A package whose hash is not
  # builds nowhere, and this evaluation fetches nothing that would show
  # it otherwise.
  "Each git crate's hash is its tree's" =
    t.checkGitCrates "nix/git-crates.nix" t.cargoLock t.gitCrates
      t.trees;

  # The nix-darwin module in a minimal system of its platform, whose
  # derivation throws on a failed assertion.
  "The nix-darwin module" =
    t.expect (builtins.tryEval (t.darwinSystem { }).system.drvPath).success
      "a nix-darwin system with services.timber enabled does not evaluate";

  # The NixOS module in a minimal system of its platform, whose toplevel
  # throws on a failed assertion.
  "The NixOS module" =
    t.expect (builtins.tryEval (t.nixosSystem { }).config.system.build.toplevel.drvPath).success
      "a NixOS system with services.timber enabled does not evaluate";
}
