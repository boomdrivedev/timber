{ pkgs, ... }:
{
  # A tracked file that no formatter claims and no exclude names fails the
  # check.
  settings.on-unmatched = "fatal";

  settings.excludes = [
    # Written by devenv, from devenv.nix.
    ".mcp.json"
    ".claude/settings.json"
    # Prose: no formatter here rewraps it.
    "*.md"
    "*.mdx"
    # Written by cargo, devenv and bun in their own layouts.
    "*.lock"
    # Drawn images and rendered diagrams; no formatter keeps them stable.
    "*.svg"
    "*.png"
    "*.ico"
    "*.webp"
    # The site's components: Biome formats only an .astro file's
    # frontmatter, and only experimentally.
    "site/**/*.astro"
    # The site's mock pages, kept as drawn; Biome's HTML support is
    # experimental.
    "site/mock/**"
    # Each elaboration's pages, kept as drawn, for the same reason.
    "design/research/**/*.html"
    # timber's two licences, each licence's text as its steward gives it,
    # with MadSwan LLC's copyright line in LICENSE-MIT
    # (each-tool-is-licensed-mit-or-apache-2-0;
    # each-tools-copyright-line-names-madswan-llc).
    "LICENSE-MIT"
    "LICENSE-APACHE"
    # Empty markers that keep OpenSpec's directories in the tree.
    "*.gitkeep"
    # The pool's two workflows, kept as `sluice init actions` writes them:
    # yamlfmt moves the two comments that open and close the room for the
    # repository's own steps to another indentation, and sluice then reads
    # the workflow as one it does not write. actionlint still reads them.
    ".github/workflows/sluice.yml"
    ".github/workflows/sluice-pr.yml"
    # The drawing of the structure: root:lint-structure checks its format with
    # LikeC4's own formatter.
    "*.c4"
    # Build outputs and caches.
    "target/**"
    ".devenv/**"
    ".moon/cache/**"
    # The herdr plugin's jq programs: no formatter or linter for jq in the
    # toolchain; plugin-herdr's tests run every program under sh and dash.
    "plugins/herdr/lib/*.jq"
    # The herdr plugin's documents and frames, compared byte for byte.
    "plugins/herdr/tests/docs/**"
    # The module's rendered files, compared byte for byte by the flake's
    # cases; taplo would rewrite them
    # (timbers-flake-gives-a-module-for-the-bindings-file).
    "nix/tests/files/**"
    # Each input's table of wrong cases, read as written, a malformed file
    # among them, and the snapshots insta writes of their answers,
    # compared byte for byte
    # (wrong-input-is-one-table-of-cases-for-each-input).
    "crates/*/src/**/wrong/**"
    # OpenSSH's published signatures, each byte as it signed it.
    "crates/timber-core/tests/core/openssh/**"
    "crates/*/src/**/snapshots/*.snap"
    # The snapshots insta writes of an integration test's answers, such as
    # the core's whole workflow text, compared byte for byte.
    "crates/*/tests/**/snapshots/*.snap"
    # timber-verify's example exports, a document that does not read among
    # them, and its example channels, which the crate's tests, bun's test of
    # the module and the binary's tests compare byte for byte with each
    # answer.
    "crates/timber-verify/tests/exports/**"
    "crates/timber-verify/tests/channels/**"
    # The case files of the rule of when, which its crate writes, one event a
    # line, and compares as text.
    "crates/timber-starts/tests/cases/**"
    # The example of a version's proof that the site shows, which the same
    # crate's tests compare byte for byte with the one that they make.
    "site/public/examples/**"
    # sluice's run records, a host's bare envelope and a pool's Sigstore
    # bundle, kept as sluice's signers wrote them: the sluice landing's
    # tests compare each with what it writes back, byte for byte
    # (timber-signs-only-what-its-own-party-observed).
    "crates/timber-command/src/profiles/landing/sluice/fixtures/**"
    # The cloud's table of the changes of a policy that a reader takes and
    # refuses, copied byte for byte.
    "crates/timber-command/src/profiles/drive_store/drive/cases.json"
    # timber's events as `weir schema gen` writes them from the published
    # schema set the shell pins, laid
    # out by weir's own printer: rustfmt would lay them out again, and
    # command:test compares them byte for byte with what weir
    # writes (each-stores-events-have-one-schema-and-one-generator).
    "crates/timber-verify/src/events/**"
    # The trust domain's ledger's events, as `weir schema gen` writes them
    # from the published set's stores/ledger/, which command:test
    # compares byte for byte with what weir writes
    # (each-stores-events-have-one-schema-and-one-generator).
    "crates/timber-command/src/profiles/domain/events/**"
  ];

  programs.rustfmt.enable = true;
  programs.rustfmt.edition = "2021";

  programs.deadnix.enable = true;
  programs.nixfmt.enable = true;
  settings.formatter.deadnix.pipeline = "nix";
  settings.formatter.deadnix.priority = 1;
  settings.formatter.nixfmt.pipeline = "nix";
  settings.formatter.nixfmt.priority = 2;

  programs.shfmt.enable = true;
  programs.shfmt.indent_size = 2;
  # The herdr plugin's stand-ins: #!/bin/sh scripts with no extension.
  settings.formatter.shfmt.includes = [ "plugins/herdr/tests/fake/*" ];

  # .prototools is TOML, under a name with no extension.
  programs.taplo.enable = true;
  settings.formatter.taplo.includes = [ ".prototools" ];
  programs.yamlfmt.enable = true;
  programs.yamlfmt.settings.formatter = {
    type = "basic";
    retain_line_breaks_single = true;
  };

  # Biome lays out the TypeScript, JavaScript, CSS and JSON by the
  # settings biome.json holds, the ones root:lint-biome lints by, so the
  # two never differ, as boomdrivedev/boom's treefmt and lint tasks share
  # one biome.json. Biome reads biome.json from the tree's root, where
  # treefmt runs it, and leaves out what its `files.includes` leaves out.
  # Biome is the package devenv.nix puts in the shell.
  settings.formatter.biome = {
    command = "${pkgs.biome}/bin/biome";
    options = [
      "format"
      "--write"
      "--no-errors-on-unmatched"
    ];
    includes = [
      "*.js"
      "*.ts"
      "*.mjs"
      "*.mts"
      "*.cjs"
      "*.cts"
      "*.jsx"
      "*.tsx"
      "*.json"
      "*.jsonc"
      "*.css"
    ];
  };
}
