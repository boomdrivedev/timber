# Proposal

## Why

A deploy needs keys, and each repository keeps them with a provider of its
own choice. A person who fills each installation's place and sets up GitHub
by hand repeats the same steps for every installation, and must remember
which ones are done. A repository now says once where its keys are and what
opens them, and `timber init` does the rest
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`,
`timbers-setup-makes-each-installations-github-environment@4db5ad68ae5e`). <!-- boom: allow environment -->

## What Changes

- **A table `[secrets]` in `.config/timber.toml`.** `store` is the address
  where the keys are, which SecretSpec reads and writes. `{installation}`
  in it becomes the component's and the installation's names, such as
  `site-production`. `sign_in` lists the names of what opens the address.
- **`timber init` sets up each installation**, and does only what is
  missing. It checks that it can read the installation's place, asks for
  each missing key and stores it through SecretSpec, makes the place's
  fingerprint key, and asks once, hidden, for each place's sign-in.
- **The sign-in goes where the deploy runs.** For GitHub Actions that is a
  GitHub environment named `<component>-<installation>`, or <!-- boom: allow environment -->
  `repository-<installation>` where no component is declared. It admits the
  default branch alone and holds each sign-in as `TIMBER_SIGN_IN_<NAME>`.
  For any other deploy it is weir's store on this machine.
- **Only what carries its mark.** `timber init` changes or removes only a
  GitHub environment with the variable `TIMBER_INSTALLATION`. <!-- boom: allow environment -->
- **The address is kept.** `timber init` keeps the address that it checked,
  beside the sign-in. An apply that reads a key refuses where the file's
  address differs from the kept one, or where none is kept, and says to run
  `timber init`.
- **BREAKING: `timber init actions` writes a job that names the GitHub
  environment by component and installation**, and hands the job the kept <!-- boom: allow environment -->
  address. Two installations whose joined names are equal are refused.
- **timber names no provider.** It makes no vault and no service account.
  A skill of timber's plugin gives an agent the steps of each provider.

## Capabilities

### New Capabilities

- `installation-setup`: what `timber init` does for each installation: the
  check of its place, its keys, its fingerprint key, its sign-in where the
  deploy runs, and the address it keeps.

### Modified Capabilities

- `policy-file`: the table `[secrets]`, its form, and the address of one
  installation's place.
- `seam-contracts`: the policy answers where a repository's keys are.
- `seam-fakes`: the fake policy answers what a test sets for it.
- `installation-apply`: the refusal of an address that is not the kept one.
- `actions-workflow`: the job's GitHub environment, the kept address in the <!-- boom: allow environment -->
  job, and the refusal of two equal joined names.
- `command-line`: `timber init` with no subcommand, its flags, its answer
  and its exits.
- `claude-code-plugin`: the skill that gives the steps of a provider.

## Out of scope

- **An apply that opens its place with the sign-in**, and the workflow's
  lines that hand a job each `TIMBER_SIGN_IN_<NAME>`: the change
  `timber-opens-each-place-by-the-sign-in-its-secrets-table-names`, which
  follows this one on the same bolt.
- **The refusal of an apply where the policy holds no `[secrets]`.** Until
  that change an apply reads a credential from the host's `[credentials]`
  file, and an apply of a repository with no `[secrets]` goes on as it does
  today. That change makes SecretSpec the one way in, and the refusal with it.
- **The fingerprints in a report.** The bolt
  `timber-reads-each-credential-through-secretspec` holds them. This change
  makes the key that they need.
- **timber's own `[secrets]` table and its `timber.yml`**, which wait on the
  person's choice of a provider for timber's keys.
- **`timber init actions --drive`** and the job's sixty minutes, which wait
  on a change of the workflow alone.
- **`timber init --key`**, which makes a local trust domain.

## Impact

- `crates/timber-seams`, `crates/timber-fakes`: the policy's `[secrets]`,
  and where a kept address is read.
- `crates/timber-core`: what each installation needs, and the apply's check.
- `crates/timber`: `timber init`, and `src/profiles/setup/`, which reaches
  SecretSpec, GitHub's `gh` and weir's store.
- The code starts from six commits up to `46b7d94e6`, built for an older
  scope and never merged. What they hold of 1Password goes.
- New dependencies: `secretspec` with every store but its keychain's, and
  `inquire`, `zeroize`. `deny.toml` names five crates off its list.
- `plugins/claude-code`: one skill. `site/`: the self-hosting guide.
- The operator needs a sign-in of their own to the provider that can write
  each place, and `gh` signed in with administration of the repository.
