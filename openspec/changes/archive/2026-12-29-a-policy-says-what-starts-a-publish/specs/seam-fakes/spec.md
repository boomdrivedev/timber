# Spec Delta

## ADDED Requirements

### Requirement: The fake policy answers what starts a publish as a test sets it

The fake policy SHALL answer what starts a publish, with a build's project and
region, as a test sets it at a revision and for the checkout, each on its own,
and none where the test sets none. It SHALL record each call and let a test
script its answer unreadable.

#### Scenario: Set at a revision

- **WHEN** a test sets the kind `timber/publish` at a revision, and nothing for the checkout
- **THEN** the fake policy answers the kind at that revision, and none for the checkout
