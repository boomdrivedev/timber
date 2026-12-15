{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

let
  # proto's own release build: nixpkgs trails it by minor versions or more.
  # Linux takes the static musl build, so no loader needs patching.
  proto =
    let
      version = "0.63.1";
      target =
        {
          aarch64-darwin = "aarch64-apple-darwin";
          x86_64-darwin = "x86_64-apple-darwin";
          aarch64-linux = "aarch64-unknown-linux-musl";
          x86_64-linux = "x86_64-unknown-linux-musl";
        }
        .${pkgs.stdenv.hostPlatform.system}
          or (throw "proto ${version}: no release build for ${pkgs.stdenv.hostPlatform.system}");
      hashes = {
        aarch64-apple-darwin = "8bfde4c862381eeb6e82d0858bb6215732cbd1e384e4eae45da8fa08095e0ffd";
        x86_64-apple-darwin = "aaaff78c7125de1b765f00177f35da75ee16fb1363e07632ace27213ff5d893b";
        aarch64-unknown-linux-musl = "111f5b6a38d3979ebafbc095c8d91ef69c99d1f018addb3582179d4ab91b3441";
        x86_64-unknown-linux-musl = "8596b98ccd833d1203e71931ba25e866d3239f9d3859c922a035a7b830f29d17";
      };
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "proto_cli";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/moonrepo/proto/releases/download/v${version}/proto_cli-${target}.tar.xz";
        sha256 = hashes.${target};
      };
      sourceRoot = "proto_cli-${target}";
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin proto proto-shim
        runHook postInstall
      '';
    };

  # sluice's own release build, for the tools layer's tests of the sluice
  # landing (crates/timber/tests/end_to_end/landing_sluice.rs): the version timber
  # reads the records of, and the release the hosts run, so the shell's
  # sluice reads the host's ~/.config/sluice/config.toml, which the host
  # writes for its own sluice. Its builds are Nix's: on Linux the loader
  # and libgcc_s, on macOS libiconv, are store paths of the machine that
  # built them, set here to this tree's, as flume's devenv.nix does. Bump
  # the version and the three checksums from the release's assets. On a
  # system sluice releases nothing for, sluice is not in the shell, and
  # those tests fail at their first step naming it.
  sluice =
    let
      version = "0.93.2";
      system = pkgs.stdenv.hostPlatform.system;
      hashes = {
        aarch64-darwin = "708225703851a928f0921e8bb2f9bb7a0b8c78565558550ab829b0c23a1bd53f";
        aarch64-linux = "f634c8c83f4ad962717f3adfe795ca6599ed98ff0a020b7e8a3fd8ff436af764";
        x86_64-linux = "3ee2d64e09ee1cf74f7a4df61c489600b2382284a212e1497c08a618c81c0345";
      };
    in
    if hashes ? ${system} then
      pkgs.stdenv.mkDerivation {
        pname = "sluice";
        inherit version;
        src = pkgs.fetchurl {
          url = "https://github.com/boomdrivedev/sluice/releases/download/v${version}/sluice-${system}.tar.gz";
          sha256 = hashes.${system};
        };
        sourceRoot = ".";
        nativeBuildInputs = lib.optionals pkgs.stdenv.hostPlatform.isElf [ pkgs.autoPatchelfHook ];
        buildInputs =
          lib.optionals pkgs.stdenv.hostPlatform.isElf [ pkgs.stdenv.cc.cc.lib ]
          ++ lib.optionals pkgs.stdenv.hostPlatform.isDarwin [ pkgs.libiconv ];
        installPhase = ''
          runHook preInstall
          install -Dm755 -t $out/bin sluice
          runHook postInstall
        '';
        postFixup = lib.optionalString pkgs.stdenv.hostPlatform.isDarwin ''
          for lib in $(otool -L $out/bin/sluice | awk '/\/nix\/store\/.*libiconv/ { print $1 }'); do
            install_name_tool -change "$lib" ${pkgs.libiconv}/lib/libiconv.2.dylib $out/bin/sluice
          done
        '';
      }
    else
      null;

  # zot's own release build, for the tools layer's tests of the registry
  # store (crates/timber/tests/end_to_end/registry_store.rs): nixpkgs holds no zot at
  # devenv.lock's pin. The minimal build is the distribution specification
  # with the referrers API and none of zot's extensions. Linux takes the
  # build's dynamic loader from nixpkgs.
  zot =
    let
      version = "2.1.22";
      target =
        {
          aarch64-darwin = "darwin-arm64";
          x86_64-darwin = "darwin-amd64";
          aarch64-linux = "linux-arm64";
          x86_64-linux = "linux-amd64";
        }
        .${pkgs.stdenv.hostPlatform.system}
          or (throw "zot ${version}: no release build for ${pkgs.stdenv.hostPlatform.system}");
      hashes = {
        darwin-arm64 = "c81a26040ae79c7e8a90c306a2377c69982a86ff35c259427bd9accea0eca14c";
        darwin-amd64 = "3b18f445a8229372b0b521c07945dfd18a0a8ec1745601a22974f554f7614fb9";
        linux-arm64 = "4224c23122c43638f92875d6fb4f23564472d2584a348cb057440bcf4b43bf08";
        linux-amd64 = "a053169f97b4ceaa051e054d53971799188a398cb36acbaf5e08622ec8664c44";
      };
    in
    pkgs.stdenv.mkDerivation {
      pname = "zot";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/project-zot/zot/releases/download/v${version}/zot-${target}-minimal";
        sha256 = hashes.${target};
      };
      dontUnpack = true;
      nativeBuildInputs = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.autoPatchelfHook ];
      installPhase = ''
        runHook preInstall
        install -Dm755 $src $out/bin/zot
        runHook postInstall
      '';
    };

  # bun's own release build, for the site (site/moon.yml): nixpkgs holds
  # 1.4.2 at devenv.lock's pin. Where `bun run` finds no node on PATH it
  # stands one of its own in, a link to itself in a directory under
  # /private/tmp (/tmp on Linux); from 1.4.4 that directory is the running
  # user's own (bun-node-<uid>-<sha>), where 1.4.2's was one for every user
  # of the host and refused to the users who did not make it, as to a gate
  # that runs as a user of its own
  # (timbers-shell-carries-buns-own-release-build). The checksums are the
  # release's SHASUMS256.txt, signed by bun's release key
  # (F3DCC08A8572C0749B3E18888EAB4D40A7B22B59); x64 takes the baseline
  # build, which asks for no AVX2. Linux takes the build's dynamic loader
  # from nixpkgs. Bump the version here and in .github/workflows/pages.yml
  # together: site:toolchain fails while they differ.
  bun =
    let
      version = "1.4.4";
      target =
        {
          aarch64-darwin = "darwin-aarch64";
          x86_64-darwin = "darwin-x64-baseline";
          aarch64-linux = "linux-aarch64";
          x86_64-linux = "linux-x64-baseline";
        }
        .${pkgs.stdenv.hostPlatform.system}
          or (throw "bun ${version}: no release build for ${pkgs.stdenv.hostPlatform.system}");
      hashes = {
        darwin-aarch64 = "c240d7f0ccb90c263a849fcdb09b7ee62630d921348ed6aafda86b9d577bc510";
        darwin-x64-baseline = "d4a155adfbfd09155eb3ba05c9e3a544f39297d7a68616d3c7759f67ab5c47dc";
        linux-aarch64 = "baa6bb36f51d6e58561e02bbea825038a9df454f673d6d776e8bbf86f8c7850e";
        linux-x64-baseline = "e0446eb55995772eb9894bebae9a6be368d985a8b9271ee124486f9946eedd76";
      };
    in
    pkgs.stdenv.mkDerivation {
      pname = "bun";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/oven-sh/bun/releases/download/bun-v${version}/bun-${target}.zip";
        sha256 = hashes.${target};
      };
      sourceRoot = "bun-${target}";
      nativeBuildInputs = [
        pkgs.unzip
      ]
      ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.autoPatchelfHook ];
      # macOS runs the build as signed; a strip would void its signature.
      dontStrip = true;
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin bun
        ln -s bun $out/bin/bunx
        runHook postInstall
      '';
    };

  # Claude Code, run by the plugin's project (plugin-claude-code:validate) and
  # by root:marketplace, both through plugins/claude.sh: the release the
  # hosts run, deneb's, so the plugin is checked against the engine its
  # users run, every host against one engine, and never the user's own
  # `claude`, which may be a wrapper adding options of its own. Bump the
  # version and the four checksums from the release's manifest.zst.json, as
  # sluice's devenv.nix does.
  claudeVersion = "2.1.327";
  claudeAssets = {
    aarch64-darwin = {
      platform = "darwin-arm64";
      sha256 = "bba95782cd2be6baa993d93fe35719eb7a168ce8cfb12b9967e84f2f31341abb";
    };
    x86_64-darwin = {
      platform = "darwin-x64";
      sha256 = "61e0618f147caa94eebfc4b3a5011c95f8ed355fc387fc7597ca58958d942567";
    };
    aarch64-linux = {
      platform = "linux-arm64";
      sha256 = "2f2201df61973fc0637e5e50c0c81c75884bec3ca7eed856e3242ab4cfb22e17";
    };
    x86_64-linux = {
      platform = "linux-x64";
      sha256 = "a7ba3640f5c656d697b743c20bcfa4470e8b4e88aa352be82dafe3041d5f8961";
    };
  };
  claudeAsset = claudeAssets.${pkgs.stdenv.hostPlatform.system};
  claude = pkgs.stdenvNoCC.mkDerivation {
    pname = "claude-code";
    version = claudeVersion;
    src = pkgs.fetchurl {
      url = "https://downloads.claude.ai/claude-code-releases/${claudeVersion}/${claudeAsset.platform}/claude.zst";
      inherit (claudeAsset) sha256;
    };
    dontUnpack = true;
    # The binary carries its program after the runtime; stripping drops it.
    dontStrip = true;
    nativeBuildInputs = [
      pkgs.zstd
      pkgs.makeBinaryWrapper
    ]
    ++ lib.optionals pkgs.stdenv.hostPlatform.isElf [ pkgs.autoPatchelfHook ];
    installPhase = ''
      mkdir -p $out/bin
      unzstd -q $src -o $out/bin/.claude
      chmod 755 $out/bin/.claude
      makeWrapper $out/bin/.claude $out/bin/claude \
        --set DISABLE_AUTOUPDATER 1 \
        --set DISABLE_INSTALLATION_CHECKS 1
    '';
  };

  # OpenSpec, which writes this repository's changes and the Claude Code
  # skills and commands the tree tracks under .claude/
  # (timbers-shell-declares-and-approves-its-mcp-servers): the release
  # flume, sluice and boomdrive pin, built as nixpkgs builds its older one.
  # Bump the version, then each hash from the mismatch the build reports,
  # then write the skills and commands again with it: `openspec init
  # --tools claude --profile custom`, with the user's OpenSpec
  # configuration naming the family's ten workflows, propose, explore, new,
  # continue, apply, ff, sync, archive, bulk-archive and verify.
  # root:toolchain fails while openspec is not this release; the release
  # the skills name is their writers' to keep
  # (timbers-writers-keep-what-a-page-says).
  openspecVersion = "1.14.3";
  openspec = pkgs.openspec.overrideAttrs (
    finalAttrs: _: {
      version = openspecVersion;
      src = pkgs.fetchFromGitHub {
        owner = "Fission-AI";
        repo = "OpenSpec";
        tag = "v${finalAttrs.version}";
        hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
      };
      pnpmDeps = pkgs.fetchPnpmDeps {
        inherit (finalAttrs) pname version src;
        pnpm = pkgs.pnpm_10;
        fetcherVersion = 3;
        hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
      };
    }
  );

  # Dash0's CLI at the release the Dash0 target's proof by hand
  # (crates/timber/tests/end_to_end/live/dash0.rs, `check-dash0`) runs, from Dash0's own
  # flake at its tag (devenv.yaml). The proof runs it by
  # TIMBER_TOOLS_DASH0_CLI, since on deneb the `dash0` on a person's path is
  # swancloud's wrapper, which hands its read-only token. timber itself runs
  # the `dash0` on PATH, which where a host runs `timber apply` in a
  # dashboards repository's shell is that repository's own pin.
  dash0 = inputs.dash0-cli.packages.${pkgs.stdenv.hostPlatform.system}.dash0;

  # devenv's own script that makes the files it declares, Claude Code's
  # among them, run from the repository's root.
  writeFiles = ''
    cd ${lib.escapeShellArg config.devenv.root} || exit
    ${config.tasks."devenv:files".exec}
  '';

  # The application toolchain .prototools pins, on PATH. proto's home is
  # this repository's, in the git common dir so every worktree shares it,
  # and only this repository's pins are read (no global .prototools).
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
  '';

  # The flake's checks' tools
  # (timbers-flake-gives-a-module-for-the-bindings-file): the nix
  # nix:typecheck and nix:test evaluate with, and the statix nix:lint
  # runs. nixpkgs' builds, pinned by devenv.lock and asserted to be these
  # versions, so every host that runs the gate runs the same
  # (tools-at-their-pinned-versions). treefmt.nix's nixfmt and deadnix are
  # from the same nixpkgs. The nix is reached by its path,
  # TIMBER_FLAKE_NIX, and is not on PATH: the tools layer's Nix cache and
  # fleet tests run the host's own nix, which devenv runs on.
  flakeNix =
    assert pkgs.nix.version == "2.34.8";
    pkgs.nix;
  statix =
    assert pkgs.statix.version == "0.5.8-unstable-2026-07-17";
    pkgs.statix;

  # The linters the root's lint tasks run, each in a task of its own and
  # none inside treefmt (one-task-per-check): shellcheck over the shell
  # scripts, actionlint over the workflows, and Biome over the
  # TypeScript, JavaScript, CSS and JSON by biome.json, the Biome
  # treefmt.nix formats with. nixpkgs' builds, pinned by devenv.lock and
  # asserted to be these versions, so every host that runs the gate runs
  # the same (tools-at-their-pinned-versions).
  shellcheck =
    assert pkgs.shellcheck.version == "0.11.0";
    pkgs.shellcheck;
  actionlint =
    assert pkgs.actionlint.version == "1.7.12";
    pkgs.actionlint;
  biome =
    assert pkgs.biome.version == "2.5.13";
    pkgs.biome;
  # cargo-deny, which root:lint-cargo-deny runs over the licence of each
  # crate that the workspace's build resolves, by deny.toml
  # (a-tools-dependencies-leave-its-license-free;
  # the-gates-use-cargo-deny-ast-grep-and-gitleaks). cargo finds a
  # subcommand in CARGO_HOME's bin before PATH, so root:toolchain reads
  # this pin and holds `cargo deny` to it too.
  cargoDenyVersion = "0.20.2";
  cargoDeny =
    assert pkgs.cargo-deny.version == cargoDenyVersion;
    pkgs.cargo-deny;

  # wasm-opt, which builds timber-verify as a WebAssembly module for size
  # (crates/timber-verify/build-wasm.sh; booms-webassembly-judge-is-built-for-size):
  # binaryen of the flake's nixpkgs, as flake.lock locks it, the build the
  # flake's timber-verify-wasm runs, so verify:module and the flake's
  # package run one wasm-opt. nixpkgs names no binaryen by its release, and
  # this shell's nixpkgs gives another. Asserted to be this release, which
  # root:toolchain and nix:test read (tools-at-their-pinned-versions).
  flakePkgs =
    (import ./nix/inputs.nix { }).inputs.nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};
  binaryen =
    assert flakePkgs.binaryen.version == "132";
    flakePkgs.binaryen;

  # The lint gate.
  lint = pkgs.writeShellApplication {
    name = "lint";
    runtimeInputs = [ pkgs.git ];
    text = ''
      cd "$(git rev-parse --show-toplevel)"
      ${activate}
      cargo clippy --workspace --all-targets --all-features -- -D warnings
    '';
  };

  # treefmt's rustfmt: the pinned toolchain's.
  rustfmt = pkgs.writeShellApplication {
    name = "rustfmt";
    text = ''
      ${activate}
      exec rustfmt "$@"
    '';
  };

  # The git hook every worktree shares: prek's own shim, keeping its header
  # so prek takes it for its own. prek reads the config at the top of the
  # worktree a commit is in; a worktree no devenv shell has run in has no
  # link to it, as a place crew takes another unit's work into has not, and
  # there the shim hands prek the config it was built with. Its header's
  # last line holds the mark an install from an earlier devenv.nix looks
  # for, so a worktree still on one leaves this hook be.
  prekShim =
    type:
    pkgs.writeScript "prek-${type}" ''
      #!/bin/sh
      # File generated by prek: https://github.com/j178/prek
      # ID: 182c10f181da4464a3eec51b83331688
      # timber's devenv.nix: a worktree with no .pre-commit-config.yaml of its own reads the one this hook was built with.
      # An earlier install's mark: a worktree with no .pre-commit-config.yaml of its own reads main's

      HERE="$(cd "$(dirname "$0")" && pwd)"
      PREK="${lib.getExe config.git-hooks.package}"

      # Check if the full path to prek is executable, otherwise fallback to PATH
      if [ ! -x "$PREK" ]; then
          PREK="prek"
      fi

      if [ -e .pre-commit-config.yaml ]; then
          exec "$PREK" hook-impl --hook-dir "$HERE" --script-version 4 --hook-type=${type} -- "$@"
      fi
      exec "$PREK" hook-impl --hook-dir "$HERE" --script-version 4 --config ${config.git-hooks.configFile} --hook-type=${type} -- "$@"
    '';

  # The hooks are prekShim's, not devenv's: devenv 2.4 writes the installing
  # worktree's absolute config path into the hook, which every worktree
  # shares (cachix/devenv#3270), and prek's own install has no fallback.
  # Each hook is a link to its shim and a root of the store's collector, so
  # the prek and the config it names outlive every worktree that built
  # them. nix-store makes no root over a file that exists, so the hook goes
  # first. Installed into the repository it runs in: by `devenv shell`
  # into this one, and by check-hooks.sh into a scratch one.
  installHooks = pkgs.writeShellApplication {
    name = "install-hooks";
    runtimeInputs = [
      pkgs.git
      pkgs.nix
    ];
    text = ''
      hooks="$(git rev-parse --path-format=absolute --git-path hooks)"
    ''
    +
      lib.concatMapStrings
        (type: ''
          if [ "$(readlink "$hooks/${type}" || true)" != ${prekShim type} ]; then
            rm -f "$hooks/${type}"
            nix-store --add-root "$hooks/${type}" --realise ${prekShim type} >/dev/null
          fi
        '')
        [
          "pre-commit"
          "commit-msg"
        ];
  };

  # The Linux archive's musl target of the host's architecture, as Rust and
  # the cc crate name it, and its C compiler: evaluated on Linux alone.
  muslTarget = "${pkgs.stdenv.hostPlatform.parsed.cpu.name}-unknown-linux-musl";
  muslUnderscored = builtins.replaceStrings [ "-" ] [ "_" ] muslTarget;
  muslCc = pkgs.pkgsMusl.stdenv.cc;
in
{
  # The system tools are this file's, pinned by devenv.lock; the application
  # tools (moon, Rust) are .prototools', installed by the
  # timber:proto:install task on entering the shell and activated by
  # enterShell. Every cargo and moon command in this repository runs inside
  # `devenv shell`.
  packages = [
    pkgs.git
    pkgs.jq
    # The herdr plugin's tests run its scripts under dash, Debian's /bin/sh,
    # and its pane asks the serving process with curl.
    pkgs.dash
    pkgs.curl
    pkgs.git-cliff
    proto
    # bindgen's libclang and C headers from nixpkgs, on each system: the
    # hook sets LIBCLANG_PATH and BINDGEN_EXTRA_CLANG_ARGS. LiveStore's
    # crates, at the revision weir's workspace names, turn on rusqlite's
    # `session` feature, which turns on libsqlite3-sys's
    # `buildtime_bindgen`, so bindgen runs at each build of the cli crate
    # and no bundled bindings stand in for it. Without the hook, bindgen
    # finds the host's libclang: on Linux one that needs the host's
    # libstdc++, which the shell's loader does not find, and on macOS
    # Xcode's, which the tree does not pin (tools-at-their-pinned-versions).
    # flume's shell takes it so too
    # (flumes-crates-take-bindgens-libclang-from-nixpkgs-through-one-list);
    # the package takes it on Linux alone, as sluice's does (flake.nix;
    # timbers-shell-takes-bindgens-libclang-from-nixpkgs-on-each-system).
    pkgs.rustPlatform.bindgenHook
    # The site (site/): bun builds it, and Playwright drives the headless
    # Chromium its screenshots are taken in (site/scripts/shots.mjs).
    bun
    pkgs.playwright-test
    # check-compile-server.sh reads the host's sluice settings, TOML.
    pkgs.taplo
    # The tools layer: ssh-keygen signs the run records its tests stage as
    # sluice's signers sign them.
    pkgs.openssh
    # The tools layer's registries: the registry store's tests start zot
    # and the reference distribution, a registry with no referrers API, and
    # reach ECR through its credential helper.
    zot
    pkgs.distribution
    pkgs.amazon-ecr-credential-helper
    # The tools layer's npm: the npm projection's pack scenarios
    # (crates/timber/tests/end_to_end/npm_projection.rs) and npm install against a
    # served layout (crates/timber/tests/end_to_end/npm_served.rs) run the npm this
    # Node.js carries. check-compile-server-cases.sh makes its sockets with
    # this node.
    pkgs.nodejs
    # The tools layer's Nix binary cache: the Nix cache target's proof
    # (crates/timber/tests/end_to_end/nix_cache.rs) starts atticd, mints its tokens
    # with atticadm and pushes with attic. Nix is the host's own, which
    # devenv runs on.
    pkgs.attic-client
    pkgs.attic-server
    # The Dash0 target's proof by hand (crates/timber/tests/end_to_end/live/dash0.rs).
    dash0
    # The Claude Code plugin's checks (plugins/claude.sh).
    claude
    # The changes and specs, and the skills and commands it writes under
    # .claude/; root:toolchain holds it to its pin.
    openspec
    # The flake's lint (nix/moon.yml).
    statix
    # The root's lint tasks (moon.yml).
    shellcheck
    actionlint
    biome
    cargoDeny
    # The bindings of timber-verify as a WebAssembly module
    # (crates/timber-verify/test-wasm.sh): the release of the crate
    # wasm-bindgen that crates/timber-verify/Cargo.toml pins with
    # `=0.2.127`, which root:toolchain holds to the version Cargo.lock locks.
    pkgs.wasm-bindgen-cli_0_2_127
    # wasm-opt, which builds that module for size, the flake's binaryen.
    binaryen
  ]
  ++ lib.optional (sluice != null) sluice;

  env.PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers-chromium}";

  # On Linux, the musl C compiler of the host's architecture, for the
  # target crates/timber/dist.sh builds (rust-toolchain.toml lists it): the
  # cc crate compiles SQLite's C code with it, and cargo links the
  # archive's static binary with it. bindgenHook stays, as bindgen reads
  # sqlite3.h for the target cargo builds. Nothing of it is on macOS. A
  # module of its own, since the variables are none at all on macOS, as
  # sluice's devenv.nix gives them at 811d8affb.
  imports = [
    {
      env = lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
        "CC_${muslUnderscored}" = "${muslCc}/bin/${muslCc.targetPrefix}cc";
        "AR_${muslUnderscored}" = "${muslCc.bintools}/bin/${muslCc.targetPrefix}ar";
        "CARGO_TARGET_${lib.toUpper muslUnderscored}_LINKER" = "${muslCc}/bin/${muslCc.targetPrefix}cc";
      };
    }
  ];

  # The folder of the published schema sets at the commit devenv.yaml pins,
  # read only in the Nix store: timber's store's schema is stores/timber of
  # it (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).
  # cli:schema-generated and the drive store's unit tests read it, and name
  # the variable among their inputs, whose store path changes exactly when
  # the pinned files do (a-test-tasks-key-changes-only-with-what-its-tests-read).
  env.TIMBER_PUBLISHED_SCHEMAS = "${inputs.schemas}";

  # The flake's checks (nix/check.sh): the pinned nix by its path, and the
  # flake's inputs as flake.lock locks them (nix/inputs.nix), fetched by
  # this shell outside the gate's sandbox and given to nix:typecheck and
  # nix:test by their store paths, which they read with no network and no
  # nix daemon, so every host evaluates the flake against the inputs the
  # lock pins (tools-at-their-pinned-versions,
  # no-gate-check-needs-a-persons-sign-in;
  # timbers-flake-gives-a-module-for-the-bindings-file).
  env.TIMBER_FLAKE_NIX = "${flakeNix}/bin/nix";
  env.TIMBER_FLAKE_INPUTS = builtins.toJSON (import ./nix/inputs.nix { }).paths;
  # And each git source of Cargo.lock at the revision it names, by its
  # tree's store path, fetched by sluice's nix/git-trees.nix from the
  # flake's input sluice, so nix:typecheck runs sluice's check of each git
  # crate's hash in nix/git-crates.nix against its tree
  # (a-tools-flake-takes-each-git-dependency-from-its-lock).
  env.TIMBER_GIT_TREES = builtins.toJSON (
    import "${(import ./nix/inputs.nix { }).inputs.sluice}/nix/git-trees.nix" {
      lock = builtins.fromTOML (builtins.readFile ./Cargo.lock);
    }
  );

  # The programs verify:module runs, by their store paths, which its key
  # names, so a test of the module replays only where it was built and
  # replayed by these same programs
  # (a-test-tasks-key-changes-only-with-what-its-tests-read): the
  # wasm-bindgen CLI and wasm-opt that build the module, and the bun that
  # holds it to the example exports.
  env.TIMBER_VERIFY_WASM_BINDGEN = "${pkgs.wasm-bindgen-cli_0_2_127}/bin/wasm-bindgen";
  env.TIMBER_VERIFY_WASM_OPT = "${binaryen}/bin/wasm-opt";
  env.TIMBER_VERIFY_BUN = "${bun}/bin/bun";

  # The tools layer's tests run the pinned sluice, ssh-keygen, registries and
  # attic by these paths: in a moon task, moon's Rust toolchain puts cargo's
  # own bin first on PATH, where a sluice or an attic built from source may
  # be. Empty where sluice releases nothing for the system, and the tests say
  # so.
  env.TIMBER_TOOLS_SLUICE = lib.optionalString (sluice != null) "${sluice}/bin/sluice";
  env.TIMBER_TOOLS_SSH_KEYGEN = "${pkgs.openssh}/bin/ssh-keygen";
  env.TIMBER_TOOLS_ZOT = "${zot}/bin/zot";
  env.TIMBER_TOOLS_DISTRIBUTION = "${pkgs.distribution}/bin/registry";
  env.TIMBER_TOOLS_ATTIC = "${pkgs.attic-client}/bin/attic";
  env.TIMBER_TOOLS_ATTICD = "${pkgs.attic-server}/bin/atticd";
  env.TIMBER_TOOLS_ATTICADM = "${pkgs.attic-server}/bin/atticadm";
  # The programs the tools layer's tests, and the timber they run, find on
  # PATH, the shell's own, named here by their store paths for the keys of
  # the tasks that run `end_to_end` alone (crates/timber/moon.yml), which
  # change with a program's build and not with the rest of this file
  # (a-test-tasks-key-changes-only-with-what-its-tests-read): git, the npm
  # of the Node.js the npm projection's tests run, and ECR's credential
  # helper, which the host's Docker configuration names for the ECR check.
  # No test reads them.
  env.TIMBER_TOOLS_GIT = "${pkgs.git}/bin/git";
  env.TIMBER_TOOLS_NPM = "${pkgs.nodejs}/bin/npm";
  env.TIMBER_TOOLS_ECR_HELPER = "${pkgs.amazon-ecr-credential-helper}/bin/docker-credential-ecr-login";
  # The Dash0 target's proof by hand runs this CLI, never the `dash0` on a
  # person's path, which on deneb is swancloud's wrapper.
  env.TIMBER_TOOLS_DASH0_CLI = "${dash0}/bin/dash0";
  # The GitHub release target's proof by hand (crates/timber/tests/
  # github_release.rs, `check-github-release`) runs nixpkgs' gh at
  # devenv.lock's pin by this path, never the `gh` on a person's path, so
  # the gh proved is the tree's; it is not on the shell's PATH. timber
  # itself runs the `gh` on PATH, the repository's own where a host runs
  # `timber apply` in its shell (tools-at-their-pinned-versions).
  env.TIMBER_TOOLS_GH_CLI = "${pkgs.gh}/bin/gh";
  # The Nix cache target's proof against Cachix by hand (crates/timber/
  # tests/end_to_end/live/cachix.rs, `check-cachix`) runs nixpkgs' cachix at devenv.lock's
  # pin by this path, never the `cachix` on a person's path, so the cachix
  # proved is the tree's; it is added to none of the shell's packages.
  # timber itself runs the `cachix` on PATH, the repository's own where a
  # host runs `timber apply` in its shell
  # (tools-at-their-pinned-versions).
  env.TIMBER_TOOLS_CACHIX_CLI = "${pkgs.cachix}/bin/cachix";

  # Claude Code's project files
  # (timbers-shell-declares-and-approves-its-mcp-servers): .mcp.json from
  # the servers below and .claude/settings.json, each a link devenv makes
  # into the store and git ignores. A Claude Code setting of the
  # repository's goes here, never into those files. devenv's hosted server
  # searches packages and devenv's options and starts no process on the
  # host; it is named because a list of the repository's own replaces
  # devenv's default. Every server named is approved by name in the
  # settings, so a session in a trusted folder, a place among them, starts
  # them and asks nothing.
  claude.code = {
    enable = true;
    mcpServers."mcp.devenv.sh" = {
      type = "http";
      url = "https://mcp.devenv.sh";
    };
    # devenv's own hook, on wherever git-hooks are, runs prek after every
    # edit. An agent here runs each tool through `devenv shell --`, so prek
    # is not on its session's PATH and the hook would fail at each edit;
    # the pre-commit hook runs treefmt and clippy on what is staged.
    hooks.git-hooks-run.enable = false;
  };
  files.${config.claude.code.settingsPath}.json.enabledMcpjsonServers =
    lib.attrNames config.claude.code.mcpServers;

  # moon's task archives (.moon/cache/outputs) are a link into the git common
  # dir, so every worktree shares them; the rest of .moon/cache records the
  # checkout's absolute paths and stays its own. moon's home is the
  # repository's too, so no moon of the user's runs in a task. In a sluice
  # run, which sources this before every command, cargo builds and the tests
  # run on the cores sluice handed the run (SLUICE_JOBS, sluice 0.37.0); a
  # session's own shell has no SLUICE_JOBS, and cargo takes every core.
  #
  # rustc compiles through a compile server and cache that the host
  # declares, and this shell sets nothing of its own for them. sluice gives
  # a run the variables of the server in the host's sluice settings (sluice
  # 0.43.0), and gives none to a run that holds a check the policy marks
  # cold. A session's own shell gets its variables from the host's login:
  # on a host that the Boomdrive set configures, the places' server, which
  # only reads the compiler cache (the-set-keeps-the-hosts-check-caches),
  # and on another host, what the host exports into every shell. Where the
  # host declares no server, rustc runs unwrapped
  # (timber-carries-no-compilation-cache-between-hosts;
  # check-compile-server.sh).
  #
  # devenv's files, Claude Code's above, are made here as well as by
  # devenv's own task: a place's readiness is sluice's equip, which sources
  # this script from `devenv print-dev-env` and runs no task, and the agent
  # started after it reads them as it starts
  # (timbers-shell-declares-and-approves-its-mcp-servers). Their words go to
  # no output a caller reads the environment from, and a working copy where
  # they cannot be written still gets its shell.
  enterShell = ''
    if ! (${writeFiles}) >/dev/null; then
      echo "devenv.nix: Claude Code's files were not written in ${config.devenv.root}" >&2
    fi
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    ${activate}
    ${lib.optionalString (sluice != null) ''
      # proto puts cargo's own bin first, where a sluice built from source
      # may be: the tree's pin comes before it.
      PATH="${sluice}/bin:$PATH"
      export PATH
    ''}
  '';

  # The tool versions .prototools lists, installed before enterShell
  # activates them and before treefmt formats with their rustfmt. Rust is
  # rustup's first, with the profile and components rust-toolchain.toml
  # names, as flume's and boomdrive's are. proto makes the toolchain's
  # directory before its Rust plugin asks `rustup toolchain list`, and
  # rustup, run in the tree, takes that empty directory for the file's
  # toolchain and adds only the file's components to it: a rustfmt with no
  # librustc_driver beside it, and no rustc or cargo. The plugin then finds
  # the toolchain listed and installs nothing. A task, not part of
  # enterShell, so a script that only sources the shell's environment never
  # installs.
  tasks."timber:proto:install" = {
    exec = ''
      cd "$(${lib.getExe pkgs.git} rev-parse --show-toplevel)"
      ${pkgs.rustup}/bin/rustup toolchain install
      ${protoHome}
      ${proto}/bin/proto install --config-mode upwards
    '';
    before = [
      "devenv:enterShell"
      "devenv:treefmt:run"
    ];
  };

  treefmt.enable = true;
  treefmt.config = {
    imports = [ ./treefmt.nix ];
    # The tree is found from where treefmt runs, by this file, rather than
    # devenv's evaluated root written into the wrapper: with that, a
    # wrapper evaluated elsewhere checks the other tree.
    projectRootFile = "devenv.nix";
    programs.rustfmt.package = rustfmt;
  };

  # The floor under every commit, installed into the common hooks directory
  # on `devenv shell`. convco refuses a message that is not a conventional
  # commit (.versionrc), since timber's publish names versions from them.
  git-hooks.hooks = {
    convco = {
      enable = true;
      settings.configPath = ".versionrc";
    };
    treefmt.enable = true;
    clippy-gate = {
      enable = true;
      name = "clippy (-D warnings)";
      entry = "${lint}/bin/lint";
      files = "\\.rs$|Cargo\\.(toml|lock)$";
      pass_filenames = false;
    };
  };

  scripts.lint = {
    description = "The lint gate: cargo clippy -D warnings";
    exec = ''exec ${lint}/bin/lint "$@"'';
  };
  # The notes since the newest tag, under cliff.toml: timber's publish
  # names the version, so the preview names none.
  scripts.release-preview = {
    description = "The notes since the newest tag, which timber's publish names the version of: git cliff --unreleased";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      git cliff --unreleased --strip all "$@"
    '';
  };

  # The commit hooks every worktree shares (installHooks), on entering the
  # shell and by hand.
  tasks."devenv:git-hooks:install".exec = lib.mkForce "${installHooks}/bin/install-hooks";
  scripts.install-hooks = {
    description = "The commit hooks, into the repository it runs in";
    exec = ''exec ${installHooks}/bin/install-hooks "$@"'';
  };

  # `devenv shell -- site-dev`: the site at http://localhost:4321/.
  scripts.site-dev = {
    description = "The site, served with live reload: astro dev";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)/site"
      bun install --frozen-lockfile
      exec bun run dev "$@"
    '';
  };
}
