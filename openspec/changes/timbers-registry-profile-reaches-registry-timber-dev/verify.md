# Verify

The verify stage's report on
`change/timbers-registry-profile-reaches-registry-timber-dev` at
`ba13c22ff`, against `bolt/timber-reaches-the-clouds-registry` at
`a6dfe80`. The branch was cut from the bolt at `e6edd1c`.

**Verdict: not archived; back to the apply stage.** The checks pass. Three
points are the apply stage's:

1. Merge the bolt, with the job's sign-in through its new `cache_of`. See
   "The merge with the bolt".
2. Add a test of `cache_of` on the hosted host.
3. In the `registry-store` delta, make "A part the registry refuses ends
   the upload" say what the code does: a 5xx answers unreadable, in the
   registry's words, and no further part and no `PUT` follows.

## The checks

`sluice exec bolt/timber-reaches-the-clouds-registry`, run once with no
command, outside the devenv shell: **passed**, 53 tasks (28 replayed),
in 2m 29s. `cli:test` ran 926 unit tests and 62 seam tests, none failed.
The three `cli:dist-*` tasks and `site:release` were left out, since they
run only on the pool.

It also said that the branch **would conflict** with the bolt, in
`crates/timber/src/profiles/store/recorded.rs`. See "The merge with the
bolt".

## OpenSpec

- `openspec instructions apply --change timbers-registry-profile-reaches-registry-timber-dev --json`:
  state `all_done`, 16 of 16 tasks done.
- `openspec validate timbers-registry-profile-reaches-registry-timber-dev --strict`:
  the change is valid.

## What a job on an account that names ghcr.io sees change

### 1. A file over 64 MiB goes in parts, as decided

`Registry::upload_to` (`crates/timber/src/profiles/store/registry/mod.rs`)
sends every blob over 64 MiB, on every registry, as `PATCH`es of up to
64 MiB with a `Content-Range`. Before, a job sent it to `ghcr.io` in one
`PUT`.

boomdrive-planner's ruling on this change: the accepted claim
`timber-sends-a-file-over-64-mib-to-a-registry-in-parts@ad3807fcd735`
says a registry, with no exception, so parts go to every registry, as
built, and nothing changes for `ghcr.io`. boomdrive-design rules on the
claim's words apart from this change.

A user of `ghcr.io` reported in 2023 that it answers 416 to a part with
a `Content-Range` over 4 MiB: "the request body is too large and exceeds
the maximum permissible limit of 4.00MiB". The same report says that a
body of several GB passes in one `PATCH` with no `Content-Range`
(<https://github.com/containers/image/pull/1869#issuecomment-1652116318>).

If that still holds, a job that publishes a file over 64 MiB to `ghcr.io`
is refused: nothing falls back to one `PUT`. This was not tried against
`ghcr.io`. By the planner's word, no file of ours meets it today: the
largest release file of any tool is 29 MiB.

### 2. The archive holds a second binary: no change of behaviour

A job that downloads timber's archive downloads
`docker-credential-timber` too, so the archive is larger. timber-action
at `v1` extracts the member `timber` alone, by name, so nothing else is
installed.

### 3. The sign-in: unchanged

`job_sign_in` answers the default unless the trade's answer says
`hosted`, so a `ghcr.io` store reads the Docker configuration as before,
and no identity token is asked for its registry. Three tests hold this:
`a_jobs_outside_registry_signs_in_nowhere`,
`a_recorded_registry_at_another_host_signs_in_as_before`, and
`another_registry_in_the_same_job_reaches_its_credential_through_the_docker_configuration`.
A blob of 64 MiB or less goes in the same one `PUT`
(`a_blob_of_the_part_size_goes_in_one_put`).

`ba13c22ff` changes only how devenv writes Claude Code's two files on a
host. No job sees it.

## The merge with the bolt

The bolt has moved from `e6edd1c` to `a6dfe80`. `recorded.rs` is the one
file that conflicts. The bolt adds `Stores::cache_of` and
`Recorded::opened(store, build)`. The merge must sign in on both of its
paths: `&self.sign_in` to `bind_for`, and
`.signing_in(&self.sign_in)` on the recorded registry, before
`bound_for`. Without it, a hosted store that is opened for its cache
reads the Docker configuration. No test covers `cache_of` on the hosted
host yet, and one is wanted.

## The requirements and the work

### registry-store

- **The credential is the host's, reached at use**, and **A job signs in
  to the hosted registry with its identity token**: met.
  `Client::credential` asks the job's token at each challenge and reads
  no Docker configuration for the hosted host. The `tests::hosted::`
  tests hold it.
- **The job's identity token goes only to the cloud's realm**: met.
  `Hosted::admits` refuses another origin before a token is asked.
- **A blob over 64 MiB is sent in parts**: met as written, on the stub at
  a part size of 8 bytes, and see point 1 above.
- **A part the registry refuses ends the upload**: met, but for one
  difference in words. The requirement says that any status but 202 is
  refused. The code answers a 5xx as unreadable, in the registry's
  words. No part and no `PUT` follows either way. The spec should say so.
- **Parts pass against real registries**: the test
  `a_file_over_64_mib_is_put_in_parts_to_each_registry` is there. It is
  in the tools layer, so it was read here and not run.

### host-bindings

- **A job's hosted registry is signed in to as the job**: met.
  `a_jobs_hosted_registry_signs_in_as_the_job` holds the publish and the
  record's store, and `a_jobs_outside_registry_signs_in_nowhere` the
  outside registry.

### registry-credential-helper

- The answers in a job, outside one, for a token that cannot be had, and
  for each other verb: met. The nine `registry::helper::tests::` hold
  each scenario.
- **The helper ships beside timber**: read in `Cargo.toml`, `dist.sh` and
  `flake.nix`. The flake was not built here.

### releases

- **Each archive is built on its own system**: `dist.sh` holds each
  binary to its revision line and to what it links, names the one that
  fails, and packs the two alone. The archives are built on the pool, and
  none was built here.

### ci-job-sync

- **A job's publish to the hosted registry is proven on staging, by
  hand**, and **The hosted check refuses to run without its settings**:
  the test, its task and its tag are there, and no gate task runs it.
  `Proof::new` reads the settings before anything reaches GitHub. It
  typechecks, and was not run here.

## What was not run here

The tools layer, the archives, the flake's package, and the live check
`cli:sign-in-hosted-registry`, which waits on a version of timber's
action that carries this change.
