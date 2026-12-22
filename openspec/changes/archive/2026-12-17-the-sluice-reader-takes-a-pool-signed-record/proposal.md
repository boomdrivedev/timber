# Proposal

## Why

timber's first publish on main was refused. On the landing of main
f39631290f6e, run 50122344927, `ci.yml`'s publish (timber v0.16.1)
answered unreadable for the component `timber`:

```
"what": "origin refs/sluice/runs/forge:7e96a39b4169f63c9da4733a544925a65a9270d1/linux-arm64/df32f393ebcd5fc4.json",
"said": "the record is not a DSSE envelope: unknown field `mediaType`, expected one of `payload`, `payloadType`, `signatures` at line 1 column 12"
```

Since 2026-12-17, main's gate runs its Linux checks on sluice's GitHub
Actions pool. The pool's sign job records each run as a Sigstore bundle:
`mediaType` `application/vnd.dev.sigstore.bundle.v0.3+json`,
`verificationMaterial` and `dsseEnvelope`. A host's record stays a bare
DSSE envelope. timber's reader takes only a bare envelope, so no timber
reads a pool's record, and every landing whose verdicts come from the
pool is refused.

boomdrive-design ruled on 2026-12-17. sluice owns the run record's
format and timber reads it
(`timber-reads-sluice-and-moon-and-neither-knows-timber@2fee66bb54b3`).
sluice's form stands, and both forms hold
`a-run-record-is-an-in-toto-statement-in-a-dsse-envelope@bdfb16bfbf00`:
a bare envelope cannot carry a keyless signature's certificate, and
each host verifies from the records alone
(`a-run-counts-only-through-a-signer-the-gate-trusts@40b9459a228e`).
The fix is timber's.

## What Changes

- The sluice landing reads a run record in either form sluice writes: a
  host's bare DSSE envelope, as before, and a pool's Sigstore bundle of
  `application/vnd.dev.sigstore.bundle.v0.3+json`, whose `dsseEnvelope`
  holds the statement and its one signature.
- A bundle's signature carries the bundle whole, every byte sluice
  wrote, its verification material among them, so a verdict carries the
  record as sluice wrote it and never the envelope alone
  (`timber-signs-only-what-its-own-party-observed@291a3616c2e9`).
- A bundle of another media type, one with no DSSE envelope, or one
  whose envelope holds other than one signature is unreadable, naming
  the record and what it lacks.
- The reader verifies no signature. Where timber must verify a pool's
  record, it calls sluice's verifier at a named revision
  (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).
- The tests read a real pool record, byte for byte, beside the host
  envelope they already held. treefmt and biome leave both as written.
- The site's landings guide says that a pool's record is a bundle,
  carried whole.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sluice-landing`: a run record is read in either of sluice's forms,
  and a pool's bundle is carried whole.

## Impact

- `crates/timber/src/profiles/landing/sluice/`, its fixtures,
  `treefmt.nix`, `biome.json`, the spec `sluice-landing` and the site's
  landings guide.
- Out of scope: `.github/workflows/`. Ops moves `ci.yml`'s publish to
  this fix's build once it lands.
- Out of scope: counting a pool's verdict under the policy. timber's own
  workflow identity profile verifies timber's own claims, and it reads
  no bundle that a signature carries whole, so it counts no pool
  verdict. `.config/timber.toml` requires the pool signer `forge`'s
  verdicts for acceptance. That acceptance waits on a later change, in
  which timber calls sluice's verifier at a named revision.
