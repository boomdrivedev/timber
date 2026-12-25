# Spec Delta

## ADDED Requirements

### Requirement: timber check names every renamed key at once

`timber check` SHALL refuse each key of the working tree's policy file
that is written by the name it had, as a refusal of its own that names
the new key and the value to write. It SHALL judge the rest of the file
as though the new key were written, so a renamed key hides no other
refusal.

#### Scenario: Two renamed keys and a bad soak time

- **WHEN** `[channels.next]` names `bound_to = "beta"`, `[channels.stable]` names `bound_to = "beta"` and requires a soak with `soak_time = "1h30m"`
- **THEN** it answers three refusals, two naming `bound_to` with `promotes_from = "beta"` to write, and one naming `soak_time` with `90m` to write, and exits as for any refusal

#### Scenario: A file of the new keys

- **WHEN** the file names `promotes_from` and `expire_after`, and neither key by the name it had
- **THEN** it answers no refusal of either

#### Scenario: An old name whose value means nothing

- **WHEN** `[channels.stable]` names `bound_to = 3`
- **THEN** it answers one refusal, naming `bound_to` with `promotes_from` to write

#### Scenario: A binding of acceptance and of the layout

- **WHEN** `[acceptance]` or `[layout]` names `promotes_from` and `bound_to`
- **THEN** it answers two refusals, one for each key

### Requirement: timber check passes no policy that would be refused in force

Each part of the working tree's policy file that a read of the policy in
force refuses SHALL be refused by `timber check` in the same words, whether
an apply reads it or not. So it SHALL read the claims that `[layout]`,
`[upstream]` and every channel require, followed or not, and the keeping
time.

#### Scenario: Each wrong policy file

- **WHEN** a policy file has any one of the faults that the policy's reader refuses in force
- **THEN** `timber check` refuses it in the reader's words

#### Scenario: A layout that no apply reads

- **WHEN** `[layout]` requires a claim of the signer `laptop`, and the file names no signer `laptop`
- **THEN** it refuses, naming `[layout]` and `laptop`
