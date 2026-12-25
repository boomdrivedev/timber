# Spec Delta

## ADDED Requirements

### Requirement: A skill gives the steps of a provider

The plugin SHALL hold a skill for the setup of a repository's places. For
each provider it covers it SHALL give the lines of `[secrets]`, how a
person or an agent makes each place, and how they make a sign-in that reads
that place alone. It SHALL then have them run `timber init`. It SHALL tell
an agent never to ask for a key or a sign-in in the conversation, since
`timber init` asks for each at a terminal, hidden.

#### Scenario: The skill is found

- **WHEN** the pinned Claude Code validates the plugin with `--strict`
- **THEN** the skill `setting-up-places` is read with its name and its description, and passes
