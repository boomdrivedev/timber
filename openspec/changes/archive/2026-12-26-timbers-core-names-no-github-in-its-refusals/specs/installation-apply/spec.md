# Spec Delta

## ADDED Requirements

### Requirement: The refusal of a key's place is held word for word

A test SHALL hold the whole sentence of each refusal that an apply gives
where it cannot tell the place of a key: the policy holds no `[secrets]`, no
address is kept, or the kept one is another. It SHALL hold each for an
installation that `github-actions` runs and for one that a host applies, as
the command line prints it.

#### Scenario: No store, in a job

- **WHEN** `web/live`, run by `ci = "github-actions"`, reads a key, and the policy holds no `[secrets]`
- **THEN** `timber apply` and `timber check` each say "web/live reads a key, and the policy holds no [secrets], which says where its keys are: write [secrets] with store, their address, and sign_in, the names of what opens it, land it, and run timber init on a machine that is signed in to GitHub"

#### Scenario: No store, on a host

- **WHEN** `web/live`, run by a kind, reads a key, and the policy holds no `[secrets]`
- **THEN** `timber apply` and `timber check` each say the same sentence, ending "and run timber init on the machine that applies it"

#### Scenario: None kept, in a job

- **WHEN** the policy gives `web/live`, run by `ci = "github-actions"`, the address `vault://b/web-live`, and none is kept
- **THEN** the apply says "the policy says that the keys of web/live are at vault://b/web-live, and GitHub keeps none for it: check that address, and run timber init on a machine that is signed in to GitHub, which keeps it"

#### Scenario: Another kept, in a job

- **WHEN** the same installation has `vault://a/web-live` kept for it
- **THEN** the apply says "the policy says that the keys of web/live are at vault://b/web-live, and the one kept where it runs is vault://a/web-live: check that address, and run timber init on a machine that is signed in to GitHub, which keeps it"

#### Scenario: None kept, on a host

- **WHEN** a kind runs `web/live`, the policy gives it `vault://b/web-live`, and none is kept
- **THEN** the apply says "the policy says that the keys of web/live are at vault://b/web-live, and this machine keeps none for it: check that address, and run timber init on this machine, which keeps it"
