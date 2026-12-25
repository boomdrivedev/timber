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
