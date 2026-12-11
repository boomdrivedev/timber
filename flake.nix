# timber as a nix package, for `nix profile install github:boomdrivedev/timber`
# and for the GHA build, and services.timber, the nix-darwin and NixOS
# modules that write the host's bindings file and install the package
# (timbers-flake-gives-a-module-for-the-bindings-file,
# the-flakes-module-writes-the-hosts-bindings-file-alone). The development
# shell is devenv's (devenv.nix); everything else of the flake's is under nix/,
# the moon project `nix`. Rust is the version .prototools names, so the release
# is built by the compiler the checks ran with. The package's version is the
# tree's, Cargo.toml's [workspace.package], and nothing else: 0.0.0 on main,
# and the release's at a release's tag, which names the release commit that
# wrote it (set-version.sh, release-commit.sh;
# timbers-own-github-release-tags-a-release-commit). The binary says that
# version beside the revision it was built from, which this gives it, and the
# build that made it. timber-verify-wasm is timber's check of a drive's
# export as a WebAssembly module and its bindings for a JavaScript host,
# built for size by its one recipe, crates/timber-verify/build-wasm.sh, for
# the cloud's shell to build at the revision of its pin of timber
# (booms-flake-gives-booms-webassembly-judge-as-a-package;
# the-page-checks-each-link-of-a-history-as-it-opens).
{
  description = "timber: build once, sign everything, promote with proof, in your own account";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # The tests' nix-darwin; a host's configuration brings its own.
    nix-darwin = {
      url = "github:nix-darwin/nix-darwin";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      ...
    }:
    let
      # nixpkgs refuses x86_64-darwin since 26.11, and no release builds
      # it (timbers-flake-gives-a-module-for-the-bindings-file).
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      forAll =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
      rustVersion = (builtins.fromTOML (builtins.readFile ./.prototools)).rust;
      workspace = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package;
      revision = self.rev or self.dirtyRev or "unknown";
      # The hash of each git source Cargo.lock names, which the package and
      # the WebAssembly module each vendor.
      outputHashes = {
        # boomdrivedev/weir at the revision Cargo.toml names, which moves
        # with it.
        "weir-resident-0.0.0" = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
        # livestore-contrib at the revision Cargo.toml names, for
        # LiveStore's Rust client (timber's store for each drive).
        "livestore-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
      };
      packages = forAll (
        pkgs:
        let
          rust = pkgs.rust-bin.stable.${rustVersion}.minimal;
          platform = pkgs.makeRustPlatform {
            cargo = rust;
            rustc = rust;
          };
        in
        {
          default = platform.buildRustPackage {
            pname = "timber";
            inherit (workspace) version;
            env.TIMBER_REVISION = revision;
            src = self;
            cargoLock = {
              lockFile = ./Cargo.lock;
              inherit outputHashes;
            };
            # bindgen's libclang and C headers from nixpkgs, on Linux alone.
            # LiveStore's crates turn on rusqlite's `session` feature, which
            # turns on libsqlite3-sys's `buildtime_bindgen`, so bindgen runs
            # at each build. In the sandbox on Linux it finds no libclang
            # without the hook. On macOS the package builds as it did, as
            # sluice's flake builds its own.
            nativeBuildInputs = pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
              platform.bindgenHook
            ];
            cargoBuildFlags = [
              "-p"
              "timber"
            ];
            # The tests run in the devenv shell, through moon, by layer.
            doCheck = false;
            meta = {
              description = "Build once, sign everything, promote with proof, in your own account";
              homepage = "https://github.com/boomdrivedev/timber";
              license = pkgs.lib.licenses.mit;
              mainProgram = "timber";
            };
          };
          # The check of a drive's export as a WebAssembly module, built
          # with the Rust .prototools pins and its target
          # wasm32-unknown-unknown
          # (booms-flake-gives-booms-webassembly-judge-as-a-package).
          timber-verify-wasm = pkgs.callPackage ./nix/packages/timber-verify-wasm.nix {
            inherit (workspace) version;
            inherit outputHashes;
            rust = pkgs.rust-bin.stable.${rustVersion}.minimal.override {
              targets = [ "wasm32-unknown-unknown" ];
            };
            src = self;
            lockFile = ./Cargo.lock;
          };
        }
      );

      # A module of a platform, keyed as sluice's and Flume's flakes key
      # their own, so a configuration that imports it twice, directly and
      # through Boomdrive's flake, declares services.timber once
      # (timbers-flake-gives-a-module-for-the-bindings-file).
      moduleOf = platform: file: {
        _file = file;
        key = "github:boomdrivedev/timber#${platform}Modules.timber";
        imports = [ (import file { inherit packages; }) ];
      };
    in
    {
      inherit packages;

      # services.timber, the host's bindings file and the package
      # (timbers-flake-gives-a-module-for-the-bindings-file,
      # the-flakes-module-writes-the-hosts-bindings-file-alone).
      darwinModules = rec {
        timber = moduleOf "darwin" ./nix/modules/darwin.nix;
        default = timber;
      };
      nixosModules = rec {
        timber = moduleOf "nixos" ./nix/modules/nixos.nix;
        default = timber;
      };
    };
}
