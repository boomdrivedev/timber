# Verify: timber-reads-public-packages-through-a-pull-through-cache

Verified on `change/timber-reads-public-packages-through-a-pull-through-cache`
at `d03395e1`, against `bolt/timber-reads-public-packages-through-a-cache`.

## Outcome

The work holds. The checks pass, every task is done, the change
validates strictly, and every requirement and scenario of its twelve
delta specs is met by the code. The notes below are tests that hold less
than a scenario says and one branch that no binding reaches. None leaves
a requirement unmet, so the change is archived.

## The checks

`sluice exec bolt/timber-reads-public-packages-through-a-cache`, run once
with no command, ran the checks the head touches since `1fe3b66`:
`root:format`, `nix:typecheck`, and lint and typecheck of `seams`,
`fakes`, `core`, `verify`, `conformance` and `cli`. **Passed: 14 tasks,
exit 0.** The results are recorded under their keys for `d03395e`.

## OpenSpec

- `openspec instructions apply --change timber-reads-public-packages-through-a-pull-through-cache --json`:
  state `all_done`, 30 of 30 tasks done.
- `openspec validate timber-reads-public-packages-through-a-pull-through-cache --strict`:
  `Change 'timber-reads-public-packages-through-a-pull-through-cache' is valid`.
- Each test that a task names exists once in the workspace (51 names).
- Task 10.1: `boom show` answers each of the five decisions proposed,
  each with this change's decision as its source:
  - `a-public-package-is-kept-under-its-upstream-name`
  - `a-fetch-claim-is-signed-before-a-kept-package-is-named`
  - `the-policy-for-upstream-packages-is-its-own-line`
  - `a-host-binds-no-upstream-until-its-file-names-one`
  - `a-projection-fetches-from-its-ecosystems-upstream`

## Requirements and scenarios

Each scenario was traced to the code that does it and the test that
asserts its THEN. Each scenario below is met.

| Spec | What holds it |
|---|---|
| pull-through-cache | `timber-core/src/render.rs`: `found` reads the owner's name, then the kept package, then a fetch only where an upstream is bound. `fetched` checks the checksum before any write, then writes in the order put-bytes, put-artifact, attach, name. `judged_public` judges under the policy for upstream packages alone, with the artifact's claims. Tests: the `pull_through_*` tests in `timber-core/tests/core/render.rs`, which cover the write order, both checksums named, the race through the `Racing` store, an unreachable upstream leaving the layout, and the served miss. |
| consumer-layouts | `layouts.rs`: the third-party pin with and without an upstream. `render.rs`: the record's exact JSON for a public package, a record written before this change read back, and a fetch kept before its refusal. |
| serving-process | `serve/serving_process.rs`: `a_public_package_missed_through_the_process_is_fetched_and_served`, beside core's served-miss tests. |
| command-line | `commands/sync.rs`: `a_public_package_is_named_fetched_then_read_from_the_pull_through_cache` for text, JSON and exit. `npm_served.rs` for the real `timber sync --json`. |
| host-bindings | `bindings/mod.rs`: `[cache.<ecosystem>]` is read, and the upstreams are carried to `For::Sync` alone. Tests: the five new `wrong/` snapshots (every command, each naming the file and the table), `two_upstreams_are_read_as_written`, `no_cache_table_binds_no_upstream`, `upstreams_are_carried_to_sync_alone` and `upstreams_and_no_signer_bind_no_key`. |
| policy-file | `policy/file/mod.rs` covers `[upstream]`, its given, and `fetch` among a signer's kinds. Tests: the five new tests in `tests.rs`, the three new `wrong/` snapshots, and the policy group over the file in `end_to_end/policy_file.rs`. |
| the registry profile's | `registry/mod.rs`: `place()` puts the upstream space at `<root>/upstream/<ecosystem>/<name>`. Before the tag, `name` holds the artifact, its blobs (mounted or uploaded) and its attestations. An owner named `upstream` is refused. A store bound for no repository reads upstream names and refuses their make. Tests: `a_kept_package_is_named_in_the_upstream_space`, `a_kept_package_is_read_with_no_remote` and `an_owner_named_upstream_is_refused`. |
| seam-contracts | The projection trait is pack, render, serve, pinned, requires, satisfying and fetch. `upstream_name` and `Name::as_upstream` each have one use per reader and writer. The fetch claim's type is `https://agentplot.github.io/timber/claim/fetch/v1`, naming no revision and no build. The upstream policy round-trips. |
| seam-fakes | `timber-fakes/src/projection.rs` and `policy.rs`. The conformance fakes' rigs set a written policy and leave the given. |
| npm-projection | `npm/fetch.rs`: `%2f` escaping, sha512 taken from the base64 integrity, a 404 absent, a tarball 500 unreadable verbatim, and a missing sha512 unreadable with no tarball read. `family.rs`: a `registry=` line makes no family. `npm_served.rs`: `npm ci` through the pull-through cache with the lockfile unchanged. |
| cargo-projection | `cargo/fetch.rs`: `dl` markers, the `/{crate}/{version}/download` fallback, the `se/rd/serde` path, a 404 absent, and a missing version line absent with no crate read. `cargo_served.rs`: `cargo build --locked` with `crates-io` replaced, and `Cargo.lock` byte for byte with crates.io's source and checksum. |
| conformance-suite | Below each group's marker: fetch in the projection group (the fake, npm in check-fast and Cargo in check-tools pass; file, image and moon cache are not applicable, each answering absent naming fetching), an upstream name at an artifact in the store group (the fake, the layout, the stub, zot and the reference distribution), the pull-through cache in the layouts' group, and the upstream policy in the policy group. |

## Notes

None of these leaves a requirement unmet. They are for a later change
that touches the same code.

1. **A signer seam bound to nothing.** In `render.rs`, `fetched` answers
   a pin absent, `signer bound`, where a fetcher is named and
   `seams.signers` is empty. The pull-through-cache spec says a claim
   that cannot be signed leaves the pin unreadable. No binding reaches
   this branch: sync binds `profiles::signer::bind` whenever it binds,
   and a fetcher exists only with `[signing]`. A failing signer's own
   words are answered unreadable. No test faults the signer; only a
   failing attach is tested.
2. **"A fetch into no layout"** (host-bindings). Sync over a layout path
   that does not exist answers unreadable naming `OCI layout <path>`, and
   makes no directory, at its binding, before any pin is asked. So the
   whole sync is answered unreadable, not the pin alone. The upstreams
   never enter the store's binding. The test
   `only_a_put_of_publish_or_push_makes_a_missing_layout` holds this
   with no `[cache.npm]`.
3. **Untested THENs.**
   - No test makes `artifact/npm/left-pad@1.3.0` and
     `upstream/npm/left-pad@1.3.0` in one store (the registry profile's
     scenario "A public package beside an artifact of one name").
     `place()` sends each to its own repository.
   - `a_kept_package_is_read_with_no_remote` does not assert that the
     refused make names the landing's remote.
   - The `registry=` family scenario is held through `family::scopes`,
     not through `pinned`.
   - "The process answers its bytes" on a served miss is asserted
     through the fake projection's response, not a real tarball.
4. **npm's public registry in `npm_served.rs`.** The test sends `npm ci`
   to the served address through `npm_config_registry`. It never points
   npm's public registry at a dead address. The lockfile's integrity is
   that of the tarball the test packs, so a read from npm's public
   registry would fail the install. The upstream being asked twice
   confirms that nothing reached it past the host.
5. **The seams' tests name `npm`.** `artifact.rs`, `claim.rs` and
   `projection.rs` in `timber-seams` now carry `npm` and `@types/node`
   as test data, as tasks 1.1 to 1.3 and the seam-contracts scenario "An
   upstream name read back" give them. The core's tests already name
   `npm` on the bolt. If "The seams name no tool" is read to cover test
   modules, a neutral ecosystem such as `eco` would satisfy it.
