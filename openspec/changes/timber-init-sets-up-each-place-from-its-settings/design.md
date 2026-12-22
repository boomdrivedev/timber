# Design

## Context

See proposal.md for why. The design rests on the claims that it names, and
on these facts:

- Six commits up to `46b7d94e6` hold a `timber init` of an older scope,
  which made 1Password vaults. They reach SecretSpec, `gh` and weir's
  store, and order the work over fakes. They pick onto this branch with no
  conflict outside `openspec/`, where they carry a change that this one
  replaces.
- SecretSpec 0.22 opens a store with the sign-in it is given, then with the
  provider's own variable, then with the person's own session. So one
  address, such as `onepassword+token://acme-site-live`, opens by the
  person's session in `timber init` and by a sign-in in a deploy.
- An apply on this branch reads a credential from a file that the host's
  `[credentials]` names. The bolt
  `timber-reads-each-credential-through-secretspec`, not landed, reads it
  through SecretSpec, after desired and before current.
- GitHub answers a secret's name and never its value, and compares the
  names of its GitHub environments without case. <!-- boom: allow environment -->
- weir's `SecretStore` takes a name of at most 32 lowercase letters, digits
  and hyphens, and a secret of at most 2048 bytes.

## Goals / Non-Goals

**Goals:**

- A run cut short at any point is finished by the next run.
- A change of the file alone sends no sign-in to another server.
- Every name that the setup writes and an apply reads is made in one place.

**Non-Goals:**

- Replacing a sign-in that still stands. A person deletes the secret on
  GitHub, and the next run asks again.
- Testing a sign-in that was given. The deploy's own read finds a wrong one.

## Decisions

### 1. The six commits come in without their OpenSpec files

`5a2f6cf5f`, `d7c598d6b`, `cea639b9f`, `37e81dab0`, `1bd8c8f23` and
`60dedc222` are picked in that order, each with `openspec/` as this branch
has it. The first five are the build, and the sixth is its fix. The other
commits up to `46b7d94e6` hold OpenSpec files alone.

- Not taken: a merge of `46b7d94e6`. It brings the older change's archive
  and its specs into the history that lands.

### 2. What goes, and what stays

| part | what becomes of it |
|---|---|
| `profiles/setup/one_password.rs`, the trait `Vaults`, `VaultName` | go |
| the stand-in `op`, `tests/end_to_end/scratch/op.rs` | goes |
| SecretSpec's own file, written by `profiles/setup/host.rs` | goes |
| `OP_SERVICE_ACCOUNT_TOKEN`, `vault-<digits>`, `<owner>.<name>.<component>.<installation>` | go |
| `profiles/setup/github.rs`, the trait `Forge` | stay, with the new names |
| the trait `Keys`, the hidden ask, `Hidden` | stay |

The live test in the commits proves the calls to GitHub, and used the
stand-in `op` for its vault. The 1Password half goes. The GitHub half
stays, with a `dotenv://` file in place of the vault, since no other test
reaches GitHub's real answers.

### 3. The policy answers `[secrets]`, and the core fills it

`timber-seams` gets `Secrets { store, sign_in }`, and `Policy` gets
`secrets(revision) -> SeamResult<Option<Secrets>>`, as it has
`workflow_action`. The file profile checks the form. `sign_in` is required,
since a line left out would otherwise be found only by a failed deploy.

One function in `timber-core`, `joined_name(channel, installation)`, gives
`<component>-<installation>` through `ChannelId::component_name`, which
already answers `repository` where none is declared. The filled address, the
name on GitHub and the refusal of two equal names all call it.

### 4. The core checks the address, before a credential is read

`Seams` gets `kept: Box<dyn KeptAddresses>`, whose one act is
`address(&Installation) -> SeamResult<Option<String>>`. It is no seam of
the statement's, so its answers name `Seam::Host`. `core::apply` calls one
function, `place::checked`, after desired answered the head and before
current. That is the point where the other bolt reads each credential, so
the check stands before that read once the two meet.

`place::checked` asks the policy for `[secrets]` only where the target names
a key, and refuses with `Why::Said`. Where the policy names no store it
answers that nothing is to check, since on this branch such an apply reads
no key through SecretSpec. The change that opens each place by its sign-in
turns that answer into the refusal that the claim asks for.

- Not taken: the check in the module that reads through SecretSpec. It is
  not on this branch, and a second reader could then skip the check.

`KeptAddresses` has two makers in `profiles/setup/kept.rs`. Where
`GITHUB_ACTIONS` is `true`, it reads `SECRETSPEC_PROVIDER`. Elsewhere it
reads weir's store. A variable of a host's shell is never read, since any
program that starts timber could set it.

### 5. What weir's store keeps

Each name is a word and the first 24 hexadecimal digits of a SHA-256:

- a sign-in: `sign-in-` and the hash of the repository's `<owner>/<name>` in
  lowercase, `<component>/<installation>` and the sign-in's name, parted by
  a zero byte;
- the address: `address-` and the hash of the first two.

The tool is `timber`, and the folder timber's state folder. The address
goes in weir's store too, not in a file, so what an apply trusts is not a
file that a checkout's script can write. An installation of a repository
whose remote gives no owner and name is refused.

### 6. The order of one installation

Removals of marked places come first, so a name that another installation
takes over holds no sign-in of the old one. Then, for each installation:

1. Check its names, and that `[secrets]` is there if it has a key.
2. Read where its deploy runs. An unmarked GitHub environment refuses here. <!-- boom: allow environment -->
3. Read through SecretSpec which keys its place holds, the fingerprint key
   among them. This is the check that the place can be read.
4. Ask for each missing key and store it. Make the fingerprint key.
5. On GitHub: make the GitHub environment, set its mark, set its rule. <!-- boom: allow environment -->
6. Count the sign-ins that are there: none where the kept address is another
   or missing. Ask for each other one, and put it.
7. Write the address, once every sign-in is there.

An answer for a place and a name is held in wiped memory for the run, so
installations that share a place are asked once. A missing key does not
stop steps 5 to 7.

A changed address is shown with the old one. With `sign_in = []` nothing is
asked, so that line is what tells the person.

### 7. The fingerprint key is SecretSpec's to make

The read of step 3 declares `TIMBER_FINGERPRINT_KEY` as a plain required
secret, so a missing one reads as missing. Step 4 declares it with
`Generation::hex()`, SecretSpec's 32 random bytes, and resolves it, which
makes and stores it. The project, profile and name are those that the other
bolt's reader uses.

### 8. The workflow names the place and hands over the address

The job's name on GitHub becomes
`${{ inputs.environment && format('{0}-{1}', inputs.component || 'repository', inputs.environment) || '' }}`, <!-- boom: allow environment -->
as `every-merge-and-each-deploy-runs-one-timber-workflow@95969dc919b8` has
it, with the fallback for a repository of no component. The job's `env`
holds `SECRETSPEC_PROVIDER`, without which every apply in a job would be
refused. The lines of `TIMBER_SIGN_IN_<NAME>` come with the change that
reads them, so no step holds a secret that it does not use.

### 9. Every store of SecretSpec's but its keychain's

`secretspec = "=0.22.0"` with no default feature and each store's feature
but `keyring` and `cli`, since timber knows no provider and a key of the
machine is weir's to keep. The list and the pin are those of the bolt
`timber-reads-each-credential-through-secretspec`, so the two merge as one.
`deny.toml`'s five exceptions come with the picked commits.

### 10. The provider's steps are a skill of their own

`plugins/claude-code/skills/setting-up-places/SKILL.md` gives the steps for
1Password, Bitwarden Secrets Manager, Vault and AWS Secrets Manager. The
bolt `timber-checks-a-repositorys-policy-before-it-lands` holds the skill
`setting-up-timber`, whose file this change leaves alone.

- Not taken: a section in `setting-up-timber`. The file is not on this
  branch, and two bolts would each add it.

### 11. `timber init` with no flag is the setup

`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign@d4e48d957621`
gives that command line to a refusal that names `--key`. The later
`timbers-setup-makes-each-installations-github-environment@4db5ad68ae5e` <!-- boom: allow environment -->
gives it to the setup, and this change follows the later one.

## Risks / Trade-offs

- [This change lands before an apply opens a place by its sign-in] → The
  next change is on the same bolt, and the bolt lands whole.
- [The two bolts both change `core::apply`, `Cargo.toml` and the guide] →
  The points of contact are chosen to match, and the later landing merges.
- [SecretSpec hands `op` a new value in an argument where the item is there
  and empty, and hands `bws` each value it stores in one] → timber names no
  provider, so it cannot see it. The skill tells a person to delete an
  emptied item before `timber init`, and, for `bws`, that they can make each
  key in the provider's own page first.
- [A project of Bitwarden Secrets Manager is addressed by its id, so one
  `store` gives every installation one project] → The skill says so before a
  person chooses it.
- [A sign-in over 2048 bytes, such as some cloud key files, does not fit
  weir's store] → weir's words are the answer. A GitHub secret takes it.
- [A run ends after GitHub makes a GitHub environment and before the mark is <!-- boom: allow environment -->
  set] → The next run refuses it by name. It holds no secret, and a person
  deletes it.
- [A private repository on a plan of GitHub's with no branch rules] →
  GitHub refuses the rule before any sign-in is asked for.
- [A person gives a sign-in that reads more than one place] → timber cannot
  tell. The ask and the skill both say to give one that reads that place
  alone.

## Migration Plan

1. Land the bolt. Nothing runs `timber init` by itself, and a repository
   with no `[secrets]` applies as before.
2. In a repository, a person makes the places, writes `[secrets]`, gives
   each credential a name that a key can take, and lands it.
3. They run `timber init` where each deploy runs, then
   `timber init actions --force`, and land the workflow. A GitHub
   environment of the older name, such as `live`, carries no mark, and a <!-- boom: allow environment -->
   person deletes it once a deploy has run.

To go back, a person removes `[secrets]` and each GitHub environment with <!-- boom: allow environment -->
the mark. The places keep the keys.
