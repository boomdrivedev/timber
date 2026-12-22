# Spec Delta

## ADDED Requirements

### Requirement: policy_landing is no kind a signer claims or a require names

`policy_landing` in a `[signers.<name>]` table's `kinds`, or as the `kind`
of an entry of any `require`, SHALL make the file unreadable, naming the
file, the revision and the table. The words SHALL say that the
repository's timber workflow alone signs the record of a policy's landing
(`a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it`).

#### Scenario: policy_landing among a signer's kinds

- **WHEN** `[signers.main]` names `kinds = ["provenance", "policy_landing"]`
- **THEN** the answer is unreadable, naming the file, the revision and `[signers.main]`, and saying that the repository's timber workflow alone signs the record of a policy's landing

#### Scenario: policy_landing a channel requires

- **WHEN** `[channels.stable]` writes `require = [{ kind = "policy_landing", signers = ["main"] }]`
- **THEN** the answer is unreadable naming `[channels.stable]`, in the same words
