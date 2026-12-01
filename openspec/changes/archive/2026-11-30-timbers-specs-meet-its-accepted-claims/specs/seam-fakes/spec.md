## ADDED Requirements

### Requirement: The fake policy answers the declarations a test sets

The fake policy SHALL answer declarations with what a test set for
every revision or for one, and with the one component `repository` over
every path under the given rule, with no output and no task, at a
revision given none; the call SHALL be recorded and faultable as
policy-for and channels are
(`the-policy-seam-answers-the-repositorys-declarations`).

#### Scenario: Declarations set for one revision

- **WHEN** a test sets declarations naming `lib` and `app` at one revision, and the core asks declarations at that revision and at another
- **THEN** the first answer is `lib` and `app` as set, and the second the one component `repository`, each call recorded

#### Scenario: Declarations made to fail

- **WHEN** a test scripts declarations to answer unreadable
- **THEN** declarations answer unreadable carrying the scripted words, and the call is recorded

### Requirement: The fake signer reads every listing but those a test names

The fake signer SHALL answer reads that it reads every listing, except a
listing whose verifier a test named as one it does not read; the call
SHALL be recorded (`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A listing the test named

- **WHEN** a test names `hello` as a listing the fake signer does not read, and reads is asked of `hello` and of `a public key`
- **THEN** the first is answered not read and the second read, each call recorded
