# Verify: a-policy-gives-each-installation-its-address

Verified on `change/a-policy-gives-each-installation-its-address` at
`2220028b`, cut from `bolt/timber-names-each-installation-and-its-address`
at `7ec64b05`.

**Verdict: the whole checks fail, so the change is not archived.**
`check-tools` fails one test, `pool_run_publish::an_archive_gone_before_the_push_refuses_its_output`.
`check-static` and `check-fast` pass. Every task is done, the change
validates strictly, and the work holds each requirement and scenario of
its specs.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree. Nothing was fixed and nothing ran a second time.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 17 tasks (1 cached), the format, lints and typechecks of every project, `cli:schema-generated` among them |
| `check-fast` | 0 | passes: 46 tasks (2 cached). `root:specs` 55 passed. `root:changes` says "changes: 1 open, each valid under openspec validate --strict and archiving to specs that are" valid. `root:targets` 16 tasks, `root:targets-cases` 12 cases hold, `root:changes-cases` every case holds. `site:build` (cached) and `site:test` 20 pass. `plugin-herdr` 29 and 29 passed. Tests, none failed: `seams:test` 123, `fakes:test` 8, `core:test` 26 and 606, `conformance:test` 37 and 38, `cli:test` 973 and 54. `conformance:coverage` passed |
| `check-tools` | 1 | **fails**: `cli:tools`, 184 passed, 1 failed, 14 filtered out |

### What fails

`cli:tools` fails `pool_run_publish::an_archive_gone_before_the_push_refuses_its_output`
in `crates/timber/tests/end_to_end/pool_run_publish.rs`, in its own
words:

```
thread 'pool_run_publish::an_archive_gone_before_the_push_refuses_its_output' panicked at crates/timber/tests/end_to_end/pool_run_publish.rs:336:5:
assertion `left == right` failed: {"answer":"ok","value":{"policy":{"answer":"unreadable","unreadable":{"source":{"seam":"ledger","profile":"drive, timber_local"},"what":"the store timber_local","said":"another process holds the store at /Users/chuck/.local/share/flume/places/c8f67e59c0b7/change--a-policy-gives-each-installation-its-address/target/tools/tmp/.tmpthRDba/state/timber/stores/timber_local, and timber waited 30 seconds for it"}},"components":[{"answer":"refused","refused":{"source":{"seam":"store","profile":"bound"},"why":{"not_in_store":{"output":"site","build":"dab3007935e7d9f9b9256f549a99c49ac373e335b5b2af7513391fdfe2fc731f"}},"said":null},"component":"repository"}]},"drive":"local"}
  left: Some(3)
 right: Some(1)

test result: FAILED. 184 passed; 1 failed; 0 ignored; 0 measured; 14 filtered out; finished in 304.15s
  × Task cli:tools failed to run.
  ╰─▶ Process cargo failed: exit code 101
```

The publish exits 3 where the test expects 1. Its component is refused
`not_in_store` for `site`, as the test expects, but its policy answers
unreadable: the drive keeper could not open the test's own store
`timber_local` because another process held it for 30 seconds. This
change does not touch the test or the store's lock. The publish reaches
this change's code only through `DeclaredPolicy::of` and the keeper's
`declared()`. Whether the failure is this change's or a race of the
test's rig is the apply stage's to find.

## OpenSpec

- `openspec instructions apply --change a-policy-gives-each-installation-its-address --json`
  answers `state: all_done`, "All tracked tasks are complete.", with all
  12 tasks ticked (1.1, 1.2, 2.1 to 2.4, 3.1 to 3.5 and 4.1).
- `openspec validate a-policy-gives-each-installation-its-address --strict`
  answers "Change 'a-policy-gives-each-installation-its-address' is
  valid" and exits 0.
- Task 3.5's claim is proposed in Boom (`boom show`):
  `timber-reads-an-installations-address-as-one-https-url-carried-as-written`,
  newest version 9f8b38372556, which amends 7a7f788d074b, a decision that
  binds timber. Its sources are
  `an-installations-address-is-declared-in-its-policy@4b99c06f0cbd`,
  `no-credential-in-the-repository@a349a974ad13`,
  `a-stores-schema-gives-only-limits-both-ends-check@13533e9c8771` and
  `a-released-schema-version-never-changes@063543dc9215`, from which it
  departs this once on the user's answer. Its origin is this change's
  design at `2220028b`. No version is accepted. Accepting it is the
  person's act.

## The specs against the work

### policy-file

| requirement | scenario | where the work holds it |
|---|---|---|
| An installation's `address` is one https URL, carried as written | An address carried as written | `an_address_is_carried_as_written` (`profiles/policy/file/tests.rs`): `staging` of `web` at `https://staging.acme.example`, the channels listed are the givens alone, and the address's text has no `/` added. `address_of` answers `InstallationAddress::new(text)`, the text as written |
| | An address with a port, a path and a query | `an_address_with_a_port_a_path_and_a_query_is_carried_as_written`: `https://acme.example:8443/app?tenant=demo` as written |
| | Two installations of one component, each at its own address | `an_address_for_each_of_two_installations_of_one_component`: `demo` at `https://demo.acme.example`, then `staging` at `https://staging.acme.example`. `address_of` reads each table alone and compares none |
| An installation that writes no `address` has none | A file from before `address` | `an_address_unwritten_is_none`: `site` with its `nix_cache` target and `address` none |
| An `address` outside its form is unreadable | Two addresses in a list | `wrong/address-that-is-a-list.toml`, its snapshot: "[installations.site] names address, which is no text, and an address is one https URL with a host and no user or password", for the channels and the installations |
| | An address over http | `wrong/address-over-http.toml`: "which does not start https://" |
| | An address with no scheme | `wrong/address-with-no-scheme.toml`: "which does not start https://" |
| | An address holding a space | `wrong/address-holding-a-space.toml`: "which holds a space or a control character" |
| | An address with no host | `wrong/address-with-no-host.toml`: "which names no host" |
| | An address that is no URL | `wrong/address-that-is-no-url.toml`: "which is no URL" |
| | An address holding a password | `wrong/address-holding-a-password.toml`: "which names a user or a password", and its snapshot holds no `hunter2`. `an_address_refused_never_holds_its_text` holds the installations' and the channels' refusals to start "[installations.site] names address,", to end in `ADDRESS_FORM`, and to hold no `hunter2` in their `Debug` or `Display` |
| The installations' words are read (modified) | An installation naming its address | `address` is among the keys `resolve` hands to `tables` and a field of `InstallationTable`, beside `runs`. `an_address_is_carried_as_written` holds that an installation naming `address` makes no channel; `an_installation_applied_by_ci_names_its_service` reads `runs = { ci = "github-actions" }`. No one test names `runs` and `address` together |
| | The scenarios before this change | unchanged, and passed in `cli:test` |
| An installation's words outside C.10 are unreadable (modified) | A domain named beside the installation's address | `an_address_beside_a_key_of_no_installation_refuses_that_key`: refused starting "[installations.site] names domain,". The refusal's list of words names `address`, as `a-targets-key-on-an-installation.toml`'s snapshot now says |
| | The scenarios before this change | unchanged, and passed in `cli:test` |

### seam-contracts

| requirement | scenario | where the work holds it |
|---|---|---|
| The policy's installations carry each one's address | An installation at its address; An installation the policy gives no address | `DeclaredInstallation.address: Option<InstallationAddress>` in `timber-seams/src/policy.rs`. The policy file's tests above, and the policy's group's "installations declared" over the fake policy (`conformance:test`) and over the policy file (`policy_file::the_policy_group_over_the_policy_file`, passed in `cli:tools`). Nothing acts on it: outside tests, `.address` is read only by `DeclaredPolicy::of`, the keeper's `declared()` and `policy_of()`, and the policy file's `address_of` |
| An installation's address, written and read back | Written and read back; An answer written before addresses | `an_installations_address_is_written_as_the_file_writes_it` (`timber-seams/src/policy.rs`): `"address": "https://staging.acme.example"` written and read back; none writes no `address`; JSON with no `address` reads as none and writes back with none |
| The keeper records each installation's address with its policy | A policy with an address recorded and read back | `PolicyInstallation.address` in `timber-seams/src/ledger.rs`, and `DeclaredPolicy::of` copies it (`a_declared_policy_is_made_from_the_policys_answers`). The drive keeper's `address_is_written_and_read_back`: `4f2a9c1`, `staging` at `https://staging.acme.example` and `prod` with none, answered as given. A policy recorded before addresses: `address_left_out_of_an_event_written_before_reads_as_none` |
| A policy that moves an installation's address is another policy | An address moved by a later landing | `declares_the_same` compares installations by equality. `two_policies_of_two_revisions_declare_the_same` (seams). `address_moved_writes_the_policy_again` (drive keeper): two rows, `4f2a9c1` at `https://staging.acme.example` then `7b0e3d9` at `https://stage.acme.example` |
| | An address given where there was none | `address_given_where_there_was_none_writes_the_policy_again`: `prod` with none, then at `https://acme.example`, two rows |
| | The same address declared by two landings | `address_kept_by_a_later_landing_writes_nothing`: one row, the policy naming `4f2a9c1` |

### drive-store

| requirement | scenario | where the work holds it |
|---|---|---|
| A Declared installation's address may be left out | An event written before addresses | `schema/v1/Declared.schema.json`: `address` is outside the item's `required`, `{ "type": "string", "pattern": "^https://\\S+$" }`. `address_left_out_of_an_event_written_before_reads_as_none` commits a `v1.Declared` with no `address` through the store's check and reads `site` with none |
| | An address over http | `address_over_http_is_refused_by_version_1` (`open.rs`): `Event::read` refuses it naming `v1.Declared`, and a commit of a `Published` with the bad `Declared` is refused naming `v1.Declared` and `address`, with no row in `publishes` or `policies` |
| | The policies table keeps each address | `address_is_written_and_read_back`: the row's installations equal the event's, `address` for `staging`, none for `prod` |
| | (the requirement's text: version 1 in place) | The schema's `v1` folder takes the property in place. The design (Context, decision 3) and the Boom claim say so, on the user's answer for this bolt |
| Each policy a landing declares is a Declared event of its installations and channels (modified) | A policy recorded; An installation that names nothing that runs its apply | unchanged, and passed in `cli:test` |
| | An installation at its address | `declared()` writes `address` from the text. The schema's first example's `production` at `https://acme.example`, which `address_over_http_is_refused_by_version_1` reads as valid. `address_is_written_and_read_back` holds the event's `address` |
| | An installation the policy gives no address | `address_is_written_and_read_back`: no `address` key for `prod`. The second example's `site` has none |

### conformance-suite

| requirement | scenario | where the work holds it |
|---|---|---|
| The policy's group holds each installation's address | Installations at their addresses | "installations declared", citing 136: `cache` following `beta` at `https://cache.acme.example` and `prod`, waiting on `box`, following `stable` with none. Over the fake policy in `conformance:test`, and over the policy file in `cli:tools`, whose `installations_file` writes `address` for an installation at one |
| The keeper's group holds each installation's address | A policy's addresses recorded and read back | "a policy's addresses recorded and read back", citing 60, 61 and 63: `srv` at `https://srv.acme.example` and `desk` with none. Over the fake keeper (`conformance:test`) and the drive keeper (`profiles::ledger::drive::conformance` in `cli:test`) |
| | An address moved by a later landing | "an address moved by a later landing", citing 61 and 63: `srv` at `https://srv.acme.example`, then at `https://srv2.acme.example`, both answered in order. Over both keepers. The module's comment names both scenarios |

### The site

`targets.mdx` has the section "An installation's address", after "What
runs an installation's apply". `ledgers.mdx`'s row of `Declared` names
each installation's address. Its paragraph says the cloud reads it from
the newest `Declared` event, and that an event written before addresses
reads as written. `site:build` and `site:test` passed in `check-fast`.

## What waits

- The apply stage: `check-tools`'s failure above.
- After the checks pass: the archive,
  `devenv shell -- openspec archive a-policy-gives-each-installation-its-address --yes`.
- The person accepts
  `timber-reads-an-installations-address-as-one-https-url-carried-as-written`
  in Boom.
- boomdrive-cloud pins timber's version 1 again, taking `Declared`'s
  `address`, in its change for
  `operation-draws-each-repositorys-channels-from-timbers-store`.
