# Spec Delta

## ADDED Requirements

### Requirement: The reader's own files are held to the proof

The reader MAY give any number of files. For each, the check SHALL compare the
SHA-256 of its bytes with the one that the proof gives for the version's file of
the same name. It SHALL answer each file apart, as one that matches or as
refused, and the exit SHALL be 0 only where each file matches, the last move
counts and nothing is not checked.

#### Scenario: A download that is the version's

- **WHEN** a reader gives `web.tar.gz` with the bytes that the version holds, and the last move counts
- **THEN** the answer says that `web.tar.gz` matches, and the exit is 0

#### Scenario: Right bytes of a version that does not count

- **WHEN** `web.tar.gz` has the bytes that the proof gives, and the last move is refused
- **THEN** the answer says that the file matches the proof, says that the move is refused and why, and the exit is 1

#### Scenario: No file given

- **WHEN** the reader gives no file
- **THEN** the proof is checked as before, and the answer names no file as given

### Requirement: A refused file is named with the reason

The answer SHALL name each file that is refused and say why: that its SHA-256 is
another than the one that the proof gives, with both; or that the version has no
file of its name, with the names that it has. Where the bytes are those of
another file of the version, it SHALL name that file.

#### Scenario: A changed program

- **WHEN** one byte of `web.tar.gz` was changed
- **THEN** `web.tar.gz` is refused naming its own SHA-256 and the one that the proof gives, and the exit is 1

#### Scenario: Another system's program under this one's name

- **WHEN** the file named `shop-x86_64-linux.tar.gz` holds the bytes of the version's `shop-aarch64-linux.tar.gz`
- **THEN** it is refused, saying that its bytes are those of `shop-aarch64-linux.tar.gz`

#### Scenario: A file that the version lacks

- **WHEN** the reader gives `extra.tar.gz`, and the version holds `web.tar.gz` alone
- **THEN** it is refused, saying that the version has no `extra.tar.gz` and has `web.tar.gz`

#### Scenario: One wrong file of two

- **WHEN** the reader gives two files, and one has other bytes
- **THEN** the answer says that the one matches and that the other is refused, and the exit is 1

### Requirement: A file that is not there is told apart from a wrong one

A given file, a proof or a policy file that is not there SHALL be answered
absent, and one that cannot be read, unreadable, each naming the file by the
path that the reader gave. Neither SHALL be told as refused.

#### Scenario: A proof that was not downloaded

- **WHEN** the reader names `timber-proof.json`, which is not in the folder
- **THEN** the answer is absent, naming the proof and `timber-proof.json`, and the exit is 4

#### Scenario: A program that was not downloaded

- **WHEN** the reader gives `web.tar.gz`, which is not in the folder
- **THEN** the answer is absent naming `web.tar.gz`, and the exit is 4

### Requirement: The guide shows the whole check of a download

The guide SHALL show how a person checks a program from a release with a
released timber: what to download, a policy file to copy that names the
project's workflow, the command, and the answer of a right file and of a changed
one. It SHALL say where the reader takes the policy from, what the check cannot
show, and that a public release makes the version's signed records and the names
of their signers public.

#### Scenario: A reader with a new computer

- **WHEN** a person who has timber's program alone follows the guide's part on a download
- **THEN** each file that they need is in the release or written out in the guide, and no step signs in anywhere
