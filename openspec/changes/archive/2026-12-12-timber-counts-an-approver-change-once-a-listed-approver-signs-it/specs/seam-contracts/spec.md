## ADDED Requirements

### Requirement: A signed policy is a kind of claim

`policy_change` SHALL be a kind of claim, written under timber's predicate
type for it, since the public catalogue holds no kind for a member's
signature over a policy
(`timber-signs-under-the-public-catalogue-of-claim-kinds`). Its subject
SHALL be the digest of the policy file. It SHALL name the landed revision
the file was read at, and its body SHALL name each root file of that
policy by its name and path, with the file's digest.

#### Scenario: A signed policy written and read back

- **WHEN** a claim of the kind `policy_change` about a policy file's digest, at revision `4f2a9c1`, naming the root `acme` at `.config/timber/roots/acme.json` with its digest, is written in its machine-readable form and read back
- **THEN** it is the same claim, its predicate type timber's for `policy_change`

#### Scenario: Read as no other kind

- **WHEN** a claim of the kind `policy_change` is read as a promotion
- **THEN** it is no promotion

### Requirement: The policy answers what a signature of it is over

The policy SHALL answer, for a landed revision, the digest of its policy
file's bytes, or of no bytes where the revision holds no file. It SHALL
answer each root that the policy names, by its name and path, with the
digest of its file's bytes, in order by name. Beside these it SHALL answer
each member that the policy lets claim a promotion: the approvers of a
channel that names none. An unreadable policy SHALL be unreadable.

#### Scenario: A policy with one root

- **WHEN** the policy at a revision names the root `acme` and lists `chuck` as a member that may claim a promotion
- **THEN** the answer names the digest of the policy file, `acme` with its path and the digest of its file, and `chuck` among the members

#### Scenario: A revision with no policy file

- **WHEN** the revision holds no policy file
- **THEN** the answer names the digest of no bytes, no root and no member

### Requirement: The policy answers the repository's first policy

The policy SHALL answer, for a landed revision, the repository's first
policy reached from that revision. This is the oldest revision on its
first-parent line, the revision itself among them, whose policy lets a
member claim a promotion. Where no revision on the line does, it SHALL
answer none, never absent. A revision on the line whose policy cannot be
read lets no member claim a promotion.

#### Scenario: Members listed from a later revision

- **WHEN** the branch's line holds revisions A, B and C, oldest first, and B is the first whose policy lets a member claim a promotion
- **THEN** the answer for C is B

#### Scenario: No member on the line

- **WHEN** no revision on the line lets a member claim a promotion
- **THEN** the answer is none

### Requirement: The keeper records and answers signed policies

The keeper SHALL record a signed policy it is given, with its branch, its
revision, the policy digest and its envelope as made, and SHALL answer it
held. It SHALL hold a signed policy once by its envelope's digest. It
SHALL answer the signed policies it holds in the order recorded, and how
they were read, as it answers a chain: absent only where the source holds
none, and as last read where the source does not answer.

#### Scenario: A signed policy recorded twice

- **WHEN** the same signed policy is recorded twice, and the signed policies are asked
- **THEN** both records answer held, and one signed policy is answered, its envelope byte for byte

#### Scenario: Signed policies read as last read

- **WHEN** the keeper's source cannot be reached after the host read two signed policies from it
- **THEN** the answer is the two signed policies, the time of that read and the source's words

### Requirement: The refusals of a signed policy

A signed policy's refusal SHALL name one of these: a claim of another
kind, naming the kind; a claim whose digests are not those of the policy
or its roots at its revision, naming the revision and each digest; or a
signed policy that would count for no channel, naming its signer and each
channel whose change waits with who may sign it, or saying no change
waits. A refusal of its record SHALL name the act `policy` (58).

#### Scenario: Each refusal read back

- **WHEN** each of the three refusals, and a refusal of the act `policy`, is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

### Requirement: A person's refusal names the change that waits

The refusal of a person's move that a signer who is no counted approver
signed SHALL name the change that waits, by its revision, where that
signer is an approver of the head's policy alone. Read back, a refusal
that names no such change SHALL be the refusal as it was before.

#### Scenario: An approver of the head alone

- **WHEN** a person's move of `stable` signed by `alice` is refused naming `chuck` as the counted approver, and `alice` is an approver at the head, whose change waits
- **THEN** the refusal names the head's revision as the change that waits

#### Scenario: A refusal from before, read back

- **WHEN** a refusal of a person's move recorded before this change is read back
- **THEN** it names no change that waits, and is otherwise the same refusal
