# timber for Boomdrive

The part of timber that a repository of a drive turns on. It gives Boom a
policy, so that a `.config/timber.toml` that timber cannot apply is refused
before it merges, and it gives flume two kinds, by which a computer of the
drive publishes and applies.

The plugin runs nothing by itself.

## The policy

`boom/policies/timber.toml` is a policy that only adds. It requires the
check `#check-timber` at the submit, bolt and main gates of every tier,
and Boom shows each gate of a repository that lacks it.

The repository gives the check, in the change that turns the plugin on:

1. It pins timber with its other tools.
2. It writes a task, in its own runner, that runs timber's check of the
   policy and carries the tag `check-timber` alone.
3. It requires `#check-timber` in each gate of its merge queue.

timber's guide, <https://timber.dev/guides/self-hosting/>, shows such a
task under "The check of the policy".

## The kinds

`flume/kinds/` holds two kinds. Each runs one command, with no agent, and
lands nothing:

| Kind | What it runs | Keys of its parameters |
|---|---|---|
| `timber/publish@1` | `timber publish --params <file>`: the newest merged commit published, then the policy's moves | `drive`, `branch` |
| `timber/apply@1` | `timber apply --yes --params <file>`: the version that a channel names put live on one installation | `drive`, `component`, `installation`, `start` |

They need a flume that holds its commit cac6bfcb9, later than v0.73.0, and a
`timber` on the computer's `PATH` that takes `--params`. An older flume leaves
the place of a run that ended waiting for its caller's word.

### On a computer

A computer runs a kind only once a person has locked it there. Choose one that
binds the store that the checks push to, and for `timber/apply` one that has the
tools of the installations and where a person ran `timber init`.

1. Name the plugin's kinds as flume's source `timber`, in
   `~/.config/flume/sources/timber.toml`:

   ```toml
   kinds_dir = "<this folder>/flume/kinds"
   ```

2. Lock both, or the one that this computer is to run:

   ```sh
   flume kinds lock --host timber/publish@1 timber/apply@1
   ```

The lock fixes each kind by the hash of its bytes, so a version of a kind never
changes. A change is a new version beside it, which a person locks anew.

### A launch

```console
$ cat release.json
{"drive": "d1", "branch": "main"}
$ flume launch --kind timber/publish@1 --name acme-main --params-file release.json
$ cat live.json
{"drive": "d1", "component": "site", "installation": "live", "start": "019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90"}
$ flume launch --kind timber/apply@1 --name acme-site-live --params-file live.json
```

A run ends in `done` where timber exits 0, and in `failed` at any other end:
another exit, or a run that stopped with none. The place is then over by itself.
Read a failure from the run's own state, its end and its exit, which say `failed`,
and from its output, which says why. flume may call the place's work `done` where
its run failed.

A failed run does not try again. Launch the kind again: both commands find what is
there already, so a second launch does no harm.

## Where a drive takes it from

A drive takes the plugin as this folder of timber's tree, at the tag of
a version of timber.
