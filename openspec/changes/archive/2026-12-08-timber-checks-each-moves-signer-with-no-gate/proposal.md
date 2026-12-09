# Proposal

## Why

timber signs each move of a channel with one signer, the gate, which
judges each offered version, attaches an acceptance claim and moves
each channel that follows each publish, so each setup needs one host
that is always up and holds the gate's key. The decision
`a-channel-move-is-signed-by-whoever-makes-it` drops the gate: a
person's passkey signs a move that they ask for, main's CI job signs a
move that the policy makes, and each apply checks the move before it
deploys. Any host may offer, an offer moves no channel, and a build
anywhere but main's workflow never moves one (`offering-is-never-trusting`).

Sources: `a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`
and `offering-is-never-trusting@54abecb2a71c`, with the versions of
2026-12-07 that rest on them:
`only-the-gate-accepts-or-promotes@86cfe5e04b04`,
`the-asker-of-a-promotion-is-a-signer-the-gate-verified@a213b8a89617`,
`the-ledger-is-a-signed-chain-held-behind-a-seam@4144c9849fa5`,
`a-channel-is-its-component-and-its-name@632dc3523d0a`,
`a-channels-line-narrows-who-asks-and-never-widens-who-signs@9178e78270de`,
`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause@4b123d64ae75`,
`an-after-channel-moves-only-to-what-every-environment-last-reported@d3d5d368eaa6`,
`publish-offers-only-what-the-verdicts-name-and-moves-nothing@54e4b403873b`,
`the-core-starts-nothing-after-an-offer-or-a-landing@1702268261f4`,
`the-policy-names-the-artifacts-each-claim-is-asked-of@16dcb406d0ae`,
`timber-signs-under-the-public-catalogue-of-claim-kinds@5acc700ad2ba`,
`verify-answers-a-claim-signed-under-timbers-old-type@281c2c88971a`
and `a-registry-lifecycle-rule-never-expires-an-accepted-versions-attestations@63ebadd08ab1`.

## What Changes

- **BREAKING: no gate.** No act accepts a version, and timber signs no
  acceptance claim. Each check of a move works out from the version's
  claims whether it carries every claim the policy requires: the claims
  each version requires, which `[acceptance]` lists, then the channel's
  own. A version that carries them all is accepted, and no claim says so.
- **BREAKING: a publish moves nothing.** `timber publish` offers and
  tells no gate; its answer carries no `gate` member. On a laptop with
  nothing written, a publish moves no channel.
- **The policy's move is `timber follow`.** Main's CI job runs it as a
  step of its own after its publish: given a version, it moves each
  channel of the version's component that follows each publish; given
  none, it moves each channel an `after` makes to the index its
  environments last reported. Each move is signed by the host's signer,
  which the channel's policy names among its promoters, and its claim
  names its asker's kind, `ci`, and its cause, the publish or the
  reports.
- **A person's move is `timber promote`.** Its claim names its asker's
  kind, `person`. Its signer is one of the channel's approvers, or,
  where the channel names none, a signer `[signers]` lets claim a
  promotion. Nothing countersigns it.
- **Each apply checks the move.** Before it hands the target anything,
  apply checks the head of the environment's channel: its signer is one
  the channel's policy names for its kind of move, it moves from the
  version its predecessor moved to, and the version carries each claim
  each version requires and each the channel requires. A move it cannot
  count refuses the apply, naming why. An apply moves no channel.
- **BREAKING: the host's bindings name no gate.** `[gate]` goes from the
  bindings file and the flake module; a file that writes it is
  unreadable naming it.
- **BREAKING: the policy file names no acceptance.** `acceptance` in a
  signer's `kinds` or in a `require` is unreadable naming its table. The
  admission of a file's one publisher as its gate, and the refusal of
  several publishers and no gate, go. The given channels' promoters, and
  a channel's approvers where it names none, are the signers `[signers]`
  lets claim a promotion.
- **A given layout admits what a counted move reached.** The given
  policy for a layout requires a promotion by the signers the file lets
  claim one, in place of the gate's acceptance.
- **A move brings a chain the store lacks.** The walk of a channel's
  attached claims before its first append, which the gate made, is made
  by whichever move appends first, each attached claim counted through
  the signer its kind of move names.
- **An old acceptance counts for no check.** An acceptance a store still
  holds stays attached and readable as made; `verify` names it and counts
  it for no check.
- **Rules proposed to Boom.** The claims that still name the gate get new
  versions or are superseded, and the decisions this change makes are
  proposed as claims.

Out of scope, each waiting on a later change:

- Main's CI job's own workflow identity as a signer, and the check of the
  forge's signed build record that the version was built on main:
  `mains-ci-job-signs-moves-by-its-workflow-identity`, the next unit of
  this bolt. Until it lands, a key the policy names stands for main's CI
  job.
- A member's passkey-signed yes as the move itself, verified under the
  account's Boomdrive root: `a-members-passkey-yes-is-the-channels-move`,
  the unit after it. Until it lands, a key the policy names stands for
  the person.
- What runs each environment's apply, `ci`, a kind or a schedule:
  `each-environments-policy-names-what-runs-its-apply`, on the bolt
  `timber-meets-each-system-through-an-adapter`.
- What starts main's CI job for a move on reports, the cloud's workflow
  dispatch or the repository's schedule: boomdrive-cloud's units, and
  timber's GitHub Action, `boomdrivedev/timber-action`.
- A refusal as a signal to millpond
  (`a-version-timbers-gate-refuses-is-a-signal-to-millpond`): millpond's.

## Capabilities

### New Capabilities

- `move-checks`: the one judgment each check of a move makes: the
  version resolved and judged under the claims each version requires and
  the channel's own, artifact by artifact; the move's signer for its kind
  of move; and the version it moves from.
- `policy-moves`: `timber follow`, the move that the policy makes, in
  main's CI job: each channel that follows each publish, on a publish,
  and each channel an `after` makes, on its environments' reports.

### Modified Capabilities

- `acceptance`: retired; each requirement goes to `move-checks` or
  `policy-moves`, or goes with the gate.
- `after-channels`: retired; each requirement goes to `policy-moves`, or
  goes with the apply's telling of its gate.
- `promotion`: a promotion is a person's move, signed by an approver,
  naming its asker's kind; any move brings a chain the store lacks.
- `channel-movement`: who signs each kind of move of a given or made
  channel; the policy's move and the ledger learn a channel through the
  answer.
- `policy-file`: no acceptance kind; the given channels' promoters and
  the approvers where none are named; the given policy for a layout.
- `seam-contracts`: the promotion claim's body names its asker's kind and
  cause; the claims a channel answers; acceptance is read, never signed.
- `environment-apply`: apply checks the head's signer and starting
  version beside its claims.
- `host-bindings`: no `[gate]`; `timber follow`'s binding; a laptop's
  publish moves nothing.
- `host-bindings-module`: no `gate` option.
- `command-line`: `timber follow`; publish's answer names no gate;
  apply's answer moves no channel.
- `consumer-layouts`: the given admits a counted promotion.
- `attestation-verification`: an old acceptance counts for no check.
- `drive-store`: whichever move appends its `Promoted` event; the
  policy's move's refusals are of the act `promote`.
- `environment-reports`: the policy's move and apply read the newest
  report.
- `publishing`: a publish tells no gate.
- `channel-status`, `host-record`: a chain comes back at its next move.
- `conformance-suite`: the scenarios of the gate become those of the
  policy's move and of each check of a move.

## Impact

- `timber-seams`: `Claim` and `Promotion` (the asker's kind and the
  cause), `Required` (a channel's claims without acceptance), `Act`.
- `timber-core`: `gate.rs` goes; the judgment of a version and the checks
  of a move are one module that `follow`, `promote` and `apply` call;
  `after.rs` moves no channel from apply; `ledger.rs` signs as a person.
- `timber`: the `follow` command; publish and apply tell no gate; the
  bindings file and `Binding` lose `[gate]`; the policy file profile and
  its givens fragment; status and the policy command's rows.
- `timber-fakes` and `timber-conformance`: the gate's group becomes the
  policy's move's and the checks of a move's.
- `nix/`: the flake module's `gate` options.
- `site/`: the pages and diagrams that name the gate.
