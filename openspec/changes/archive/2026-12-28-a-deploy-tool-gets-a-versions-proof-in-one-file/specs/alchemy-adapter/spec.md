# alchemy-adapter Delta

## MODIFIED Requirements

### Requirement: The alchemy adapter deploys the program at the version's revision

The adapter's apply SHALL run `alchemy deploy <program> --stage
<stage>`, once, in the checkout at the revision the verified index names
(`at_revision = true`), and so SHALL be refused where the checkout is at
another revision or holds a change to a tracked file.

#### Scenario: A stage deployed

- **WHEN** the version `1.2.0` of `control-plane` is applied to an installation naming `stage = "production"`, with the checkout at the index's revision, and timber runs with no terminal
- **THEN** `alchemy` is run once with `deploy`, `alchemy.run.ts`, `--stage`, `production` and `--yes`, seeing `TIMBER_INDEX`, `TIMBER_VERSION`, `TIMBER_TAG`, `TIMBER_FILES`, `TIMBER_AT` and `TIMBER_PROOF`

#### Scenario: A checkout at another revision

- **WHEN** the checkout's head is not the revision the index names
- **THEN** the apply is refused naming both revisions, and `alchemy` is not run
