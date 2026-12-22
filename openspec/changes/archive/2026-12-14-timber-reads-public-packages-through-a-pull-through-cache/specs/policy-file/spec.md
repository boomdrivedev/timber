## ADDED Requirements

### Requirement: `[upstream]` lists the claims a public package requires

`[upstream]` SHALL hold `require`, a list of claims in the order the
verdict reads them, each with its `kind`, its `check` where it is a
verdict, and the `signers` by their names in `[signers]`, as `[layout]`
does, and SHALL name no channel (82, C.10,
`timber-reads-public-packages-through-a-pull-through-cache`). Each claim
SHALL be asked of the package's artifact.

#### Scenario: A fetch by the CI host required

- **WHEN** the file names `[signers.ci]` with `kinds = ["fetch"]` and `[upstream]` requires a fetch from `ci`
- **THEN** the policy for upstream packages requires that fetch alone, asked of the package's artifact, and is not marked as given

#### Scenario: `[upstream]` naming a channel

- **WHEN** `[upstream]` names `bound_to`
- **THEN** the answer is unreadable, naming the file and the table

### Requirement: The given policy for upstream packages requires a fetch

A file with no `[upstream]` SHALL answer for upstream packages, marked as
given, one required claim: a fetch, by every signer its `[signers]` lets
claim a fetch, in the file's order, and by no signer where it names none
that may, so its reader reads the fetch through its host's trusted
signers (118, C.10). A revision with no policy file SHALL answer absent
naming the audience, as for a layout.

#### Scenario: No signer may claim a fetch

- **WHEN** the file names `[signers.ci]` with `kinds = ["promotion"]` alone, and no `[upstream]`
- **THEN** the policy for upstream packages requires a fetch naming no signer, marked as given, never absent and never unreadable

#### Scenario: A signer that may claim a fetch

- **WHEN** the file names `[signers.ci]` with `kinds = ["promotion", "fetch"]`, and no `[upstream]`
- **THEN** the policy for upstream packages requires a fetch by `ci`, marked as given

### Requirement: fetch is a kind a signer may claim

A `[signers.<name>]` table's `kinds` SHALL take `fetch`, letting that
signer claim the fetch of a public package (116). A `require` entry of
kind `fetch` SHALL be read in `[upstream]` alone; one in `[acceptance]`,
`[layout]` or a channel's table SHALL make the file unreadable naming
that table, since no version of the owner's carries a fetch.

#### Scenario: A host that fetches

- **WHEN** `[signers.box]` names `kinds = ["fetch"]`
- **THEN** a policy requiring a fetch names `box` as a signer that may claim one, and `box` may claim nothing else

#### Scenario: A fetch the layout line requires

- **WHEN** `[layout]` writes `require = [{ kind = "fetch", signers = ["box"] }]`
- **THEN** the answer is unreadable naming `[layout]`, saying a fetch is required under `[upstream]` alone

### Requirement: An `[upstream]` table outside its form is unreadable

A key under `[upstream]` other than `require`, or a `require` entry
outside its form as `[layout]`'s are, SHALL make the policy for upstream
packages unreadable naming the file, the revision and the table (58,
59).

#### Scenario: An unknown key

- **WHEN** the file's `[upstream]` writes `admit = ["left-pad"]`
- **THEN** the policy for upstream packages is unreadable, naming the file, the revision and `[upstream]`

### Requirement: The policy for upstream packages carries the file's signers

The policy for upstream packages, given or written, SHALL carry every
signer `[signers]` names, in the file's order, each with what it may
claim, so a consumer reads each claim through its file's signers alone
where the file names one for it, and through its host's trusted signers
only where the file names none (C.10, 118).

#### Scenario: The signers carried

- **WHEN** the file names `[signers.ci]` with `kinds = ["fetch"]` and `[signers.laptop]` with `kinds = ["provenance"]`, with or without an `[upstream]`
- **THEN** the policy for upstream packages carries `ci` then `laptop`, each with its verifier and the kinds the file lets it claim
