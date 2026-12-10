# nix:test: each system's timber-verify-wasm, timber's check of a drive's
# export as a WebAssembly module, at the tree's version, built by the script
# that verify:module builds it with, with the wasm-bindgen CLI at the
# version Cargo.lock locks
# (booms-flake-gives-booms-webassembly-judge-as-a-package) and the wasm-opt
# of the binaryen release devenv.nix asserts
# (booms-webassembly-judge-is-built-for-size). Boom's nix/tests/packages.nix
# for its judge, for timber-verify.
t:
let
  inherit (t) lib outputs systems;
  workspace = (builtins.fromTOML (builtins.readFile ../../Cargo.toml)).workspace.package;
  # The version Cargo.lock locks for the crate wasm-bindgen.
  wasmBindgen =
    (lib.findFirst (locked: locked.name == "wasm-bindgen") {
      version = "none";
    } (builtins.fromTOML (builtins.readFile ../../Cargo.lock)).package).version;
  # The binaryen release devenv.nix asserts of the flake's nixpkgs, which
  # the shell's wasm-opt is.
  binaryen =
    let
      asserted = lib.findFirst (match: match != null) [ "none" ] (
        map (builtins.match " *assert flakePkgs\\.binaryen\\.version == \"(.*)\";") (
          lib.splitString "\n" (builtins.readFile ../../devenv.nix)
        )
      );
    in
    builtins.head asserted;

  # Each system the flake gives, with its module.
  given = lib.filter (system: outputs.packages ? ${system}) systems;
  module = system: outputs.packages.${system}.timber-verify-wasm or { };
in
{
  "The WebAssembly module is at the tree's version" = lib.concatMap (
    system:
    let
      version = (module system).version or "none";
    in
    t.expect (
      version == workspace.version
    ) "packages.${system}.timber-verify-wasm names ${version}, not the tree's ${workspace.version}"
  ) given;

  "The WebAssembly module is built by the crate's script" = lib.concatMap (
    system:
    let
      buildPhase = (module system).buildPhase or "none";
    in
    t.expect (lib.hasInfix "crates/timber-verify/build-wasm.sh" buildPhase) "packages.${system}.timber-verify-wasm's buildPhase runs ${builtins.toJSON buildPhase}, not crates/timber-verify/build-wasm.sh"
  ) given;

  "The WebAssembly module's wasm-bindgen is Cargo.lock's" = lib.concatMap (
    system:
    let
      cli = (module system).wasmBindgen.version or "none";
    in
    t.expect (cli == wasmBindgen)
      "packages.${system}.timber-verify-wasm builds with wasm-bindgen ${cli}, not Cargo.lock's ${wasmBindgen}"
  ) given;

  "The WebAssembly module's wasm-opt is the shell's" = lib.concatMap (
    system:
    let
      wasmOpt = (module system).wasmOpt.version or "none";
    in
    t.expect (wasmOpt == binaryen)
      "packages.${system}.timber-verify-wasm builds with binaryen ${wasmOpt}, not devenv.nix's ${binaryen}"
  ) given;
}
