# Spec Delta

## ADDED Requirements

### Requirement: The fake signer lists a scripted identity by a key

A test SHALL be able to script an identity of the fake signer as listed by a
key, and the fake SHALL then say that its listing names a key. An identity not
so scripted SHALL be told as none, so a test that scripts neither a key nor a
run still sees its policy's move refused as made in no run.

#### Scenario: A computer scripted

- **WHEN** a test scripts `studio` as listed by a key, and the fake signs a promotion as `studio`
- **THEN** the fake says that `studio`'s listing names a key, and verify names `studio` and no run

#### Scenario: An identity not scripted

- **WHEN** the fake is asked of the listing of `desk`, which no test scripted
- **THEN** it says that the listing names no key

### Requirement: The fake landing names the signed results a test scripts

A test SHALL be able to script the signed results that a landed revision's
commit names, each by its check, its system and its digest. Landed SHALL
answer them for that revision, as last fetched too, and none for any other.

#### Scenario: A landing scripted with a result

- **WHEN** a test lands `7b0e3d9` on `main` naming a result of `site:release`, and landed is asked of it, from the source and then as last fetched
- **THEN** both answers name that result
