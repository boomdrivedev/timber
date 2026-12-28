# Proposal

## Why

A repository says once, in `[secrets]`, where its deploys' keys are and
what opens them, and `timber init` puts each place's sign-in where its
deploy runs. An apply does not use either yet: on a host it reads a store
that SecretSpec's own file names, and in a CI job it takes a token from a
variable that a table in timber's code gives for each provider. This change
makes the apply read what the setup wrote, so one table is enough and
timber knows no provider
(`timber-gets-each-credential-through-secretspec@0b5dbea34b20`,
`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

## What Changes

- **BREAKING: an apply reads each key at the address that `[secrets]`
  gives.** It is the address of the installation's place, already held to
  the one that `timber init` kept. SecretSpec's own file on a host names no
  store of timber's any more.
- **timber hands SecretSpec the place's sign-in by SecretSpec's own name**,
  the one that `sign_in` gives, through a provider alias with a credential
  source.
- **The sign-in comes from where `timber init` put it**: in a GitHub
  Actions job, from the job's variables `TIMBER_SIGN_IN_<NAME>`, which
  GitHub fills from the installation's own secrets; on a host, from weir's
  store
  (`a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec@aea8219f2ebd`).
  It serves the one read, and no other program of timber's sees it. One
  that is missing answers unreadable, and SecretSpec is not asked.
- **A place with `sign_in = []` is opened by the provider's own session**,
  as the machine or the job has it.
- **No code of timber names a provider or a provider's variable.** The
  table of tokens goes, and so does 1Password's token in the workflow.
- **BREAKING: an apply that reads a key is refused where the policy holds
  no `[secrets]`**, naming the table and `timber init`.
- **BREAKING: `timber init actions` writes one line for each name in
  `sign_in`** in place of `OP_SERVICE_ACCOUNT_TOKEN`.
- **A GitHub release's credential in a job is the job's own token**, read
  from the job and not through SecretSpec. It needs no `[secrets]`, and no
  report names a fingerprint of it, since GitHub makes it anew for each run
  (`a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46`,
  `each-report-names-a-fingerprint-of-each-credential-it-used@d7b5525be1e4`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `installation-credentials`: the place an apply reads, the sign-in it
  hands SecretSpec, where the sign-in comes from, a place with none, and
  the job's own token.
- `installation-apply`: the refusal of an apply that reads a key where the
  policy holds no `[secrets]`.
- `installation-reports`: no fingerprint of the job's own token.
- `actions-workflow`: the job's line for each sign-in.
- `command-line`: what `timber init actions` says of each installation.
- `github-release-target`: where the release's token comes from.
- `adapter-definitions`: a scenario's words for a credential among the job's
  own variables, with no store of them.

## Out of scope

- **timber's own `[secrets]` table and its `timber.yml`**, which wait on the
  person's choice of a provider for timber's keys. That workflow runs an
  earlier timber by its commit until then, so nothing of it changes here.
- **`boomdrivedev/timber-action`**, another repository. Its own change
  hands timber the job's `TIMBER_SIGN_IN_<NAME>` as they are, and waits on
  the first timber version that holds this one.
- **A signed identity in place of a kept sign-in**
  (`a-signed-identity-replaces-a-stored-token-where-the-store-trusts-it`),
  which waits on a change of its own.
- **The refusal of a changed credential on an installation that waits on a
  yes**, which waits on a change of its own.
- **`timber init actions --drive` and the job's sixty minutes**, which wait
  on a change of the workflow alone.

## Impact

- `crates/timber-seams`: the reader of credentials is handed the place, and
  answers the job's own token; a credential may have no fingerprint.
- `crates/timber-core`: the apply's place, its refusal, and the workflow.
- `crates/timber-fakes`, `crates/timber-conformance`: the fake reader, and
  the scenarios of an apply that reads a key.
- `crates/timber`: `src/credentials/`, `src/profiles/setup/` and the
  bindings. The read of SecretSpec's own file, the names of a host's token
  and the table of providers' variables go.
- The self-hosting guide, the targets guide and the skill
  `setting-up-places`.
- A host that applies today by an entry of SecretSpec's own file needs
  `[secrets]` in the policy and one run of `timber init` there.
- No new dependency. No event and no schema changes.
