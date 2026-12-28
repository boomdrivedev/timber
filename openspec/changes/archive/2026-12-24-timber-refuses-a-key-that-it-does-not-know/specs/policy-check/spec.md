# Spec Delta

## ADDED Requirements

### Requirement: timber check names every key that timber does not know

`timber check` SHALL refuse each unknown key of the working tree's policy
file as a refusal of its own, in the words that a read of the policy in
force gives, naming no revision. It SHALL judge the rest of the file as
though those keys were not written, so an unknown key hides no other
refusal.

#### Scenario: A misspelled key and a bad installation

- **WHEN** `[channels.stable]` names `aprovers`, and `[installations.live]` names `runs = { ci = "jenkins" }`
- **THEN** it answers two refusals, one naming `aprovers` and `approvers`, and one naming `runs.ci`, and exits as for any refusal

#### Scenario: A file with no unknown key

- **WHEN** every key of the file is one that timber knows
- **THEN** it answers as it does without this requirement
