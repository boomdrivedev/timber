This narrative explains the cloud's side of when an apply starts: the drive's TimberStore object runs timber's rule of when, writes the cloud's starts, checks a host's, and starts each CI job and each kind's launch. It also explains what Operation and the inbox show of each start. The narrative `when-an-installations-apply-starts` explains the rule and why it holds.

## The TimberStore object runs timber's rule

The drive's TimberStore object holds timber's store, so it sees each event of timber's as it takes it. It runs timber's crate `timber-starts`, built as WebAssembly, for each installation that an event can change, and again at its alarm. Where the rule makes a start for an installation that the cloud runs, the object writes the start by its own method. Where a host pushes a start, the object takes it only where the rule makes the same start, and refuses it with the rule's words otherwise. (`timbers-rule-of-when-is-one-crate-that-the-binary-and-the-timber-store-object-run`, `timbers-store-takes-a-start-only-where-timbers-rule-makes-it`)

```mermaid
flowchart LR
  push["an event taken: policy, move, report, begin, end, ask"] --> obj["TimberStore object"]
  alarm["the alarm at the next wait's end"] --> obj
  obj -->|"each installation it can change"| rule["timber-starts module"]
  rule -->|start| write["write the start"]
  write -->|"ci"| wf["apply-dispatch Workflow"]
  write -->|"kind"| broker["broker: offer the launch"]
  rule -->|nothing| alarm2["set the alarm"]
```

The cloud runs the rule for each installation bound to `ci` or to a kind. A start that names the cloud as its maker comes only from the object's method, and the object refuses a client's push of one (`an-event-a-method-writes-comes-from-no-client-push`). The object keeps no copy of timber's facts beside the store, and no other object of the cloud reads timber's store to start an apply. The Planning object keeps no start, and the broker starts no apply. (`an-object-keeps-no-log-beside-its-store`, `each-drive-has-one-broker-that-hands-its-work-to-its-machines`)

## The pin of timber's module

The control-plane Worker carries the module that timber's flake builds. boomdrive-cloud pins timber's flake by a revision, as it pins Boom's for Boom's judge. So the rule in the cloud changes only when the cloud moves its pin, and on a drive with the cloud the object's revision of the rule decides each start.

```yaml
# devenv.yaml
inputs:
  timber:
    url: github:boomdrivedev/timber/<revision>
```

```console
$ devenv shell -- moon run store-tables:timber
copied timber-starts-wasm into packages/store-tables/timber/
```

## A CI job and a kind's launch

For an installation bound to `ci`, the object starts the apply-dispatch Workflow for the start. The Workflow starts the repository's `timber.yml` job through the Boomdrive App, and names the start in the job's `start` input. A Workflow that GitHub refuses ends with its line, and the start lapses at its wait's end. For an installation bound to a kind, the object asks the broker to offer the kind's launch, and the run begins when a host takes it. (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`, `an-apply-runs-wherever-the-operator-binds-it`)

```json
{ "ref": "main",
  "inputs": { "drive": "7c9e6679-…", "component": "site", "environment": "production",
              "start": "019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90" } }
```

The object dispatches no start of an installation while a run of it goes on, so the job's concurrency group seldom holds a second job. Each step of the path delivers at least once, and a repeat finds its start begun or ended and does nothing. (`one-apply-of-an-installation-runs-at-a-time`)

## What Operation and the inbox show

Operation reads each installation's newest start and its run's end from the page's copy of timber's store. Where an installation does not run its channel's version, its row says why: a start that is out with its try, an unreadable end with its next try, or a refused end that waits for a member. A refused or absent end raises a card in the drive's inbox with two answers, try again or leave it. An unreadable end raises a card with the next try, and one answer, try now. (`operation-says-why-an-installation-does-not-run-its-channels-version`)

![Operation, the inbox and a host's terminal: an installation that could not apply, one that was refused, and an apply refused while another runs](what-a-member-sees.svg)

A member's answer is an ask, an event of timber's store that names the member and the ended start. The page commits it, and the object takes it only from the member whom it names, where the member's role carries `boomdrive.rail.answer`. The rule reads the ask as a new fact and starts the installation at try 1. Leave it records nothing, and the card closes. (`a-refused-apply-starts-again-only-on-a-new-fact`, `an-event-that-names-its-maker-is-pushed-by-its-maker`)
