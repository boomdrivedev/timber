# Spec Delta

## ADDED Requirements

### Requirement: The fakes answer the store and the kept address a test sets

The fake policy SHALL answer, at every revision, the store and the sign-in
names that a test sets, and none where it sets none. A fake SHALL answer
the kept address that a test sets for an installation, and none where it
sets none. Each SHALL record its calls and let a test script its answer
unreadable.

#### Scenario: A store and an address set

- **WHEN** a test sets the store `awssm://eu-west-1` and the same address as kept for `site/live`, and the core applies `site/live`
- **THEN** each fake answers what was set, and the calls name the revision and the installation
