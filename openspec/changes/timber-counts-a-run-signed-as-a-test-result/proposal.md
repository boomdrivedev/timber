# Proposal

## New names

timber brings no command, setting or answer with a new name. These names
stand in a record that sluice signs, and timber starts to read them:

- **Test Result**: in-toto's public record of one run of tests, of the type
  `https://in-toto.io/attestation/test-result/v0.1`.
- `passedTests`, `failedTests`, `warnedTests`, `result`, `configuration`: the
  Test Result's own fields, as in-toto defines them.
- `combination`: the entry of `configuration` for the commit that the run
  tested, with the commit as its `gitCommit` digest.
- `executor`: the entry of `configuration` for what ran the checks.
- `replayed`: the mark on a check's subject that says that the runner answered
  it from an earlier run.
- `pushed`: the mark on `executor` that says whether the run pushed the files
  that its checks made.

## Why

sluice signs each run under a type of its own, which no reader outside our
tools knows. The accepted rule makes it in-toto's Test Result
(`every-record-a-signer-signs-is-a-kind-from-in-totos-catalogue@f002c5157e5b`).
timber reads sluice's own type alone, and one record that it cannot read stops
the whole publish. So timber reads the Test Result first, and sluice signs one
after.

## What Changes

- timber reads a run signed as a Test Result, from a host's envelope and from
  a pool's Sigstore bundle, and gives the same verdicts as for the same run in
  sluice's own form.
- timber keeps reading sluice's own form. A signer's ref is only added to, and
  a replay rests on a pass signed before
  (`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it@fa16ad0b5081`).
- A replay in one form rests on a pass in the other, on the same key and
  system.
- A Test Result that says two things of one check, or names a check and no
  outcome, is unreadable. The refusal names the record and what it must hold.
- A Test Result in which a member that timber reads stands twice, or has
  another shape than its own, is unreadable. sluice's own form keeps each
  answer and each refusal that it has today.
- A record of any other type stays unreadable, and the refusal names the two
  types that timber reads.
- The site's page on landings names both forms.

Out of scope:

- Signing a Test Result. It is sluice's change
  `sluice-signs-each-run-as-a-test-result`, which waits on this one in use.
- Refusing sluice's own form. Records of it stay on the signers' refs, and the
  accepted rule leaves them there to be read.
- The type of the claims that timber signs, its own `test` among them. It is
  the change `timber-signs-each-claim-under-a-type-that-stays`.
- Showing the platform that a run was on. timber reads it nowhere, so no
  answer changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sluice-landing`: a signed run is read as a Test Result too, and counts as
  the same run in sluice's own form does.

## Impact

- `crates/timber-command`: the sluice landing profile alone,
  `src/profiles/landing/sluice/`.
- `site`: `src/content/docs/guides/integrations/landings.mdx`.
- No seam, claim, stored event, setting, command or dependency changes. The
  crate turns on `raw_value`, a feature of the `serde_json` that it has.
- sluice, sluice-action and boomdrive-cloud have lines of their own to change,
  which design.md names with the order.
