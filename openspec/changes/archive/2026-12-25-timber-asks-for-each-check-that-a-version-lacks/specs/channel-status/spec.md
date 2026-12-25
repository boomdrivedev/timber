# Spec Delta

## ADDED Requirements

### Requirement: Status gives the command for a missing check

Where a required check is missing, status SHALL answer with the channel's
checks the command that asks for it, `timber qualify <version> --for
<channel>`, with `--component <name>` where the channel names a component.
Where none is missing, it SHALL answer no command.

#### Scenario: A declared component

- **WHEN** `live` of `shop` requires `shop:accessibility`, which is missing of `2.4.0`
- **THEN** its checks carry `timber qualify 2.4.0 --for live --component shop`

#### Scenario: Failed alone

- **WHEN** each check not passed has failed
- **THEN** the checks carry no command

### Requirement: Status shows a check as passed, failed or missing alone

Status SHALL show a required check as passed, failed or missing. It SHALL
not say that a check runs or waits, and SHALL ask the landing to run none.

#### Scenario: A check that was asked for

- **WHEN** `timber qualify` asked for `shop:accessibility`, which now runs, and status is asked
- **THEN** it shows `shop:accessibility` missing with the command, says nothing of a run, and the landing is asked for its results alone

### Requirement: Status counts a move's results only where the move counts

Status SHALL count the results that a channel's newest move names only
where that move counts by its signature, its run and its place in the
chain, as an apply checks them by the same code. The results of any other
move SHALL be judged as if no move had named them. Status SHALL ask no
version's store for this (`offering-is-never-trusting`).

#### Scenario: A forged move beside a failure

- **WHEN** `ci` passed `shop:load-test` at the revision of `2.4.0` and then failed it there, and `live`'s newest move, to `2.4.0`, names that pass and is signed by one the policy names for no move
- **THEN** status shows `shop:load-test` failed by `ci`, and an apply refuses the move

#### Scenario: A forged move that names an expired signer's pass

- **WHEN** `ci`'s identity has expired, and `live`'s newest move names its pass of `shop:load-test` and is signed by one the policy names for no move
- **THEN** status shows `shop:load-test` missing

#### Scenario: A move that counts

- **WHEN** a member whom the policy lets sign it moved `live` to `2.4.0` naming the pass, and `ci` then failed the check there
- **THEN** status shows `shop:load-test` passed by `ci`

#### Scenario: A move whose signature cannot be told

- **WHEN** the signer seam cannot read what it tells the move's signature by
- **THEN** `live`'s checks are unreadable with its words, and the rest of status is answered

## MODIFIED Requirements

### Requirement: A channel's checks print under its line

`timber status` SHALL print under the channel's line the version whose
checks it shows and one line for each required check, with its standing
and its signer, and at the end of a missing one's line the command that
asks for it; `--json` SHALL carry them with the channel as `checks`, the
command as `ask`, and no `checks` for a channel that requires none (57).

#### Scenario: As text and as JSON

- **WHEN** `timber status` is asked as text and with `--json`, and `live` of `shop` requires `shop:load-test`, passed by `ci`, and `shop:accessibility`, missing, of `2.4.0`
- **THEN** the text prints under `live`'s line `2.4.0`, `shop:load-test` passed by `ci` and `shop:accessibility` missing with `timber qualify 2.4.0 --for live --component shop`, the JSON's `checks` carries the same, and `beta` prints and carries none
