# Proposal

## Why

A computer of a drive can publish a release and put a site live by itself, with
no agent. A policy can already name the kinds that do it, `runs = { kind =
"timber/publish" }` and `runs = { kind = "timber/apply" }`, but no such kind
exists. The work is one command, which flume runs in a place of its own
(`a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af`,
`an-apply-runs-wherever-the-operator-binds-it@f44f09885208`,
`a-command-stage-runs-one-declared-command-in-place-of-an-agent@4a85c160859d`).
A kind lies with the tool whose program it runs, so both lie here
(`a-kind-lies-with-the-tool-whose-program-it-runs-else-in-the-core-plugin@f86ebab399fe`).

```console
$ cat release.json
{"drive": "d1", "branch": "main"}
$ flume launch --kind timber/publish@1 --name acme-main --params-file release.json

$ cat live.json
{"drive": "d1", "component": "site", "installation": "live",
 "start": "019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90"}
$ flume launch --kind timber/apply@1 --name acme-site-live --params-file live.json
```

## New names

| Name | Where | What it is |
|---|---|---|
| `timber/publish@1` | `plugins/boomdrive/flume/kinds/publish@1/` | the kind that publishes a branch's newest merged commit and makes the policy's moves |
| `timber/apply@1` | `plugins/boomdrive/flume/kinds/apply@1/` | the kind that puts one installation's version live |
| `--params <file>` | `timber publish` and `timber apply` | the command's arguments, read from the file that a launch carries |

## What Changes

- timber's Boomdrive plugin gives flume the two kinds. Each has one command
  stage, no agent and no prompt, and lands nothing.
- `timber publish` and `timber apply` take `--params <file>`: one JSON object with
  each key of the command's launch, no more and no fewer. flume gives a command
  only the path of a launch's parameters, and reads none of them
  (`a-launch-carries-parameters-that-flume-never-reads@5a6546679164`).
- Each kind takes every end of its command to a final state, so a run that failed
  holds no launch. The failure is flume's end `failed`, with timber's exit and the
  path of its output.
- An apply that the kind runs asks nobody, though flume runs it in a terminal.
- An apply that the kind runs gets its credentials as an apply at GitHub does: the
  installation names each one, and SecretSpec gives it for the one run from the
  place that the policy's `[secrets]` gives. The kinds hold nothing for keys
  (`an-apply-reads-its-credentials-the-same-way-wherever-it-runs@e5958db9c9c6`,
  `timber-gets-each-credential-through-secretspec@0b5dbea34b20`,
  `timber-keeps-no-credential@9f1fbdd83602`).
- A publish that is refused since its store lacks a file or a result says which
  store it asked. A computer other than the one that ran the checks has the files
  only where both bind one store.
- The plugin's README, the guides and the skill `setting-up-timber` say how a
  computer gets the kinds, which computer can take each, and what a launch carries.
  The guide shows the whole setting of a small website that a computer publishes and
  puts on Cloudflare, which is some lines of `.config/timber.toml`.

## Out of scope

| Part | Claim | Where it is made |
|---|---|---|
| The offer of a launch at each merge and at each move of a channel, and the offer made again after a miss | `a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af`, `an-apply-runs-wherever-the-operator-binds-it@f44f09885208` | the drive's cloud, which waits on the names and the keys that this change gives. Until then a person or a script launches a kind |
| timber's plugin given to flume as the source `timber` on each computer of the set | `the-set-gives-each-tools-plugin-to-the-tools-that-read-it-and-locks-no-kind@9bfb9ca44ab6` | the set's own repository. Until then a person writes the source's file, as the README shows. A person locks the kinds in either case |
| An apply that runs only under a start that counts, with its begin and its end recorded | `each-run-of-an-apply-records-its-begin-and-its-end-under-its-start@8ac53c13a155`, `a-start-counts-only-where-timbers-rule-makes-it@141254fac35e` | timber's change `timber-records-what-starts-a-publish-and-how-a-deploy-went`, which waits on new events of timber's store. This change takes the start's id and gives it back in the answer |
| The drive of a command that names none | `timber-takes-the-named-drive-else-its-repositorys-else-the-default@cf45b6c82244` | timber's fix of its own. A launch always names the drive |
| The build in AWS that a publish or an apply starts | `a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af` | timber. Where the policy names `codebuild`, both kinds are refused as the commands are |

timber's own policy keeps GitHub Actions for its publish and its installations.

## Capabilities

### New Capabilities

- `flume-kinds`: the kinds that timber gives flume, what each runs, and how a
  run of one ends.

### Modified Capabilities

- `boomdrive-plugin`: the plugin holds the kinds beside its policy.
- `command-line`: `timber publish` and `timber apply` take their arguments from
  a file.
- `installation-credentials`: an apply gets the same credentials whatever runs it.
- `publishing`: a publish refused for what its store lacks names that store.

## Impact

- `plugins/boomdrive`: two packages and the README.
- `timber-command`: `publish`, `apply` and the reading of the file, before the
  command is bound to a drive.
- `timber-core`: the words of a refused publish.
- `timber-command`'s tests take `weir-kinds`, weir's reader of a kind, at the
  revision of weir's other crates. `Cargo.lock` and `nix/git-crates.nix` gain it
  and `weir-engine`. The program takes neither.
- The self-hosting guide, the page of targets and the skill
  `setting-up-timber`.
- A computer that runs a kind needs a flume that holds its commit cac6bfcb9,
  which is later than v0.73.0, and a timber that holds this change on its `PATH`.
- No change to what timber signs or to its store's events.
