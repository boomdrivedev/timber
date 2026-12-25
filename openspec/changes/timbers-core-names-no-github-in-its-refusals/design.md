# Design

## Context

See proposal.md for why. What shapes the approach:

- `crates/timber-core/src/place.rs` writes three refusals that say GitHub.
  `no_store` is reached from an apply and, through `reading`, from `timber
  check`. `checked` is reached from an apply alone. `one_of_each_joined_name`
  is reached from `setup` and from `installations_in_ci`.
- `timber check` binds no `Seams`, so the words cannot come from `Seams` alone.
- The core chooses between a job's words and a host's by `actions::in_ci`. The
  policy's reader takes one CI service, `github-actions`.
- `one_of_each_joined_name` says "one on GitHub" whatever runs the two.
- `profiles/workflow/github` holds what timber knows of GitHub Actions. The
  core cannot import it.
- `actions_names_no_github` refuses `github` in any case, which a claim's name
  can hold too.

## Goals / Non-Goals

**Goals:**

- Each phrase about GitHub is written once, in the profile.
- The same sentences, proved by texts recorded before the code changes.

**Non-Goals:**

- A choice of words among CI services. One exists.
- Other words for a host's refusals, which name no service.

## Decisions

### 1. The words are plain data, `CiWords`

In `crates/timber-seams/src/bind.rs`:

```rust
/// What the core's refusals say of the CI service that runs installations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CiWords {
    /// The machine on which a person runs the setup of an installation that
    /// the service runs, after "run timber init on".
    pub setup_on: &'static str,
    /// That the service keeps no address for an installation.
    pub keeps_none: &'static str,
    /// What two installations of one joined name would share on the service,
    /// after "one place for their keys and".
    pub shares: &'static str,
}
```

The GitHub profile gives them as `pub const WORDS: CiWords`:

| field | GitHub's |
|---|---|
| `setup_on` | `a machine that is signed in to GitHub` |
| `keeps_none` | `GitHub keeps none for it` |
| `shares` | `one on GitHub` |

The core keeps the rest of each sentence, which is timber's own.

- Not taken: the service's name alone. The core would then still say that a
  person signs in to the service, which is GitHub's way.
- Not taken: a typed refusal that the command line puts into words. An apply
  records its refusal, and the seams' code that prints one names no tool either.
- Not taken: a trait with an operation for each phrase. Nothing is asked and
  nothing can fail.

### 2. `Seams` holds them, and the core's functions take them

`Seams` gains `pub ci: CiWords`. `bindings/mod.rs` sets it to
`workflow::github::WORDS` for every command. It is no seam of the statement's,
as `kept` is none.

| function | takes the words from |
|---|---|
| `place::checked` | its `seams.ci` |
| `place::no_store` | a `ci: &CiWords` parameter |
| `place::one_of_each_joined_name` | a `ci: &CiWords` parameter |
| `reading` | a last parameter `ci: &CiWords`: `apply` gives `seams.ci`, `commands/check.rs` gives `github::WORDS` |
| `installations_in_ci` | a last parameter `ci: &CiWords`: the profile's `written_from` gives its own `WORDS` |
| `setup` | its `seams.ci` |

- Not taken: the words in `Targets`, which `reading` and `installations_in_ci`
  already take. A target says nothing of the CI service's words.
- Not taken: an operation on `KeptAddresses`. `timber check` has none.

### 3. The comments lose the name, and the claims stay cited

The comments of the three files say "the CI service" where they say GitHub.
Two claims have it in their names. `lib.rs`'s table already cites
`timbers-setup-makes-each-installations-github-environment` for `place` and <!-- boom: allow environment -->
`setup`, and the docs of the profile's `WORDS` cite it too. In step 7 of
`apply.rs` the comment on a job's own token cites
`timber-gets-each-credential-through-secretspec` alone, and
`output_settings.rs` and the GitHub release target still cite
`a-github-release-target-runs-gh-with-a-token-read-at-use`.

### 4. The sentences are recorded before the code changes

Tests in `crates/timber-command/src/commands/check.rs`, named
`refusal_words_…`, hold each whole sentence as a literal, through the command
line over the real policy file. Its helper `over` binds the fakes. Once the
fakes give the words of `Builds`, `over` sets `seams.ci = github::WORDS`, as it
sets the real policy, and no literal changes. A test of `bindings/tests.rs`
holds that a host's binding gives the same constant, so the two together hold
what a person reads.

### 5. The fakes speak of another service

`timber-fakes` gives `pub const CI_WORDS: CiWords` with `a machine that is
signed in to Builds`, `Builds keeps none for it` and `one on Builds`, and
`Fakes::seams` binds it. A word about GitHub left in the core then fails the
core's own tests.

## Risks / Trade-offs

- [A literal edited along with the code would hide a changed word] → the
  literals are committed first, and the check of the task that moves the words
  shows that commit's literals unchanged.
- [A second CI service would be given GitHub's words] → the policy's reader
  refuses any other today. The change that adds one gives the words by service.
