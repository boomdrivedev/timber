# Verify

The work on `change/timbers-store-keeps-and-moves-each-entry-a-branchs-newest-landing-names`
at `3c1f2c8eb`, checked against this change, 2026-12-21.

## The checks

`sluice exec bolt/timber-reaches-the-clouds-registry`, run once, outside
the devenv shell, read the bolt at `e6edd1c` from the host's copy and
ran the checks that the branch's changes affect: 32 tasks completed and
2 failed, exit 1.

- Passed: `root:format`, `root:commits` ("no errors in 9 commits"),
  `root:changes` (the one open change valid under `openspec validate
  --strict` and archiving to specs that are), `root:lint-biome`,
  `nix:typecheck`; the format, lint, typecheck and test of `seams`,
  `fakes`, `core`, `conformance`, `cli` and `verify`, with
  `conformance:coverage`, `cli:schema-generated` and `verify:module`;
  `site:toolchain`, `site:install`, `site:build`, `site:test` and
  `site:release`; and `cli:dist-aarch64-darwin`, whose archive holds
  timber at revision `3c1f2c8eb`. Every test result read ok, among them
  `core:test` 426 and 12, `cli:test` 909 and 62, `seams:test` 68,
  `conformance:test` 41 and 11, `fakes:test` 11 and `verify:test` 95.
- Failed: `cli:dist-aarch64-linux` and `cli:dist-x86_64-linux`, each in
  `dist.sh`'s words "the archive for <system> is built on <system>
  alone, and this host is aarch64-darwin; it packed nothing". Each Linux
  archive is built only on timber's pool, on its Linux runners, so this
  host refuses them whatever the branch holds. No code of this change
  causes the refusal, and none can remove it. The pool builds both at
  the gate.

The binary tier, `check-tools`, is run by hand and was not run here. Its
tests of this change exist: `the_landing_group_over_sluice` and
`the_landing_group_over_a_branch_on_a_remote` (the conformance
scenario "Each branch's newest landing" over both profiles), and
`prune_keeps_nothing_a_landing_with_no_verdicts_names`.

## OpenSpec

- `openspec instructions apply --change timbers-store-keeps-and-moves-each-entry-a-branchs-newest-landing-names --json`:
  state `all_done`, all 16 tasks done.
- `openspec validate timbers-store-keeps-and-moves-each-entry-a-branchs-newest-landing-names --strict`:
  "Change 'timbers-store-keeps-and-moves-each-entry-a-branchs-newest-landing-names' is valid".
- Each test that a task names is in the tree, and `tests/core/main.rs`
  registers `moved` and `named`.

## The requirements and their scenarios

- **seam-contracts.** `Landing::newest` and `Newest`/`NewestLanding`
  are in `timber-seams/src/landing.rs`, documented as the delta says,
  with the round trip `every_newest_answer_reads_back_from_its_json`.
  The landing's operations are landed, verdicts-of and newest. The
  conformance scenario `each_branchs_newest_landing` holds two landings
  on one branch, the order by name, a deleted branch, and the read from
  the landing. The fake's test covers "No landing yet".
- **seam-fakes.** The fake keeps the order that `land` gives, and
  `delete` forgets a branch. `the_fake_landing_answers_each_branchs_newest_landing`
  is the scenario "Landed twice and deleted", and it also covers the
  answer from the copy.
- **sluice-landing.** `profiles/landing/sluice/newest.rs` answers each
  branch whose log and head the listing holds, at the last landing done.
  It widens `ls-remote` to `refs/heads/*` and fetches nothing more. With
  no remote it reads the host's own logs and branches, and from the copy
  it answers every log that the copy holds. `newest_takes_the_last_landing_done`
  and `newest_leaves_out_a_branch_the_remote_no_longer_holds` are the
  bolt scenarios.
- **branch-landing.** The plain branch answers each listed branch at its
  head, the repository's own branches where no remote is bound, and the
  copy as last fetched where the remote does not answer.
- **cache-keeping.** `named` is called after the keeping time and before
  the store, and its error ends prune. `Fate::Named` comes before the
  checks of the push moment, so an entry that a newest landing names is
  kept however old, with no moment or with one. The conformance scenarios
  cover these: kept past its time for a bolt, removed for an older
  landing and for a deleted bolt, and the store asked nothing where the
  newest landings are unreadable. The core's property and
  `prune_asks_the_store_nothing_where_the_newest_landings_cannot_be_read`
  cover them too. A failing verdict, and one branch's verdicts that
  cannot be read, are held at `named`. Prune calls `named` and nothing
  else for them (`named_takes_no_failing_verdict_and_no_older_landing`,
  `named_answers_the_first_verdicts_that_cannot_be_read`). An entry that
  two branches name gets both branches from `Named::builds`, which the
  named tests hold.
- **publishing.** `moved` runs after rooted and before the policy. It
  reads `published(None)`, and absent there means no move. It compares
  the newest record's store with `Ask::store`, then resolves each named
  build in the bound store first. It opens the store left once, through
  `cache_of`, and only for an entry that the bound store lacks. Then it
  puts the entry's bytes, checks the digest and makes the name from
  nothing. The name held at a digest is answered held already. Any other
  answer goes through `publish`'s `refused::recorded`, which records a
  refusal and nothing for absent or unreadable, and no `Publish` is
  written. Each scenario has its own test in `tests/core/moved.rs`, and
  the conformance carry scenarios cite 52, 16 and 58.
- **version-stores.** `Recorded::cache_of` binds a recorded registry for
  `profiles::build::name()`, read only. Its two tests are the two
  scenarios.
- **command-line.** Publish prints `carried the cache from <from> to <to>:
  <n> carried, <m> held already` and a line for each entry not held, and
  its JSON carries `moved`. Prune prints each branch's newest landing and
  `<build> kept, named by the newest landing of <branches>`, and counts a
  named entry as answered. `publish_text_names_the_cache_it_carried` and
  `prune_text_names_each_branchs_newest_landing` are the scenarios.
- **conformance-suite.** The landing rig gains `landed_on` and `delete`,
  and the cache group holds the prune and carry scenarios over the fakes.
  Both groups passed in `conformance:test`.
- **The site.** `stores.mdx` and `self-hosting.mdx` say what task 4.1
  asks, and `site:test` passed.

## Notes

- The publishing requirement "A publish answers the cache entries it
  carried" ends with "say nothing of a move where it carried nothing".
  The work reads that as "where it read no move": a carry again answers
  the move with each entry held already, and "Nothing named" answers the
  move with no entry, as those scenarios say.
- The design takes the branches that the landing lands on, not those
  that the policy's channels name. It names its departure from the
  accepted `prune-removes-each-cache-entry-once-its-keeping-time-has-passed@51a53169afa3`.
  The new version, `@777734afd6e6`, is proposed in Boom and waits for
  the person.
