# Design

## Context

sluice writes a run record in one of two forms, by its signer
(`crates/sluice/src/profiles/github/keyless.rs`):

- A host signs with an SSH key or a key in a key service, and writes a
  bare DSSE envelope: `payload`, `payloadType` and `signatures`.
- A pool's sign job signs keylessly with the job's identity, and writes
  a Sigstore bundle: `mediaType`
  `application/vnd.dev.sigstore.bundle.v0.3+json`, `verificationMaterial`
  (the job's certificate and the log's entry) and `dsseEnvelope` (the
  bare envelope's three fields). sluice's verifier,
  `keyless::verify(bundle, identity)`, takes the bundle whole as text.

timber's reader, `crates/timber/src/profiles/landing/sluice/dsse.rs`,
read the bare form alone, with `deny_unknown_fields`. The record the
publish refused is `refs/sluice/runs/forge` at bf3c5deb7e76, the file
`7e96a39b4169f63c9da4733a544925a65a9270d1/linux-arm64/df32f393ebcd5fc4.json`.
It is 10,301 bytes, one line of JSON and a newline after it.

The seams' `Signature` has a field `material`: what its signer's
verifier verifies it by, where the policy's listing alone does not hold
it. The core reads none of it.

The claims that bind this change:

- `timber-reads-sluice-and-moon-and-neither-knows-timber@2fee66bb54b3`
- `a-run-record-is-an-in-toto-statement-in-a-dsse-envelope@bdfb16bfbf00`
- `a-run-counts-only-through-a-signer-the-gate-trusts@40b9459a228e`
- `timber-signs-only-what-its-own-party-observed@291a3616c2e9`
- `a-carried-act-counts-only-by-its-makers-own-signature@3ae4a3155196`
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`
- `absent-refused-and-unreadable-are-three-answers@828b967a760f`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`
- `each-tracked-file-has-a-formatter@7bd720a7a6c1`

## Goals / Non-Goals

**Goals:**

- The landing reads both forms, and both forms of one statement read to
  the same run and the same envelope.
- Every byte of a pool's record is carried, so a verdict gives back the
  bundle as sluice wrote it.
- A record of neither form is unreadable, naming the record and what it
  lacks.

**Non-Goals:**

- Verifying a signature, keyless or not, in the landing.
- Counting a pool's verdict under the policy.
- Any file under `.github/workflows/`.

## Decisions

### 1. The form is told by the record's media type

A record whose JSON object has a `mediaType` is a bundle. Any other
record is read as a bare envelope, with the reader's words as before. A
bundle is read only where its media type is
`application/vnd.dev.sigstore.bundle.v0.3+json`, the one form sluice
writes. Its `dsseEnvelope` is read as a bare envelope is, field for
field. The rest of the bundle is not read.

### 2. A bundle's signature carries the bundle whole

From a bundle, the reader takes the envelope's payload type, payload
and signatures. The one signature carries, as its material,
`{"bundle": "<the record, as text>"}`: the record's bytes, the
verification material and the newline after the JSON among them.
`as_written` gives back those bytes for an envelope whose one signature
carries a bundle, and DSSE's own form for any other envelope. So
whatever timber keeps or passes on from a record, the copy in its
cache, a verdict, or a provenance that carries the verdict, it keeps
the record as sluice wrote it.

`material` is the place the seams give for what a signer's verifier
verifies a signature by. For a pool's record, that is the bundle whole,
which sluice's verifier takes. The material is a JSON object with one
key, so that it says what it holds.

Alternatives considered:

- **Rebuild the bundle from its parsed parts.** The signature would
  carry the verification material as Sigstore's bundle writes it, and
  `as_written` would lay out the bundle again. The pool's record ends
  with a newline that the JSON does not hold, so the rebuilt bytes
  differ from the record. They would also hang on serde_json writing
  every key, number and escape as sluice's writer did.
- **A new field on the seams' envelope.** It would hold the record's
  bytes beside the envelope. It changes a type that every profile and
  the core build, for something that `material` already holds.

### 3. A bundle holds exactly one signature

A Sigstore bundle's verification material is one signature's. A bundle
whose envelope holds no signature or two has no one signature to carry
it, so it is unreadable, saying how many it holds. sluice's pool never
writes one.

### 4. The landing verifies nothing; sluice's verifier verifies a bundle

The reader verifies no signature, a keyless one least of all, as the
landing never has. sluice owns the verifier of its bundles. Where timber
must verify a pool's record, it calls sluice's verifier at a named
revision and keeps no rule of its own
(`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). timber's own
workflow identity profile verifies the claims timber signs. It reads a
signature's material as Sigstore's verification material, so it counts
no pool verdict that carries a bundle whole.

### 5. The fixtures are kept byte for byte

`crates/timber/src/profiles/landing/sluice/fixtures/` holds the pool's
record, copied byte for byte from the ref, and the host's envelope that
`dsse.rs`'s tests held inline. treefmt and biome exclude the folder, as
they exclude other files that tests compare byte for byte
(`each-tracked-file-has-a-formatter@7bd720a7a6c1`). The test of the
bundle checks that the fixture's SHA-256 digest starts with the 16 hex
that sluice named the file by, so a fixture laid out again fails.

## Risks / Trade-offs

- A provenance that carries a pool's verdict carries the bundle's text
  beside the envelope's payload, about 10 KB for each record. This is
  the cost of carrying every byte.
- `.config/timber.toml` requires the pool signer `forge`'s verdicts for
  acceptance, through a workflow listing. Until timber calls sluice's
  verifier, no pool verdict counts, and that acceptance is not met. The
  publish does not count verdicts, so this change ends its refusal.
