## Why

An environment converges only when something runs `timber apply` for
it, and the policy file says nothing of what that is. The accepted
decision `an-apply-runs-wherever-the-operator-binds-it` settles it: each
environment's table names its binding, `runs`, in one of three forms,
the repository's CI, a kind that any host of the drive can take, or a
scheduler on its own clock, and names no workflow, token or host. The
cloud starts the first two from what the binding says, and an operator
reads what runs each environment beside its state. timber reads the
file, so timber reads the binding, and every reader takes timber's
answer.

## What Changes

- **An environment names what runs its apply.** The policy file profile
  reads `runs` on an environment's table: a table of exactly one key,
  `ci`, `kind` or `schedule`, whose value is a string.
  - `runs = { ci = "github-actions" }`: the repository's CI, which the
    cloud starts. `github-actions` is the one CI service the cloud
    starts, and any other is unreadable, saying that a CI service the
    cloud does not start is bound as a `schedule`.
  - `runs = { kind = "timber/apply" }`: a kind, which the cloud offers
    to any host of the drive that can take it. The kind's name is
    carried as written, since flume reads a kind's name.
  - `runs = { schedule = "dagu" }`: a scheduler, such as Dagu, cron or a
    systemd timer, which runs `timber apply` on its own clock. The
    scheduler's name is carried as written.
- **A binding names no workflow, token or host.** A `runs` that is no
  table, names no key or two, names a key but those three, or gives a
  value that is no string or is empty, makes the channels and the
  environments unreadable, naming the environment's table and the key.
- **An environment that writes no `runs` has no binding.** Nothing starts
  its apply, and it converges when someone runs `timber apply`.
- **The policy seam carries the binding.** The environments answer
  carries each environment's binding, or none, in its machine-readable
  form, so the cloud and every other reader take timber's reading of the
  file.
- **Status shows each environment's binding.** `timber status` names
  what runs each environment's apply on the environment's line, and its
  JSON carries it as `binding`.
- **Apply is the same whatever runs it.** `timber apply` reads no binding.
  Its checks, its report and its signer are the same for every binding
  and for none, and timber starts no CI job, offers no launch and runs
  no scheduler (`the-core-starts-nothing-after-an-offer-or-a-landing`).
- **The site** says what `runs` names and what each form does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: an environment's words take `runs`, read in one of the
  three forms, and the environments answer carries it; a `runs` outside
  its form is unreadable.
- `seam-contracts`: the policy's environments carry each environment's
  binding, or none.
- `environment-status`: status shows each environment's binding, and
  its JSON carries it.
- `environment-apply`: apply answers the same whatever binding the
  environment names, and starts nothing that a binding names.
- `conformance-suite`: the policy's group declares environments with
  bindings, and the apply group applies an environment bound to `ci` as
  one bound to nothing.

## Impact

- `crates/timber-seams/src/policy.rs`: the binding's type, and
  `DeclaredEnvironment` carries it.
- `crates/timber/src/profiles/policy/file/`: `runs` read and refused
  outside its form, with cases in `wrong/`.
- `crates/timber-core/src/status.rs` and
  `crates/timber/src/commands/status.rs`: each environment's binding in
  status's answer, its text and its JSON.
- `crates/timber-conformance/`: the policy's group and the apply group;
  `crates/timber/tests/end_to_end/policy_file.rs` writes the binding for
  the policy file's rig.
- `site/src/content/docs/guides/integrations/targets.mdx`: what runs an
  environment's apply.
- Boom: a decision for the binding's form as timber reads it.

## Out of scope

- The cloud's compare of each environment's channel with its last
  report, its start of the CI job by workflow dispatch and its offer of
  the kind's launch: boomdrive-cloud's change, which reads each
  environment's binding from timber's answer.
- The job that timber's setup writes, `.github/workflows/timber.yml`,
  and timber's GitHub Action, `boomdrivedev/timber-action`: the change
  for `timber-runs-in-a-ci-job-by-its-own-action`.
- The kind `timber/apply` that a host of the drive takes, and its
  launch: flume's and Boomdrive's change for
  `a-launch-is-offered-only-to-hosts-that-can-take-it`.
- An environment's adapter: the change
  `timber-meets-a-system-through-an-adapter-definition`.
- A `runs` that every environment must write. An environment with none
  stays readable, so a repository whose file predates `runs` stays
  readable (design D4).
