## MODIFIED Requirements

### Requirement: The repository names the task that makes each output

The moon build SHALL run, for each output, the moon task it is handed
beside the output, which the core takes from the policy seam's
declarations at the revision asked about, where each output is named
with the task's target (65, 92, C.3). It SHALL read no policy file
(`the-policy-seam-answers-the-repositorys-declarations`). An output
handed no task SHALL be refused by ensure as one the build could not
make, and answered absent by report.

#### Scenario: An output and its task

- **WHEN** ensure is asked for `site` at a revision, handed the task `web:build`
- **THEN** moon runs `web:build`, and report of `site` handed `web:build` answers that task's hash

#### Scenario: An output with no task

- **WHEN** ensure is asked for an output handed no task
- **THEN** ensure is refused naming that output among those the build could not make

#### Scenario: A checkout's edit is not read

- **WHEN** the publisher's checkout changes the task named for an output, uncommitted, and ensure is asked of the landed revision
- **THEN** moon runs the task it is handed, which the policy at the landed revision names

#### Scenario: The policy file is not read

- **WHEN** the policy file at the revision names the task `web:lint` for the output `site`, and ensure is asked for `site` handed the task `web:build`
- **THEN** moon runs `web:build` and not `web:lint`

#### Scenario: A revision with no policy file

- **WHEN** the revision holds no policy file, and ensure is asked for `site` handed the task `web:build`
- **THEN** moon runs `web:build`, and ensure answers `site` present

#### Scenario: The moon build names no policy file

- **WHEN** the moon build profile's sources are searched for `.config/timber.toml`
- **THEN** it appears in none of them
