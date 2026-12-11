# Verify: timber-calls-what-follows-a-channel-an-installation

Verified on `change/timber-calls-what-follows-a-channel-an-installation`
at `9c9945a3`, cut from `bolt/timber-names-each-installation-and-its-address`.

**Verdict: the whole checks pass and the work holds, so the change is
archived.** Every task is done, the change validates strictly, and the
work meets each requirement and scenario of its deltas.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 17 tasks (1 cached), the format, lints and typechecks of every project |
| `check-fast` | 0 | passes: 46 tasks (1 cached). `root:targets` says "check-targets: 16 tasks build a binary, each in a target folder of its own". `root:specs` 55 passed. `root:changes` says "changes: 1 open, each valid under openspec validate --strict and archiving to specs that are" valid. `site:build` passed, and `site:test` 20 passed. `plugin-herdr:test-sh` and `plugin-herdr:test-dash` all 29 passed each. Tests, none failed: `seams:test` 122, `fakes:test` 8, `core:test` 26 and 606, `conformance:test` 37 and 38, `cli:test` 961 and 54 |
| `check-tools` | 0 | passes: `cli:tools`, 185 passed, none failed |

## OpenSpec

- `openspec instructions apply --change timber-calls-what-follows-a-channel-an-installation --json`
  answers `state: all_done`, with all 20 tasks ticked (1.1, 2.1, 3.1
  to 3.3, 4.1, 5.1 to 5.5, 6.1 to 6.3, 7.1, 7.2, 8.1 to 8.3 and 9.1).
- `openspec validate timber-calls-what-follows-a-channel-an-installation --strict`
  answers "Change 'timber-calls-what-follows-a-channel-an-installation'
  is valid" and exits 0.
- Task 1.1's claim is proposed in Boom (`boom show`):
  `timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`
  9bb04606317c, a decision that binds timber, with
  `installation@f721298b59c3`,
  `a-released-schema-version-never-changes@063543dc9215`,
  `verify-answers-a-claim-signed-under-timbers-old-type@281c2c88971a`
  and `a-lapsed-signers-signature-is-made-and-expired@80543c133002` as
  its sources and this change's design as its origin. No version is
  accepted. Accepting it is the person's act.

## The work against the specs

The change renames what follows a channel and changes no behavior but
those the design's decisions 2 to 5 add, so the work is held to its
deltas in two parts: the word everywhere, and each behavior with its
test.

**The word.** The tasks' word check, `git grep -n -i` of the old word,
over `crates`, `plugins`, `site`, `schema`, `nix`, `README.md` and
`CLAUDE.md` lists 145 lines. Each is one the check lets through:

- a line carrying the term's marker: the serde aliases, the wrong cases
  of the table of before, the policy file's refusal, the scenarios'
  tests and `how-it-works.mdx`'s example of a place that holds several
  installations;
- a claim cited as Boom names it, the four the proposal names;
- another sense of the word: a process's or a run's variables (the
  serving host read from them, `run.rs`, the targets' cleared
  variables, the tests' locks on them, `notes.rs`), NixOS's
  `systemPackages` option and its tests' option names, GitHub's
  deployment target in `self-hosting.mdx`'s workflow, the AWS chain,
  and a package of that name in the site's `bun.lock`;
- the two snapshots of the refusal, which name the table as written,
  as the policy-file delta says they do.

No requirement name that design 7 changes is still cited under its old
name: each old name in its table is found in the code only as the
prefix of its new one, or in prose that cites no requirement
(`bindings/mod.rs`'s "Apply binds the host's signer to sign its
report", `policy/file/mod.rs`'s "An approver that may not claim a
promotion is unreadable"). The RENAMED blocks' old names each hold the
old word, so the word check covers them. Each quoted message of the
deltas that names an installation is in the code, among them "The
policy declares no installation." (`commands/serve/page.rs`) and the
adapters' `{{installation}}` (`target/adapter/definition.rs`).

**The behaviors.**

| delta | requirement | where it holds |
|---|---|---|
| policy-file | The table of before is refused naming the installations' table | wrong cases `an-installation-under-the-table-of-before.toml` and `one-under-its-component-in-the-table-of-before.toml`; their snapshots answer the channels, the channel `beta` and the installations unreadable, naming `.config/timber.toml`, the revision, the table as written, and `[installations.site]` or `[installations.lib.site]` as the form to use |
| installation-reports | A report signed under the key of before reads as made | `Reported`'s `installation` takes the key of before by `#[serde(alias)]` (`timber-core/src/apply.rs:109`); `reported_of_a_body_of_before_names_its_installation`, `reported_writes_installation` and `tests/core/status.rs`'s `a_report_of_before_counts_in_status` pass in `core:test` |
| dash0-target | A marker written under the key of before reads as made | `Record`'s `installation` takes the key of before by `#[serde(alias)]` (`target/dash0/marker.rs:70`); `a_marker_of_before_reads_as_made` and `the_next_apply_writes_a_marker_of_before_naming_installation` pass in `cli:test` |
| drive-store | Version 1 names what follows a channel an installation | `schema/v1/` and the generated events name `installation` and `installations`; `cli:schema-generated` passes in `check-static`; `open.rs`'s `an_event_under_the_key_of_before_is_refused_by_version_1` passes |
| host-bindings | the repository's tables refused in the host's file | `bindings/mod.rs` refuses `installations` with `build`, `projections` and `targets` as "the repository's to bind, in its policy file" |
| serving-process | its records and asks under the new keys | `PROTOCOL` is 4 (`ledger/drive/protocol.rs`), its comment saying a serving process of version 3 cannot read them |
| command-line | Apply converges one installation | `timber apply`'s argument is `installation` (`commands/apply.rs`) |
| herdr-plugin, serving-process | the pane's and the page's words | `plugins/herdr/tests/docs/installations/` holds the documents, read by `herdr_documents` in `cli:tools`; the plugin's tests pass |

The six Purposes design 7 names say installation in
`openspec/specs/`, and the three capabilities of the old word retire
into `installation-apply`, `installation-reports` and
`installation-status` at the archive, each requirement moved whole.

## What is left to others

The proposal's out of scope stands, each in a change of its own: the
claims in Boom whose names hold the old word, boomdrive-cloud's copy
of version 1, timber-action's words, and the installation's address.
The person accepts task 1.1's claim in Boom, and cleans each store's
`Declared`, `Reported` and `Refused` events of before by hand once the
release lands.
