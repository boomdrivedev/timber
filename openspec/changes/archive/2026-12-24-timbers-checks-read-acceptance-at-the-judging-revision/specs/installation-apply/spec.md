# Spec Delta

## MODIFIED Requirements

### Requirement: Apply judges the head's claims before it hands over the version

The core SHALL judge (`move-checks`) the head's index by the claims each
version requires, and then by those the policy for the installation's
channel requires at the landed head, once every other check of its move
is made and before the target is handed anything. A claim found wanting
SHALL refuse the apply naming it, the target asked to apply nothing
(42, 58, rule core.29, `a-reconciler-verifies-before-every-apply`). No
apply path SHALL skip the judgment.

#### Scenario: A head whose claim is wanting

- **WHEN** the policy for `stable` requires a rebuild by `box`, and the index `stable`'s head names carries none
- **THEN** the apply is refused naming the rebuild and `box`, and the target was asked to apply nothing

#### Scenario: A head wanting a claim each version requires

- **WHEN** `[acceptance]` at the judging revision of the version `stable`'s head names requires provenance by `laptop`, and the index carries an acceptance the gate signed before and no provenance by `laptop`
- **THEN** the apply is refused naming the provenance and `laptop`, and the target was asked to apply nothing

## ADDED Requirements

### Requirement: An acceptance landed after a move stops no apply

An apply SHALL ask the version at its channel's head no claim that
`[acceptance]` adds in a landing after the version's own
(`each-check-of-a-move-works-out-the-acceptance`).

#### Scenario: A check added after the move

- **WHEN** `stable` moved to `0.2.0`, and the branch then lands a revision whose `[acceptance]` adds a verdict `0.2.0` lacks
- **THEN** an apply of an installation on `stable` hands the target `0.2.0`
