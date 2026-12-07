## ADDED Requirements

### Requirement: A refused apply is recorded

An apply the core answers refused SHALL be recorded through the keeper
as a refusal of the act `apply`, naming the environment, its component,
the channel it follows, the version and index it was to apply, the
refusing source and its words verbatim. An apply answered unreadable
SHALL record none. A keeper that cannot record it SHALL leave apply's
answer as it is, with the keeper's words beside it.

#### Scenario: A head whose claims are wanting

- **WHEN** apply judges the head of `srv`'s channel and a claim its policy requires is wanting
- **THEN** apply answers refused naming the claim, nothing is handed to the target, and the fake keeper records one refusal of the act `apply` naming `srv`, the version and the claim's words
