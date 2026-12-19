This narrative explains timber's side of when an apply starts: the crate that holds the rule of when, what `timber apply` does with it on a host and in a CI job, and the events that it writes in timber's store. The narrative `when-an-installations-apply-starts` explains the rule itself and why it holds.

## The crate of the rule

`crates/timber-starts` holds timber's rule of when, and nothing else. It takes the events of timber's store for one installation, in the store's order, and the time. It answers nothing, with why, or a start. It reads no file, no network and no clock, so the binary and the cloud give it the same facts and get the same answer. (`timbers-rule-of-when-is-one-crate-that-the-binary-and-the-timber-store-object-run`)

```rust
pub fn next(events: &[Event], now: Timestamp) -> Answer;

pub enum Answer {
    Nothing(Why),   // runs its version, a run goes on, it waits, it was refused
    Start(Start),   // version, try, wait_until, replaces
}
```

timber's flake gives the crate as WebAssembly, the package `timber-starts-wasm`, by the one recipe that builds `timber-verify-wasm`. The crate's tests replay each case of the rule against both builds, so the module that the cloud runs answers as the binary does.

```console
$ nix build .#timber-starts-wasm
$ ls result
timber_starts.js  timber_starts_bg.wasm
```

## `timber apply` on a host

On a host, `timber apply <installation>` runs the rule before it changes anything. Where the rule makes a start, the command writes it, and waits until the cloud's object takes it where the drive has the cloud. It then records the run's begin, applies, and records the run's end with its answer. Where the rule makes no start, the command says why and applies nothing. A scheduler runs the same command on its own clock, and a run that finds nothing to do ends at once. (`timbers-store-takes-a-start-only-where-timbers-rule-makes-it`, `one-apply-of-an-installation-runs-at-a-time`)

```mermaid
flowchart TB
  rule["timber-starts: next"] -->|nothing| why["say why, exit 0"]
  rule -->|start| write["write the start"]
  write -->|"refused by the store"| other["say whose start is out, exit 1"]
  write -->|taken| begin["record the run's begin"]
  begin --> apply["apply through the adapter"]
  apply --> finish["record the run's end, the report or the refusal"]
```

`--again` records an ask to try again over a refused or absent end, naming no member, and then runs the rule. A run holds its start for one hour at most, so a host's apply ends its adapter's program at that hour, and its end is unreadable. (`a-refused-apply-starts-again-only-on-a-new-fact`)

```console
$ timber apply github
nothing: github's 2.4.0 was refused at 14:02: lacks tests/passed. It waits for a move or an ask.
$ timber apply github --again
asked: try github's 2.4.0 again, after its refusal at 14:02
start 2.4.0 on github, try 1, by the command line
applied 2.4.0 on github; report signed beside sha256:9f2c…
```

## `timber apply` in a CI job

In a CI job, timber's action passes the dispatch's `start` input to `timber apply --start <id>`. The command writes no start. It checks that its start is the installation's newest and still out, records the run's begin, applies, and records the run's end. A run whose start ended or was replaced applies nothing. (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`)

```console
$ timber apply production --start 019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90
began production's start 019b2f1e…, 2.4.0, try 1
applied 2.4.0 on production; report signed beside sha256:9f2c…
```

## Every end is recorded

Each run records its end with timber's answer, whatever the answer is. An apply that cannot read a credential, reach its target or reach its store answers unreadable, and its end names what it could not read. A refusal also records its refusal, and a converged apply its report, beside the end. So the store holds each failed deploy, and the rule and the page read it. (`an-apply-that-cannot-read-its-credential-changes-nothing`, `an-apply-that-could-not-read-is-tried-again-on-a-longer-wait`)

| timber's answer | Exit | The run's end | The start |
|---|---|---|---|
| converged | 0 | `converged`, with the index applied | ends |
| refused | 1 | `refused`, with the source's words | ends; waits for a new fact or an ask |
| unreadable | 3 | `unreadable`, with what it could not read | keeps its wait |
| absent | 4 | `absent`, with what the policy does not declare | ends; waits for a new fact or an ask |

## What timber writes in its store

timber writes four events of version 5 of its store. A host writes each of them. A CI job writes a run's begin and end, under the permission of a report. (`timber-records-each-apply-start-in-its-own-store`)

| Event | Fields | Permission |
|---|---|---|
| `v5.ApplyStarted` | the fields of `v2.ApplyStarted`, and `id`, `replaces` | `timber.start` |
| `v5.ApplyBegan` | `repository`, `component`, `installation`, `start`, `at` | `timber.report` |
| `v5.ApplyEnded` | `repository`, `component`, `installation`, `start`, `answer`, `index`, `source`, `words`, `at` | `timber.report` |
| `v5.ApplyAsked` | `id`, `repository`, `component`, `installation`, `start`, `by`, `at` | `boomdrive.read` |

timber reads these events into its table `starts`: each installation's newest start, its run's begin and end, and the asks after it. `timber status` shows that row beside the installation's report.

```console
$ timber status --installation production
production  runs 2.3.0 since 2026-12-17 09:12
  start 2.4.0  try 2  unreadable at 14:02: cannot read cloudflare-sites  next try 14:32
```
