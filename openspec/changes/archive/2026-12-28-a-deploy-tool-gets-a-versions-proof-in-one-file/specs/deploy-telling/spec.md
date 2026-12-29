# deploy-telling Delta

## ADDED Requirements

### Requirement: A tool's program gets the version's proof

At `started`, `succeeded` and `failed` a tell's program SHALL see
`TIMBER_PROOF`, the path of a file with the proof that the deploy's version
carries (`version-proof`). The file SHALL be the same for each of those states,
and SHALL be removed once the tool is told the last one. timber SHALL ask the
store nothing for it.

#### Scenario: The proof at each state

- **WHEN** an apply deploys `1.2.0`, and it succeeds
- **THEN** the program sees at `started` and at `succeeded` one path in `TIMBER_PROOF`, whose file holds the index of `1.2.0`, and the file is gone once the apply ends

### Requirement: A tool is told of a deploy that has no proof

Where the version carries an unread answer in its proof's place, or the apply
ended before it gathered one, `TIMBER_PROOF` SHALL be unset and the program
SHALL be run. For an unread answer the run SHALL say once that the tool was
given no proof, naming why.

#### Scenario: A proof that cannot be read

- **WHEN** the proof of `1.2.0` cannot be read, `TIMBER_PROOF` is set where timber runs, and a target that needs no proof deploys it
- **THEN** the program is run for `started` and `succeeded` with no `TIMBER_PROOF`, and the run says once why

#### Scenario: An apply that ended before the proof

- **WHEN** the installation's credential cannot be read, so the apply ends before it gathers the proof
- **THEN** the program is run for `failed` with no `TIMBER_PROOF`

## MODIFIED Requirements

### Requirement: The state inactive names the version before

At `inactive` the program SHALL see `TIMBER_VERSION`, `TIMBER_TAG`,
`TIMBER_INDEX` and `TIMBER_ISSUES` of the version before, and nothing of the
new version. It SHALL see no `TIMBER_FILES` and no `TIMBER_PROOF`, and timber
SHALL read no file and no proof of that version. The other variables SHALL be as at `succeeded`.

#### Scenario: The version before, in variables

- **WHEN** `1.2.0` succeeded on `site/production` after `1.1.0`, whose commits name `SHOP-9`
- **THEN** the program sees `TIMBER_STATE=inactive`, `TIMBER_VERSION=1.1.0`, `TIMBER_TAG=site-v1.1.0`, the index of `1.1.0`, `TIMBER_ISSUES=SHOP-9` and `TIMBER_INSTALLATION=site/production`, no `TIMBER_PROOF`, and no variable holds `1.2.0`

#### Scenario: Commits of the version before that cannot be read

- **WHEN** the history lacks a commit of `1.1.0`
- **THEN** the program is run for `inactive` with no `TIMBER_ISSUES`, and the run says once that the tool was told no issues of `1.1.0`
