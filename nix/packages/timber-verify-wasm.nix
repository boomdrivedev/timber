# timber-verify as a WebAssembly module and its bindings for a JavaScript
# host, built for size by cargo from the flake's own tree with the Rust
# .prototools pins and run through wasm-opt
# (booms-webassembly-judge-is-built-for-size), by the module's one recipe,
# crates/timber-verify/build-wasm.sh, which the module's test builds it
# with too, so the module that the cloud runs is the one that timber's
# test replays (booms-flake-gives-booms-webassembly-judge-as-a-package).
# It names no version: no file of the tree carries timber's version, which
# timber's publish names (no-file-of-a-tree-carries-a-version), and a build
# names its revision, never a version
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# Boom's nix/packages/boom-judge-wasm.nix, for timber-verify.
{
  lib,
  stdenv,
  makeRustPlatform,
  wasm-bindgen-cli_0_2_127,
  binaryen,
  rust,
  src,
  lockFile,
  outputHashes,
}:
let
  platform = makeRustPlatform {
    cargo = rust;
    rustc = rust;
  };
in
stdenv.mkDerivation {
  # A name and no version: a `pname` needs a `version` beside it.
  name = "timber-verify-wasm";
  inherit src;
  # Cargo.lock's crates, each git package at the revision the lock names by
  # the hash the flake gives the default package, vendored so that cargo
  # builds offline.
  cargoDeps = platform.importCargoLock { inherit lockFile outputHashes; };
  nativeBuildInputs = [
    rust
    platform.cargoSetupHook
    # The wasm-bindgen CLI at the release that timber-verify pins the crate
    # wasm-bindgen to, `=0.2.127`, which nix:test holds to Cargo.lock
    # (tools-at-their-pinned-versions).
    wasm-bindgen-cli_0_2_127
    # wasm-opt, which builds the module for size: binaryen of the flake's
    # nixpkgs, which devenv.nix takes too and asserts the release of, so
    # verify:module runs the same wasm-opt, and which nix:test holds to
    # that release (booms-webassembly-judge-is-built-for-size).
    binaryen
  ];
  buildPhase = ''
    runHook preBuild
    sh crates/timber-verify/build-wasm.sh timber-verify module
    runHook postBuild
  '';
  installPhase = ''
    runHook preInstall
    cp -R module "$out"
    runHook postInstall
  '';
  # The tests run in the devenv shell, through moon.
  doCheck = false;
  # The wasm-bindgen CLI that it builds with, whose version nix:test reads.
  passthru.wasmBindgen = wasm-bindgen-cli_0_2_127;
  # The binaryen that it builds with, whose version nix:test reads.
  passthru.wasmOpt = binaryen;
  meta = {
    description = "timber's check of a drive's export as a WebAssembly module, with its bindings for a JavaScript host";
    homepage = "https://github.com/boomdrivedev/timber";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
    ];
  };
}
