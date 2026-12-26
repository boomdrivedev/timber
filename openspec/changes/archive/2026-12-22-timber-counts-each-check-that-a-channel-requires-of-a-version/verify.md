# Verify

The verify stage's report on
`change/timber-counts-each-check-that-a-channel-requires-of-a-version` at
`517afdbd8`, against
`bolt/timber-moves-a-channel-only-after-the-checks-it-requires` at
`1b17818bd`. The checks pass, every requirement is met by the work, and
nothing found goes back to the apply stage.

## The checks

`sluice exec bolt/timber-moves-a-channel-only-after-the-checks-it-requires`,
with no command, outside the devenv shell: **passed**, 28 tasks, exit 0,
in 3m 49s. A first call was made from the change's own folder, where
sluice opened no repository (exit 3) and ran no check, so the run from
the place's root is the one run of the checks.

- `cli`, `core`, `seams`, `fakes`, `conformance`, `verify`: `lint`,
  `typecheck` and `test`, with `conformance:coverage` and `verify:module`
- `root:changes`, `root:commits`, `root:format`, `root:lint-biome`
- `site:build`, `site:test`, `nix:typecheck`

It left out `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
`cli:dist-aarch64-darwin` and `site:release`, which run on the pool alone.

It ran each test that `tasks.md` names, and each passed, but for those of
the binary tier `check-tools`, which no gate requires:
`landing_sluice::the_results_at_a_landed_revision` (2.1) and
`the_landing_group_over…` (2.2). This stage read those two and did not
run them.

## OpenSpec

- `openspec instructions apply --change timber-counts-each-check-that-a-channel-requires-of-a-version --json`:
  state `all_done`, 27 of 27 tasks complete.
- `openspec validate timber-counts-each-check-that-a-channel-requires-of-a-version --strict`:
  the change is valid.
- Each MODIFIED requirement keeps every scenario that `openspec/specs/`
  holds of it.

## The requirements and the work

### version-checks

`crates/timber-core/src/checks.rs` is the one judgement. `check.rs` asks
it for a person's ask, the record of a signed move, the policy's move and
an apply, and `status.rs` asks it for status.

- **A pass at the version's own revision; a failure there; an expired
  signer; read only where required.** `standing` tells each result as a
  verdict of its check, through the signers the policy names. Each
  scenario has its test in `tests/core/checks.rs`, and a property test
  holds that the order of the results changes no standing.
- **Asked of the version once.** `Judging::judge_own` judges the checks
  before any artifact. The `check::a_required_check…` tests hold three
  artifacts and one result, and a verdict in a provenance that meets
  nothing.
- **One code for each move and deploy.** The scenario's four askers are
  held by `a_move_wanting_checks…` at the ask and as signed, by
  `…moves_on_checks_alone…`, and by the apply refused for a check required
  since the move.
- **A move names what it counted, and keeps it.** The digests stand first,
  in the policy's order, a record that holds two passes once. An apply
  counts them past a later failure, an expiry and a copy as last fetched.
- **Unreadable is never missing.** `Checks::acted_on` answers unreadable,
  naming the landing with its words, for any check not met by a counted
  pass on a copy.
- **Promote's refusal and its command.** `Why::ChecksWanting` names each
  check not met and gives `timber test <component>@<version> --for
  <channel>`, the version alone where no component is declared, and no
  command where all failed. The command line's test holds the text, the
  JSON and exit 1.

### seam-contracts, seam-fakes

- `ClaimKind::Check` is read from no predicate type, and each signer
  profile and the fake refuse to sign it. `AskedOf::Version` is asked of
  no artifact and round-trips.
- `Landing::checks_at` is apart from `verdicts_of`, in the trait and in
  the fake, which records each ask as its own call and answers as last
  fetched once unreachable.
- The refusal and the wait round-trip with each check; a wait for a soak
  writes no `checks`.

### sluice-landing, branch-landing, conformance-suite

- sluice's `checks_at` reads the records of the revision by the code that
  reads a combination's, so the check of the signed statement, the replay
  rule and the copy are the same. Its end-to-end test covers each
  scenario, and was read here, not run.
- A plain branch answers `checks_at` as `verdicts_of`: an empty set, or
  git's words.
- The landing's group gains three scenarios, and the core's check and
  follow groups one each. They pass over the fakes.

### policy-file

- `stable`'s two checks and a rebuild, a canary's check, and the signer of
  a check read as the scenarios say.
- Each wrong file answers as its snapshot: a check with no name, naming an
  installation or a tag, in `[acceptance]`, `[layout]` or `[upstream]`,
  under an auto `beta`, among a signer's `kinds`, and a review that names
  a check.

### move-checks, policy-moves

- A version that lacks two checks and an artifact's claim is refused
  naming both checks and no artifact.
- A check waits on a publish and on reports, with no refusal recorded.
  `stable` moves on checks alone to the newest version that has them all,
  passes over one that failed, and names `beta`'s promotion and then each
  result as its cause.
- `timber follow` prints each check, missing or failed, in text and in
  JSON, and exits 0.

### channel-status

- Status shows the newest version of the channel followed, or of the
  component's record, at the revision its record names, with each standing.
  A channel that requires none carries no `checks`, and the landing is not
  asked for it. The store is asked nothing.
- Unreadable results leave the chain and the notes as they were, and
  results as last fetched show the time and the landing's words.

### publishing, drive-store

- timber's store refuses the policy with `Why::CheckNotKept` before it
  compares it, appends no event and keeps the policy before as its newest.
  The words name the channel, the component and the check, and no unit or
  plan.
- The publish hands that refusal on as its policy, publishes each
  component, records no refusal of an act and exits 1.

## The site

The guides on self-hosting, landings, signers and ledgers say what the
code does: what meets and fails a check, where an entry may be written,
that a tag is refused, the refusal, the wait and status as printed, and
that a publish refuses such a policy for now.
