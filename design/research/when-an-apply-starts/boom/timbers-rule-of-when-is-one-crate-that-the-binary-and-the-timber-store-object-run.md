## Context and problem statement

timber's rule of when says when an installation's apply starts. timber's command line runs it on a host, and the cloud runs it for each installation that its CI or a kind applies (`timber-records-each-apply-start-in-its-own-store`). On 2026-12-18 the rule ran only in the cloud, as TypeScript in the drive's Planning object. Planning copied timber's policies, heads and reports into its own store, and kept its starts there. timber's command line held no rule. Two copies of one rule drift (`a-rule-two-tools-apply-has-one-owner`).

The person chose on Pending You, 2026-12-18: "timber's code holds the rule; the cloud runs it." A Worker runs no native code, so the cloud runs Rust only as WebAssembly. Boom's judge is the precedent: one Rust crate, which Boom's flake builds as WebAssembly, and which the cloud pins by the revision of Boom's flake (`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`). timber builds the check of a drive's export the same way (`the-check-of-a-drives-export-is-one-crate-that-the-binary-and-the-page-run`).

## Considered options

1. A crate of its own, `timber-starts`. The binary runs it natively. The drive's TimberStore object, which holds timber's store, runs it as WebAssembly (chosen).
2. The same crate, run by a separate object of the cloud that reads timber's store from its position.
3. The rule inside `timber-verify`, the crate of the check of a drive's export.
4. The rule in TypeScript in the cloud, as on 2026-12-18.

## Decision outcome

Option 1. The person chose it on 2026-12-18, with each recommendation of the elaboration's page.

1. `crates/timber-starts` holds the rule of when and nothing else. It takes the events of timber's store for one installation and the time, and answers nothing, with why, or a start. It holds no input or output of its own, no clock and no runtime.
2. timber's binary calls the crate before each apply on a host.
3. timber's flake gives the package `timber-starts-wasm`, built by the one recipe that builds `timber-verify-wasm`. The crate's tests replay the rule's cases against the native build and the WebAssembly build.
4. boomdrive-cloud pins timber's flake by a revision, and bundles the module in the control-plane Worker.
5. The drive's TimberStore object runs the module on each event that it takes and at its alarm. It writes the cloud's starts by a method of its own, checks each start that a host pushes, and starts the dispatch of each CI job.

```mermaid
flowchart LR
  crate["timber-starts"] -->|native| bin["timber binary"]
  crate -->|"timber-starts-wasm"| pin["the cloud's pin of timber"]
  pin --> obj["TimberStore object"]
  bin -->|"start"| store[("timber's store")]
  obj -->|"start, check"| store
```

- Not taken: option 2. TimberStore still runs the module to check a host's start, so the module runs in two objects. The second object keeps a copy of timber's facts in a store of its own.
- Not taken: option 3. The export's check and the rule change for different reasons, and a change of either builds the other's module again.
- Not taken: option 4. It is the copy that drifts, and timber with no cloud has no rule.

## Consequences

- Good: one rule decides every start, on a host and in the cloud.
- Good: one object orders every start of a drive, a host's start too, and no other store copies timber's facts.
- Good: Planning's starts and its copies of timber's policies, heads and reports go.
- Bad: timber has a seventh crate and a second module.
- Bad: the rule in the cloud changes only when the cloud moves its pin of timber. On a drive with the cloud, the store object's revision of the rule decides.
- Bad: the control-plane Worker carries one more module, beside Boom's judge.
