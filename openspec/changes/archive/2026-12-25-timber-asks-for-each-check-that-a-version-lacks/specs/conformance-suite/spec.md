# Spec Delta

## ADDED Requirements

### Requirement: The landing's group holds an ask for checks

The landing's group SHALL hold every landing to answering an ask for
checks either with each check once, in the order asked, or refused naming
each. It SHALL hold one that runs checks when asked to unreadable where it
cannot be reached, and an ask to change no answer of checks-at (58, 59).

#### Scenario: A landing that runs checks

- **WHEN** the group runs over the fake landing, and over sluice's with a stand-in for its command
- **THEN** two checks asked for are answered in order, checks-at answers as before, and an ask that cannot be made is unreadable

#### Scenario: A landing that runs none

- **WHEN** the group runs over the plain branch's landing
- **THEN** the ask is refused naming each check
