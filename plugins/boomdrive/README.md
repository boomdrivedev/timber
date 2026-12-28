# timber for Boomdrive

The part of timber that a repository of a drive turns on, so that a
`.config/timber.toml` that timber cannot apply is refused before it
merges.

`boom/policies/timber.toml` is a policy that only adds. It requires the
check `#check-timber` at the submit, bolt and main gates of every tier,
and Boom shows each gate of a repository that lacks it.

The plugin runs nothing. The repository gives the check, in the change
that turns the plugin on:

1. It pins timber with its other tools.
2. It writes a task, in its own runner, that runs timber's check of the
   policy and carries the tag `check-timber` alone.
3. It requires `#check-timber` in each gate of its merge queue.

timber's guide, <https://timber.dev/guides/self-hosting/>, shows such a
task under "The check of the policy".

A drive takes the plugin as this folder of timber's tree, at the tag of
a version of timber.
