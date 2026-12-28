# Proposal

## New names

- **`output`**: a setting type of an adapter definition, for a setting
  that names one output of the component, beside `outputs`, a list.
- **`OutputSetting`**: a setting of a target that names outputs: its key,
  whether the table must give it, and the outputs it names.
- **`Target::outputs`**: the question that asks a target which of an
  installation's settings name outputs, and which outputs they name.
- **`IndexMeta::file_of`**: the file that a version holds of an output,
  where it holds one.
- **`names_outputs`**: what a test calls on the fake target to say which
  settings name outputs.

## Why

A version carries the outputs that the revision whose gate judged its
landing declares. timber's apply reads every setting of an installation
at the branch's landed head, so a landing that adds an output and names
it in an installation makes the next apply ask the version for a file it
does not carry. The accepted rules say that an apply reads each setting
that names an output at the judging revision, and each other setting at
the head (`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`,
`a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46`).

## What Changes

- **Output settings at the judging revision.** An apply reads each
  setting that names an output at the judging revision of the version it
  applies, where that revision declares the installation with the head's
  target: the files that a GitHub release attaches, Dash0's dashboards,
  the Nix cache's list of closures, the closure of a clan machine, the
  archive of `cloudflare_workers`, and each such setting of a host's or a
  repository's own adapter.
- **Otherwise at the head.** Where that revision does not declare the
  installation, or declares it with another target, those settings are
  read at the landed head. Every other setting always is.
- **A target says which settings name outputs.** The core asks the
  target, so it names no adapter and no setting's key. A setting that is
  renamed later needs no change here.
- **The type `output`.** An adapter definition types a setting that names
  one output as `output`. timber's own `cloudflare_workers` types
  `archive` so, and its own `nix_cache` types `list` so.
- **Absent, before anything is applied.** An apply answers absent where
  the version lacks an output that those settings name, naming the
  output, the installation, the setting and the revision it was read at.
- **BREAKING** for `nix_cache`: a `list` whose name holds a character
  other than a letter, a digit, `.`, `-` or `_`, or begins or ends with
  `.`, is refused by the table's reader, before the script runs. The
  `archive` of `cloudflare_workers` is held to the same form.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `installation-apply`: output settings read at the judging revision or
  the head; the absent answer for an output the version lacks.
- `seam-contracts`: a target answers which of its settings name outputs.
- `seam-fakes`: the fake target answers the output settings a test sets.
- `conformance-suite`: the target's group and the apply group hold both.
- `adapter-definitions`: the type `output`, its default, its form and its
  placeholder.
- `nix-cache-target`: `list` is read as the name of one output.
- `cloudflare-workers-adapter`: `archive` is the name of one output.

## Out of scope

- The checks of a version, and `timber verify`, reading the claims each
  version requires at the judging revision:
  `timbers-checks-read-acceptance-at-the-judging-revision`, on this bolt.
- The rename of `github_release`'s `assets` to `files`, and the packslip:
  a later change of the GitHub release target. This change works under
  either name.
- sluice writing the `Sluice-Judged-At` trailer: sluice's unit
  `a-landing-commit-names-the-revision-whose-gate-judged-it`. Until a
  landing names a judging revision, the settings are read at the
  version's own revision.
- `timber check` refusing an installation that names an output its
  component does not declare: no change waits for it.

## Impact

- `crates/timber-seams/src/`: `target.rs`, `artifact.rs`,
  `declarations.rs`.
- `crates/timber-core/src/`: `apply.rs`, `check.rs`, a new
  `output_settings.rs`.
- `crates/timber/src/profiles/target/`: `adapter/` (`definition.rs`,
  `table.rs`, `mod.rs`, `nix_cache.toml`, `cloudflare_workers.toml`),
  `dash0/mod.rs`, `nix_fleet/push/mod.rs`, `file_artifact.rs`.
- `crates/timber-fakes/src/target.rs` and `crates/timber-conformance/`.
- `site/src/content/docs/guides/integrations/targets.mdx`.
- No new dependency, no new file of the policy, and no change to a report
  or to an event of the drive store.
