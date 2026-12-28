# Spec Delta

## ADDED Requirements

### Requirement: A signer's listing carries the installations its reports count for

A signer as a policy names it SHALL carry the installations its reports
count for, each as the policy writes it, or none where the policy names
none, which is every installation
(`a-report-signer-that-names-installations-counts-only-for-them`). A
listing with none SHALL be written with the bytes it had before.

#### Scenario: Written and read back

- **WHEN** a listing that names `control-plane.staging` is written as JSON and read back
- **THEN** it is the same listing, naming `control-plane.staging`

#### Scenario: A listing with no list

- **WHEN** a listing that names no installations is written as JSON
- **THEN** it holds no `installations` member, and JSON written before the member reads as that listing
