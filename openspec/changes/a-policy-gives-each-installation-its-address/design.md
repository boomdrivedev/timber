# Design

## Context

See proposal.md, Why. What stands today:

- The policy file profile reads an installation's table as
  `InstallationTable` in `crates/timber/src/profiles/policy/file/mod.rs`:
  `channel`, `policy`, `after`, `target`, `runs` and `approvers`, any other
  key kept in `other` and refused, with the list of words in the refusal's
  text and in the keys handed to `tables`. `runs` is read by
  `applied_by_of`, each refusal ending in the words of `RUNS_FORM`, and
  each kind of refusal has its case under `wrong/` with a snapshot.
- The seam's `DeclaredInstallation` (`crates/timber-seams/src/policy.rs`)
  carries `applied_by: Option<AppliedBy>`, written only where there is
  one. `DeclaredPolicy::of` (`crates/timber-seams/src/ledger.rs`) copies
  each installation into a `PolicyInstallation`, and
  `DeclaredPolicy::declares_the_same` compares the installations and the
  channels by equality. The fake keeper and the drive keeper both hold a
  policy once through that comparison.
- `schema/v1/Declared.schema.json` holds each installation closed
  (`additionalProperties: false`), every property required. The drive
  keeper writes `v1::Declared` in `declared()` and reads a row of
  `policies` back in `policy_of()`; the row keeps the installations as
  the event's JSON.
- Version 1 changes in place this once, for this bolt, on the user's
  answer (signal
  2026-12-11-boomdrive-design-33bcf680/01-timber-store-version-1-renamed-in-place-once):
  production speaks version 1, and no store holds an event of it. The
  answer departs from `a-released-schema-version-never-changes` this
  once, since no event of version 1 is there to break. A store's schema gives no
  format but `date-time`, and a `pattern` may limit a text in place of a
  format both ends do not check
  (`a-stores-schema-gives-only-limits-both-ends-check`).
- The `url` crate is in the timber crate's graph already, at 2.5.8,
  through `sigstore-verify` and `weir-resident`.
- boomdrive-cloud pins timber's version 1 by its tree. The `Declared`
  file of its pin is older than the rename to installation, so the cloud
  has to pin timber's version 1 again for the rename already.

## Goals / Non-Goals

**Goals:**

- One reading of an installation's address, by the policy file profile
  alone (`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`),
  carried through the seam and recorded in `Declared` as written.
- A policy whose only difference is an address is recorded, so the
  newest `Declared` event always holds the addresses in force.
- Every event a store holds now stays readable under version 1.

**Non-Goals:**

- Checking that an address answers, or that it is the address a target's
  deploy set: timber reaches nothing at a read of the policy.
- An address for anything but an installation: a channel, a component
  and a target take none.
- Reading an address from an apply's report or a target's roster.

## Decisions

### 1. The key and its form

An installation's table takes `address`, read as `Option<toml::Value>`
beside `runs`, and `address_of` reads it beside `applied_by_of`, in this
order, the first that fails answering:

1. it is text;
2. the text starts `https://`;
3. the text holds no whitespace and no control character;
4. `url::Url::parse` takes the text, and the URL has a host;
5. the URL names no user and no password.

Each refusal names the installation's table and `address`, says what
failed, and ends in the words of `ADDRESS_FORM`: an address is one https
URL with a host and no user or password. No refusal repeats the text, so
a password written there is never printed, logged or recorded in a
`Refused` event (`no-credential-in-the-repository`). The address is
carried as written, the text itself, never the URL's own serialization.

- Why step 2 reads the text and not the URL's scheme: the URL standard
  reads `https:site.acme.example` as `https://site.acme.example/`, and
  the record keeps the text, which must start `https://` to pass the
  event's own limit (decision 3).
- Why step 3: the URL standard takes `https://site.acme.example/a b` and
  encodes the space, while the text as written would fail the event's
  limit.
- Not taken: carrying `Url::as_str()`. It adds a `/` to a bare host and
  lowercases the host, so the record would say what no one wrote, and a
  change of the crate's serialization would make two landings of one
  file declare two policies.
- Not taken: a hand-written check of the text. `url` is in the graph
  already and knows hosts, ports and IPv6 literals: `https://[::1` is
  refused for what it is.
- Not taken: `http://`. The decision gives one https address.
- Not taken: refusing a query or a fragment. An address may name a page
  of an app; a token in a query is the writer's to keep out, as the site
  says.

### 2. The seam carries the text

`timber-seams` takes `text! { InstallationAddress }` beside `AppliedBy`
in `policy.rs`, exported from `lib.rs`. `DeclaredInstallation` and
`PolicyInstallation` each take `address: Option<InstallationAddress>`,
`#[serde(default, skip_serializing_if = "Option::is_none")]`, as
`applied_by` is, so an answer written before reads with none and one
with none writes no key. `DeclaredPolicy::of` copies it.

- Not taken: `url::Url` in the seam. It would put the URL crate into
  `timber-seams` and serialize the crate's form (decision 1). The policy
  profile is the one reader of the file, and the type carries what it
  checked.
- Not taken: a struct of scheme, host and path. Nothing reads the parts.

### 3. The event leaves out an address that is not there

`Declared`'s installation item takes the property `address`,
`{ "type": "string", "pattern": "^https://\\S+$" }` with its description,
outside `required`. The keeper writes it where the installation has one
and leaves it out where it has none, and reads it back the same way, in
`declared()` and `policy_of()`. The weir generator writes the field
`address: Option<…>` skipped where none; where it writes a type of its
own for the pattern, the keeper makes it from the text, and a text the
type refuses answers the record unreadable, naming the installation,
never a panic.

- The pattern is weaker than decision 1, so every address the profile
  carries passes it, and both ends check it.
- Not taken: `address` required and `null` where none, as `applied_by`
  is. An installation the policy gives no address would carry a `null`
  that says nothing, and a `Declared` event written before addresses
  would fail version 1's check.
- Not taken: `format: "uri"`. Both ends do not check it, and a store's
  schema gives none
  (`a-stores-schema-gives-only-limits-both-ends-check`).
- Not taken: a version 2 of `Declared`. The user's answer changes
  version 1 in place for this bolt, as no store holds an event of it,
  and an optional property leaves every event of version 1 readable.

### 4. An address counts in what a policy declares

`declares_the_same` compares `PolicyInstallation`s by equality, so an
address counts with no change to it, to the fake keeper or to the drive
keeper: a policy that moves only an address is written, and a policy
with the same addresses is held once. The tests prove it, in the seam,
the fake, the drive keeper and the keeper's group.

### 5. Nothing acts on an address

No apply, publish, check, move, status or page reads an address. A
publish hands the keeper `DeclaredPolicy::of` as now, which copies it.
The cloud reads it from the repository's newest `Declared` event, as it
reads each installation's channel and what runs its apply.

### 6. The site and Boom

`site/src/content/docs/guides/integrations/targets.mdx` takes a section
"An installation's address" after "What runs an installation's apply",
and `ledgers.mdx`'s row of `Declared` names the address. Boom takes the
decision `timber-reads-an-installations-address-as-one-https-url-carried-as-written`,
from decisions 1 to 4 with the paths not taken, citing
`an-installations-address-is-declared-in-its-policy`,
`no-credential-in-the-repository` and
`a-stores-schema-gives-only-limits-both-ends-check`.

## Risks / Trade-offs

- [A deploy program also sets the domain, as the cloud's stage
  declarations set theirs, so a change of domain changes two files] →
  The decision accepts it; the site says the address is where the
  installation answers and timber checks only its form.
- [A token written in an address's query] → timber cannot tell a token
  from a query; the site says an address is public and holds no
  credential, and a user or a password is refused.
- [The cloud's store checks events against its pin of version 1, which
  holds no `address`] → The cloud pins timber's version 1 again for the
  rename already, and its one new pin takes `address` with it; the
  proposal names the cloud's change.
- [Snapshots of other refusals change] → The refusal of a key beside an
  installation's words lists `address` among them, so the snapshot of
  `a-targets-key-on-an-installation.toml` takes the new words, read
  before it is kept.

## Migration Plan

No file changes: an installation with no `address` reads as before. No
store changes: an event written before reads under version 1 as written.
The cloud's pin of version 1 moves in boomdrive-cloud's change, before a
host syncs a `Declared` event that carries an address.
