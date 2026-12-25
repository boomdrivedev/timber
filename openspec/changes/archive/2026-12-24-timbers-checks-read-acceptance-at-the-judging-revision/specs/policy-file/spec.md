# Spec Delta

## ADDED Requirements

### Requirement: The profile answers the signers the file names

The profile SHALL answer the signers of `[signers]` at a revision, in the
file's order, each as the claims that name it carry it, and none where
the revision holds no file. A file that cannot be read SHALL answer
unreadable naming the file and the revision, with the parser's words.

#### Scenario: Signers in the file's order

- **WHEN** the file names `[signers.main]` and then `[signers.laptop]`, and a channel's claim names `laptop`
- **THEN** the profile answers `main` and then `laptop`, and `laptop` is the entry that the channel's claim carries

#### Scenario: No layout table that reads

- **WHEN** the file's `[layout]` cannot be read, and its `[signers]` can
- **THEN** the profile answers the signers

#### Scenario: A file that cannot be read

- **WHEN** the file at the revision is not well formed
- **THEN** the answer is unreadable naming the file and the revision
