This narrative explains the cloud's side of when an apply starts. The drive's TimberStore object runs timber's rule of when, writes the cloud's starts and each lapse, and starts each CI job and each kind's launch. Operation and the inbox say why an installation does not run its channel's version. The narrative `when-an-installations-apply-starts` explains the rule and why it holds.

## The TimberStore object runs timber's rule

The drive's TimberStore object holds timber's store and orders it, so it sees each event of timber's as it takes it. It runs timber's crate `timber-starts`, built as WebAssembly, once for each push that it takes, over each installation that the push can change, and again at its alarm. Where the rule makes a start for an installation that the cloud runs, the object writes the start. A host's start and the person's ask that it carries reach the object in one push, so the object's own run of the rule finds the host's start out and makes none. (`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run`, `a-start-counts-only-where-timbers-rule-makes-it`)

```mermaid
flowchart LR
  push["a push taken"] --> obj["TimberStore object"]
  alarm["its alarm"] --> obj
  obj -->|"each installation it can change"| rule["timber-starts module"]
  rule -->|start| write["write the start"]
  rule -->|"a wait or an hour passed"| lapse["write the lapse"]
  write -->|ci| wf["apply-dispatch Workflow"]
  write -->|kind| broker["broker: offer the launch"]
  lapse -->|kind| end["broker: end the offer"]
```

The cloud runs the rule for each installation bound to `ci` or to a kind. The object takes each start that a host pushes and refuses none for the rule's sake, and the rule, over the store's order, decides which start counts. The object writes each lapse by its own clock, under a permission that it alone holds, so no host's or job's time decides one. It keeps no copy of timber's facts beside the store, and no other object of the cloud reads timber's store to start an apply. The Planning object keeps no start, and the broker starts no apply. (`one-apply-of-an-installation-runs-at-a-time`, `an-object-keeps-no-log-beside-its-store`, `each-drive-has-one-broker-that-hands-its-work-to-its-machines`)

## The pin of timber's module

The control-plane Worker and the page carry the module that timber's flake builds. boomdrive-cloud pins timber's flake by a revision, as it pins Boom's for Boom's judge. So the rule in the cloud changes only when the cloud moves its pin, and on a drive with the cloud the object's revision of the rule decides each start. (`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run`)

```yaml
# devenv.yaml
inputs:
  timber:
    url: github:boomdrivedev/timber/<revision>
```

## A CI job and a kind's launch

For an installation bound to `ci`, the object starts the apply-dispatch Workflow for the start. The Workflow starts the repository's `timber.yml` job through the Boomdrive App, and names the start in the job's `start` input. A Workflow that GitHub refuses ends with its line, and the start lapses at its wait's end. For an installation bound to a kind, the object asks the broker to offer the kind's launch, naming the start, and the run begins when a host takes it. A lapse or a move ends that offer. (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`, `an-apply-runs-wherever-the-operator-binds-it`)

```json
{ "ref": "main",
  "inputs": { "drive": "7c9e6679-7425-40de-944b-e07fc1f90ae7", "component": "site",
              "environment": "production", "start": "019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90" } }
```

The object dispatches no start of an installation while a run of it holds a start, so the job's concurrency group seldom holds a second job. Each step of the path delivers at least once, and a second job of one start finds that its begin does not count, and applies nothing. (`one-apply-of-an-installation-runs-at-a-time`)

## What Operation and the inbox show

Operation runs the same module over the page's copy of timber's store. Where an installation does not run its channel's version, its row says why: a start that is out with its try, an unreadable end with its next try, or a refused end that waits for a member. A refused or absent end raises a card in the drive's inbox with two answers, try again or leave it. An unreadable end raises a card with the next try, and one answer, try now. (`operation-says-why-an-installation-does-not-run-its-channels-version`)

![Operation, the inbox and a host's terminal: an installation that could not apply, one that was refused, and an apply that waits for another](what-a-member-sees.svg)

A member's answer is an ask, an event of timber's store that names the member and the ended start, under `boomdrive.rail.answer`. The object takes it only from the member whom it names. The rule reads the ask as a new fact and starts the installation at try 1. Leave it records nothing, and the card closes. (`a-refused-apply-starts-again-only-on-a-new-fact`, `an-event-that-names-its-maker-is-pushed-by-its-maker`)
