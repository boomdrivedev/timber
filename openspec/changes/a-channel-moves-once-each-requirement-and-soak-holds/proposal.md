# Proposal

## Why

A channel's policy lists what a version meets before the channel moves
to it: people's yes, a suite passed on an installation, a soak on an
installation, and a catalogued claim from a named signer
(`stable-moves-once-every-requirement-of-its-policy-holds@bb007d2658f0`),
(`main-lands-on-light-checks-and-stable-takes-the-heavy-testing@29da84185f79`).
A soak names an installation and a `soak_time`, and counts the versions
after it
(`a-soak-names-an-installation-and-a-duration-in-timber-and-weir@c2ed5f85839f`,
`a-soak-counts-the-versions-after-it@9e5381c9d3d0`). timber's policy
cannot say that a suite passed on `staging`, or that `staging` ran a
version for two days, and its policy's move runs only on a publish or
on an `after`'s reports, so a channel whose requirements come to hold
later never moves by itself. The cloud's version 4 of timber's store
carries a suite and a `soak_time`.

## What Changes

- A channel's `require` lists requirements of a closed set of kinds, in
  the gate's one `require`
  (`every-tools-policy-spells-a-gate-with-require-policy-and-approvers@cbc088199b9d`):
  - a claim of a kind from the signers it names, as today;
  - a suite passed on an installation: a `test` entry naming its
    `suite` and the `installation` it passed on, met by a test claim of
    that suite and installation that says it passed;
  - a soak: a `report` entry naming its `installation` and a
    `soak_time`, a whole number from 1 and `m`, `h` or `d`, which holds
    once the installation has run the version, or a later version, for
    the soak time with no failed apply and no move back since.
- An installation that names `after` may name `soak_time`, and then the
  channel it makes requires a soak of each installation it comes after
  in place of their reports; an installation that makes a channel may
  name `require`, its channel's own claims
  (`a-canary-waits-for-the-first-installations-smoke-check-and-soak@1b3a13c5fe48`).
- **BREAKING** A test naming an installation, or a soak, in `[acceptance]`,
  `[layout]` or `[upstream]`, or in an auto channel bound to no other,
  which takes each publish at once, is unreadable. A `report` entry
  that names no `soak_time` stays unreadable.
- Each check judges a suite and a soak as of the move's moment, so an
  apply's check of a move counts what counted when it was made.
- `timber follow` with no version also moves each auto channel bound to
  another: to the newest version its bound channel held after the one
  it is at, once every requirement holds, naming as its cause each claim
  that met one, the bound channel's promotion among them. An `after`'s
  channel that names `soak_time` moves to the newest version whose soak
  holds on each installation it comes after, and still follows them
  back at once.
- A channel whose requirement of an installation is wanting waits: its
  answer names the version and the requirement, nothing is recorded, and
  `timber follow` exits 0 for it.
- `timber policy` words each requirement in its kind's words, and
  `timber follow` prints each channel that waits.
- timber builds from a published set that holds version 4 of its store,
  and the drive store writes each policy as one `v4.Declared` event, each
  required claim tagged by its kind with only the fields its kind takes.
- The site's self-hosting guide documents the suite, the soak and an
  installation's `soak_time` and `require`.

Out of scope:

- A number of approvals, and an approval as a claim of its own on the
  version (`a-manual-gate-asks-for-a-number-of-approvals-one-unless-set`).
  A person's yes stays the move, judged against every other requirement
  first. It waits on the bolt `a-channel-moves-on-its-approvers-signed-yes`.
- A command that signs a test claim. The suite's runner attaches it
  beside the version's index; staging's suites wait on boomdrive-cloud's
  bolt `staging-runs-suites-against-its-test-drives`. A test in in-toto's
  Test Result form waits on the change that moves timber's claims to the
  catalogued kinds (`timbers-claims-move-to-the-catalogued-kinds`),
  which no change plans yet; until then timber reads a test in its own
  form.
- The cloud's row that times each soak and starts the repository's timber
  job when it is due
  (`the-cloud-starts-the-timber-job-when-a-channels-soak-is-due`), a
  change of boomdrive-cloud that reads `v4.Declared`; and a scheduled
  `timber follow` in `boomdrivedev/timber-action`, that repository's
  change.
- The card that lists each requirement met or waiting, which waits on
  boomdrive-cloud's bolt `a-channels-card-shows-what-its-move-waits-on`;
  and a channel's waits in `timber status`, which no change plans yet.
- Version 4's other events, its signed policy, its offer and its refusal,
  which timber's change of an approver change that waits writes. This
  change writes `v4.Declared` alone.
- weir's soak in a rule's `when` and the policy library's `soak_time`,
  each its own repository's change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: a `require` entry names a test's suite and installation,
  or a soak's installation and soak time; where each may be written; an
  installation's `soak_time` and `require`; the form of a soak time.
- `channel-movement`: a made channel requires its installation's claims,
  and an `after`'s channel the soak of each installation it comes after
  where its installation names `soak_time`.
- `move-checks`: each check judges a suite and a soak as of the move's
  moment; a test counts only passed; a move on requirements names each
  claim as its cause.
- `policy-moves`: `timber follow` with no version moves each auto channel
  bound to another once every requirement holds, and an `after`'s channel
  on its installations' soaks; a channel whose requirement of an
  installation is wanting waits.
- `seam-contracts`: a required claim carries its suite and its soak time;
  a cause names the requirements' claims; a wait names its requirement.
- `drive-store`: each policy is a `v4.Declared` event, each required claim
  tagged by its kind.
- `conformance-suite`: the policy's, the checks' and the policy's move's
  groups hold the suite, the soak and the move on requirements.
- `command-line`: `timber policy` words each requirement; `timber follow`
  prints a channel that waits and exits 0 for it.

## Impact

- `devenv.yaml` and `devenv.lock`: the pin of `boomdrivedev/schemas` moves
  to a commit whose `stores/timber` marks version 4 stable; the drive's
  generated events gain version 4's.
- `crates/timber-seams`: `RequiredClaim`'s suite and soak time, the
  `SoakTime` type, the cause of a move on requirements, the wait's answer,
  and the generators.
- `crates/timber/src/profiles/policy/file`: the `require` entry's and the
  installation's keys, their checks, the wrong files and their snapshots,
  the module's documentation.
- `crates/timber-core`: `check.rs` judges a suite and a soak as of a
  moment; `follow.rs` and `after.rs` move and answer a channel that
  waits; a soak's reading of reports and refusals; `jiff` for a report's
  convergence time.
- `crates/timber/src/profiles/drive_store/drive`: `v4.Declared` written,
  read and materialized.
- `crates/timber-fakes`, `crates/timber-conformance` and
  `crates/timber-core/tests/core`: the fakes' tests and reports, and the
  groups and tests of the suite, the soak and the move on requirements.
- `crates/timber/src/commands`: `policy.rs`, `follow.rs` and the words of
  a cause and a wait.
- The site's self-hosting guide.
- Boom: a decision of this change's design, proposed for the person to
  accept.
- No repository of the family writes a test naming an installation or a
  soak today, so none reads unreadable.
