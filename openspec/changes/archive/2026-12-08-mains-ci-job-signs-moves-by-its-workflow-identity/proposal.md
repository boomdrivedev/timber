# Proposal

## Why

A move that the policy makes is signed by main's CI job, and it counts
only where the forge's signed build record of the version names the
workflow on the repository's main branch
(`a-channel-move-is-signed-by-whoever-makes-it`). timber signs now only
with a host key or a key in a key service, so a key that someone keeps
stands for main's CI job, and no check can tell a move or a build made in
main's workflow from one made on a laptop with the same key. The job's
own workflow identity, which the forge issues for each run and which no
person keeps, is the signer the decision names, and the one that
`timber-runs-in-a-ci-job-by-its-own-action` has the job sign its report
with.

Sources: `a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`,
`timber-runs-in-a-ci-job-by-its-own-action@68ac7561fa5c` and
`offering-is-never-trusting@54abecb2a71c`.

## What Changes

- **A signer profile for a CI job's workflow identity (C.9).** In a
  GitHub Actions job, timber signs each claim and each move with a
  short-lived certificate that Sigstore's certificate authority issues
  for the job's ID token, logged in Sigstore's transparency log. Each
  signature takes the token, a key of its own and its certificate at
  that moment, and keeps none of them. The signature carries its
  certificate and the log's entry beside it.
- **A policy names a workflow identity as a signer.**
  `[signers.main] workflow = "https://github.com/<owner>/<repo>/.github/workflows/<file>@refs/heads/main"`
  lists the identity of one workflow on one ref. A signature counts
  through it only where its certificate names that identity, issued by
  GitHub Actions' token issuer.
- **Verify reaches no service.** A workflow identity's signature is
  verified under a trusted root that timber is given, Sigstore's
  public-good root as the pinned Sigstore crates carry it, or the root
  that the host's `[sigstore]` names: its certificate chain, its
  certificate's timestamp from the log, and its inclusion in the log
  (142, `a-bundle-is-verified-under-a-given-root-with-no-service`). The
  verifier answers the run the certificate names: the branch it ran on
  and the revision it ran at.
- **A move that the policy makes counts only when main's workflow made
  it and built the version.** A `ci` move counts only where its own
  signature was made in a run on the governed branch, and where each
  artifact of the version carries a provenance made by one of the
  channel's promoters in a run on that branch at the version's revision.
  A key's move and a version built on any other branch or host move no
  channel (`offering-is-never-trusting`).
- **A person's move is never main's CI job's.** A `person` move whose
  signature was made in a CI job's run is refused at every check
  (`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).
- **A move is told before it is appended.** `timber follow` and
  `timber promote` verify their own signed move through the list its
  kind names, with its run, before the ledger appends it, so a move that
  no apply would count is never appended.
- **The host binds the workflow identity.** `[signing]` names `signer`
  and `workflow = "github-actions"` for a CI job, and `[sigstore]`
  names another Sigstore instance by its trusted root and its signing
  configuration. Every host binds the new profile for verify. A host
  bound to a workflow identity promotes nothing. The flake module
  declares the new keys.
- **The suite and the register.** The signer group gains a scenario of
  a signature verified with no service reached, citing 142, which leaves
  the register. 143 waits on the passkey unit. The fake signer tells the
  run that a scripted identity signs in.
- **Rules proposed to Boom.** A new version of
  `a-signers-name-names-one-key-and-never-moves` for a workflow
  identity, and the decisions this change makes, as claims.

Out of scope, each waiting on a later change:

- A member's passkey-signed yes as a person's move, a policy naming the
  account's Boomdrive root as a signer (143), and whether a person's move
  of a channel bound to no other asks the version's build record:
  `a-members-passkey-yes-is-the-channels-move`, the next unit of this
  bolt. Until it lands, a key that the policy names stands for a person.
- timber's GitHub Action, `boomdrivedev/timber-action`, which writes
  `[signing] workflow` in the job that timber's setup writes, and the
  workflow dispatch that starts it: that repository's own units and
  boomdrive-cloud's.
- What runs each environment's apply:
  `each-environments-policy-names-what-runs-its-apply`, on the bolt
  `timber-meets-each-system-through-an-adapter`.
- The workflow identity of another forge's CI, such as GitLab's: a
  change of its own, which no plan holds yet. This change reads GitHub
  Actions' identities alone.

## Capabilities

### New Capabilities

- `workflow-identity-signer`: the signer seam bound to a CI job's
  workflow identity (C.9): signing through a Sigstore instance with the
  job's ID token, verifying under a given trusted root with no service,
  the run a signature was made in, and the listing form it reads.

### Modified Capabilities

- `seam-contracts`: a signature carries the material its profile
  verifies it by, and verify names the run a CI job's signature was made
  in.
- `move-checks`: a `ci` move made in a run on the governed branch, the
  version's build record, a `person` move made in no run, and a move
  told before it is appended.
- `policy-moves`: the policy's move signed by main's CI job's workflow
  identity, and told before it is appended.
- `environment-apply`: apply checks a `ci` head's run and the version's
  build record, and refuses a `person` head made in a run.
- `policy-file`: a signer listed by its workflow identity.
- `host-bindings`: `[signing] workflow`, `[sigstore]`, every host
  binding the new profile for verify, and promote refused on a workflow
  identity.
- `host-bindings-module`: the `signing.workflow` and `sigstore` options.
- `seam-fakes`: the fake signer tells the run of a scripted identity.
- `conformance-suite`: the signer group's offline scenario and run, and
  the checks' scenarios of a move's run and the build record.
- `clause-coverage`: 142 is cited, and 143 waits on the passkey unit.
- `tools-layer`: the workflow identity's check against Sigstore's
  public-good instance, in a GitHub Actions job dispatched by hand.

## Impact

- `timber-seams`: `Signature` gains `material`, `Made` gains `ran`, and
  new refusals for a move's run and the build record.
- `timber-core`: `check.rs` checks a move's run, the build record and a
  person's move made in no run; `follow`, `after` and `ledger` tell their
  own move before the append; `apply` checks the head's run and build
  record.
- `timber`: a new signer profile, `profiles/signer/workflow`, with
  sigstore-rust's `sigstore-sign`, `sigstore-verify` and
  `sigstore-trust-root` crates; the bindings' `[signing] workflow` and
  `[sigstore]`; promote's binding; its tests' stand-in Sigstore
  instance; the binary tier's `timber follow`.
- `timber-fakes` and `timber-conformance`: the fake signer's runs; the
  signer group's offline scenario; the checks', follow's, after's and
  apply's scenarios; the register.
- `nix/`: the module's new options.
- `.github/workflows/`: a job dispatched by hand that runs the live
  check with the job's own identity.
- `site/`: the signers' page and the self-hosting guide.
