# timber for Claude Code

Keeps a Claude Code session publishing a timber repository only through
`timber publish`: an ecosystem's own publish command is refused before
it runs, and the refusal names `timber publish` for a landed revision
instead. Its three skills teach an agent timber's rules, its
setup, and the places of a repository's keys.

```
/plugin marketplace add boomdrivedev/timber
/plugin install timber@timber
```

One hook: before each shell command, a guard (`scripts/guard.sh`, tested
by `tests/hooks.sh`). In a repository whose HEAD holds
`.config/timber.toml` it refuses a command that runs any of these, as a
segment of a longer command too:

| ecosystem | command |
|---|---|
| npm | `npm publish`, `pnpm publish`, `yarn publish`, `yarn npm publish`, `bun publish` |
| Cargo | `cargo publish` |
| Maven | `mvn deploy`, `mvn deploy:*`, `mvnw deploy`, `gradle publish`, `gradlew publish` |
| Python | `uv publish`, `poetry publish`, `hatch publish`, `flit publish`, `twine upload` |
| NuGet | `dotnet nuget push`, `nuget push` |
| an image | `docker push`, `podman push` |

A command is read as words, never run: the program's verb anywhere after
it counts (`mvn clean deploy`, `npm --workspace ui publish`, `npm run
publish`), a dry run counts, and a command only quoted (`echo "npm
publish"`) does not. Everything else, and every command in a repository
whose HEAD holds no `.config/timber.toml`, goes through with no output.
The guard keeps an agent from the obvious command; a script that
publishes is beyond what it sees, and the store's credentials and the
check of each move's signer stop the rest.

The plugin answers nothing of the core's (56, core.31). It reads only
whether HEAD holds `.config/timber.toml`, never the file's contents, and
never runs `timber`, so it refuses the same on a host that has none. Its
refusal names the command to run and no version, component or channel,
each of which is the core's to derive.

## Skills

Three skills, each a `SKILL.md` under `skills/`, teach an agent timber's
rules, each rule beside the name of the claim it rests on, so they hold
in a session that reads nothing else.

`using-timber` loads in a repository whose HEAD holds
`.config/timber.toml`, when work names a version, a tag, a release pin,
a channel, a promotion, a deploy, an installation, a fix build or an
Action's `v<major>`, and before any `timber` command. It teaches that a
version comes only from the path from a landing, which timber's publish
names and tags; that a fix build is named by its commit's hash, and only
while a release is stuck; that the timber workflow moves beta and a
person's signed yes moves stable; that an installation deploys only
through `timber apply` and its adapter; and which acts are a person's.

`setting-up-timber` loads when a session sets timber up, writes or
explains `.config/timber.toml` or `.github/workflows/timber.yml`, or
meets a publish refused naming its registry or its drive. It teaches
each table of the policy, that `timber init actions` writes the workflow
whole from the policy in the checkout, so that both land in one change
and no one edits the workflow by hand, and that a job learns its registry
when it signs in.

`setting-up-places` teaches how to make the place that holds each
installation's keys and the sign-in that reads it, for 1Password, Bitwarden
Secrets Manager, HashiCorp Vault and AWS Secrets Manager, how to name them
in the policy's `[secrets]`, and to leave each key and sign-in to `timber
init`, which asks for them at a terminal, hidden, and never to ask for one
in the conversation.

`plugin-claude-code:validate` reads the skills in the pinned Claude
Code's strict validation, and `plugin-claude-code:skills`
(`tests/skills.sh`) finds each at its path. The skills are checked for
their place and their form, never for their words.

Guide: <https://timber.dev/guides/claude-code/>.

This directory sits outside timber's core: no crate imports it, so it
may name the commands it refuses (section 9, rule core.1).
