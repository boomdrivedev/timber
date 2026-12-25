# Proposal

## Why

Timber's core says "GitHub" in three refusals: a key that a deploy in a CI
job reads and the policy gives no store for, an address that is not the kept
one, and two installations that would share one place for their keys. Code
outside a profile names no forge
(`the-core-names-no-outside-system@1db04bfcca10`), and timber takes GitHub
where it already makes a choice, an installation's `runs = { ci =
"github-actions" }`
(`each-tool-takes-github-where-it-already-makes-a-choice@052924dfe31f`). The
words belong to the profile for that choice, which already holds the
workflow's text.

## What Changes

- The GitHub profile holds each word about GitHub that these refusals say.
- The binding gives the core those words, and the core puts them in its
  refusals. `timber check`, which has no binding, gives them itself.
- `place.rs`, `setup.rs` and `apply.rs` of `crates/timber-core/src/` name no
  GitHub, in code or in comments, and a test holds it.
- What a person reads stays the same, word for word. Tests of the command line
  hold each whole sentence, recorded before the code changes.

Out of scope, and waiting on no later change:

- `lib.rs` and `output_settings.rs` of the core, whose comments cite claims
  with GitHub in their names and say nothing of it themselves.
- `crates/timber-command/src/credentials/sign_in.rs`, which is in the command
  line and not the core, and says "GitHub" of a job's missing sign-in.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `installation-apply`: the whole sentence of each refusal of a key's place is
  held.
- `installation-setup`: the whole sentence of the refusal of two installations
  of one joined name is held.
- `seam-contracts`: the binding gives the core the words about its CI service,
  and the core's refusals name none.
- `seam-fakes`: the fakes give the words of a CI service that does not exist.

## Impact

- `crates/timber-seams/src/bind.rs`: one field more on `Seams`, and its type.
- `crates/timber-core/src/`: `place.rs`, `setup.rs`, `apply.rs`,
  `actions.rs` and `reading.rs`.
- `crates/timber-command/src/`: `profiles/workflow/github/mod.rs`,
  `bindings/mod.rs` and `commands/check.rs`.
- `crates/timber-fakes`, and the tests of the core and the command line.
- No setting, dependency, JSON key, exit code or page of the site changes.
