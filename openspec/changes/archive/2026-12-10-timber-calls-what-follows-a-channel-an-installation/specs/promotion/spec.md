## MODIFIED Requirements

### Requirement: A person's move of a channel an after makes is refused

A person's move asked of a channel an `after` makes SHALL be refused,
naming the channel and the installations it comes after, since only the
policy's move moves it, on their reports
(`an-after-channel-moves-only-to-what-every-environment-last-reported`,
37, 43, C.10, rule core.72). It SHALL be refused before the channel's
chain is read, with nothing signed or appended, whoever signs, among
them the channel's own promoters and approvers.

#### Scenario: Asked ahead of what first last reported

- **WHEN** `first` reported `0.4.0`, then was moved back and reported `0.3.0`, the policy's move moved `second` to `0.3.0`, and the host signing as one of `second`'s promoters asks `timber promote 0.4.0 --to second`
- **THEN** the promotion is refused naming `second` and `first`, nothing is appended, and `second` stays at `0.3.0`
