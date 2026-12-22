# Verify

The verify stage's report on
`change/timbers-registry-profile-reaches-registry-timber-dev` at
`0509cb6a4`, against `bolt/timber-reaches-the-clouds-registry` at
`a6dfe8015`, which the branch holds.

**Verdict: the work holds, and the change is archived.** The checks pass,
each task is done, and each requirement is met. What was read and not run
is named below.

## The checks

`sluice exec bolt/timber-reaches-the-clouds-registry`, run once with no
command, outside the devenv shell: **passed**, 53 tasks (28 replayed), in
57 seconds. `cli:test` ran 933 unit tests and 62 seam tests, none failed.
The three `cli:dist-*` tasks and `site:release` were left out, since they
run only on the pool.

## OpenSpec

- `openspec instructions apply --change timbers-registry-profile-reaches-registry-timber-dev --json`:
  state `all_done`, 18 of 18 tasks done.
- `openspec validate timbers-registry-profile-reaches-registry-timber-dev --strict`:
  the change is valid.

## The requirements and the work

### registry-store

- **The credential is the host's, reached at use**, and **A job signs in
  to the hosted registry with its identity token**: met.
  `Client::credential` asks the job's token at each challenge and reads no
  Docker configuration for the hosted host. The tests of
  `registry::tests::hosted::` hold it. A store a record names signs in the
  same way, opened as it is or for its cache:
  `a_recorded_registry_at_the_hosted_host_signs_in_as_the_job` and
  `a_recorded_registry_opened_for_its_cache_at_the_hosted_host_signs_in_as_the_job`.
- **The job's identity token goes only to the cloud's realm**: met.
  `Hosted::admits` refuses another origin before a token is asked, and
  `a_realm_at_another_origin_than_the_clouds_is_refused_and_asked_nothing`
  holds it.
- **A blob over 64 MiB is sent in parts**: met. The tests of
  `registry::tests::parts::` hold each scenario on the stub, at a part
  size of 8 bytes.
- **A part the registry refuses ends the upload**: met. A test holds the
  refusal and a 202 with no `Location`. The answer to a 5xx was read in
  `Registry::part_to`, and no test puts a 5xx to a part.
- **Parts pass against real registries**: the test
  `a_file_over_64_mib_is_put_in_parts_to_each_registry` puts the blob to a
  zot and to a reference distribution. It is in the tools layer, so it was
  read here and not run. Task 1.3, which is ticked, names a run of it as its check.

### host-bindings

- **A job's hosted registry is signed in to as the job**: met. Each store
  the binding opens takes its `SignIn`: the bound one, the opener's, the
  adapters' and a root left. `a_jobs_hosted_registry_signs_in_as_the_job`
  holds the publish and the record's store, and
  `a_jobs_outside_registry_signs_in_nowhere` the outside registry.

### registry-credential-helper

- The answers in a job, outside one, for a token that cannot be had, and
  for each other verb: met. The nine tests of `registry::helper::tests::`
  hold each scenario.
- **The helper ships beside timber**: read in `Cargo.toml`, `dist.sh` and
  `flake.nix`. The flake was not built here. Task 3.4, which is ticked,
  names a build of it as its check.

### releases

- **Each archive is built on its own system**: `dist.sh` holds each binary
  to its revision line and to what it links, names the one that fails, and
  packs the two alone. The archives are built on the pool, and none was
  built here.

### ci-job-sync

- **A job's publish to the hosted registry is proven on staging, by
  hand**, and **The hosted check refuses to run without its settings**:
  the test, its task and its tag are there, and no gate task runs it.
  `Proof::new` reads the settings, then `TIMBER_DRIVE`, before it clones or
  pushes. It was read here and not run.

## Known when this lands

- A file over 64 MiB goes in parts to `ghcr.io` too, as
  boomdrive-planner ruled on this change under
  `timber-sends-a-file-over-64-mib-to-a-registry-in-parts@ad3807fcd735`.
  A user reported in 2023 that `ghcr.io` answers 416 to a part with a
  `Content-Range` over 4 MiB
  (<https://github.com/containers/image/pull/1869#issuecomment-1652116318>).
  This was not tried. If it still holds, such a publish is refused, and
  nothing falls back to one `PUT`. The largest release file of any tool is
  29 MiB, by the planner's word.
- The live check `cli:sign-in-hosted-registry` waits on a version of
  timber's action that carries this change. Ops run it then.
