# Verify

The verify stage of this change, on its branch at `e9a2ad55`, cut from
`bolt/timber-records-where-each-version-runs` (`6bd0536e`). The report
names the change as "this change": its name holds a word the
vocabulary replaces with installation.

## The repository's checks

`sluice exec bolt/timber-records-where-each-version-runs` ran the checks
the branch's changes affect since `6bd0536`, and passed: 14 tasks, exit
0, their results recorded under their keys for `e9a2ad5`.

| task | outcome |
|---|---|
| `root:format` | passed |
| `nix:typecheck` | passed |
| `seams:lint`, `seams:typecheck` | passed |
| `core:lint`, `core:typecheck` | passed |
| `fakes:lint`, `fakes:typecheck` | passed |
| `conformance:lint`, `conformance:typecheck` | passed |
| `cli:lint`, `cli:typecheck` | passed |
| `verify:lint`, `verify:typecheck` | passed |

## OpenSpec

- `openspec instructions apply --change <this change> --json` answers
  `state: all_done`: every one of the 13 tasks is done.
- `openspec validate <this change> --strict` answers that the change is
  valid.

## The specs against the work

**policy-file.** `ChannelTable` reads `followers_see`, which is among
`CHANNEL_KEYS` and not among `GIVEN_KEYS`; `followers_of` keeps the
names in the order written, each once, and refuses a value that is no
list or an item that is no text, naming the table and `followers_see`.
Step 6 of `resolve` refuses a name that is no installation of the
channel's component the file declares, naming the table,
`followers_see` and the name. A line under a channel an installation
makes carries it, and a table naming it alone is a channel's. Each
scenario has its test in `profiles/policy/file/tests.rs`
(`followers_see_names_installations_in_the_order_written`,
`_unwritten_or_empty_shows_none`, `_takes_a_name_written_twice_once`,
`_on_a_components_channel_names_its_installation`,
`_under_a_manual_installations_channel_is_carried`,
`_alone_makes_a_channels_table`, `_the_givens_shipped_show_none`), and
each refusal its case under `wrong/` with a snapshot that names the
table, `followers_see`, and the name where it refuses one: a word, a
list of numbers, an installation not declared, one of another
component, and a fragment naming it, refused as a key a given's table
does not hold.

**seam-contracts.** `DeclaredChannel` carries `followers_see`, default
empty and left out where empty;
`the_installations_a_channels_followers_see_are_written_as_the_policy_names_them`
holds the writing, the reading back and a channel written before.
`arbitrary.rs` draws zero to two, each once.
`a_channel_whose_followers_see_an_installation_asks_the_same_move` holds
that a move reads none of it.

**conformance-suite.** `PolicyRig::followed` and the scenario
`a_channels_followers_see_its_installations`, citing 131 and 136, run
over the fake policy (`FakePolicyRig`) and the policy file
(`PolicyFileRig`).

**channel-status.** `timber status` prints `, followers see` and the
names joined by `and` on a channel's line, and nothing for one that
names none; the JSON carries `followers_see` through the flattened
`DeclaredChannel`. Held by
`each_channel_carries_the_installations_its_followers_see_and_every_installation_is_shown`
and `the_installations_a_channels_followers_see_print_on_its_line_and_in_its_json`.

**installation-status.** `RunsOn` and `Shown::runs`, set by
`where_each_runs` in `overview` and `overview_kept` from the
installations part's answer alone: an installation whose `runs` answers
the version's index, in the part's order, or the part's refusal in
place of the list; `status()` leaves it none. The text prints
`runs on <installation> since <converged_at>` beneath the version's
line and above its notes. Held by the four `where_a_version_runs_` tests
and `where_each_version_runs_prints_beneath_its_line_and_in_its_json`.

**The site.** `self-hosting.mdx` says what `followers_see` names and
does, its refusals, that the givens name none and that the store
records it from version 3; `surfaces.mdx` says what status shows of
both.

**Boom.** `a-channels-table-names-the-installations-its-followers-see`
(`ce8e27a2908c`) and
`status-names-where-each-version-runs-from-the-newest-counted-reports`
(`0901c3cdc520`) are proposed, each citing
`a-follow-carries-where-the-publisher-runs-each-version`; the person
accepts them.

## Outcome

The checks pass, every task is done, the change validates strictly and
the work meets each requirement and scenario of its specs. The change
is archived.
