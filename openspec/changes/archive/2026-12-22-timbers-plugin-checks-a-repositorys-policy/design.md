# Design

## Context

See proposal.md, Why. What the code gives today:

- `PolicyFile` (`crates/timber/src/profiles/policy/file/mod.rs`) is the
  one reader of `.config/timber.toml`. `AtRevision::new` takes the file's
  bytes and a function that reads a path of the same tree, so it needs no
  git of its own. Each operation judges its own part, when it is asked.
- The core's `apply` asks the declarations and the installations. It reads
  the acceptance and the channel's claims only after the chain, and its
  target's settings later still. It reads neither `[workflow]` nor another
  installation's settings.
- `Target::credentials` answers from an installation's settings alone,
  opens no credential, and is unreadable naming the key where the settings
  cannot be read, as `desired` is. `timber init actions` asks it of targets
  that are bound over stores never opened (`NoStores`).

## Goals / Non-Goals

**Goals:**

- One reading, which `timber check` and `timber apply` both run.
- A place where the family's release rules can be added as further
  refusals, by the change that owns them.

**Non-Goals:**

- To judge what no apply reads: `[layout]`, `[upstream]`, `[cache]`, a
  definition that no installation names, and the CI names that
  `timber init actions` holds apart.
- To say whether a credential, a store or a host is there.

## Decisions

### 1. The reading is a function of the core over what the policy states

`crates/timber-core/src/reading.rs` holds the reading. It takes `Stated`,
a plain struct of the answers of the policy seam: the declarations, the
installations, the claims of `[acceptance]` and of each channel that an
installation follows, and the workflow's action, each a `SeamResult`. It
takes too the targets by name and the maker of targets from definitions.
It answers the refusals in a fixed order, equal ones once, or, with none,
the declarations, the installations and the target of each.

- `Stated::at(policy, revision)` asks the policy seam, for apply.
- `PolicyFile::stated_in(checkout)` reads the working tree through
  `AtRevision`, for `timber check`. A root's file, and the policy, that is
  a symbolic link is read as git holds it, by its link's text, so that the
  checkout and the landed tree read alike.

The struct has no optional field, so a part added to one maker and left
out of the other does not compile. An audience with no table is absent in
the policy seam, and the reading passes over it.

The order is: declarations, installations and channels, acceptance, each
followed channel's claims, `[workflow]`, then each installation's target
in the order the policy seam answers them, by component and then name.
Within the tables of installations and channels the
reader answers its first break, as it does today.

Alternatives: a second `Policy` profile over a checkout would answer
operations by revision that a checkout has none of. `timber check` as an
apply with fakes would put test code in the binary.

### 2. A target's settings are read by `Target::credentials`

It already has the contract that the reading needs, for every target, code
or definition. A new operation would state the same contract twice. The
specs say often that a target is asked nothing. One new requirement of
`installation-apply` says that this question is not such an ask, and the
core's apply tests leave it out of the operations they count.

### 3. The host's definitions are the one thing check cannot see

`timber check` reads the repository's definitions and timber's own. A host
may define an adapter too, and its definition stands over timber's own of
that name (`timber-meets-each-system-through-an-adapter`).

- A name that neither the repository nor timber defines is refused by
  `timber check`, absent, in the words an apply gives on a host that binds
  none. A check that a gate requires fails what it cannot judge
  (`a-gate-check-fails-what-it-cannot-read`).
- An apply reads with its own binding, so the host's definition judges the
  settings there.
- An apply passes over another installation whose adapter its own host
  lacks. Otherwise a repository applied from two hosts, each with an
  adapter of its own, could be applied from neither.

A repository whose hosts define adapters writes the definition into its
own `[adapters]` to pass the check. No repository of the drive names an
adapter that only a host defines.

### 4. Check answers every refusal, and apply the first

A person who fixes a policy wants the whole list, and an apply answers
one. Apply takes the first of the same list. The words are the reader's
own. Apply's reason line also names the revision it read, and check's line
begins `.config/timber.toml: `, the form that
`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`
shows. For a policy that cannot be read, the words are what the reader
said. For a target they are what could not be read, then what the adapter
said.

The four answers and their exits stay as every command has them, so most
refusals of a policy are unreadable and exit 3. Apply records none of
those, as today.

### 5. An installation with neither `runs` nor a target passes

`policy-file` lets an installation name no target. One that names no
`runs` either is a declaration that nothing applies, and a repository of
the drive has two. One that names `runs` has an apply, which would answer
absent, so the reading refuses it.

### 6. `timber check` binds nothing

It takes the way of `verify --export` and `serve`: `Command::binding`
answers absent and the command never reads it. It finds the root of the
working tree that holds the folder it runs in by the git library and no
process. Its targets are `profiles::target::bound` over
`NoStores`, with no credentials and no host's definitions. The new module
is `commands/check.rs`. The core's `check.rs`, the check of a move, keeps
its name.

The check governs nothing. A publish, a move and an apply still read the
policy at a landed revision
(`the-policy-is-read-from-a-landed-revision`).

### 7. timber's own task builds the program from the tree

`cli:policy` runs `cargo run --quiet --locked -p timber -- check`, in a
target folder of its own (`root:targets`). No version of timber holds the
command yet, and timber's own policy may use a key that this tree's reader
is the first to read. So the tree is the pin, and the task's inputs are
what the binary is built from: the crates' sources, `Cargo.toml`,
`Cargo.lock` and `rust-toolchain.toml`, beside `.config/timber.toml`. The
policy names no root's file. The task is a task of `cli`, whose group
names those sources.

`[place]` keeps `#check-timber` on the hosts, since the bolts' and main's
own system is deneb's. The task and the gates' entries land in one commit
(`a-gate-never-passes-on-a-check-that-nothing-gives`).

Alternative: a released timber pinned in `devenv.nix`. It could not be
written until a version holds the command, and it would refuse a policy
that uses a new key.

### 8. The plugin is one policy in a moon project of its own

`plugins/boomdrive/boom/policies/timber.toml` is the place that
`a-plugin-gives-each-part-under-a-name-one-tool-owns` names. It has nine
gate tables, `[tier.<tier>.<gate>]`, each `require = ["#check-timber"]`.
Boomdrive's own check of a policy, `policies/check-policies.sh` at
004b82256e5d, accepts that file. The folder holds no manifest, no
`sluice/` folder and no version. timber's tree at a tag is what a drive
takes, as it takes headwater's, so the flake needs no new output.

`plugin-boomdrive` in `.moon/workspace.yml` has one check, `policies`,
which reads the file with the shell's `taplo` and `jq` and compares it
whole with what the spec states. A comparison of the whole file leaves the
format's schema nothing to add, so timber keeps no copy of that schema.
treefmt's taplo formats the file, and `root:lint-shellcheck` reads the
script.

## Risks / Trade-offs

- [An entry that is broken stops the apply of every installation] → The
  unit asks for it, and the gate refuses such an entry before it lands.
  For a policy that landed before the check, the answer names the entry.
- [The tree's reader accepts a key that the released timber, which applies
  in CI, does not] → That holds of timber's repository alone, and is so
  today. Another repository pins one version for the check and the action.
- [Another build of the binary on deneb at each change to a crate] → The
  task replays when neither the crates nor the policy changed.
- [A repository's host overrides a timber adapter with other settings] →
  Check refuses settings that the host would read. The repository writes
  the definition in its own file.

## Migration Plan

The landing puts the task, the gates' entries and the command in together.
Each other repository turns the plugin on once a version of timber holds
the command, with its pin, its task and its gates' entries in one change.
To go back, revert the landing.
