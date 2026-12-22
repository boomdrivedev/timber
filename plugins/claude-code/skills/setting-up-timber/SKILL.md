---
name: setting-up-timber
description: Set timber up in a repository, writing its policy `.config/timber.toml` and the one workflow `.github/workflows/timber.yml` that timber writes from it. Use when asked to set up or adopt timber, to write, change or explain `.config/timber.toml` or `.github/workflows/timber.yml`, to run the timber workflow on more branches, or when a job's publish is refused naming its registry or its drive. Load using-timber for the rules of every session.
---

# Setting up timber

A repository is set up for timber by two files. `.config/timber.toml` is
the policy, which you write and land through the merge queue.
`.github/workflows/timber.yml` is the workflow, which timber writes from
the landed policy. Each rule below names, in backticks, the claim it
rests on, and states the rule whole.

## 1. The binary

Run `timber --version` before anything else. Where it fails, show the
person how you would install timber, from timber's flake or from the
archive for the host's system, and install it only after they say yes.

## 2. The repository first

Read what the repository already declares before you propose a line:

- its packages, and which of them its ecosystem marks public;
- its build tasks, such as moon's, and the file each task's outputs
  make;
- its merge queue, the branches it lands, and the checks each branch's
  gate requires;
- its Conventional Commits, and the tags it already carries, which give
  a component's prefix.

Then propose the file, show it to the person, and ask what to change.

## 3. The tables of `.config/timber.toml`

timber reads the policy from the file at a landed revision, never from
a checkout. Where the file writes none, the channels beta and stable,
the policy for a layout and `[cache]` are timber's givens.

**`[[component]]`.** Each component: its `name`, its `outputs`, the
`paths` whose changes make a version of it, the `prefix` of its tags,
and `projections`, the ecosystem each output is packed in, such as
`file`, `npm`, `cargo` or `image`. No two components share a prefix.

```toml
[[component]]
name = "api"
outputs = ["api.tar.gz"]
paths = ["src/**"]
prefix = "v"
projections = { "api.tar.gz" = "file" }
```

A repository of one component may declare no `[[component]]`, and write
`outputs = [...]`, `[projections]` and `[version] prefix` at the top
level instead. Then every path is that component's.

**`[version]`.** The rule git-cliff names each version by: `prefix`,
`initial`, `prerelease`, `features_always_bump_minor` and
`breaking_always_bump_major`. A breaking change bumps the minor version,
never the major, while the major version is 0, so
`breaking_always_bump_major = true` and
`features_always_bump_minor = false` are refused
(`a-breaking-change-bumps-the-minor-version-while-the-major-is-0`).

```toml
[version]
features_always_bump_minor = true
breaking_always_bump_major = false
```

**`[build.outputs."<output>"]`.** The build task that makes an output,
which the gate requires, so the publish takes what the gate built.

```toml
[build.outputs."api.tar.gz"]
task = "api:dist"
```

**`[signers.<name>]`.** One signer: exactly one key that it is verified
by, such as `ssh` for a host's key, `workflow` for a CI job's workflow
identity or `passkey` for a member under a root; `kinds`, the claims it
may make; and `checks`, the checks it may claim a verdict of.

```toml
[signers.main]
workflow = "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[signers.release-lead]
passkey = "mbr_7Q2@acme"
kinds = ["promotion"]
```

**`[roots.<name>]`.** A trusted root, by `trusted_root`, the path of a
file in the repository, which a `passkey` signer names after its `@`.

```toml
[roots.acme]
trusted_root = ".config/timber/roots/acme.json"
```

**`[acceptance]`, `[layout]` and `[upstream]`.** Each holds `require`,
the claims in the order they are read, each with its `kind`, its `check`
where it is a verdict, and its `signers`, by their names in
`[signers]`. `[acceptance]` is what accepts
a version, `[layout]` what a consumer's layout requires, and
`[upstream]` what a public package read through the pull-through cache
requires. None names a channel.

```toml
[acceptance]
require = [
  { kind = "provenance", signers = ["main"] },
  { kind = "verdict", check = "api:dist", signers = ["pool"] },
]
```

**`[cache]`.** `keep_days`, how long cache entries are kept, given 30.

**`[channels.<component>.<name>]`.** A channel of a component, or
`[channels.<name>]` where no component is declared. timber gives each
component `beta`, `auto`, and `stable`, `manual` and bound to beta. A
table names `policy` (`auto` or `manual`), `bound_to`, `require`,
`approvers` (teams, `@<name>`), `prereleases` and `followers_see`. A
table whose name ends in `/*` is a channel pattern, a channel for each
branch that its `branches` names:

```toml
[channels.api.stable]
approvers = ["@release"]

[channels.api."lts/*"]
branches = "release/*"
```

**`[installations.<component>.<name>]`.** A running copy of a component,
or `[installations.<name>]` where no component is declared. It names
the `channel` it follows; `runs`, what runs its apply, one of
`{ ci = "github-actions" }`, `{ kind = "<kind>" }` or
`{ schedule = "<scheduler>" }`; `target.<adapter>`, the adapter and its
settings; `setup`, what the CI job installs first; `address`, the one
https URL where it answers; and `agents`, its rules for an agent's acts.
A `manual` installation may name its `approvers`.

```toml
[installations.api.staging]
channel = "beta"
runs = { ci = "github-actions" }
setup = "proto"
address = "https://staging.acme.example"

[installations.api.staging.target.cloudflare_workers]
folder = "site"
credentials = { CLOUDFLARE_API_TOKEN = "cf-staging" }
```

**`[adapters.<name>]`.** The repository's own definition of an adapter:
the program the apply runs, as a list of runs with no shell, its
`settings`, its credentials and how to read what runs. timber gives its
own adapters, such as `github_release`, `cloudflare_workers`,
`nix_cache` and `alchemy`, and a repository defines one only for a
system those do not meet. An installation names an adapter and its
settings, never a command line
(`timber-meets-each-system-through-an-adapter`).

**`[workflow]`.** `action`, the full 40-hex commit of timber's action,
written only while timber's release is stuck, and removed once the next
version publishes
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`).

The list is the one that `File` in
`crates/timber/src/profiles/policy/file/mod.rs` of timber's repository
reads, each table as timber's `policy-file` spec states it. Where the
binary refuses a key, its words name the table and the form to use.

## 4. The check of the policy

`timber check` refuses a `.config/timber.toml` that timber could not
apply, before it merges. It reads the checkout's file, committed or not,
with no bindings file, no key and no network, and `timber apply` refuses
the same policy in the same words. So write no check of the policy of
the repository's own.

1. Pin timber with the repository's other tools, and write a task in the
   repository's own runner that runs `timber check`
   (`a-plugins-check-is-a-program-that-its-project-pins-and-runs`).
   `timber init` writes no task.
2. Give the task the tag `check-timber` and no other, the tag that
   timber's Boomdrive plugin requires of each gate
   (`a-plugin-gives-policies-that-require-its-own-checks`).
3. Name among the task's inputs the policy, the roots' files and the file
   that holds the pin, so that it runs again when any of them changes.
4. Require `#check-timber` in each gate of the merge queue in the same
   change as the task. sluice lands no tree whose gate requires a check
   that no task gives (`a-gate-never-passes-on-a-check-that-nothing-gives`).

In moon, with timber pinned by devenv:

```yaml
tasks:
  policy:
    command: 'timber check'
    inputs:
      - '/.config/timber.toml'
      - '/.config/timber/roots/**/*'
      - '/devenv.nix'
      - '/devenv.lock'
    tags: [check-timber]
    options: {runFromWorkspaceRoot: true}
```

An adapter that only a host's file defines is absent to the check, which
fails what it cannot judge (`a-gate-check-fails-what-it-cannot-read`).
Write its definition in the repository's own `[adapters]`.

## 5. The host's file is the operator's

`~/.config/timber/config.toml` binds a host's store, landing and signer,
each seam's table naming its profile by one key. The repository binds
the build, the projections and the policy
(`the-host-binds-its-seams-in-one-file`). Write the host's file only
when the person asks you to.

## 6. The workflow

One workflow, `timber.yml`, runs at every merge into main or into a
bolt, at each deploy that the cloud asks for, and when a bolt's branch
is deleted. Its one job runs one step, timber's action, and timber
writes the workflow from the policy
(`every-merge-and-each-deploy-runs-one-timber-workflow`).

1. Land the policy first, through the merge queue.
2. Then run `timber init actions`. It reads the policy at the branch's
   landed head and writes `.github/workflows/timber.yml` whole.
3. Run again on the same policy, it leaves the file as it is. Where the
   file differs from what timber writes, it names the first line that
   differs and exits 1, and `timber init actions --force` writes
   timber's file in its place.
4. Land the workflow through the merge queue.

No one edits a line of `.github/workflows/timber.yml` by hand. A change
of its triggers, its branches or its action's commit is a change of the
policy: a channel pattern's `branches`, or `[workflow] action`. Land it,
then write the workflow again with `timber init actions --force`. To
run the workflow on a push of each `release/*` branch, declare a channel
pattern whose `branches` is `release/*`, as in part 3.

`timber init actions` also names each credential that each
installation's secret `TIMBER_CREDENTIALS` holds, and prints no value.
The step names the drive from the variable `TIMBER_DRIVE` and the
credentials from the secret `TIMBER_CREDENTIALS`. Their values are the
operator's.

## 7. The registry

timber publishes a checkout's versions under its drive's path in the
account's registry. A job, or an attached host, learns that registry
only from the cloud, when it signs in. A drive of no account publishes
to the registry its host's file names, else to an OCI layout on that
host (`timber-binds-the-registry-of-the-checkouts-drive`).

So the account's setting of its registry is the one place that names
it. No workflow line, no step input, no repository variable and no
organization variable names it, and you write none. When you are asked
to make a job publish to a given registry, tell the person to set it as
the account's registry.

Where the action that a workflow runs still asks for an input that
`timber init actions` does not write, such as `registry`, that line is
the person's. Say so, and do not write it.

## 8. Read back

Once the policy lands, run `timber policy` at the landed head and read
its answer against what the person asked for: what acceptance and a
layout require, how long cache entries are kept, and each channel, with
how it moves, its claims and its promoters.
