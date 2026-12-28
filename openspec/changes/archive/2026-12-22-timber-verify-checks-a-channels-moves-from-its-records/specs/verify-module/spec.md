# Spec Delta

## ADDED Requirements

### Requirement: The module checks a channel's moves

The module SHALL export `moves(records, sigstore, at)`. `records` is the
JSON text of the anchors and the records of the check of one channel's
moves (`followed-moves`), `sigstore` the text of the Sigstore trusted root
that the caller trusts, empty for the public-good instance, and `at` the
moment in RFC 3339. It SHALL give that check's answer as JSON text, in the
form of timber's other answers.

#### Scenario: A channel whose moves count

- **WHEN** the module is given a channel's records whose every move counts
- **THEN** its answer is ok and names each move counted

#### Scenario: The public-good instance

- **WHEN** `sigstore` is empty, and a policy record was signed under another Sigstore instance
- **THEN** the answer is refused naming that record's digest

### Requirement: An input of the moves' check that does not read is named

The module SHALL throw no error for any input of `moves`. An input that
does not read SHALL be answered unreadable, naming `records`, `sigstore`
or `at`, with the reason, and no move SHALL be checked.

#### Scenario: Records that are an array

- **WHEN** `records` is `[]`
- **THEN** the module answers unreadable, naming `records`

#### Scenario: A trusted root of no form

- **WHEN** `sigstore` is `{`
- **THEN** the module answers unreadable, naming `sigstore`

#### Scenario: No moment

- **WHEN** `at` is `yesterday`
- **THEN** the module answers unreadable, naming `at`

### Requirement: Both builds are held to the example channels

The crate SHALL keep example channels, each with its records, its trusted
root, its moment and its answer, and no private key. The crate's native
tests and bun's test of the module SHALL each replay every example, and
SHALL fail, naming the example and the first line that differs, where an
answer is not the example's.

#### Scenario: The examples in both builds

- **WHEN** `verify:test` and `verify:module` run
- **THEN** each replays every example channel, and each answer is the example's text

#### Scenario: An answer that differs

- **WHEN** an example channel's `answer.json` is changed by one character
- **THEN** both tasks fail, naming that example and the line
