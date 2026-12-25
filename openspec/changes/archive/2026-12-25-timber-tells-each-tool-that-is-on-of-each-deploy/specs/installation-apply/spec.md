# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Apply moves no channel and tells nothing after its report`
- TO: `### Requirement: Apply moves no channel and starts nothing after its report`

## MODIFIED Requirements

### Requirement: Apply moves no channel and starts nothing after its report

Apply SHALL move no channel. After it signs its report it SHALL start
nothing and tell no channel: it tells the tools that are on that the deploy
succeeded (`deploy-telling`), and ends. A channel an `after` makes SHALL move
only at the policy's move, `timber follow`
(`an-after-channel-moves-only-to-what-every-environment-last-reported`, <!-- boom: allow environment -->
`the-core-starts-nothing-after-an-offer-or-a-landing`). Its answer SHALL
carry no `after` member.

#### Scenario: A report that a channel comes after

- **WHEN** `second` comes after `first`, and apply converges `first` and signs its report
- **THEN** the drive store holds no new promotion of any channel, `second` stays where it was, and apply's answer carries no `after` member
