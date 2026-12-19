timber's store of a drive holds timber's records for the drive: each publish of a version, each policy that a landing declares, each promotion of a channel, each report of what an installation runs, each refusal, each start of an apply with its run's begin and end, its lapse and each ask to try it again, each policy that a member signed, and each signature of a change of approvers that a member offered. Its id is `timber_<drive>`, and each id names one Durable Object of the class `TimberStore`. This narrative explains who writes the store and who reads it, the entities that its events describe, and each event of its schema. It draws versions 1 to 4, which boomdrive-cloud defines and publishes. (`timbers-records-are-events-of-its-store-for-each-drive`, `each-store-of-a-drive-is-one-durable-object`, `a-store-of-a-drive-is-named-by-its-store-and-its-drive`, `each-kind-of-store-is-a-durable-object-class-of-its-own`)

```mermaid
flowchart LR
  TH["timber on a host"] -->|"publish, policy, promotion, report, refusal, start, run's begin and end, ask, signed policy"| S[("timber's store")]
  CI["CI job"] -->|"publish, policy, promotion, report, refusal, run's begin and end, signed policy"| S
  S -->|"events"| TH
  S -->|"events"| PG["drive's page"]
  PG -->|"signature offered, ask"| S
  S -->|"each event"| RU["timber's rule, in the store's object"]
  RU -->|"the cloud's start, lapse"| S
```

A host of the drive's Account writes each event of the store, and holds each of timber's five permissions: `timber.publish`, `timber.promote`, `timber.report`, `timber.refuse` and `timber.start`. A repository's CI job syncs the store on a sync token that the cloud trades for the job's forge identity. The job writes promotions, reports, refusals and signed policies, and never a start. The job of the repository's own timber workflow also writes each publish and the policy that the landed revision declares, under `timber.publish`, on a push of main or of a bolt's branch. A signed policy needs `timber.promote`, the permission of a person's move, since it decides who signs one. A member writes one event of timber's: a signature of a change of approvers, offered for timber to hold or refuse. It needs `boomdrive.read`, which every member who can see the drive holds, since timber judges who may sign at its check. A member also writes an ask to try an ended start again, which needs `boomdrive.rail.answer` and names the member. A CI job writes a run's begin and end under `timber.report`. The store's object writes the cloud's starts under `timber.start`, and each lapse under `timber.lapse`, which no principal but the object holds. (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`, `an-event-that-names-its-maker-is-pushed-by-its-maker`)

The store keeps the newest policy of each branch. The default branch's policy alone governs main's channels, installations, gates and rules for agents' acts. A bolt's policy governs only that bolt's own channel and its preview (`the-policy-is-read-from-a-landed-revision`).

The store's object checks each pushed event against its schema's version, the permission that it needs and, for an ask, its maker. It refuses no start for the rule's sake: timber's rule of when, over the store's order, decides which start counts. It verifies no claim in an event's envelope and no signature that an offer carries, and signs none, since timber needs no part of the cloud. Each copy pulls each event as its host pushed it, envelope and all. (`timber-needs-no-part-of-the-cloud-and-the-cloud-signs-no-timber-claim`)

The drive's page syncs a copy of the store, and Operation draws each repository's channels from it: the version on each channel, where it runs, and the work in it. The store's object runs timber's rule of when over the events of each installation that an event changes, and again at its alarm. It writes the cloud's starts and each lapse, and no other object of the cloud reads the store to start an apply. The narrative `how-the-cloud-starts-an-installations-apply` explains it. (`a-start-counts-only-where-timbers-rule-makes-it`, `the-page-syncs-a-copy-of-each-store-its-member-may-see`, `operation-draws-each-repositorys-channels-from-timbers-store`)

## The entities

A repository's policy declares its channels and its installations. An installation is one running copy of a component that follows one channel and runs the version that the channel names. A target, such as a Switchboard environment, can hold many installations of one component. The policy gives each installation what runs its apply and, where it has one, the one `https` address where it answers. (`installation`, `an-installations-address-is-declared-in-its-policy`)

A channel's head is the index of its last promotion. Each promotion is a claim signed by whoever made the move, and it names the promotion before it by digest, so the promotions of a channel are one chain. A report is a claim that an apply signed about the index that an installation converged on. A start records that the cloud or timber's command line started an installation's apply, with its try, when its wait ends, its id and the start that it replaces. A run records its begin and its end under its start, and an ask names an ended start to try again. (`a-channels-head-is-read-from-its-chain`, `the-ledger-is-a-signed-chain-held-behind-a-seam`, `timber-records-each-apply-start-in-its-own-store`)

Each channel of a policy has a gate. Its `policy` is `auto`, a channel that the policy's move moves once its required claims are there, or `manual`, one that waits for a person's move. Its `require` names the claims that a move into it needs, and its `approvers` name the teams of the account whose members approve a manual move, each `@<name>`. A signed policy is a member's claim over the policy at a landed revision, which counts for each channel whose approvers include its signer. (`a-stores-gate-records-use-the-gates-words`, `every-gate-names-its-approvers-as-members`)

A change of approvers waits where a channel's newest approvers differ from those of the policy that counts for it. A channel's newest approvers are those of the newest policy of the branch that governs the channel. The change names the counted revision, the teams that it adds and removes, a move of the trust domain that the approvers' keys belong to, and who may sign it. An approver of the counted policy signs timber's `policy_change` statement over the revision with their key itself, on the page or at timber's command line. On the page, the signature is the passkey's own, by WebAuthn, in weir-sign's passkey form, and the page signs in the browser the same way whichever owner of keys the person picks. The signature is an offer in the store. timber checks it against the keys the ledger holds, and holds the offer for each channel whose counted approvers include its signer, or refuses it with its words.

Each claim that a channel requires has a kind, and the signers that may make it. A test names the suite that passed, and the installation that it passed on. A report names the installation that runs the version. A soak is a report with a `soak_time`: the installation ran the version, or a later one, for that time with no failed apply and no move back. A verdict names the check that it is for. (`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`)

Each installation also has its rules for agents' acts. An agent's act through a connection passes the `policy` and the `approvers` of the installation that the connection's sign-in belongs to. Under `auto`, the act goes at once. Under `manual`, it waits for a yes from a member of one of its `approvers`, each a team `@<name>`, or from one of the account's owners where the rules name no team. The yes grants temporary access for one task, for at most the rules' `access`, and never more than one hour. An act passes no `require`: the rules hold none, since an agent's act carries no artifact that a claim is required of. (`an-agents-act-passes-its-installations-rules`, `a-yes-grants-temporary-access-for-one-task`)

```mermaid
erDiagram
  REPOSITORY ||--o{ POLICY : "declares on each branch, each branch's newest stands"
  POLICY ||--|{ CHANNEL : "holds"
  POLICY ||--o{ INSTALLATION : "holds"
  INSTALLATION }o--|| CHANNEL : "follows"
  COMPONENT ||--o{ VERSION : "published at an index"
  CHANNEL ||--o{ PROMOTION : "chain, head last"
  PROMOTION }o--|| VERSION : "names by index"
  INSTALLATION ||--o{ REPORT : "runs an index"
  INSTALLATION ||--o{ START : "apply started"
  REPOSITORY ||--o{ REFUSAL : "act refused"
  REPOSITORY ||--o{ SIGNED_POLICY : "a member signed"
  POLICY ||--o{ CHANGE : "waits for a signature"
  CHANGE }o--|| CHANNEL : "changes approvers of"
  CHANGE ||--o{ OFFER : "signed and offered"
  OFFER ||--o| SIGNED_POLICY : "held as"
  CHANNEL ||--o{ REQUIRED_CLAIM : "requires, in order"
  REQUIRED_CLAIM }o--o| INSTALLATION : "names"
  INSTALLATION ||--o| AGENT_RULES : "acts pass"
  INSTALLATION {
    string component
    string installation
    string channel
    string address "optional"
  }
  CHANNEL {
    string component
    string channel
    string bound_to "or null"
    string policy "auto or manual, optional"
    string approvers "teams, optional"
  }
  REQUIRED_CLAIM {
    string kind
    string check "a verdict's, optional"
    string suite "a test's, optional"
    string installation "a report's, or a test's, optional"
    string soak_time "a soak's, optional"
    string signers
  }
  CHANGE {
    string counted "revision"
    string adds "teams"
    string removes "teams"
    string domain "from and to, optional"
    string may_sign "teams"
  }
  OFFER {
    string id "UUID version 7"
    string statement "base64"
    string signature "sshsig"
  }
  AGENT_RULES {
    string policy "auto or manual"
    string approvers "teams"
    string access "manual's, optional"
  }
```

## The schema and its versions

boomdrive-cloud defines timber's schema before timber writes it: closed JSON Schema at `workers/control-plane/stores/timber/schema/`, one folder for each version. Each event is one file, `<Name>.schema.json`, named `v<N>.<Name>`, and its root names its one permission in `x-permission`. The cloud's deploy publishes each version to `boomdrivedev/schemas`, at `stores/timber/`, and timber builds from that copy. A version that production speaks only grows: it gains an event, a property that no event requires, or a shared definition, and a new event joins the newest version. (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`, `each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`, `the-cloud-leads-each-stores-schema`, `a-released-schema-version-only-grows`, `a-stores-narrative-draws-its-newest-schema-version`)

```console
$ ls stores/timber
v1  v2  v3  v4
$ ls stores/timber/v3
Declared.schema.json  PolicySigned.schema.json  Refused.schema.json  shared.schema.json
$ ls stores/timber/v4
ApplyAsked.schema.json  ApplyBegan.schema.json  ApplyEnded.schema.json  ApplyLapsed.schema.json  ApplyStarted.schema.json  Declared.schema.json  PolicySigned.schema.json  Refused.schema.json  SignedPolicyOffered.schema.json  shared.schema.json
```

### Version 1

| Event | What it records | Fields | Permission |
|---|---|---|---|
| `v1.Published` | A version of a component published: its name moved to its index in the store that the host binds | `repository`, `component`, `version`, `tag`, `revision`, `branch`, `index`, `store`, `notes`, `at` | `timber.publish` |
| `v1.Declared` | The policy that a landed revision declares, where it differs from its branch's newest | `repository`, `branch`, `revision`, `installations`, `channels`, `at` | `timber.publish` |
| `v1.Promoted` | A promotion at the head of a channel's chain, its claim whole as signed | `repository`, `component`, `channel`, `index`, `digest`, `predecessor`, `envelope` | `timber.promote` |
| `v1.Reported` | A report of what an installation runs, its claim whole as signed | `repository`, `component`, `installation`, `channel`, `index`, `digest`, `envelope` | `timber.report` |
| `v1.Refused` | An act refused: a publish, a judgment of a version, a promotion or an apply, with the source's words | `repository`, `act`, `branch`, `revision`, `component`, `version`, `channel`, `installation`, `index`, `source`, `words`, `at` | `timber.refuse` |

Each installation of `v1.Declared` holds its `component`, its `installation`, its `channel` and `applied_by`, and an `address` where the policy gives one. Each channel holds its `component`, its `channel`, `bound_to` and the installations that it comes `after`. The schema's first example of `v1.Declared`:

```json
{
  "repository": "acme/app",
  "branch": "main",
  "revision": "4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c",
  "installations": [
    {
      "component": "repository",
      "installation": "production",
      "channel": "stable",
      "applied_by": { "by": "ci", "name": "github-actions" },
      "address": "https://acme.example"
    }
  ],
  "channels": [
    { "component": "repository", "channel": "eu", "bound_to": "us", "after": ["us"] },
    { "component": "repository", "channel": "stable", "bound_to": null, "after": [] }
  ],
  "at": "2026-12-07T09:25:05Z"
}
```

### Version 2

| Event | What it records | Fields | Permission |
|---|---|---|---|
| `v2.ApplyStarted` | A start of an installation's apply, by the cloud or by timber's command line | `repository`, `component`, `installation`, `channel`, `index`, `try`, `wait_until`, `at`, `by` | `timber.start` |

`by` is `cloud` or `command-line`, and names the kind of writer, never a member or a host. `try` is 1 where the installation has no start since its last report, and one more than its last start otherwise. (`timber-records-each-apply-start-in-its-own-store`)

### Version 3

timber changed three events of version 1 after a stable set held it. So version 3 defines them anew under their names, and versions 1 and 2 keep their files. timber writes these three events at version 3. (`a-released-schema-version-only-grows`)

| Event | What it records | Fields | Permission |
|---|---|---|---|
| `v3.Declared` | The policy that a landed revision declares, each channel with its gate | `repository`, `branch`, `revision`, `installations`, `channels`, `at` | `timber.publish` |
| `v3.PolicySigned` | A member's signed policy at a landed revision, its claim whole as signed | `repository`, `branch`, `revision`, `policy`, `digest`, `envelope` | `timber.promote` |
| `v3.Refused` | An act refused, the record of a signed policy among the acts | `repository`, `act`, `branch`, `revision`, `component`, `version`, `channel`, `installation`, `index`, `source`, `words`, `at` | `timber.refuse` |

Each channel of `v3.Declared` holds what a channel of `v1.Declared` holds, and its gate where the policy gives one: `policy`, `require` and `approvers`, each left out where it holds nothing. `v3.Refused`'s `act` is `publish`, `accept`, `promote`, `apply` or `policy`. A channel of the schema's first example of `v3.Declared`:

```json
{
  "component": "repository",
  "channel": "stable",
  "bound_to": null,
  "after": [],
  "policy": "manual",
  "require": [{ "kind": "review", "signers": ["qa"] }],
  "approvers": ["@release"]
}
```

### Version 4

A policy can require a suite and a soak, and a required claim of version 3 names neither. So version 4 defines `Declared` anew, and versions 1 to 3 keep their files. timber writes its policy at version 4. (`a-released-schema-version-only-grows`)

| Event | What it records | Fields | Permission |
|---|---|---|---|
| `v4.Declared` | The policy that a landed revision declares, each channel with its gate, each required claim tagged by its kind, and each installation with its rules for agents' acts | `repository`, `branch`, `revision`, `installations`, `channels`, `at` | `timber.publish` |

Each item of a channel's `require` is one of twelve closed objects, one for each kind. Each object holds its `kind` and its `signers`, and only the fields that its kind takes. A claim with a field of another kind matches no object, and the store's object refuses it. A `soak_time` is a whole number from 1 and `m`, `h` or `d`.

```mermaid
flowchart LR
  R["require item"] -->|"kind = report"| RP["installation, soak_time?"]
  R -->|"kind = test"| T["suite?, installation?"]
  R -->|"kind = verdict"| V["check?"]
  R -->|"nine other kinds"| O["no other field"]
  RP & T & V & O --> SG["signers"]
```

A channel of the schema's first example of `v4.Declared`, which waits for a test of `e2e` on `staging` and then a soak of `staging` for 48 hours:

```json
{
  "component": "repository",
  "channel": "stable",
  "bound_to": "beta",
  "after": [],
  "policy": "manual",
  "require": [
    { "kind": "test", "suite": "e2e", "installation": "staging", "signers": ["qa"] },
    { "kind": "report", "installation": "staging", "soak_time": "48h", "signers": ["deployer"] }
  ],
  "approvers": ["@release"]
}
```

Each installation of `v4.Declared` requires `agents`, its rules for agents' acts as timber's policy answers them. `agents` is one of two closed objects. Each fixes its `policy`, and requires `policy` and `approvers`, which is empty where the policy names no team. Only the `manual` object takes `access`, and only where the policy writes one. An `access` is a whole number from 1 and `m` or `h`, one hour at most: `30m` and `1h` decode, and `90m` and `2h` are refused. An `auto` rule with an `access`, a rule with `require` and an installation with no `agents` each match no form, and the store's object refuses them.

```mermaid
flowchart LR
  I["installation"] -->|"agents"| P{"policy"}
  P -->|"auto"| AU["approvers"]
  P -->|"manual"| MA["approvers, access?"]
  AU -->|"an act"| GO["goes at once"]
  MA -->|"an act"| W["waits for a yes"]
```

The installations of the schema's first example of `v4.Declared`. `staging` acts `auto` with no approver, and `production` waits `manual` on `@release`, whose yes grants at most one hour:

```json
[
  {
    "component": "repository",
    "installation": "staging",
    "channel": "beta",
    "applied_by": { "by": "ci", "name": "github-actions" },
    "address": "https://staging.acme.example",
    "agents": { "policy": "auto", "approvers": [] }
  },
  {
    "component": "repository",
    "installation": "production",
    "channel": "stable",
    "applied_by": { "by": "ci", "name": "github-actions" },
    "address": "https://acme.example",
    "agents": { "policy": "manual", "approvers": ["@release"], "access": "1h" }
  }
]
```

### Version 4's growth

A change of approvers waits for a signature in the store, and a member offers the signature there. No event that version 4 holds fails for it, so version 4 grows. `Declared` gains `waits` and `statement`, and requires neither. Three new events join version 4: `SignedPolicyOffered`, `PolicySigned` and `Refused`. The new `PolicySigned` and `Refused` are version 3's with what each gains, and version 3 keeps its files. timber writes version 4's growth, and checks, holds or refuses each offer. (`a-released-schema-version-only-grows`)

| Event | What it records | Fields | Permission |
|---|---|---|---|
| `v4.Declared` | The policy, and each change of approvers that waits with timber's statement over the revision | `repository`, `branch`, `revision`, `installations`, `channels`, `waits`, `statement`, `at` | `timber.publish` |
| `v4.SignedPolicyOffered` | A member's signature of a change, offered for timber to hold or refuse | `id`, `repository`, `branch`, `revision`, `statement`, `signature`, `at` | `boomdrive.read` |
| `v4.PolicySigned` | timber's hold of an offer, its claim whole in timber's envelope | `repository`, `branch`, `revision`, `policy`, `digest`, `envelope`, `offer`, `channels` | `timber.promote` |
| `v4.Refused` | An act refused, and the offer that it refuses, or none | the fields of `v3.Refused`, and `offer` | `timber.refuse` |

`waits` and `statement` are written together, and only where a change waits. Each item of `waits` names its channel, the `counted` revision, the teams that it `adds` and `removes`, a `domain` move where the trust domain moves, and who may sign it in `may_sign`. One revision gives one statement, so the statement is the policy's, not each channel's. The offer carries the statement byte for byte and the member's passkey signature over its DSSE encoding: one WebAuthn assertion, written in weir-sign's passkey form, an armored SSH signature in `timber-claim` of the algorithm `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`. It carries no Sigstore bundle. It names no member, since timber reads who signed from the key, and checks the signature against the keys the ledger holds. timber's hold names each channel whose counted policy it moves, so the page drops those channels and keeps the rest.

```mermaid
sequenceDiagram
  participant T as timber on a host
  participant S as timber's store
  participant P as drive's page
  T->>S: v4.Declared, waits and statement
  S->>P: the change that waits
  P->>P: the approver signs the statement with a passkey
  P->>S: v4.SignedPolicyOffered
  S->>T: the offer
  T->>S: v4.PolicySigned, or v4.Refused naming the offer
  S->>P: the answer
```

The change of the schema's first example of `v4.Declared`, which adds `@ops` and removes `@release` on `stable`, and its statement, cut:

```json
{
  "waits": [
    {
      "component": "repository",
      "channel": "stable",
      "counted": "9c3e1b7a5d2f4e6a8b0c1d3e5f7a9b2c4d6e8f0a",
      "adds": ["@ops"],
      "removes": ["@release"],
      "may_sign": ["@release"]
    }
  ],
  "statement": "eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEi…"
}
```

The schema's example of `v4.SignedPolicyOffered`, its statement and its signature cut:

```json
{
  "id": "019b2a4c-6e80-7a12-8b34-5c6d7e8f9a0b",
  "repository": "acme/app",
  "branch": "main",
  "revision": "5e7a9c1b3d5f7a9c1e3b5d7f9a1c3e5b7d9f1a3c",
  "statement": "eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEi…",
  "signature": "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg…\n-----END SSH SIGNATURE-----\n",
  "at": "2026-12-15T11:05:00Z"
}
```

### Version 4's growth: starts and runs

Version 4 grows by five events, the record of when an apply starts. A start names its id, the start that it replaces and the person's ask where it carries one. A run records its begin and its end under its start, the store's object records a lapse by its own clock, and a member's ask names an ended start to try again. No event that version 4 holds fails for them. (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`, `a-refused-apply-starts-again-only-on-a-new-fact`, `a-released-schema-version-only-grows`)

| Event | What it records | Fields | Permission |
|---|---|---|---|
| `v4.ApplyStarted` | A start of an installation's apply, with its id, the start that it replaces, and the person's ask where it carries one | the fields of `v2.ApplyStarted`, and `id`, `replaces`, `asked` | `timber.start` |
| `v4.ApplyBegan` | A run's begin, before it changes anything | `repository`, `component`, `installation`, `start`, `at` | `timber.report` |
| `v4.ApplyEnded` | A run's end: `converged`, `refused`, `unreadable` or `absent`, with the source's words | `repository`, `component`, `installation`, `start`, `answer`, `index`, `source`, `words`, `at` | `timber.report` |
| `v4.ApplyLapsed` | A start that no run began by its wait's end, or whose run passed one hour, by the store's object's clock | `repository`, `component`, `installation`, `start`, `at` | `timber.lapse` |
| `v4.ApplyAsked` | A member's ask to try an ended start again | `id`, `repository`, `component`, `installation`, `start`, `member`, `at` | `boomdrive.rail.answer` |

## The tables

Every TypeScript copy of the store makes timber's tables from its events, the page's copy among them. `policies` holds each branch's newest policy, with each installation and its address. `versions` holds each version of a component by its index. `channels` holds each channel's head, and `promotions` each promotion by its digest. `installations` holds each installation's newest report, and since when it runs that index. `refusals` holds each act refused. `starts` holds each installation's newest start that counts, its run's begin and end, its lapse, and the asks after it. A policy of version 3 writes the row that a policy of version 1 writes, with each channel's gate. A policy of version 4 writes that row too, and keeps each required claim's suite and soak time and each installation's rules for agents' acts. A policy of version 4 with a change that waits also keeps each change and its statement. A refusal of version 3 or 4 writes the row that one of version 1 writes. `offers` holds each signature offered, by its id, with timber's answer: held with each channel that it moves, or refused with timber's words. A start and a signed policy of version 3 write no row. The tables read a report's time and a promotion's versions from the claim in its envelope, and verify no signature. (`tables-are-livestores-wherever-they-are-read`)

One function of the tables, `agentRulesOf`, answers an installation's rules in force from the rows of `policies`. It reads the default branch's newest policy alone. It says whether that policy declares the installation, and gives its rules where that policy gives them. A bolt's policy never sets an installation's rules. Where no policy wrote them, for an installation of a policy of version 1 or 3, one that no policy declares, or a repository with no policy, the rules are `manual` with no approver and no access. So an act on rules that no policy wrote waits for a yes, which the account's owners give.

```ts
agentRulesOf(rows, { repository: "acme/app", component: "repository", installation: "production" });
// { declared: true, rules: { policy: "manual", approvers: ["@release"], access: "1h" } }
agentRulesOf(rows, { repository: "acme/app", component: "repository", installation: "canary" });
// { declared: false, rules: { policy: "manual", approvers: [], access: null } }
```

The store's object builds these tables only for its typed read of a repository's releases, in a client of its own. It keeps the store's events and the tables that every store's object shares: the hash tree over the log, its signed heads, the refusals of pushes and the copies that wait. The narrative `how-each-store-keeps-its-log` explains them. (`an-object-keeps-no-log-beside-its-store`)
