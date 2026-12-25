# timber as a nix package, for `nix profile install github:boomdrivedev/timber`
# and for the GHA build, and services.timber, the nix-darwin and NixOS
# modules that write the host's bindings file and install the package
# (timbers-flake-gives-a-module-for-the-bindings-file,
# the-flakes-module-writes-the-hosts-bindings-file-alone). The development
# shell is devenv's (devenv.nix); everything else of the flake's is under nix/,
# the moon project `nix`. Rust is the version .prototools names, so the
# package is built by the compiler the checks ran with. Its `bin/` holds
# `bin/timber` and, beside it, `bin/docker-credential-timber`, the
# credential helper for the cloud's own registry, both of the one build of
# the timber crate
# (docker-credential-timber-signs-in-to-the-clouds-registry). The packages name no
# version, and the flake reads none from Cargo.toml: no file of the tree
# carries timber's version, which timber's publish names and tags
# (no-file-of-a-tree-carries-a-version). The binary names the tree of the files
# that it was built from, which its build works out from the flake's source,
# and the build that made it, never a commit, so two commits of the same files
# are one package (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# A file package's bytes hold no version, so whatever installs timber writes
# the version it installed beside the binary
# (a-tool-reads-its-version-from-the-package-that-installed-it,
# whatever-installs-timber-writes-timber-version-beside-its-binary): the
# package's `withVersion "<x.y.z>"` gives the same files, copied, both
# binaries among them, with `bin/timber.version` beside them, for an
# installer that takes a version's tag. It compiles nothing.
# The crates that timber takes from others are a build of their own,
# `libraries`, which a change to timber's own code leaves as it is, so the
# package compiles timber's crates alone.
# timber-verify-wasm is timber's check of a drive's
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
    # sluice's source, for the gate's check of each git crate's hash
    # (a-tools-flake-takes-each-git-dependency-from-its-lock): the devenv
    # shell fetches Cargo.lock's git sources by its nix/git-trees.nix, and
    # nix:typecheck runs its nix/tests/git-crates.nix. No output reads it,
    # so a host that builds timber never fetches it.
    sluice = {
      url = "github:boomdrivedev/sluice";
      flake = false;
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
      # The git crates, weir's and LiveStore's, which the package and the
      # WebAssembly module each vendor, by the hashes nix/git-crates.nix
      # holds beside the revisions Cargo.lock names, which nix:typecheck
      # holds to their trees
      # (a-tools-flake-takes-each-git-dependency-from-its-lock).
      outputHashes = nixpkgs.lib.mapAttrs (_: crate: crate.hash) (import ./nix/git-crates.nix);
      # The names of timber's own crates and of the programs their manifests
      # name, by which cargo names the files that it makes of them.
      ownCrates = nixpkgs.lib.unique (
        nixpkgs.lib.concatMap (
          member:
          let
            manifest = builtins.fromTOML (builtins.readFile (./. + "/${member}/Cargo.toml"));
          in
          [ manifest.package.name ] ++ map (program: program.name) (manifest.bin or [ ])
        ) (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.members
      );
      packages = forAll (
        pkgs:
        let
          rust = pkgs.rust-bin.stable.${rustVersion}.minimal;
          platform = pkgs.makeRustPlatform {
            cargo = rust;
            rustc = rust;
          };
          # What `libraries` and the program build alike. cargo compiles a
          # library again where its features, its flags or the path of its
          # source differ, so the two take them from here.
          shared = {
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
            # The crates build the C libraries their features ask for, as
            # Cargo.lock locks them: rusqlite's `bundled` SQLite, which its
            # `session` feature needs compiled in, and aws-lc-sys's own
            # AWS-LC, as a cargo build in the devenv shell does. Since
            # nixpkgs 26.11, cargoSetupHook points libsqlite3-sys, aws-lc-sys
            # and others at nixpkgs' own libraries, which the build has none
            # of, unless a package opts out
            # (each-tools-package-builds-sqlite-and-aws-lc-from-their-crates-sources).
            dontCargoUseSystemLibs = true;
            # cargo reads the libraries' sources in the Nix store, at one
            # path in both builds. cargoSetupHook copies them into each
            # build's own folder, whose name differs where Nix has no
            # sandbox, and names the copy in cargo's configuration.
            postPatch = ''
              substituteInPlace "$NIX_BUILD_TOP/.cargo/config.toml" \
                --replace-fail 'directory = "cargo-vendor-dir"' "directory = \"$cargoDeps\""
            '';
            cargoBuildFlags = [
              "-p"
              "timber"
            ];
            # The tests run in the devenv shell, through moon, by layer.
            doCheck = false;
          };
          # Every crate that timber takes from others, compiled: cargo's
          # target folder, which the program's build starts from. Its source
          # is the lock, the manifests and empty stand-ins, and it is given
          # no tree id, so it is new only where one of those, the flags,
          # Rust or nixpkgs is.
          libraries = platform.buildRustPackage (
            shared
            // {
              name = "timber-libraries";
              src = pkgs.callPackage ./nix/packages/libraries-source.nix { root = ./.; };
              # Nothing of timber's own crates is kept. Nix gives every file
              # one old date, by which cargo would take a crate built from a
              # stand-in for the crate itself.
              installPhase = ''
                runHook preInstall
                sh ${./nix/packages/drop-own-crates.sh} target ${pkgs.lib.escapeShellArgs ownCrates}
                mv target "$out"
                runHook postInstall
              '';
              # Fixup strips and rewrites files, and cargo then builds from
              # others than it made.
              dontFixup = true;
            }
          );
        in
        {
          # A name and no version: a `pname` needs a `version` beside it.
          default = platform.buildRustPackage (
            finalAttrs:
            shared
            // {
              name = "timber";
              # git works the tree id out.
              nativeBuildInputs = shared.nativeBuildInputs ++ [ pkgs.gitMinimal ];
              # nix:build roots them, so the nightly clean-up leaves them.
              passthru.libraries = libraries;
              # The package at `version`, three release numbers: its files
              # copied whole, so bin/timber and bin/docker-credential-timber
              # are the same bytes and no link into a package of no version,
              # and bin/timber.version beside them. It compiles nothing.
              passthru.withVersion =
                version:
                if builtins.match "[0-9]+\\.[0-9]+\\.[0-9]+" version == null then
                  throw "timber's withVersion takes three release numbers, and ${version} is not"
                else
                  pkgs.stdenvNoCC.mkDerivation {
                    pname = "timber";
                    inherit version;
                    inherit (finalAttrs) meta;
                    buildCommand = ''
                      cp -R ${finalAttrs.finalPackage}/. "$out"
                      chmod -R u+w "$out"
                      printf '%s\n' ${version} > "$out/bin/timber.version"
                    '';
                  };
              src = self;
              # The libraries' target folder, written over by this build, each
              # file with its date: cargo compiles a crate again where a
              # library that it uses is newer than it.
              # Then the tree id of the flake's source, which has no git
              # folder to ask, by the script of the crate that names a
              # checkout's build (a-rule-two-tools-apply-has-one-owner).
              preBuild = ''
                cp -Rp --reflink=auto ${libraries} target
                chmod -R u+w target
                TIMBER_TREE=$(sh "$cargoDeps/weir-git-tree-0.0.0/source-tree.sh" ${self})
                export TIMBER_TREE
              '';
              # Each binary's panic messages name the libraries' sources by
              # their path in the store, which Nix would keep with the package.
              postInstall = ''
                ${pkgs.removeReferencesTo}/bin/remove-references-to -t "$cargoDeps" \
                  "$out/bin/timber" "$out/bin/docker-credential-timber"
              '';
              disallowedReferences = [
                libraries
                finalAttrs.cargoDeps
              ];
              meta = {
                description = "Build once, sign everything, promote with proof, in your own account";
                homepage = "https://github.com/boomdrivedev/timber";
                license = [
                  pkgs.lib.licenses.mit
                  pkgs.lib.licenses.asl20
                ];
                mainProgram = "timber";
              };
            }
          );
          # The check of a drive's export as a WebAssembly module, built
          # with the Rust .prototools pins and its target
          # wasm32-unknown-unknown
          # (booms-flake-gives-booms-webassembly-judge-as-a-package).
          timber-verify-wasm = pkgs.callPackage ./nix/packages/timber-verify-wasm.nix {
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
