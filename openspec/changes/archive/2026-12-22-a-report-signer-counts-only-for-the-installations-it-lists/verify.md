# Verify

The verify stage's report on
`change/a-report-signer-counts-only-for-the-installations-it-lists` at
`efda056e4`, against the bolt
`bolt/timber-counts-each-report-for-its-signers-installations` at
`1b17818`, which the head holds. **The checks pass and the work holds.**

## The checks

`sluice exec bolt/timber-counts-each-report-for-its-signers-installations`,
run once, with no command, outside the devenv shell: **passed**, exit 0,
28 tasks, in 2m 23s:

- `root:changes`, `root:commits`, `root:format`, `root:lint-biome`
- lint, typecheck and test of `seams`, `verify`, `core`, `fakes`,
  `conformance` and `cli`; `verify:module`, `conformance:coverage`
- `nix:typecheck`, `site:toolchain`, `site:install`, `site:build`,
  `site:test`

It left out `cli:dist-*` and `site:release`, which run only in the forge.

**Not run here:** `the_policy_group_over_the_policy_file` (task 5.2). It
is in the `end_to_end` program, of the layer `check-tools`, which is run
by hand and which the checks above do not name. Its code was read, and it
type-checks; that it passes rests on the apply stage's tick.

## OpenSpec

- `openspec instructions apply --change a-report-signer-counts-only-for-the-installations-it-lists --json`:
  state `all_done`, 18 of 18 tasks complete.
- `openspec validate a-report-signer-counts-only-for-the-installations-it-lists --strict`:
  the change is valid.
- Each MODIFIED requirement is in `openspec/specs/`, and keeps every
  scenario it has there.

## The requirements and the work

Each test named here ran in the checks above and passed, unless it says
otherwise.

### seam-contracts

- **A signer's listing carries the installations its reports count for.**
  `NamedSigner::installations` is skipped in JSON where none.
  `a_report_signers_installations_are_written_and_read_back` holds both
  scenarios, the bytes of before among them. `may_report` is the one
  comparison, held by `a_report_signers_installations_are_all_it_may_report`.

### policy-file

- **Signers are named with their verifier and their reach.**
  `trust::signer` sets `installations` aside from the verifier. The
  snapshot `a-signer-verified-by-two-keys` holds the words for two.
- **report is a kind a signer may claim**, and **a report signer may name
  the installations its reports count for.**
  `a_signers_installations_are_answered_as_written` holds the staging job,
  its promotion with a list, and a signer with none;
  `a_signers_installations_on_each_form_of_signer` the four forms.
- **The policy for an after channel requires a report of each
  installation**, and **an after installation's soak time makes each of
  its reports a soak.** `channel_policy` filters by `may_report`.
  `an_after_requires_each_report_by_its_installations_signers` holds a
  reporter each, none, and one with no list, as reports and as soaks.
- **A signer's list of installations out of form is unreadable.**
  `reporters_installations` runs in `AtRevision::new`, so in every answer.
  `a_signers_installations_out_of_form_are_unreadable_in_every_answer` and
  `a_signers_installations_are_written_with_their_component_where_one_is_declared`
  hold the four scenarios and a list that is no list of text.
- **A soak names only signers that count for its installation.**
  `a_soak_by_another_installations_signer` holds both scenarios.

### installation-reports

- **A report counts only through a signer the policy lets claim one.**
  `tell_run` asks `may_report` of the body's installation and component.
  `a_report_of_an_installation_its_signer_does_not_name` holds verify's
  listing, the other component, and a body that is no report's.
- **No newest report is absent or unreadable, never a guess.**
  `newest_through_the_installations_signers_says_where_none_may_report_it`
  holds the words of each absent answer.
- **Each reader counts an installation's reports through its own
  signers.** Status and apply read through `newest_of`, which filters
  first; a soak and an `after` get their signers from the channel's
  policy, already narrowed, and `tell_run` counts by the same rule. The
  scenarios are held by `status_reads_each_installation_through_its_signers`,
  `an_after_counts_its_installations_signers` and
  `a_soak_starts_at_its_installations_signers_report`; apply's reading is
  the same `newest_of`.

### installation-status

- **What an installation runs is its newest counted report.** The later
  report by another installation's signer is in
  `status_reads_each_installation_through_its_signers`.
- **A report counts without reaching a signer.** A listing this host
  cannot read, for another installation, is in
  `newest_through_the_installations_signers_asks_no_listing_of_anothers`,
  over the function status reads by.

### installation-apply

- **Apply's answer says where its report does not count.** `uncounted` is
  set only where this apply signed.
  `apply_says_where_its_report_does_not_count` and the two tests that
  begin with its name hold the uncounted signer, the second apply, the
  counted report and the policy's own words;
  `an_apply_whose_report_does_not_count_names_its_signer_and_exits_0`
  holds the text, the JSON and exit 0.

### export-verification

- **A trusted root's signer may name installations.**
  `trust_reads_a_signers_installations` holds what is read and what is
  unreadable; `a_signers_installations_narrow_no_step` that the report's
  step is judged alike.

### conformance-suite

- **The policy's group holds a report signer to its installations.** The
  scenario `a canary's soak by the signers that count` passes over the
  fake, in `the_fake_policy_keeps_the_policys_contract`. Over the policy
  file it is in the test not run here; the unit test
  `an_after_requires_each_report_by_its_installations_signers` holds the
  same narrowing of that profile.

### The site

`signers.mdx` says each point of task 6.1, and `site:build` passes.

## Noted, and no shortfall

In `crates/timber-core/tests/core/status.rs`, the new test was put between
the constant `DEPLOYER` and its doc comment, "The signer whose reports
the policy lets count.", which now heads the test's own. It is a comment
in a test, and changes no behaviour.
