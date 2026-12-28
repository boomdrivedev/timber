# Spec Delta

## ADDED Requirements

### Requirement: A repeat publish takes a claim of either form as made

A repeat publish of a version whose index carries this signer's link, in
either form, naming the same revision and the same verdicts, SHALL sign no
second link and SHALL answer that one. A layout policy in either form that
requires the same claims SHALL be signed no second time (10, 113).

#### Scenario: A version published by a newer timber

- **WHEN** a version whose link and layout policy are in the form that stays is published again at the same revision
- **THEN** its index carries one link and one layout policy, and the answer names that link

#### Scenario: A layout policy with a member added later

- **WHEN** an index carries two layout policies that require the same claims, one of them with a member that timber does not know
- **THEN** a consumer's layout reads them as one policy
