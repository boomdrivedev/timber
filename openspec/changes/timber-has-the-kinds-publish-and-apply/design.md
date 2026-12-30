# Design

## Context

flume runs a command stage as a program in the stream's terminal, in a place: a
worktree of the host's clone, on a branch of its own. It fills one part of the
command, `{{params}}`, with the path of the file that the launch carried. A run
that exits 0 with nothing committed is delivered only where the kind reads that
exit. A place whose kind lands nothing is over by itself at a final state, from
flume's commit cac6bfcb9 on, which no release up to v0.73.0 holds.

`timber publish` with no revision is already the one command for a scheduler, a
kind and a person. `timber apply` takes its installation as an argument, and
asks a question where its input and its output are a terminal. A command is
bound to its drive's store from `--drive` before it runs.

### Which computer has the files that a publish needs

A publish builds nothing that a check's result names. It takes each output, and
the signed result, from the store that the command is bound to, and that the run
of the checks pushed to (`[cache] push = "timber push {folder}"`).

| The drive | The store a publish is bound to | A computer that did not run the checks |
|---|---|---|
| an account's, on an attached computer | the registry that the cloud names for the drive | has the files, once the run's push ended |
| of no account, `[store] registry` in the computer's file | that registry | has them, where both files name one registry |
| of no account, nothing written | a layout on the computer's own disk | does not have them, and the publish is refused |

A landing with no result, under a policy that names no signer of results, is
built where it is published, on any computer that has the repository's tools.

Rules that bind this work, beside those that the proposal and the specs name:

| Rule | What it asks here |
|---|---|
| `a-plugin-gives-each-part-under-a-name-one-tool-owns@b214b1b9f6c2` | the kinds in `flume/kinds/` |
| `each-next-version-of-a-family-kind-is-a-statechart-kind@cd599be228f4` | the statechart form |
| `the-core-starts-nothing-after-an-offer-or-a-landing@7e077ff4fec6` | no core crate learns of a launch |
| `the-kind-format-is-weirs-and-read-through-weir-kinds-alone@71994cf7abc8` | the test reads a package through `weir-kinds`, and no script parses one |
| `a-crate-is-split-only-where-a-measured-edit-rebuilds-less@051587feb9c0` | no new crate |
| `absent-refused-and-unreadable-are-three-answers@828b967a760f` | what a wrong file is answered |
| `a-refused-apply-starts-again-only-on-a-new-fact@0cece64880aa` | no kind tries again by itself |
| `an-apply-reads-its-credentials-the-same-way-wherever-it-runs@e5958db9c9c6` | the kind only runs `timber apply`, which reads the place that `[secrets]` names |
| `timber-gets-each-credential-through-secretspec@0b5dbea34b20` | no key of a launch carries a credential |

## Goals / Non-Goals

**Goals:**

- Kinds so thin that a change of timber's behaviour needs no new version of them.
- One reading of a launch's parameters, for both commands.

**Non-Goals:**

- A stage that mends a failed publish or apply.
- A check in a kind of what the policy names for its publish. The command holds
  the policy's refusals.
- A copy of files from one computer's layout to another's.
- Any code for credentials. `timber apply` holds the one reading of them.

## Decisions

### 1. The two packages

```toml
# plugins/boomdrive/flume/kinds/publish@1/kind.toml
[kinds.publish]
title = "A publish"
version = 1
lands = false

[kinds.publish.regions.main]
initial = "publish"

[kinds.publish.regions.main.states.publish]
machine = "command"
params = { command = ["timber", "publish", "--params", "{{params}}"] }
transitions = [
  { when = { ev = "stage.exit", is = 0 }, to = "done" },
  { when = { final = "failed" }, to = "failed" },
]

[kinds.publish.regions.main.states.done]
final = true

[kinds.publish.regions.main.states.failed]
final = true
```

`apply@1` is the same, with the kind and its state named `apply`, the title "A
deploy" and the command `["timber", "apply", "--yes", "--params", "{{params}}"]`.
A comment at the head of each says what it runs, how it ends and which flume it
needs.

flume reads an exit before `failed`, so an exit 0 is `done`. Every other end is
`failed`: each other exit, a run that stopped with no exit, and one that began
otherwise than recorded. The stage runs once, so the bound of its failures is
never reached.

A failed run is not lost. flume gives the place's recipients the end `failed`,
with the exit and the path of the output. Another try is another launch, since
what starts a publish or an apply decides when to try again. Both commands find
what is there already, so a second launch does no harm.

- Not taken: a failure that waits on the place's caller. The caller is the cloud or
  a schedule, which answers nothing, so the place would hold its launch for good.
- Not taken: a transition for each of timber's exits. A new exit, or a run that
  stopped with none, would be taken by nothing.
- Not taken: one kind for both. The policy names each apart, and a lock trusts each
  apart.

### 2. The file has each key of its command

| Command | Keys |
|---|---|
| `timber publish` | `drive`, `branch` |
| `timber apply` | `drive`, `component`, `installation`, `start` |

`commands/params.rs` reads the file for both: it takes the path and the command's
keys, and gives each key's text. The values go into the command's own arguments
before it is bound, in `main` of `timber-command`, since the binding opens the
store of the drive that they name. Where the file can't be read, that answer
stands as the binding's own, so each command prints it as it prints any binding
that could not be made: as text or as JSON, with exit 3, and with no store opened.

`ApplyArgs.installation` becomes optional for the parser and required unless
`--params` is given. The usage says so.

Each key is required, and another is refused by its name. So the two sides of a
launch can't differ unseen: a file with no `drive` would write to a store that
nobody chose.

An apply gives its `start` back in its answer, and checks nothing of it. timber
holds no rule that says whether a start counts, and its store has no event of a
run's begin and end. The change `timber-records-what-starts-a-publish-and-how-a-deploy-went`
adds both, and finds the id where the launch puts it.

- Not taken: the arguments as words of the kind's command. flume fills in the path
  alone, so that no word of a launch reaches a command line.
- Not taken: a command of its own for a launch, such as `timber run`. It would be a
  second name for each act, with a second set of answers.
- Not taken: a script in the package that reads the file with `jq`. The computer
  would need `jq`, and the package would hold timber's logic.

### 3. The apply kind says `--yes`

A place's terminal is a terminal, so `timber apply` would print its question and
wait for ever. `--yes` prints the same lines and asks nothing, so the place's
output shows what the apply changed.

- Not taken: `--params` that means yes. A person who tries the file by hand at a
  terminal would put a version live unasked.
- Not taken: `--json`, which asks nothing too. A person reads the output of a run
  that failed.

### 4. A refused publish names the store that it asked

The core's ask holds the store's name already, such as `layout <path>`, for the
publish that it records. The refusals `NotInStore` and `ResultNotStored` of a
publish take it into their words, in one place of `publish.rs`:

```text
timber asked the store layout /home/ci/.local/share/timber/layout. The run of the
checks pushed to another store, or did not push: publish on a computer that binds
the store it pushed to.
```

The guide says which computer to lock the publish kind on: one that binds the store
that the checks push to.

- Not taken: words that the kind itself gives. A kind only runs a command, and a
  person at a terminal meets the same refusal.
- Not taken: a build on the computer that lacks the files. It would offer bytes that
  no check passed (`each-file-is-built-once-and-taken-everywhere-by-its-digest`).

### 5. The credentials are the apply's own

This tree's `timber apply` has one reading of credentials, for a job and for a
computer (`an-apply-reads-its-credentials-the-same-way-wherever-it-runs@e5958db9c9c6`). A
value in the computer's own variables or files is never taken for one that the
policy names, and where the policy names a sign-in, no person's session opens the
place. The job that `timber init actions` writes hands over a sign-in and an
address, and no credential's value.

| | At GitHub | On a computer |
|---|---|---|
| Names of the credentials | the installation's `credentials` | the same |
| Where the values are | the place that `[secrets]` gives, by SecretSpec | the same |
| What opens the place | the job's variables, from the installation's GitHub environment | weir's store on the computer |
| Who put that there | `timber init` | `timber init`, run once on that computer |
| A credential that is missing | unreadable, naming it, the installation and the place | the same words |

So the apply kind only runs the command. The test runs the same policy both ways,
with weir's store in memory, as the tests of a host's sign-in have it, since the
binary's own store is the computer's keychain.

The guide shows the whole setting of the kinds' first use, a small website, in one
place, all of it in `.config/timber.toml`:

```toml
[[component]]
name = "site"
outputs = ["site.tar.gz"]
paths = ["site/**"]
prefix = "site-v"
projections = { "site.tar.gz" = "file" }

[build.outputs."site.tar.gz"]
task = "site:release"

[publish]
runs = { kind = "timber/publish" }

[signers.laptop]
ssh = "<the computer's public key>"
kinds = ["provenance", "promotion"]

[acceptance]
require = [{ kind = "provenance", signers = ["laptop"] }]

[secrets]
store = "onepassword+token://acme-{installation}"
sign_in = ["service_account_token"]

[installations.site.live]
channel = "beta"
runs = { kind = "timber/apply" }

[installations.site.live.target.cloudflare_workers]
folder = "site"
credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }
```

- Not taken: the action's input `credentials`, lines of a name and a value. The
  released action writes each to a file for an older timber. This tree's timber
  reads no such file, and the workflow that it writes has no such input. The input
  goes with the release that carries this change.
- Not taken: a profile or an entry of the computer's own SecretSpec file, which
  would name the place. The policy names it once for every runner, and an apply
  reads no other (`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

### 6. Two checks of the kinds, no new crate

| Check | Where | What it holds |
|---|---|---|
| `kinds::kinds_` of `end_to_end` | `crates/timber-command/tests/end_to_end/kinds.rs`, in `check-tools` | the folder's entries, each package through `weir-kinds`, its states, its hash, and its own words run by the built binary in a worktree |
| the unit tests of `commands::params` | `timber-command`, in `check-fast` | the file's form |

The end-to-end test reads the words from the package and fills in the path as
flume does. So a kind and a command line that no longer agree fail there. No test
starts flume.

An edit of a kind runs `command:tools` and no other check of a crate. The
plugin's project gives its packages as the file group `kinds`, as herdr's gives
its documents, and an empty `sources`. So neither `command:test` nor
`command:lint` runs for it.

- Not taken: a crate at `plugins/boomdrive`. timber's workspace is its seven
  crates, and the plugin holds no Rust.
- Not taken: a shell check with taplo and jq, as the plugin's policy has. It would
  be a second parser of kinds, and it can't say whether flume would read the package.

## Risks / Trade-offs

- [A computer takes a publish whose files are in another computer's layout] → The
  publish is refused, names its store, and the place ends as `failed`. The guide
  says which computer to lock the kind on.
- [A failed place is over, so nobody has to act on it] → flume's end says `failed`
  to the place's recipients. What the page shows of a failed deploy waits on the
  record of each run's end.
- [flume calls the place's work `done` also where its run failed] → The run's own
  state, its end and its exit say `failed`, and the README says to read those.
- [The place's clone has no local branch of the name that `branch` gives, or an
  older one] → The commands read the policy at the clone's own branch, as on any
  computer. A missing branch is answered absent, by name.
- [An adapter's tool is not on the computer's `PATH`, since a command stage has no
  devenv shell] → The apply names the program that it lacks. The guide says that a
  computer that takes the kind needs the tools of the installations that it applies.
- [A computer where nobody ran `timber init` takes an apply] → The apply is refused,
  naming `timber init`, and changes nothing. The guide puts it before the lock.
- [An older flume leaves the place waiting for its caller's word] → The comment of
  each package and the README name the commit.
- [A timber on the computer without `--params`] → The command exits 2 and names it.
  The set gives the plugin and the program from one version.

## Migration Plan

1. The kinds come with the version of timber that holds this change. Nothing runs
   them by itself.
2. A person runs `timber init` on a computer that is to apply. The computer names `plugins/boomdrive/flume/kinds` of that version as flume's
   source `timber`, and a person locks `timber/publish@1` and `timber/apply@1`
   there.
3. A repository names the kinds in its policy. To go back, it names another `runs`,
   and a person removes the lock's entries.
