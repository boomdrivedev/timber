# Spec Delta

## MODIFIED Requirements

### Requirement: Promote names each check that a version lacks

`timber promote` of a version that does not meet every required check
SHALL be refused, naming the channel, its component, the version, its
revision and each required check not met, as missing or failed, with the
signers that count for it. The refusal SHALL name every such check, and
SHALL be recorded as any refused promotion is. A promote SHALL ask the
landing for no check.

#### Scenario: One missing and one failed

- **WHEN** `timber promote 2.4.0 --to live --component shop` is asked, `live` requires `shop:load-test`, `shop:accessibility` and `shop:scan` from `ci`, and at the version's revision the first passed, the second is not recorded and the third failed
- **THEN** it exits 1, its words name `shop:accessibility` missing and `shop:scan` failed by `ci` and do not name `shop:load-test` as wanting, its JSON carries the same two, and the channel does not move

#### Scenario: An artifact claim lacking too

- **WHEN** the version lacks a required check and an artifact lacks a required rebuild
- **THEN** the refusal names each check it lacks

### Requirement: The refusal gives the command that asks for the missing checks

Where a check is missing, the refusal's words SHALL give the command that
asks for it, `timber qualify <version> --for <channel>`, with `--component
<name>` where the channel names a component. Where every check not met has
failed, the words SHALL give no command and SHALL say that the version
cannot meet it and a later version starts with no check passed.

#### Scenario: A declared component

- **WHEN** a move of `live` to `shop` `2.4.0` is refused with `shop:accessibility` missing
- **THEN** its words give `timber qualify 2.4.0 --for live --component shop`

#### Scenario: A repository that declares no component

- **WHEN** a move of `live` to `2.4.0` is refused with a check missing in a repository that declares no component
- **THEN** its words give `timber qualify 2.4.0 --for live`

#### Scenario: Failed alone

- **WHEN** the one check not met failed
- **THEN** the words name it failed, give no `timber qualify` command, and say a later version starts with no check passed
