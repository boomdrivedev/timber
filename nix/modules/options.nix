# services.timber, the options both modules share
# (timbers-flake-gives-a-module-for-the-bindings-file,
# the-flakes-module-writes-the-hosts-bindings-file-alone), given the
# flake's own `packages`: timber's package for the host's system, which a
# host may replace or set to null; and `settings`, the host's bindings
# file, ~/.config/timber/config.toml, under the file's own names, free-form
# TOML with every table and key timber's reader takes declared for its type
# (RFC 42). A table or key left unset is left out of the file, so the given
# binding holds (the-host-binds-its-seams-in-one-file); a table set empty,
# such as `landing.branch = { }`, is written, since it binds its profile. A
# key the module does not declare passes to the file, and timber, which
# refuses a table it does not bind, judges it. That a seam's table names
# one profile, that `kms` stands alone, that `workflow` takes
# `github-actions` beside `signer` alone, that `sigstore` names both its
# paths, and every given binding are timber's, refused or given at its
# read, naming the table. A `ledger`
# fails evaluation naming it: each chain is kept in timber's store for the
# drive, which the file does not bind. A `gate` fails evaluation naming it:
# no gate accepts a version, and main's CI job runs `timber follow` as a
# step of its own after its publish. A signing key
# and a credential are named by their paths outside the store, since the
# file is in the store, which every user reads: one in the store, one that
# is no path, or a Nix path value, fails evaluation saying so, and the
# module reads and copies neither (timber-keeps-no-credential;
# a-targets-credential-is-a-file-the-host-names). boomdrivedev/sluice's
# nix/modules/options.nix at 7ce112b4, for timber's file.
{ packages }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.services.timber;
  toml = (pkgs.formats.toml { }).type;
  render = import ./toml.nix { inherit lib; };

  inherit (pkgs.stdenv.hostPlatform) system;
  flakes =
    packages.${system}.default
      or (throw "timber's flake gives no package for ${system}: it gives ${lib.concatStringsSep ", " (builtins.attrNames packages)}");

  # A key of the file: unset, and so left out, unless the host sets it.
  unset =
    type: description:
    mkOption {
      type = types.nullOr type;
      default = null;
      inherit description;
    };

  # A table of the file, free-form beside the keys it declares.
  table =
    options:
    types.submodule {
      freeformType = toml;
      inherit options;
    };

  # What is unset taken out before rendering: every null at any depth, and
  # nothing else. A table left with no key stays, since `branch = { }`
  # binds its profile with no options; and a list stays as written.
  prune =
    value:
    if builtins.isAttrs value then
      lib.filterAttrs (_: v: v != null) (builtins.mapAttrs (_: prune) value)
    else if builtins.isList value then
      map prune value
    else
      value;

  # A path on the host, written as a string. The type also takes a Nix
  # path value, so that `outside` refuses it saying the store is read by
  # every user, which a type's own failure, "is not of type", would not
  # say; it is never written, and the renderer refuses one, naming its
  # key, without copying it.
  onHost = lib.mkOptionType {
    name = "pathOnHost";
    description = "string, a path on the host";
    descriptionClass = "noun";
    check = value: builtins.isString value || builtins.isPath value;
    merge = lib.options.mergeEqualOption;
  };

  # A path's failures: none where it is unset, or a path, `/…` or `~/…`,
  # outside the store. A Nix path value is told apart before anything
  # reads it as a string, which would copy its file into the store.
  outside =
    option: put: path:
    if path == null then
      [ ]
    else if builtins.isPath path then
      [
        {
          assertion = false;
          message = "${option} is a Nix path value, which would copy its file into the Nix store, which every user reads: ${put}";
        }
      ]
    else
      [
        {
          assertion = lib.hasPrefix "/" path || lib.hasPrefix "~/" path;
          message = "${option} is no path, /… or ~/…, and the file that names it is in the Nix store, which every user reads: ${put}";
        }
        {
          assertion = !lib.hasPrefix (builtins.storeDir + "/") path;
          message = "${option} is in the Nix store, which every user reads: ${put}";
        }
      ];
  key = if cfg.settings.signing == null then null else cfg.settings.signing.key;
  keyOutside =
    outside "services.timber.settings.signing.key"
      "put the key in a file on the host, readable by the user who runs timber alone, by hand or by the host's handling of secrets, and name its path (118, C.8)"
      key;
  credentialsOutside = lib.concatLists (
    lib.mapAttrsToList (
      name:
      outside "services.timber.settings.credentials.${name}" "put the credential in a file on the host, readable by the user who runs timber alone, by hand or by the host's handling of secrets, and name its path (118)"
    ) (if cfg.settings.credentials == null then { } else cfg.settings.credentials)
  );

  remote = unset types.str "The remote the landing reads, by its name in the checkout. Where unset, the repository's own refs.";

  # `ledger`, which the file does not bind: each chain is kept in timber's
  # store for the drive (timbers-records-are-events-of-its-store-for-each-drive).
  ledgerSet = lib.optional (cfg.settings ? ledger) {
    assertion = false;
    message = "services.timber.settings.ledger binds nothing: each chain is kept in timber's store for the drive, which the bindings file does not bind; remove it";
  };

  # `gate`, which the file does not bind: no gate accepts a version, and
  # each channel move is signed by whoever makes it
  # (a-channel-move-is-signed-by-whoever-makes-it).
  gateSet = lib.optional (cfg.settings ? gate) {
    assertion = false;
    message = "services.timber.settings.gate binds nothing: no gate accepts a version, and main's CI job runs `timber follow` as a step of its own after its publish; remove it";
  };
in
{
  options.services.timber = {
    enable = lib.mkEnableOption "timber's bindings file, linked for the user who runs timber, and its package";

    package = mkOption {
      type = types.nullOr types.package;
      default = flakes;
      defaultText = lib.literalExpression "timber.packages.\${pkgs.stdenv.hostPlatform.system}.default";
      description = "The timber the system profile holds: timber's flake's for the host's system. `null` installs none, for a host that installs timber its own way.";
    };

    settings = mkOption {
      type = table {
        store =
          unset
            (table {
              layout = unset types.str "An OCI layout's path, absolute or under `~/`, made by the first publish or push where it is missing (C.2).";
              registry = unset types.str "A registry's host and the root every repository of the store is under, `<host>/<root>`, such as `ghcr.io/<owner>/timber` or `localhost:5000/timber`. Each repository's components and cache hang under the root at the owner and name its landing's remote gives, `<root>/<owner>/<name>/`, and artifacts' names under `<root>/artifact/` (C.1). The credential is never the file's: it is the host's Docker configuration and the credential helper it names for the registry, reached when the registry asks and kept nowhere (C.1, 64).";
            })
            "`[store]`: the store timber writes into and reads from for the drives of no account, the drive `local` and, outside a GitHub Actions job, a drive that no account's `host.toml` names, named by its one key, `layout` or `registry`. Where unset, an OCI layout at `timber/layout` under the user's data directory (118, C.2). An account's drive binds the registry its sign-in names, never this one, and every version is read in the store its publish record names.";
        landing =
          unset
            (table {
              sluice = unset (table {
                inherit remote;
              }) "`sluice = { }`: sluice's landing, its records read from `remote` (C.5).";
              branch = unset (table {
                inherit remote;
              }) "`branch = { }`: a plain branch's landing, its refs read from `remote` (C.6).";
            })
            "`[landing]`: what says a revision landed, named by its one key, `sluice` or `branch`. Where unset, sluice where the repository's `HEAD` commit holds `.config/sluice.toml`, and a plain branch otherwise, over the checkout's `origin` or its one remote (118, C.5, C.6).";
        signing =
          unset
            (table {
              signer = unset types.str "The name the host signs as, beside `key` (C.8).";
              key = unset onHost "The path of the signer's SSH private key on this host, absolute or under `~/`, outside the Nix store, which every user reads (C.8).";
              kms = unset types.str "A key in AWS KMS by its key ARN, alone in the table: the signer's name is the ARN. The credential is the host's AWS chain, found at each signature and kept nowhere (C.7, 64).";
              workflow = unset types.str "`github-actions`, beside `signer`: a GitHub Actions job's workflow identity, signing as `signer` with a certificate for the job's ID token, asked at each signature and kept nowhere, so the table names no key (C.9, 64).";
            })
            "`[signing]`: the host's signer, `signer` and its `key`, a key in AWS KMS, `kms`, alone, or `signer` and `workflow = \"github-actions\"`, a GitHub Actions job's workflow identity. Where unset, for a publish, a promote, a follow or an apply, the host key at `timber/host/signing.key` under the user's data directory, made by the first claim it signs (118, C.7 to C.9).";
        sigstore =
          unset
            (table {
              root = unset types.str "The path of the Sigstore instance's trusted root, in Sigstore's JSON, absolute or under `~/` (142).";
              signing = unset types.str "The path of the Sigstore instance's signing configuration, in Sigstore's JSON, absolute or under `~/`, naming its certificate authority and its log (C.9).";
            })
            "`[sigstore]`: the Sigstore instance the workflow identity signs through and verifies under, `root` and `signing` both. Where unset, Sigstore's public-good instance as the pinned Sigstore crates carry it, whose log is public (118, C.9).";
        trust = unset (types.attrsOf (types.attrsOf types.str)) "`[trust.<signer>]`: each signer the host trusts, by its name, a table of the one key its profile verifies it by, such as `ssh`, a public key and never a credential (118, C.10). Where unset, the host trusts its own signer alone.";
        adapters = unset (types.attrsOf toml) "`[adapters.<name>]`: the host's `[adapters]`, each adapter it defines by its name, a definition in the form timber's own take: the settings its installations give, how their credentials reach its programs, the host's variables it drops and those it sets, the runs of its apply and its read of what runs. timber reads each with the one reader of definitions, and the host's stands over timber's own of its name; the file names no installation's target, which is the repository's to name. Where unset, the host defines no adapter.";
        credentials = unset (types.attrsOf onHost) "`[credentials]`: each credential by its name, as an installation's target table names it, the path of a file on the host that holds that credential alone, absolute or under `~/`, outside the Nix store, which every user reads. timber hands the path to the target's own tool, which alone reads it; the module reads and copies no credential (118; record 0033). Where unset, the host names no credential.";
      };
      default = { };
      description = "The host's bindings, `~/.config/timber/config.toml`, each table and key named as the file names it, rendered at evaluation. A table or key left unset is left out of the file, so the given binding holds (118); a table set empty, such as `landing.branch = { }`, is written, since it binds its profile; a key the module does not declare is written as given, for timber to judge. The file is in the Nix store, which every user reads: a signing key and a credential are named by their paths on the host, never held here.";
    };

    text = mkOption {
      type = types.str;
      internal = true;
      readOnly = true;
      description = "The file's text, rendered from `settings` with what is unset taken out, which each platform's module writes.";
    };
  };

  config = lib.mkMerge [
    { services.timber.text = render (prune cfg.settings); }
    (lib.mkIf cfg.enable { assertions = keyOutside ++ credentialsOutside ++ ledgerSet ++ gateSet; })
  ];
}
