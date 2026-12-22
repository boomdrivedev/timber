# Proposal

## Why

An installation applied in CI runs its apply in a GitHub-hosted job,
whose runner has none of the repository's tools: the `alchemy` adapter
needs the `bun` that `.prototools` pins. The accepted decision
`an-installation-applied-in-ci-names-its-setup` has the installation
name its setup, such as `setup = "proto"`, and timber's action install
it before the apply. timber-action reads that setup from the
installation in `timber status --json`. Today timber refuses `setup` as
a key that an installation's table does not hold, and status hands no
setup, so no repository can name one and the action installs none.

Sources: `an-installation-applied-in-ci-names-its-setup@2d37ca07917f`;
`a-pool-names-the-setup-of-its-machines@51b44af9a58d`.

## What Changes

- **An installation applied in CI names its setup.** The policy file
  profile reads `setup` on an installation's table, beside
  `runs = { ci = "github-actions" }`: one name, or a list of names in
  the order of their install, each once. A `setup` of `[]` names none.
  Each name is carried as written.
- **Only an installation applied in CI names a setup.** A `setup` on an
  installation whose `runs` is a `kind` or a `schedule` binding, or that
  writes no `runs`, makes the channels and the installations unreadable,
  naming the installation's table and `setup`.
- **A setup outside its form is unreadable.** A `setup` that is no name
  and no list, an empty name, a list that holds anything but names, and
  a name written twice make the channels and the installations
  unreadable, naming the installation's table and `setup`.
- **The policy seam carries the setup.** The installations answer
  carries each installation's setup, in its machine-readable form as
  `setup`, a list of names, and no `setup` where the installation names
  none. The policy carries it and acts on none of it.
- **`timber status` hands the setup to timber's action.** Status answers
  each installation's setup from the policy at the landed head. The text
  prints `setup` then the names on the installation's line, after what
  runs its apply; `--json` carries the installation's `setup`, the list
  that timber-action reads.
- **The site** says how an installation applied in CI names its setup,
  and what status prints of it.
- **Boom** takes a decision for how timber reads and hands the setup.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: an installation's words take `setup`; the profile reads
  one name or a list of names, refuses a setup outside its form, and
  refuses one on an installation that is not applied in CI.
- `seam-contracts`: the policy's installations carry each one's setup,
  written and read back as `setup`, an answer written before it reading
  as naming none.
- `conformance-suite`: the policy's group holds each installation's
  setup, over the fake policy and over the policy file.
- `installation-status`: status answers each installation's setup, and
  prints it on the installation's line and carries it as `setup` in its
  JSON.

## Impact

- `crates/timber-seams/src/policy.rs`: the setup name's type, and
  `DeclaredInstallation` carries the setup.
- `crates/timber/src/profiles/policy/file/`: `setup` read and refused
  outside its form, with cases in `wrong/` and their snapshots.
- `crates/timber-core/src/status.rs` and
  `crates/timber/src/commands/status.rs`: the installation's setup, on
  its line and in its JSON.
- Every maker of `DeclaredInstallation` in `timber`, `timber-core`'s
  tests, `timber-fakes` and `timber-conformance`.
- `crates/timber-conformance/src/seams/policy.rs` and
  `crates/timber/tests/end_to_end/policy_file.rs`.
- `site/src/content/docs/guides/integrations/targets.mdx` and
  `surfaces.mdx`.
- No schema and no event changes. An older timber refuses a policy that
  names `setup`, as it refuses any key it does not know.

## Out of scope

- **Installing the setup.** timber-action installs each setup from its
  own pinned release and applies at the version's revision, in its
  change `timbers-action-runs-the-setup-an-applied-installation-names`,
  already landed. `timber apply` reads nothing of `setup` and installs
  nothing.
- **Which setups exist.** timber judges a setup's form, not its names.
  The action holds each setup's pins and refuses a name that it does not
  know, naming the setups that it knows
  (`a-tools-action-reads-the-policy-from-the-tool`, proposed).
- **The record of the setup in timber's store.** Version 3's `Declared`
  installation holds no setup and never changes
  (`a-released-schema-version-never-changes`), and the cloud starts the
  job without it, since the action reads the setup from status. So a
  landing that changes only an installation's setup records no new
  policy. Nothing waits on it; a later change records the setup only if
  the cloud comes to read it.
- **timber's own policy.** `[installations.timber.github]` runs `gh`,
  which the runner has, and names no setup.
- **timber's other surfaces.** The served page and the herdr plugin show
  no setup; a change of its own adds it to what they draw.
