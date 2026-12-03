## MODIFIED Requirements

### Requirement: The layout keeps the store's contract in the conformance suite

The layout store SHALL pass every scenario of the conformance suite's
store group, each on a fresh layout in a temporary directory, in the
profile's own tests, in `check-fast` (93, core.33).

#### Scenario: The store group over a layout

- **WHEN** the suite's store group runs over the layout store, a new layout in a temporary directory for each scenario
- **THEN** the report names the layout's profile and every scenario passes
