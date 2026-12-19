# Verify

The verify stage's report on
`change/timbers-registry-publish-is-proven-against-the-clouds-sign-in`
at `de8d5398a`, against the bolt
`bolt/timber-publishes-to-the-registry-sign-in-names` at `a70a7fa`,
which the head holds.

## The checks

`sluice exec bolt/timber-publishes-to-the-registry-sign-in-names`, run
once, with no command, outside the devenv shell: **passed**, 21 tasks
(3 replayed), in 3m 12s. It ran the checks that the head's changes since
`a70a7fa` affect:

- `root:commits`, `root:format`, `root:lint-actionlint`,
  `root:lint-biome`, `root:lint-cargo-deny`, `root:lint-shellcheck`
- `cli:lint`, `cli:typecheck`, `cli:schema-generated`
- `core:lint`, `core:typecheck`, `verify:lint`, `verify:typecheck`,
  `seams:lint`, `seams:typecheck`, `fakes:lint`, `fakes:typecheck`,
  `conformance:lint`, `conformance:typecheck`
- `nix:lint`, `nix:typecheck`

## OpenSpec

- `openspec instructions apply --change timbers-registry-publish-is-proven-against-the-clouds-sign-in --json`:
  state `all_done`, tasks 1.1 to 1.4 and 2.1 to 2.3 each done.
- `openspec validate timbers-registry-publish-is-proven-against-the-clouds-sign-in --strict`:
  the change is valid.
- Each MODIFIED requirement keeps every scenario of the requirement in
  `openspec/specs/`, and adds its own: `ci-job-sync` adds "The cloud's
  own registry", and `host-bindings` adds "A registry in version 1's
  form".

## The requirements and the work

### ci-job-sync

- **Each trade asks a new identity token for the cloud's address.**
  `TRADE` is `/ci/v2/sync-token` (`job.rs`). The unit test
  `a_trade_given_sends_the_jobs_identity_token_for_the_clouds_origin`
  asserts the literal path, the audience, the bearer and the body. The
  end-to-end test `ci_job` asserts the stand-in cloud took
  `POST /ci/v2/sync-token` with `{ "store": "timber_d1" }`. "Two trades"
  is unchanged.
- **A job's trade names its drive's registry.** `JobRegistry::Named`
  holds `SignedIn { name, path, hosted }`, read with
  `deny_unknown_fields`, and named only where `Registry::new` takes
  `root()`, `<name>/<path>`. The scenarios map to the tests:
  - "A registry named": `ghcr.io/acme-inc` and `shop`, not hosted, root
    `ghcr.io/acme-inc/shop`.
  - "An account that names none": `null` is `None`.
  - "A cloud that names nothing": no key is `Unnamed(None)`.
  - "A registry of no form": a string, an object that lacks `hosted`,
    one with a field more, `hosted` as a string, and a `name` of
    `https://ghcr.io`. Each is `Unnamed(Some(<its JSON text>))`.
  - "The cloud's own registry": `the_clouds_own_registry_is_kept_hosted`.

  No reading fails the trade: `of` answers a `JobRegistry` for every
  value.
- **A job's publish to its sign-in's registry is proven on staging, by
  hand.** `live/sign_in_registry.rs` does design decision 4's steps 1
  to 7:
  - Before it pushes, it reads `TIMBER_DRIVE`, refuses a branch that
    holds the policy, the workflow or its own file, and commits the empty
    policy, `proof/<nonce>` under `fix(proof): <nonce>`, and the written
    workflow with `TIMBER_CLOUD` and the `registry` input.
  - After the push, it finds the run by its head commit and reads the
    publish's answer from `gh run view --log`. It requires
    `published: "version"`, the store `registry <TIMBER_TOOLS_SIGN_IN_REGISTRY>`
    and an index. Otherwise it fails naming both registries, with the
    run printed first. It requires the run to conclude success, and reads
    the index through the registry profile with a Docker configuration
    of its own.
  - `Drop` pushes a commit that removes the three files.

  The task `cli:sign-in-registry` is tagged `check-sign-in-registry`
  alone, uncached, so no gate runs it. Unit tests hold the log's
  reading and the workflow's two lines.
- **The sign-in check refuses to run without its settings.**
  `settings` reads the three settings before anything reaches GitHub and
  names each that is missing, empty or of no form. The test
  `each_missing_setting_is_named` holds this. `drive` fails naming the
  repository and `TIMBER_DRIVE` before the clone, and so before any
  push.

### host-bindings

- **An account's drive in a job is bound to its sign-in's registry.**
  `signed_in_registry` binds `Named(signed)` as
  `[store] registry = signed.root()`, whatever `hosted` says. The
  binding tests use `acme_shop()`, which is `localhost:5000/acme` and
  `shop`, and keep their assertions of `registry localhost:5000/acme/shop`
  for publish and for a job's `TIMBER_REGISTRY`, and of `unbound` for
  promote. Push's test still reaches the store in binding.
- **A job whose cloud names no registry binds none.**
  `Unnamed(Some(value))` is unreadable, naming the cloud's origin, the
  value, and the form that `/ci/v2/sync-token` answers. The test
  `a_job_whose_cloud_names_a_registry_in_version_1s_form_is_unreadable_naming_it`
  asserts the origin, `d1`, the value and the words, and that nothing is
  bound. "A cloud before the registry" is unchanged.

### The site

`ledgers.mdx` names `/ci/v2/sync-token`. `stores.mdx` names the
answer's `name`, `path` and `hosted`, says a job binds `<name>/<path>`,
such as `ghcr.io/acme-inc/shop`, whatever `hosted` says, and says that
an answer in another form is unreadable, naming the cloud.

## What was not run here

The live check `cli:sign-in-registry` against staging. The proposal puts
it out of scope. Ops run it once timber's action at a version carries
this change, as the tasks' workflow follow-up says.

## Verdict

The checks pass and the work meets each requirement and scenario. The
change is archived.
