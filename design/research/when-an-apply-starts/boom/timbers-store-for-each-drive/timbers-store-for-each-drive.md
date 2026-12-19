timber's store for a drive holds timber's records of the drive as events. It records each publish, each policy that a landing declares, each promotion, each apply's report and each refusal, each start of an apply with its run's begin and end, its lapse and each ask to try it again, each policy that a member signed, and each signature of a change of approvers that a member offered. The store's id is `timber_<drive>`, such as `timber_7c9e6679-7425-40de-944b-e07fc1f90ae7`, and a host keeps each drive that no account holds on the host, with timber's store of it as `timber_<drive>` and no backend. This narrative explains who writes the store, who reads it, the entities that its records describe, and each event of its schema. (`timbers-records-are-events-of-its-store-for-each-drive`, `timber-takes-the-named-drive-else-its-repositorys-else-the-default`, `a-store-of-a-drive-is-named-by-its-store-and-its-drive`)

## Who writes the store and who reads it

timber's publish, its gate and each apply write the store through timber's drive store, wherever the installation's binding runs the apply. The drive store has one profile, this store, so no git ref and no file holds a chain or a record. A member offers a signature of a change of approvers from the drive's page, for timber to hold or refuse. Each host keeps its copy in `stores/timber_<drive>/` of `$XDG_STATE_HOME/timber`, else `~/.local/state/timber`. The copy syncs with the store's object in the cloud while an account's `host.toml` names the drive, and has no backend otherwise. Every host of the drive reads the store, and a command opens it alone when no timber process runs. Operation on the drive's page draws each repository's channels from the store, and timber.dev's pages read the same store. (`timbers-drive-store-has-one-profile-its-livestore-store`, `an-apply-runs-wherever-the-operator-binds-it`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive`, `every-record-is-readable-with-no-timber-process-running`, `operation-draws-each-repositorys-channels-from-timbers-store`, `timber-dev-is-a-way-into-the-same-cloud`)

```mermaid
flowchart LR
  P["timber's publish"] -->|"publish, policy"| K["timber's drive store"]
  G["timber's gate"] -->|"promotion, signed policy, refusal"| K
  A["timber's apply"] -->|"report, refusal, run's begin and end"| K
  K -->|"events"| S[("timber's store")]
  W["the cloud or timber's command line"] -->|"start of an apply, by timber's rule"| S
  L["the cloud's object"] -->|"lapse"| S
  M["member on the page"] -->|"signature offered, ask"| S
  S -->|"events"| H["timber on each host"]
  S -->|"channels"| O["Operation on the page"]
  S -->|"releases"| T["timber.dev's pages"]
  S -->|"each branch's newest policy"| C["the cloud's job start"]
```

## The schema and its versions

boomdrive-cloud defines timber's schema before timber writes it: closed JSON Schema at `workers/control-plane/stores/timber/schema/`, one folder for each version. Each event is one file, `<Name>.schema.json`, named `v<N>.<Name>`, and its root names its one permission in `x-permission`. The cloud publishes each version in a schema set to `boomdrivedev/schemas`, and timber builds from that copy, not from a folder of its own. This narrative draws versions 1 to 4, version 4 the newest, as the cloud's set holds them. (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`, `each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-narrative-draws-its-newest-schema-version`)

```console
$ ls workers/control-plane/stores/timber/schema
v1  v2  v3  v4
$ ls workers/control-plane/stores/timber/schema/v4
ApplyAsked.schema.json  ApplyBegan.schema.json  ApplyEnded.schema.json  ApplyLapsed.schema.json  ApplyStarted.schema.json  Declared.schema.json  PolicySigned.schema.json  Refused.schema.json  SignedPolicyOffered.schema.json  shared.schema.json
```

## What the records describe

A repository publishes versions, and each landing on its main or on a bolt declares a policy: its installations and its channels. Each installation follows one channel, and a channel moves by promotions, each of which follows the promotion before it. An apply reports what an installation runs. A refusal records an act that timber refused, and why. Each record that timber signs carries its signed claim whole, so a verify checks each signature. (`timbers-records-are-events-of-its-store-for-each-drive`)

A start records that the cloud or timber's command line started an installation's apply, by timber's rule of when, with its try, when its wait ends, its id and the start that it replaces. A run records its begin and its end under its start, and the end gives timber's answer. The cloud's object records a lapse by its own clock, and an ask names an ended start to try again. Each installation of a policy also carries its rules for agents' acts. A member signs a policy at a landed revision. Where a channel's approvers in the newest policy differ from those of the policy that counts for it, a change waits for a signature: an approver of the counted policy signs timber's statement over the revision and offers the signature in the store, and timber holds the offer or refuses it. (`timber-records-each-apply-start-in-its-own-store`, `each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`)

```mermaid
erDiagram
  REPOSITORY ||--o{ PUBLISH : "publishes"
  REPOSITORY ||--o{ POLICY : "declares at a landing"
  POLICY ||--|{ INSTALLATION : "holds"
  POLICY ||--o{ CHANNEL : "holds"
  INSTALLATION }o--|| CHANNEL : "follows"
  CHANNEL ||--o{ PROMOTION : "moves by"
  PROMOTION |o--o| PROMOTION : "follows"
  INSTALLATION ||--o{ REPORT : "runs, as reported"
  INSTALLATION ||--o{ START : "apply started"
  START ||--o| RUN : "runs"
  START ||--o{ ASK : "asked again"
  REPOSITORY ||--o{ REFUSAL : "has refused"
  REPOSITORY ||--o{ SIGNED_POLICY : "a member signed"
  POLICY ||--o{ CHANGE : "waits for a signature"
  CHANGE }o--|| CHANNEL : "changes approvers of"
  CHANGE ||--o{ OFFER : "signed and offered"
  OFFER ||--o| SIGNED_POLICY : "held as"
  PUBLISH {
    string version
    string tag
    string revision "landed"
    string index "digest"
    string link "signed, optional"
  }
  POLICY {
    string branch
    string revision "landed"
  }
  INSTALLATION {
    string installation PK
    string component
    string applied_by "ci, kind or schedule"
    string address "optional"
    string agents "rules for agents' acts"
  }
  CHANNEL {
    string channel PK
    string component
    string bound_to
    string after "installations it comes after"
    string policy "auto or manual"
    string require "claims a move requires"
    string approvers "teams"
  }
  PROMOTION {
    string index "digest moved to"
    string predecessor "the claim before"
    string envelope "signed, whole"
  }
  REPORT {
    string index "digest it runs"
    string envelope "signed, whole"
  }
  START {
    string id "UUID version 7"
    string index
    int try
    string wait_until
    string replaces "a start, optional"
    string by "cloud or command-line"
  }
  RUN {
    string began
    string answer "converged, refused, unreadable or absent"
    string words
  }
  ASK {
    string member
  }
  REFUSAL {
    string act
    string source
    string words
  }
  SIGNED_POLICY {
    string revision "landed"
    string policy "the file's digest"
    string envelope "signed, whole"
  }
  CHANGE {
    string counted "revision"
    string adds "teams"
    string removes "teams"
    string domain "optional"
    string may_sign "teams"
  }
  OFFER {
    string id "UUID version 7"
    string statement "base64"
    string signature "sshsig"
  }
```

## Each event

| Event | What it records | Fields | Permission |
|---|---|---|---|
| `v1.Published` | A version of a component published from a landed revision: its name moved to its index in the store that the host binds | `repository`, `component`, `version`, `tag`, `revision`, `branch`, `index`, `store`, `notes`, `link` (optional), `at` | `timber.publish` |
| `v1.Declared` | The installations and the channels that a landed revision declares, where they differ from its branch's newest | `repository`, `branch`, `revision`, `installations`, `channels`, `at` | `timber.publish` |
| `v1.Promoted` | A promotion at the head of a channel's chain, its claim whole as signed | `repository`, `component`, `channel`, `index`, `digest`, `predecessor`, `envelope` | `timber.promote` |
| `v1.Reported` | What an installation runs, after an apply: the signed report whole | `repository`, `component`, `installation`, `channel`, `index`, `digest`, `envelope` | `timber.report` |
| `v1.Refused` | An act that timber refused: a publish, a judgment of a version, a promotion or an apply, with the source's words | `repository`, `act`, `branch`, `revision`, `component`, `version`, `channel`, `installation`, `index`, `source`, `words`, `at` | `timber.refuse` |
| `v2.ApplyStarted` | A start of an installation's apply, by the cloud or by timber's command line | `repository`, `component`, `installation`, `channel`, `index`, `try`, `wait_until`, `at`, `by` | `timber.start` |
| `v3.Declared` | The policy that a landed revision declares, each channel with its gate | `repository`, `branch`, `revision`, `installations`, `channels`, `at` | `timber.publish` |
| `v3.PolicySigned` | A member's signed policy at a landed revision, its claim whole as signed | `repository`, `branch`, `revision`, `policy`, `digest`, `envelope` | `timber.promote` |
| `v3.Refused` | An act refused, the record of a signed policy among the acts | the fields of `v1.Refused` | `timber.refuse` |
| `v4.Declared` | The policy, each channel with its gate and each required claim tagged by its kind, each installation with its rules for agents' acts, and each change of approvers that waits with timber's statement over the revision | `repository`, `branch`, `revision`, `installations`, `channels`, `waits` (optional), `statement` (optional), `at` | `timber.publish` |
| `v4.SignedPolicyOffered` | A member's signature of a change of approvers, offered for timber to hold or refuse | `id`, `repository`, `branch`, `revision`, `statement`, `signature`, `at` | `boomdrive.read` |
| `v4.PolicySigned` | timber's hold of an offer, its claim whole in timber's envelope, and each channel whose counted policy it moves | `repository`, `branch`, `revision`, `policy`, `digest`, `envelope`, `offer`, `channels` | `timber.promote` |
| `v4.Refused` | An act refused, and the offer that it refuses, or none | the fields of `v1.Refused`, and `offer` | `timber.refuse` |
| `v4.ApplyStarted` | A start of an installation's apply, with its id, the start that it replaces, and the person's ask where it carries one | the fields of `v2.ApplyStarted`, and `id`, `replaces`, `asked` | `timber.start` |
| `v4.ApplyBegan` | A run's begin, before it changes anything | `repository`, `component`, `installation`, `start`, `at` | `timber.report` |
| `v4.ApplyEnded` | A run's end: `converged`, `refused`, `unreadable` or `absent`, with the source's words | `repository`, `component`, `installation`, `start`, `answer`, `index`, `source`, `words`, `at` | `timber.report` |
| `v4.ApplyLapsed` | A start that no run began by its wait's end, or whose run passed one hour, by the store's object's clock | `repository`, `component`, `installation`, `start`, `at` | `timber.lapse` |
| `v4.ApplyAsked` | A member's ask to try an ended start again | `id`, `repository`, `component`, `installation`, `start`, `member`, `at` | `boomdrive.rail.answer` |

Each installation of `v4.Declared` holds its `component`, its `installation`, its `channel`, `applied_by`, an `address` where the policy gives one, and `agents`, its rules for agents' acts. Each channel holds its `component`, its `channel`, `bound_to`, the installations that it comes `after`, and its gate where the policy gives one. Each change that waits names its channel, the `counted` revision, the teams that it `adds` and `removes`, a `domain` where the trust domain moves, and the teams that may sign it in `may_sign`.

## Starts and runs

Each start, each run's begin and end, and each ask is the one record of when an installation's apply starts. timber's rule of when reads them in the store's order, and a start counts only where the rule makes it. timber reads them into its table `starts`: each installation's newest start that counts, its run's begin and end, its lapse, and the asks after it. The narrative `how-timbers-command-line-starts-and-runs-an-apply` explains what timber writes, and when. (`a-start-counts-only-where-timbers-rule-makes-it`, `each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`)

```json
{
  "repository": "acme/app",
  "component": "site",
  "installation": "production",
  "start": "019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90",
  "answer": "unreadable",
  "index": null,
  "source": { "seam": "target", "profile": "alchemy" },
  "words": "cannot read cloudflare-sites from the installation's store",
  "at": "2026-12-18T14:02:41Z"
}
```

## The chain of a channel

A channel's chain is the order of its promotion records in the store. Each promotion names the claim before it, and the store's order lets a chain go only forward. timber reads a channel's head from its chain, never from a resolve of the channel's name in the artifact store. A promotion is in the store before the channel reads as moved, and nothing removes or rewrites one. (`the-ledger-holds-one-promotion-claim-per-event-in-timbers-store`, `a-channels-head-is-read-from-its-chain`, `a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved`)

## Reports and what an installation runs

An apply records its report through timber's drive store before it attaches the report beside the index. Where an attach fails, the apply attaches the recorded report again, and signs no second report. timber's status learns what an installation runs from the newest counted report in the store. It never asks a target or the registry, and it reaches no signer. (`timber-records-a-report-before-it-attaches-it`, `status-reads-what-an-environment-runs-from-its-reports`)

## The policy record and the cloud

The publish of each landing on a repository's main or on a bolt records the policy that the landed revision declares. It records the policy only where it differs from its branch's newest policy record. The cloud reads main's installations only from the default branch's newest record, and a bolt's preview from that bolt's, to know which job to start. It reads no repository's content. An apply still reads the policy from the landed revision, so a policy record admits no move. (`timbers-records-are-events-of-its-store-for-each-drive`, `the-policy-is-read-from-a-landed-revision`)

Each channel of a policy record names its gate in the gate's words. `policy` says whether the channel moves on its own or waits for a person's move. `require` lists each claim that a move into the channel requires: the claims each version requires first, then the channel's own, each by its kind, the fields that its kind takes, such as a verdict's check or a soak's installation and time, and its signers' names. `approvers` lists each team of the account whose members approve a manual move, each `@<name>`, as the file names it. An installation names no gate, since the channel that it follows carries the gate. So the cloud learns from the newest record whether a channel waits for an approval, who may give it, and what a move into it requires. A landing that changes only a channel's gate records the policy again. (`a-stores-gate-records-use-the-gates-words`)

A policy record holds what these tables of `.config/timber.toml` declare:

```toml
[acceptance]
require = [{ kind = "verdict", check = "test", signers = ["landing"] }]

[channels.edge]
policy = "auto"

[channels.next]
policy = "manual"
bound_to = "edge"
require = [{ kind = "review", signers = ["qa"] }]
approvers = ["@release"]

[installations.us]
channel = "next"
runs = { kind = "timber/apply" }

[installations.eu]
channel = "next"
after = ["us"]
runs = { kind = "timber/apply" }
```

The record names the channel `next` with its gate, the verdict that each version requires before the channel's own review, and the team `@release` as its approvers:

```json
{
  "component": "repository",
  "channel": "next",
  "bound_to": "edge",
  "after": [],
  "policy": "manual",
  "require": [
    { "kind": "verdict", "check": "test", "signers": ["landing"] },
    { "kind": "review", "signers": ["qa"] }
  ],
  "approvers": ["@release"]
}
```

## What stays outside the store

The artifacts stay in the operator's registry. The store holds records and digests, never an artifact's bytes. The cloud keeps the store as it keeps each tool's, signs no timber claim, and verifies timber's claims under timber's roots. A version that timber refuses is also a signal to millpond, which names the landing and the refusal by hash. (`timbers-records-are-events-of-its-store-for-each-drive`, `timber-needs-no-part-of-the-cloud-and-the-cloud-signs-no-timber-claim`, `a-version-timbers-gate-refuses-is-a-signal-to-millpond`)

## The store keeps events, and each reader builds its tables

The store keeps its events and the tables that every store shares, and nothing else. No object keeps a log or a table of timber's records beside the store. Each reader builds its own tables from the events: timber on each host, Operation on the drive's page, and timber.dev's pages. The narrative `how-each-store-keeps-its-log` explains the tables that every store shares. (`an-object-keeps-no-log-beside-its-store`, `tables-are-livestores-wherever-they-are-read`)
