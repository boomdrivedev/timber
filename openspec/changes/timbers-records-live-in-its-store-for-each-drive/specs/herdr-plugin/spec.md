## MODIFIED Requirements

### Requirement: The pane shows what status prints on a machine that never published

On a machine that never published, a repository's view SHALL show every
part of the answer the process gives at its path. That answer is what
`timber status --json` prints in its checkout. The root answer the
pane renders SHALL be the one the process makes for the same host (57,
132).

#### Scenario: The binary's own documents

- **WHEN** the root and a repository's answers are made for a scratch host whose repository declares two channels with promotions in the drive's store and has no record of a publish
- **THEN** they equal the documents the plugin's tests render, apart from times, revisions and digests, and the pane's frames of them show every channel, version, promotion, the environments' answer and the absent record
