# Proposal

## Why

An operation agent acts in a vendor through the drive's gateway, and the
gateway lets the act run at once, pauses it for a person's yes, or
refuses it. The accepted decision
`an-agents-act-passes-its-installations-rules` says the rules for an act
belong to the timber installation that the connection's sign-in belongs
to, written in the gate's words beside the installation's promotion
rules, as `[installations.<component>.<name>.agents]` in
`.config/timber.toml`. Today timber refuses that table: an installation's
table holds only its promotion words, and any other key makes the policy
unreadable. So no repository can write the rules, and nothing can carry
them to the gateway.

Sources: `an-agents-act-passes-its-installations-rules@d4f6ceed879a`;
`the-drive-keeps-what-each-phase-gets@e417ef987df6`.

## What Changes

- **An installation holds its rules for agents' acts.** The policy file
  profile reads `agents` on an installation's table, a table of
  `policy` (`auto` or `manual`), `approvers` (teams of the account,
  `@<name>`, under `manual` alone) and `access` (the longest temporary
  access that an approver's yes may grant, under `manual` alone).
- **An installation that writes no rules waits as `manual` does.** An
  installation with no `agents` table, or one whose table writes no
  `policy`, answers `manual`. Where the table names no `approvers`, the
  installation's own `approvers` answer for its acts too, so one set of
  approvers serves its promotions and its acts.
- **`access` is a time of one hour or less.** It is written in the form
  of a soak's `soak_time`, a whole number from 1 and `m` or `h`, such as
  `"30m"` or `"1h"`, and is carried as written. An `access` past one
  hour is unreadable, since a yes grants at most one hour. An `access`
  left out reads as one hour.
- **Rules outside their form are unreadable.** An `agents` that is no
  table, a `policy` but `auto` or `manual`, `approvers` or `access`
  under `auto`, an approver that is no team, an `access` outside its
  form, and any other key, `require` among them, make the channels and
  the installations unreadable, naming the installation's `agents` table
  and the key.
- **The policy seam carries the rules.** The installations answer
  carries each installation's rules for agents' acts, in its
  machine-readable form as `agents`. The policy carries them and acts on
  none of them: no apply, publish, check or move reads them.
- **The site** says how an installation writes its rules for agents'
  acts, what each word means, and what the gateway does with them.
- **Boom** takes a decision for how timber reads the rules.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: an installation's words take `agents`; the profile reads
  its `policy`, `approvers` and `access`, answers `manual` with the
  installation's approvers where the file writes none, and refuses rules
  outside their form.
- `seam-contracts`: the policy's installations carry each one's rules for
  agents' acts, written and read back as `agents`, an answer written
  before them reading as `manual` with no approver named.
- `conformance-suite`: the policy's group holds each installation's rules
  for agents' acts, over the fake policy and over the policy file.

## Impact

- `crates/timber-seams/src/policy.rs`: the rules' type and the access
  time's, and `DeclaredInstallation` carries the rules.
- `crates/timber/src/profiles/policy/file/`: `agents` read and refused
  outside its form, with cases in `wrong/` and their snapshots.
- Every maker of `DeclaredInstallation` in `timber`, `timber-core`'s
  tests, `timber-fakes` and `timber-conformance`.
- `crates/timber-conformance/src/seams/policy.rs` and
  `crates/timber/tests/end_to_end/policy_file.rs`.
- `site/src/content/docs/guides/integrations/targets.mdx`.
- No schema, no event and no command's words change.

## Out of scope

- **The record of the rules in timber's store.** The cloud reads a
  repository's installations from its newest `Declared` event, and
  version 3's installation holds no rules and never changes
  (`a-released-schema-version-never-changes`). The cloud defines each
  version of timber's store (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`).
  So the record waits on the cloud's version of `Declared` whose
  installation holds `agents`, and on timber's change that pins the set
  holding it and writes the rules there. Until then the store holds no
  rules, and a landing that changes only an installation's rules
  records no new policy.
- **The gateway's decision.** Whether an act runs, pauses for a yes or
  is refused is boomdrive-cloud's, from the phase's access
  (`the-drive-keeps-what-each-phase-gets`), the connection's most, and
  these rules: its change for
  `the-gateway-runs-agents-code-in-code-mode`. So are the access request,
  the yes and the time a grant lasts
  (`a-yes-grants-temporary-access-for-one-task`).
- **timber's own surfaces.** `timber status`, the served page and the
  herdr plugin show no rules for agents' acts; a change of its own adds
  them to what they draw.
- **`require` for an act.** An agent's act carries no artifact that a
  claim could be required of, so `agents` takes no `require` until a
  decision names what an act's required check is.
