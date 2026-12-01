## MODIFIED Requirements

### Requirement: One interface per seam
Each seam of Part B SHALL be exactly one interface holding that seam's
operations and no other: the store (66 to 72, 138, 145), the build (74,
75, 139), the landing (77, 78), the signer (79, 80, and `reads` of
`a-listed-signer-that-cannot-be-read-is-unreadable`), the policy (82,
131, 136, 145, and `declarations` of
`the-policy-seam-answers-the-repositorys-declarations`), a projection
(84 to 86, 137, 140), a target (88 to 91) and the keeper (120, 121). A
profile implements one interface and nothing of the core (core.2).

#### Scenario: Each seam's operations
- **WHEN** a reader lists the operations of each seam's interface
- **THEN** the store has put-bytes, put-artifact, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report and left; the landing has landed and verdicts-of; the signer has sign, verify and reads; the policy has policy-for, channels, environments, cache-kept and declarations; a projection has pack, render, serve, pinned, requires and satisfying; a target has desired, current, apply and report; the keeper has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile

### Requirement: The build's contract

The build SHALL answer ensure, given a revision and every output
declared in one asking, each with the build task the policy names for
it, with those outputs present, or refused naming each output it could
not make (74); and report, given an output and its build task, with the
build identity the output came from, the build's outcome, and where its
files are (75). The build SHALL take each output's task from what it is
handed and read no policy
(`the-policy-seam-answers-the-repositorys-declarations`).

#### Scenario: Outputs that could not be made

- **WHEN** ensure is asked for three outputs and the build can make two
- **THEN** the answer is refused, naming the one it could not make

#### Scenario: Each output handed with its task

- **WHEN** the core ensures the outputs `site` and `server` at a revision whose declarations name the tasks `web:build` and `app:build` for them
- **THEN** the build is handed `site` with `web:build` and `server` with `app:build`, and report of `site` is handed `web:build`

#### Scenario: What a checkout left

- **WHEN** left is asked of a checkout whose build state holds the outputs of two build identities
- **THEN** the answer names both, each with its tasks, its outcome and where its files are, and names no build identity the checkout's build state does not hold

#### Scenario: A checkout that ran nothing

- **WHEN** left is asked of a checkout whose build has recorded no run
- **THEN** the answer is an empty list, which is neither absent nor unreadable

### Requirement: The signer's contract

The signer SHALL answer sign with the claim signed in the identity of
the party running timber, or absent when no identity is at hand
(79); verify with which of the signers given made an attestation,
or refused when none did (80); and reads with whether a listing's
verifier is of the profile's own form, one that cannot be read included.
A signature by an identity that has expired SHALL be answered as made by
that signer and expired, never as current and never as absent (81).

#### Scenario: An expired signer

- **WHEN** verify is asked of an attestation whose signer's identity has expired
- **THEN** it answers that signer, marked expired

#### Scenario: A listing of the profile's form

- **WHEN** reads is asked of the listing that the profile's own rig names its identity by
- **THEN** it answers that the profile reads it

#### Scenario: A listing of no profile's form

- **WHEN** reads is asked of a listing whose verifier is `hello`
- **THEN** it answers that the profile does not read it, and the profile reaches nothing to answer

## ADDED Requirements

### Requirement: A listing that no bound signer profile reads is unreadable

Before it tells any envelope by the signers a policy gives, the core
SHALL ask the bound signer profiles whether they read each signer's
listing. Where no bound profile reads a listing, the core SHALL answer
unreadable naming the signer seam, the signer and its listing, ask no
profile to verify, and tell nothing
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A listing no bound profile reads

- **WHEN** the policy requires provenance from the signers `laptop` and `x`, the bound signer profile reads `laptop`'s listing and not `x`'s listing `hello`, and verify is asked of a version whose provenance `laptop` made
- **THEN** the answer is unreadable naming `x` and `hello`, and no signer profile was asked to verify

#### Scenario: A listing one of two bound profiles reads

- **WHEN** two signer profiles are bound, the first reads none of the policy's listings and the second reads each of them, and verify is asked
- **THEN** the envelopes are told as before, by the profile that reads them

### Requirement: The policy answers the repository's declarations

The policy SHALL answer declarations, given a landed revision, with the
components the repository declares, each with its name, its outputs,
its paths and its tag prefix (123); each output's build task where one
is named; the version rule; and each component's projections, the
ecosystem of each output (C.10). Where the revision declares no
component, the answer SHALL be the one component `repository` over
every path under the given rule.

#### Scenario: Two components declared

- **WHEN** declarations are asked at a revision declaring `lib` with the output `library` over `lib/**` with the prefix `lib-v` packed as `file`, and `app` with the output `server` over `app/**` with the prefix `app-v` packed as `image` and made by the task `app:build`
- **THEN** the answer names both components with those outputs, paths and prefixes, `server`'s task `app:build`, no task for `library`, the given rule and each output's ecosystem

#### Scenario: No component declared

- **WHEN** declarations are asked at a revision that declares no component
- **THEN** the answer is the one component `repository` over every path, with the given prefix `v` and the given rule

#### Scenario: Declarations that cannot be reached

- **WHEN** the policy cannot be read while declarations are asked
- **THEN** the answer is unreadable with the source's words, never the one component

#### Scenario: Declarations written and read back

- **WHEN** a declarations answer holding two components, a task, a rule and projections is written in its machine-readable form and read back
- **THEN** it is the same value
