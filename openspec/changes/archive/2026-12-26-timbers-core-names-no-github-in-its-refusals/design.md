# Design

## Context

See proposal.md for why. What shapes the approach:

- `crates/timber-core/src/place.rs` writes three refusals that say GitHub.
  `no_store` is reached from an apply and, through `reading`, from `timber
  check`. `checked` is reached from an apply alone. `one_of_each_joined_name`
  is reached from `setup` and from `installations_in_ci`.
- `timber check` binds no `Seams`, so the words cannot come from `Seams` alone.
- The core chooses between a job's words and a host's by `actions::in_ci`, so
  it says GitHub's of any CI service. `applied_by_of` in
  `crates/timber-verify/src/policy/mod.rs` refuses every service but
  `github-actions` before this code runs, so nobody reads a false sentence.
- `one_of_each_joined_name` says "one on GitHub" whatever runs the two.
- The profile's `written_from` keeps GitHub's installations only after
  `installations_in_ci` has compared the names and asked the targets of every
  CI service's.
- `profiles/workflow/github` holds what timber knows of GitHub Actions. The
  core cannot import it.
- Two claims that the core cites hold `github` in their names, in `place.rs`,
  `setup.rs`, `apply.rs`, `output_settings.rs` and the table of modules in
  `lib.rs`.

## Goals / Non-Goals

**Goals:**

- Each phrase about GitHub is written once, in the profile.
- The same sentences, proved by texts recorded before the code changes.

**Non-Goals:**

- Words for a second CI service. One exists.
- A true sentence for two hosts' installations of one joined name (risks).
- Other words for a host's refusals, which name no service.

## Decisions

### 1. The words are plain data, `CiWords`

In `crates/timber-seams/src/bind.rs`:

```rust
/// A CI service, and what the core's refusals say of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CiWords {
    /// The service, as the policy's `runs` names it.
    pub service: &'static str,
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
| `service` | `github-actions`, its `GITHUB_ACTIONS` |
| `setup_on` | `a machine that is signed in to GitHub` |
| `keeps_none` | `GitHub keeps none for it` |
| `shares` | `one on GitHub` |

The core keeps the rest of each sentence, which is timber's own.

`no_store` and `checked` say `setup_on` and `keeps_none` where `applied_by` is
`AppliedBy::Ci` of `service`, and otherwise what they say of a host. For
another CI service that is true: its job is no GitHub Actions job, so the kept
address is read from weir's store on the machine that runs it. `shares` is
said whatever runs the two, as today. `in_ci` stays for
`installations_in_ci` alone.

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

### 3. A cited rule's name does not count as the core naming GitHub

A rule keeps its name, and a comment cites it by that name. The core then
names the rule, not GitHub, and nothing in what it does or says turns on the
word. So the citations stay in all five files, and `lib.rs` and
`output_settings.rs` do not change. The comments of `place.rs`, `setup.rs`
and `apply.rs` that say GitHub in their own words say "the CI service", or
"what runs it", instead.

The test takes out these two names, whole and by no pattern, and refuses
`github` in any case in what is left of the five files:

- `timbers-setup-makes-each-installations-github-environment` <!-- boom: allow environment -->
- `a-github-release-target-runs-gh-with-a-token-read-at-use`

A third such citation fails the test until a person adds its name there.

- Not taken: a pattern for a rule's name. `github-actions` in code could pass
  as one.
- Not taken: the citations moved out of the core. The files would no longer
  say which rules bind them.

### 4. The sentences are recorded before the code changes

Tests in `crates/timber-command/src/commands/check.rs`, named
`refusal_words_…`, hold each whole sentence as a literal, through the command
line over the real policy file. Its helper `over` binds the fakes. Once the
fakes give the words of `Builds`, `over` sets `seams.ci = github::WORDS`, as it
sets the real policy, and no literal changes. A test of `bindings/tests.rs`
holds that a host's binding gives the same constant, so the two together hold
what a person reads.

### 5. The profile filters first

`written_from` drops each declared installation that `runs` says is not
GitHub's before it calls `installations_in_ci`, in place of the `retain` after
it. It costs one line moved, and no policy that timber reads today is answered
otherwise.

### 6. The fakes speak of another service

`timber-fakes` gives `pub const CI_WORDS: CiWords` for the service `builds`,
with `a machine that is signed in to Builds`, `Builds keeps none for it` and
`one on Builds`, and `Fakes::seams` binds it. A word about GitHub left in the core then fails the
core's own tests.

## Risks / Trade-offs

- [A literal edited along with the code would hide a changed word] → the
  literals are committed first, and the check of the task that moves the words
  shows that commit's literals unchanged.
- [The refusal of one joined name stays untrue for a host] → where a host
  applies either installation, GitHub holds nothing for that one, and the two
  share no place there. The sentence is kept word for word here, and its mend
  is a change of its own.
- [A second CI service would be told a host's words] → they are true of it
  (decision 1), and the change that adds a service gives it words of its own.
