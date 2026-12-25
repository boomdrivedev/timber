# Design

## Context

See proposal.md for why, and the spec `integrations` for each rule. Read at
`297acb2b8`, which is main.

- The policy file has one parser, `crates/timber-verify/src/policy/mod.rs`.
  `installation_tables` gives each `[installations]` table as an
  `InstallationTable` with its component, name and header. `resolve` makes
  of them the channels and the `DeclaredInstallation`s that every reader
  takes, and `reporters_installations` holds the signers' lists to them.
- `crates/timber-verify/src/policy/keys.rs` holds the known keys of each
  table. `[integrations]` stands there as "not read yet".
- `github_release` is timber's own definition,
  `crates/timber-command/src/profiles/target/adapter/github_release.toml`, with
  timber's code in `profiles/target/github_release/`.
- `crates/timber-core/src/output_settings.rs` hands an apply each setting
  that names outputs as the judging revision gives it, for the installation
  of the same component, name and target.
- The drive store records what runs each installation, and the cloud starts
  an apply from that record. So what runs a release is known where the
  policy is read, not where a target is bound.

Accepted rules this change meets:
`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@9fecc35b2274`,
`timber-meets-each-system-through-an-adapter@bf91dc200fd8`,
`a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46`,
`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`,
and `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a`.

## Goals / Non-Goals

**Goals:**

- One place turns a release table into an installation, so no reader of
  installations learns of integrations.
- A repository moves from the old table to the new one with the
  installation's name, history and reports unbroken.

**Non-Goals:**

- A list of integrations on the policy seam. Nothing reads one until timber
  tells of deploys.

## The file

```toml
# .config/timber.toml
[[component]]
name = "cli"

[integrations.github.releases.cli]        # the installation cli/github
channel = "stable"
files   = ["cli-x86_64-linux.tar.gz", "cli-aarch64-darwin.tar.gz"]
```

It reads as this table does today, but for the token's name:

```toml
[installations.cli.github]
channel = "stable"
runs    = { ci = "github-actions" }
target.github_release = { credential = "TIMBER_GITHUB_TOKEN", files = ["cli-x86_64-linux.tar.gz", "cli-aarch64-darwin.tar.gz"] }
```

A second table of one tool, a release that a host makes, and a tool that is
off:

```toml
[integrations.github]
on = false                                # its settings stay

[integrations.github.releases.cli]
channel = "stable"

[integrations.internal]
adapter = "github"
runs    = { kind = "timber/apply" }       # for each of its releases

[integrations.internal.releases.cli]      # cli/internal
channel    = "beta"
credential = "CLI_RELEASES"               # a host has no job's token
draft      = true
```

```mermaid
flowchart LR
  file["[integrations.github.releases.cli]"] --> policy["the policy's reader"]
  own["timber's definition: release, runs"] --> policy
  old["[installations...]"] --> policy
  policy --> inst["installations: cli/github, ..."]
  inst --> all["channels, workflow, record, apply, status"]
```

## Decisions

### 1. The policy's reader makes the installations

A new module, `crates/timber-verify/src/policy/integrations.rs`, reads the
table `integrations` of `File` and gives an `InstallationTable` for each
release table of an integration that is on: the installation's keys split
off, every other key under `target.<release adapter>`, the header
`[integrations.<name>.releases.<component>]`, the name `<name>`.
`installation_tables` appends them. So channels, `after`, soaks, agents'
rules, signers' lists, the workflow, `timber init`, the record, status and
apply take them unchanged, at whatever revision the caller asks, and each
refusal names the release table.

- Not taken: the core makes them from a new seam operation. The page, a
  follower and the cloud read the policy with `timber-verify` alone.

### 2. timber's definition of `github` stands beside the givens

`crates/timber-verify/src/policy/integrations.toml` holds:

```toml
[adapters.github]
release = "github_release"
runs = { ci = "github-actions" }
```

It is embedded and read by the function that reads a repository's
definition. A repository's `[adapters.<name>]` stands over it whole.

A host's file cannot define an integration's adapter, although
`timber-meets-each-system-through-an-adapter` lets a host define adapters
in general. A publish, the cloud, a follower and the page all read what the
releases are and what runs them, and none has that host's file. The adapter
that `release` names is a target, and may still be a host's. So
`definition::read` in `crates/timber-command/src/profiles/target/adapter/` refuses
`release` in words of its own.

In a definition with `release`, `runs` is an installation's `runs`. In one
with `code`, it is the code's runs by role. The walk of the keys judges it
as the former only where `release` stands beside it.

### 3. What an integration's table holds

`on`, `adapter`, `runs` and `releases` are read. `deployments`,
`credential` and `credentials` are refused while the integration is on: no
definition gives a tell yet. A key of an installation but `runs` is
refused. Each other key is a setting that a release takes where it does not
name it.

`tells` joins the "not read yet" keys of a definition, in the place that
`integrations` leaves.

The adapter that applies a release judges its settings, as it judges a
target's: the policy's reader knows no adapter's settings. So `aprovers` in
a release table is refused by the reading of the targets, which
`timber check` and each apply do first, in words that name it and the
settings that the adapter reads.

### 4. Off

An integration that is off gives no `InstallationTable`. The module also
answers the names that its releases would have, for two uses: the refusal
of a name that an installation has, and the words "is off" where another
table names such an installation. Its adapter, its `deployments` and its
credential are not judged while it is off, and neither is the component of
a release table, so a component can go before the integration's tables do.
A misspelled key of its own, such as `adaptr`, is still found by its
closeness to one, where no release would take it.

### 5. The job's token

`TIMBER_GITHUB_TOKEN` is supplied by one function in
`crates/timber-core/src/actions.rs`. For a `github_release` target that
`github-actions` runs, with no definition of the repository's and with
neither `credential` nor `credentials`, it gives the settings with
`credential = "TIMBER_GITHUB_TOKEN"`. The three places that build an
`Installation` from a declared target call it: `credentials_of` there,
`target` in `reading.rs`, and the apply in `apply.rs`. The workflow's line,
the read of the job's variable and the answer of `timber init actions` then
follow as for a credential that a table names.

`TIMBER_*` is dropped from each run of an adapter, so `gh` sees the token in
`GH_TOKEN` alone.

- Not taken: the policy's reader writes the credential. The record and the
  page would then show a credential that no one wrote.
- Not taken: `GITHUB_TOKEN`. A repository may have a key of that name for
  another target, and `gh` reads that variable itself.

### 6. `files`, and the old table

`github_release.toml` names `files = { type = "outputs", default = [] }` in
place of `assets`, and the code's declared settings and its `Settings`
follow.

`{{files}}` is also what timber gives an apply's runs, the folder of the
version's files, and the reader of definitions refuses a setting that bears
the name of such a placeholder. A boolean and a list fill no placeholder, so
that refusal is for a string and an output alone, and a definition whose
`files` is a list names no `{{files}}` in its runs. timber's own names none.

`a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46`
calls the setting `files`. The table of before,
`target.github_release` under `[installations]`, still reads until each of
our repositories has changed. One function in the policy's reader carries
its `assets` as `files`, unless the repository defines `github_release`
itself. It does so at each revision, so the judging revision of a version
under the old table and a head with the new table name one setting, and
`output_settings.rs` finds the old list.

`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it@fa16ad0b5081`
would have timber refuse `assets` in a file that a person writes. This
change departs from it for that one key and for that time, as the brief
of this work says: a timber that refused it would stop the workflow of every
repository that still has the table. The later change that removes the
function ends the departure.

### 7. Room for a checksum file beside each file

The code's `Read`, one thing that the release carries, holds the output's
name. It becomes an attachment: the name on the release, the path of its
bytes and their digest. The upload, the comparison with what the release
holds, and the refusal of a missing file take attachments and never an
output. A checksum file is then one more attachment made from the one
beside it. Nothing here makes one, and no setting is held for it. An asset
of the release that no attachment names is left, as today.

## Risks / Trade-offs

- [The timber that a repository's workflow runs is older, and refuses
  `[integrations]`] → a repository changes its policy only after
  `boomdrivedev/timber-action` names a timber with this change. timber's own
  policy, `check-release.sh` and the spec `releases` stay as they are here.
- [The token's name changes with the table, and so does `timber.yml`] → the
  site and the skill say to run `timber init actions --force` in the same
  change, and `timber check` refuses a workflow that differs.
- [After the old reading goes, a version judged under `assets` names no
  `files`, and an apply of it would make a release with none] → the change
  that removes the reading decides that case. Its design is to name it.
- [`on = false` makes a file unreadable where a signer's list names the
  release] → the words name both tables and say that the integration is
  off.
- [A definition of a host's with `code = "github_release"` and `assets`
  stops reading] → its refusal names `settings.files`, the one line to
  rename.

## Migration Plan

1. This change lands, and timber publishes.
2. `boomdrivedev/timber-action` names that timber.
3. Each repository moves `[installations.<component>.github]` to
   `[integrations.github.releases.<component>]`, `assets` to `files`, and
   writes `timber.yml` again, timber's own first. The installation keeps
   its name, so its chain and its reports go on.
4. A later change removes the old way.

A repository goes back by putting its old table back.
