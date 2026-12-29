# What the resting change held

`change/timber-signs-each-claim-under-a-type-that-stays` has rested at
`157aec4ddb` since 2026-12-25, on a `main` of before. This list gives each
point of it, and where the point stands. "Here" is this change's second
landing, whose tasks are numbered. Nothing of the branch was merged: what fits
was read and written anew.

## Its own points

| point | where it stands |
|---|---|
| One table of types: provenance, rebuild, test and link under the catalogue's | The table and its readers were on `main`. Signing under them is here, 8.1 and 8.3 |
| timber's own kinds under `https://timber.dev/claim/<kind>/v1` | Here as `/v2`, since the names change what counts. `main`'s reader of `/v1` stays as it is, and timber signs none |
| An acceptance is never signed | So on `main` |
| A catalogued claim's body is the catalogue's predicate, whole | Here, 8.1 and 8.3 |
| The constructors are the only way to make one, and a debug build panics where a claim's revision or build is not its predicate's | The constructors are here. The panic isn't needed: a body tells its own form, and a claim of before is still made for tests |
| An output's record in SLSA's layout, field by field | Here, 8.3 |
| No `uri` on `source`, since clones write a remote in their own ways and it can hold a credential | Overturned by `each-claim-that-timber-signs-names-its-repository-and-its-component@073e6f40211d`. The address has one normal form and holds no credential |
| No member for a build's outcome, nor for its times | The same here |
| Each record names the policy file that judged the version | Here, 8.3 and 8.5. `main` had the check of it and no publish that signed it |
| What made an output's file, and the executor | Not in the resting change: `main` gained both later. Here they take the places that `main`'s reader has, `internalParameters.made_by` and `builder.timber_executor`, 8.3 |
| The notes' record in SLSA's layout | Here, 8.3, with the executor and the address |
| A link as in-toto's Link of the step `publish`, its subject named `index` | Here, 8.1, with the address and the component at `source` |
| A test as in-toto's Test Result | Here, 8.1. No act of timber's signs one |
| A rebuild as SLSA's Verification Summary, with a claim of its own | The layout and its reader were on `main`. A constructor of the claim isn't needed until an act signs one |
| Times as RFC 3339 text in UTC in a move, a report and a fetch, and as numbers in answers | Here, 8.2 |
| `converged_at` in UTC, and no report signed for text that is no time | Here, 8.5 |
| A reader passes over a member that it does not know | On `main` |
| The drive's store and its events stay as they are | The same here |
| A repeat publish compares by what a claim says, whatever its form | On `main`, and here it asks too that the claim counts for the repository and the component |
| A chain, an export and a soak that hold both forms | Their tests are on `main` |
| Envelopes signed before, kept as files: a followed channel's, a move's and a report's | Not taken. `crates/timber-seams/tests/signed_before` holds one of each kind from `main`, and `crates/timber-verify/tests/channels` holds whole channels |
| `form::made`, which makes a catalogued claim for a test from few facts | Not needed: a test's body of before is still sealed as one of before |
| The site's page of the claims, with a redirect from each address | Here, 8.8 |
| The five faults that its `verify.md` found in that page | Mended in the page here: `from` and `predecessor` are null in a first move, `asked_by` and each form of `cause` are named, `credentials` and the members of a layout policy too, a report's `converged_at` of before was text, and the link leads to a version of SLSA that lists `SLSA_BUILD_LEVEL_UNEVALUATED` |
| Its reading of who writes and who reads each claim | It holds. Boomdrive Cloud alone reads outside timber: a move, a report and a signed policy. It is to read `/v2` and DSSE's form of an envelope before the release that signs them |
| Version 2 of timber-action, for a repository that takes the new form | Not needed: the first landing reads the lasting form, so the order of the guide is enough. The release of timber-action is the planner's |

## What it carried of other changes

Its branch stood on `bolt/what-timber-writes-and-signs-has-its-lasting-form`,
and held that bolt's other changes. None is a part of signing a claim, and this
change neither needs them nor brings them.

| change | on `main` |
|---|---|
| `timber-prints-each-error-in-one-form` | no |
| `a-channel-names-what-it-promotes-from` | no |
| `a-drives-export-names-its-format` | no |
| `timber-counts-a-run-signed-as-a-test-result`, for the merge queue's own claim | no |
| `timber-pushes-each-file-under-its-own-name`, with the lasting names of an index's annotations | `main` reads both sets of names and writes those of before. The unit that writes the lasting ones goes into the release of this change's second landing |

`a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec` binds timber's
JSON answers too, and they still give a number. Neither the resting change nor
this one alters them, so that part of the claim is open.
