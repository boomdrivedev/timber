This narrative explains timber's side of when an apply starts: the crate that holds the rule of when, what `timber apply` does with it on a host and in a CI job, and the events that it writes in timber's store. The narrative `when-an-installations-apply-starts` explains the rule itself and why it holds.

## The crate of the rule

`crates/timber-starts` holds timber's rule of when, and nothing else. It takes the events of timber's store for one installation, in the store's order, and the time. It answers nothing, with why, or a start, and it says which starts and begins count. It reads no file, no network and no clock, so the binary, the cloud and the page give it the same facts and get the same answer. (`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run`)

```rust
pub fn next(events: &[Event], now: Timestamp) -> Answer;
pub fn counts(events: &[Event], event: usize) -> bool;

pub enum Answer {
    Nothing(Why),   // runs its version, a run goes on, it waits, it was refused
    Start(Start),   // version, try, wait_until, replaces
}
```

timber's flake gives the crate as WebAssembly, the package `timber-starts-wasm`, by the one recipe that builds `timber-verify-wasm`. The crate's tests replay each case of the rule against both builds, so the module that the cloud and the page run answers as the binary does. (`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run`)

```console
$ nix build .#timber-starts-wasm
$ ls result
timber_starts.js  timber_starts_bg.wasm
```

## `timber apply` on a host

On a host, `timber apply <installation>` runs the rule before it changes anything, whatever the installation's binding. Where the rule makes a start, the command writes it. Where the drive has the cloud, it waits until the cloud takes the start, and goes on only where the start counts in the store's order. It records the run's begin the same way, applies only once the begin counts, and records the run's end with its answer. Where the rule makes no start, or a start does not count, the command says why and applies nothing. A scheduler runs the same command on its own clock, and a run that finds nothing to do ends at once. (`a-start-counts-only-where-timbers-rule-makes-it`, `one-apply-of-an-installation-runs-at-a-time`)

```mermaid
flowchart TB
  rule["the rule"] -->|nothing| why["say why, exit 0"]
  rule -->|start| write["write the start"]
  write -->|"does not count"| other["say whose start is out, exit 0"]
  write -->|counts| begin["write the run's begin"]
  begin -->|"does not count"| other
  begin -->|counts| apply["apply through the adapter"]
  apply --> finish["report, then the run's end, in one push"]
```

`--again` writes a start that carries the person's ask, over a refused or absent end. A host's apply ends its adapter's program one hour after its begin, on a clock that counts the host's sleep, and its end is then unreadable. (`a-refused-apply-starts-again-only-on-a-new-fact`, `one-apply-of-an-installation-runs-at-a-time`)

```console
$ timber apply production-eu
nothing: production-eu's 2.4.0 was refused at 14:02: lacks tests/passed. It waits for a move or an ask.
$ timber apply production-eu --again
start 2.4.0 on production-eu, try 1, on your ask, after its refusal at 14:02
applied 2.4.0 on production-eu; report signed beside sha256:9f2c…
```

## `timber apply` in a CI job

In a CI job, timber's action passes the dispatch's `start` input to `timber apply --start <id>`. The command writes no start. It records the run's begin under that start, and applies only once the begin counts. A job whose start ended, lapsed or was replaced finds that its begin does not count, and applies nothing. A job whose dispatch names no start applies nothing, and says that the cloud starts each apply. (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`)

```console
$ timber apply production --start 019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90
began production's start 019b2f1e…, 2.4.0, try 1
applied 2.4.0 on production; report signed beside sha256:9f2c…
```

## Every end is recorded

Each run records its end with timber's answer, whatever the answer is. An apply that cannot read a credential or reach its target answers unreadable, and its end names what it could not read. A refusal also records its refusal, and a converged apply its report, beside the end. A run that cannot reach its store records nothing, and its start lapses. So the store holds each failed deploy, and the rule and the page read it. (`an-apply-that-cannot-read-its-credential-changes-nothing`, `an-apply-that-could-not-read-is-tried-again-on-a-longer-wait`, `absent-refused-and-unreadable-are-three-answers`)

| timber's answer | Exit | The run's end | The start |
|---|---|---|---|
| converged | 0 | `converged`, with the version applied | ends |
| refused | 1 | `refused`, with the source's words | ends; waits for a new fact or an ask |
| unreadable | 3 | `unreadable`, with what it could not read | keeps its wait |
| absent | 4 | `absent`, with what the policy does not declare | ends; waits for a new fact or an ask |

## What timber writes in its store

timber writes three of the five events that join version 4 of its store. The cloud's object writes the lapse, and a member writes the ask. (`timber-records-each-apply-start-in-its-own-store`)

| Event | Fields | Permission |
|---|---|---|
| `v4.ApplyStarted` | the fields of `v2.ApplyStarted`, and `id`, `replaces`, `asked` | `timber.start` |
| `v4.ApplyBegan` | `repository`, `component`, `installation`, `start`, `at` | `timber.report` |
| `v4.ApplyEnded` | `repository`, `component`, `installation`, `start`, `answer`, `index`, `source`, `words`, `at` | `timber.report` |

A host writes each of the three, and a CI job writes a run's begin and end. timber reads the five into its table `starts`: each installation's newest start that counts, its run's begin and end, its lapse, and the asks after it. `timber status` shows that row beside the installation's report. (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`)

```console
$ timber status --installation production
production  runs 2.3.0 since 2026-12-17 09:12
  start 2.4.0  try 2  unreadable at 14:02: cannot read cloudflare-sites  next try 14:32
```
