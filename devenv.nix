{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

let
  # nixpkgs trails proto by minor versions or more, so this takes its release
  # build: the static musl one on Linux, which needs no patched loader.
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

  # The sluice that the tools layer's tests run, null where sluice releases no
  # build. To bump: the version, and the three checksums from the release's
  # assets. The release's store paths, the loader and libgcc_s on Linux and
  # libiconv on macOS, are of the machine that built it, so they are set to
  # this tree's.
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

  # The registry that the tools layer's tests start, which nixpkgs does not
  # hold. The minimal build has the referrers API and none of zot's
  # extensions.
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

  # 1.4.4 or later: its `bun run` makes a node stand-in for each user, where
  # nixpkgs' 1.4.2 shares one that only the user who made it can run. The
  # checksums are the release's SHASUMS256.txt's, and x64 takes the baseline
  # build, which asks for no AVX2. To bump: the version here and in
  # .prototools, which site:toolchain compares, and the checksums.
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

  # What plugins/claude.sh runs, never the user's own `claude`, which may be a
  # wrapper that adds options. To bump: the version, and the four checksums
  # from the release's manifest.zst.json.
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

  # To bump: the version, each hash from the mismatch the build reports, then
  # .claude/'s skills and commands, by `openspec init --tools claude --profile
  # custom` with the ten workflows propose, explore, new, continue, apply, ff,
  # sync, archive, bulk-archive and verify.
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

  dash0 = inputs.dash0-cli.packages.${pkgs.stdenv.hostPlatform.system}.dash0;

  # devenv's own script that makes the files it declares.
  writeFiles = ''
    cd ${lib.escapeShellArg config.devenv.root} || exit
    ${config.tasks."devenv:files".exec}
  '';

  # In the git common dir, so every worktree shares one proto home. proto's
  # bun puts ~/.bun/bin on PATH, whose global packages would shadow the pinned
  # tools, so it is dropped again.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  activateTools = ''
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    PATH="$(printf '%s' "$PATH" | ${pkgs.gawk}/bin/awk -v RS=: -v ORS=: -v off="$HOME/.bun/bin" '$0 != off' | ${pkgs.gnused}/bin/sed 's/:$//')"
    export PATH
  '';
  activate = protoHome + activateTools;

  # nixpkgs' builds are asserted to be the versions named here, so a lock that
  # moves one fails to evaluate. This nix is not on PATH: the tools layer's
  # tests run the host's own.
  flakeNix =
    assert pkgs.nix.version == "2.34.8";
    pkgs.nix;
  statix =
    assert pkgs.statix.version == "0.5.8-unstable-2026-07-17";
    pkgs.statix;

  shellcheck =
    assert pkgs.shellcheck.version == "0.11.0";
    pkgs.shellcheck;
  actionlint =
    assert pkgs.actionlint.version == "1.7.12";
    pkgs.actionlint;
  biome =
    assert pkgs.biome.version == "2.5.13";
    pkgs.biome;
  cargoDeny =
    assert pkgs.cargo-deny.version == "0.20.2";
    pkgs.cargo-deny;

  # wasm-opt from the flake's nixpkgs, so verify:module and the flake's
  # timber-verify-wasm run one build.
  flakePkgs =
    (import ./nix/inputs.nix { }).inputs.nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};
  binaryen =
    assert flakePkgs.binaryen.version == "132";
    flakePkgs.binaryen;

  # treefmt's rustfmt: the pinned toolchain's. It takes PROTO_HOME where that
  # is set, since root:format runs it in a copy of the tree, which is no git
  # repository.
  rustfmt = pkgs.writeShellApplication {
    name = "rustfmt";
    text = ''
      if [ -z "''${PROTO_HOME:-}" ]; then
        ${protoHome}
      fi
      ${activateTools}
      exec rustfmt "$@"
    '';
  };

in
{
  imports = [ "${inputs.boomdrive}/nix/devenv/structure.nix" ];

  # The system tools are this file's. The application tools are .prototools',
  # which timber:proto:install installs.
  packages = [
    pkgs.git
    pkgs.jq
    # The herdr plugin's: its tests run under dash too.
    pkgs.dash
    pkgs.curl
    pkgs.git-cliff
    proto
    # libsqlite3-sys runs bindgen at each build of the cli crate, since
    # LiveStore turns on rusqlite's `session`. Without this it finds the
    # host's libclang.
    pkgs.rustPlatform.bindgenHook
    bun
    pkgs.playwright-test
    # check-compile-server.sh's.
    pkgs.taplo
    # From here to dash0, what the tests of end_to_end run.
    pkgs.openssh
    zot
    pkgs.distribution
    pkgs.amazon-ecr-credential-helper
    # npm, and check-compile-server-cases.sh's sockets.
    pkgs.nodejs
    pkgs.attic-client
    pkgs.attic-server
    dash0
    claude
    openspec
    # It runs the openspec above.
    inputs.plugin-openspec.packages.${pkgs.stdenv.hostPlatform.system}.check-openspec
    statix
    shellcheck
    actionlint
    biome
    cargoDeny
    # The release of the crate that crates/timber-verify/Cargo.toml pins: the
    # CLI reads only a module that its own release built.
    pkgs.wasm-bindgen-cli_0_2_127
    binaryen
  ]
  ++ lib.optional (sluice != null) sluice;

  env.PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers-chromium}";

  # moon's maker has a new name, and its plugins come from there: moon's own and
  # proto's.
  env.MOON_BUILTIN_REGISTRY_NAMESPACE = "titon";
  env.PROTO_BUILTIN_REGISTRY_NAMESPACE = "titon";

  # A task that reads it names this file and devenv.lock as inputs, never the
  # variable: moon counts a task whose input is a set variable as affected by
  # every change.
  env.TIMBER_PUBLISHED_SCHEMAS = "${inputs.schemas}";

  # Fetched by the shell, outside the gate's sandbox, which has no network.
  env.TIMBER_FLAKE_NIX = "${flakeNix}/bin/nix";
  env.TIMBER_FLAKE_INPUTS = builtins.toJSON (import ./nix/inputs.nix { }).paths;
  # The tree of each git source of Cargo.lock, for sluice's check of the
  # hashes in nix/git-crates.nix.
  env.TIMBER_GIT_TREES = builtins.toJSON (
    import "${(import ./nix/inputs.nix { }).inputs.sluice}/nix/git-trees.nix" {
      lock = builtins.fromTOML (builtins.readFile ./Cargo.lock);
    }
  );

  # The root certificates of the tests, which .moon/tasks/rust.yml gives them as
  # SSL_CERT_FILE. Under a name of its own, so a timber that a person runs in
  # this shell trusts what that person's environment says.
  env.TIMBER_TEST_CERTIFICATES = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";

  # The tests run these by path: in a task, moon puts cargo's own bin first on
  # PATH, where a sluice or an attic built from source may be, and a person's
  # `dash0` or `gh` may be a wrapper.
  env.TIMBER_TOOLS_SLUICE = lib.optionalString (sluice != null) "${sluice}/bin/sluice";
  # The pin itself, where a person names another sluice in the variable above.
  env.TIMBER_TOOLS_SLUICE_PIN = lib.optionalString (sluice != null) "${sluice}/bin/sluice";
  env.TIMBER_TOOLS_SSH_KEYGEN = "${pkgs.openssh}/bin/ssh-keygen";
  env.TIMBER_TOOLS_ZOT = "${zot}/bin/zot";
  env.TIMBER_TOOLS_DISTRIBUTION = "${pkgs.distribution}/bin/registry";
  env.TIMBER_TOOLS_ATTIC = "${pkgs.attic-client}/bin/attic";
  env.TIMBER_TOOLS_ATTICD = "${pkgs.attic-server}/bin/atticd";
  env.TIMBER_TOOLS_ATTICADM = "${pkgs.attic-server}/bin/atticadm";
  env.TIMBER_TOOLS_DASH0_CLI = "${dash0}/bin/dash0";
  env.TIMBER_TOOLS_GH_CLI = "${pkgs.gh}/bin/gh";
  env.TIMBER_TOOLS_CACHIX_CLI = "${pkgs.cachix}/bin/cachix";

  # Naming a server replaces devenv's default list, so devenv's own is named.
  claude.code = {
    enable = true;
    mcpServers."mcp.devenv.sh" = {
      type = "http";
      url = "https://mcp.devenv.sh";
    };
  };
  # Copies, never links: Claude Code watches a settings file by its real path,
  # and a link has it watch the whole store.
  files.${config.claude.code.settingsPath} = {
    json.enabledMcpjsonServers = lib.attrNames config.claude.code.mcpServers;
    copyMode = "copy";
  };
  files.".mcp.json".copyMode = "copy";

  enterShell = ''
    # A place's readiness sources this script and runs no devenv task, so
    # devenv's files are written here too, silently, since the caller reads the
    # environment from the output.
    if ! (${writeFiles}) >/dev/null; then
      echo "devenv.nix: Claude Code's files were not written in ${config.devenv.root}" >&2
    fi
    # A sluice run keeps to its share of the host's cores.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    # moon's task archives are shared by every worktree; the rest of .moon/cache
    # records the checkout's absolute paths and stays its own.
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH: this repository's, so no
      # moon of the user's runs in a task.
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

  # rustup installs Rust first, with rust-toolchain.toml's components: proto's
  # own install leaves them out, and takes the empty directory it made for an
  # installed toolchain. A task, not enterShell, so a check run that sources
  # enterShell installs nothing.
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
    # Found from where treefmt runs: devenv's default writes this checkout's
    # path into the wrapper, which would then check this tree from any other.
    projectRootFile = "devenv.nix";
    programs.rustfmt.package = rustfmt;
  };

  scripts.release-preview = {
    description = "The notes since the newest tag, which timber's publish names the version of: git cliff --unreleased";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      git cliff --unreleased --strip all "$@"
    '';
  };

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
