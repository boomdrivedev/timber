## ADDED Requirements

### Requirement: The profile answers what a signature of the policy is over

The profile SHALL answer the SHA-256 of the bytes of `.config/timber.toml`
at the revision asked, or of no bytes where the revision holds no file.
It SHALL answer each `[roots.<name>]` by its name and its `trusted_root`
path, with the SHA-256 of that file's bytes in the same tree, in order by
name. It SHALL answer each member that may claim a promotion, in the
file's order. Each file SHALL be read from the revision's tree, never from
a checkout.

#### Scenario: A file with one root

- **WHEN** the file at a revision names `[roots.acme] trusted_root = ".config/timber/roots/acme.json"` and lists `chuck` with `passkey = "mbr_7Q2@acme"` and `kinds = ["promotion"]`
- **THEN** the answer names the digest of the file's bytes, `acme` with its path and the digest of that root file's bytes, and `chuck` among the members

#### Scenario: A checkout's edit is not read

- **WHEN** a checkout's working tree holds a policy file or a root file that differs from the one at the revision asked
- **THEN** the digests answered are those of the files at the revision

#### Scenario: A root file that cannot be read

- **WHEN** a `[roots]` table names a file that the revision lacks
- **THEN** the answer is unreadable, naming the file, the revision and the table, as each answer of that revision is

### Requirement: The profile answers the first policy along the first-parent line

The profile SHALL answer, for a revision, the oldest revision on its
first-parent line, the revision itself among them, whose file lets a
member claim a promotion. It SHALL read only the revisions on that line
that change `.config/timber.toml`, oldest first, and stop at the first
whose file does. A revision whose file cannot be read SHALL let no member
claim a promotion. Where none does, the answer SHALL be none.

#### Scenario: Members added by a later commit

- **WHEN** the first commit adds a file that lists only `main`, a workflow, and a later commit on the first-parent line lists `chuck` as a member that may claim a promotion
- **THEN** the answer is the later commit

#### Scenario: A member added on a merged branch

- **WHEN** a commit on a side branch lists the first member, and the branch's merge commit brings it onto the first-parent line
- **THEN** the answer is the merge commit, and not the side branch's commit

#### Scenario: A malformed file before the first member

- **WHEN** a commit on the line holds a file that cannot be parsed, and a later one lists the first member
- **THEN** the answer is the later commit

### Requirement: policy_change is no kind a signer claims or a require names

`policy_change` in a `[signers.<name>]` table's `kinds`, or as the `kind`
of an entry of any `require`, SHALL make the file unreadable, naming the
file, the revision and the table. The words SHALL say that a member signs
a change of the policy as an approver of the counted policy, and that no
kind lets a signer do so
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

#### Scenario: policy_change among a signer's kinds

- **WHEN** `[signers.chuck]` names `kinds = ["promotion", "policy_change"]`
- **THEN** the answer is unreadable, naming the file, the revision and `[signers.chuck]`, and saying a member signs a change of the policy as an approver of the counted policy

#### Scenario: policy_change a channel requires

- **WHEN** `[channels.stable]` writes `require = [{ kind = "policy_change", signers = ["chuck"] }]`
- **THEN** the answer is unreadable naming `[channels.stable]`, in the same words
