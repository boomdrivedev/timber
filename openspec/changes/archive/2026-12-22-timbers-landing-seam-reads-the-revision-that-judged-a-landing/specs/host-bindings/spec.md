## MODIFIED Requirements

### Requirement: The given landing is sluice where the repository is set up for it

Where the file names no `[landing]`, the landing SHALL be sluice where
the repository's `HEAD` commit holds sluice's policy file,
`.config/sluice.toml`, read with git from that commit and never from the
working tree, and a plain branch otherwise, either over the given
landing remote (C.5, C.6). A repository git cannot read SHALL be
answered unreadable with git's words (58, 59).

#### Scenario: A repository sluice gates

- **WHEN** the repository's `HEAD` commit holds `.config/sluice.toml` and the file names no `[landing]`
- **THEN** a revision is landed when it is one of sluice's landing commits on the branch's first-parent line, and publish carries sluice's verdicts

#### Scenario: A repository with no sluice

- **WHEN** the repository's `HEAD` commit holds no `.config/sluice.toml` and the file names no `[landing]`
- **THEN** a revision is landed when the branch's history holds it, and publish attaches no verdicts (78)

#### Scenario: sluice's file only in the working tree

- **WHEN** `.config/sluice.toml` is in the working tree and not in the `HEAD` commit
- **THEN** the landing is a plain branch

#### Scenario: A repository with no commit

- **WHEN** the repository's `HEAD` names no commit yet
- **THEN** the landing is a plain branch, which answers every revision not landed

### Requirement: A laptop with nothing written publishes and moves no channel

The built binary, on a host with no bindings file, SHALL publish a
landed revision into the given layout with a host key it makes, and the
publish SHALL move no channel. Once the policy lists the key's
`signing.key.pub` line for provenance only and writes no channel, a
later landing's publish SHALL still move no channel, and verify SHALL
count its provenance (S1, 80, 118, C.10,
publish-offers-only-what-the-verdicts-name-and-moves-nothing).

#### Scenario: The first publish on a fresh laptop

- **WHEN** a host with a home and no bindings file, no layout and no key publishes a revision sluice landed, in a repository whose policy does not yet list the host
- **THEN** the given layout and the key are made, the answer names the version and its index and no gate, each provenance is signed as the host's name, and no channel's chain in `timber_local` holds a promotion

#### Scenario: The next landing moves no channel

- **WHEN** the repository's policy then lists the host's name with the line `signing.key.pub` holds, for provenance only, names no other signer and writes no channel, a later revision that changes the component lands, and the built binary runs `timber publish` on the same host
- **THEN** the version is offered, `beta`'s chain in `timber_local` holds no promotion, no ref under `refs/timber/ledger/` is written, and the exit code is 0

#### Scenario: Verify after listing the made key

- **WHEN** the built binary then runs `timber verify <that version> --json` on the same host
- **THEN** every provenance is made by the host's name and counts under the acceptance policy, read at the revision whose gate judged that version's landing, a revision at which the policy lists the host's key
