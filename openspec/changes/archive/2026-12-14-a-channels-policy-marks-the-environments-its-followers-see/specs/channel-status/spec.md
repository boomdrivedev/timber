## ADDED Requirements

### Requirement: Each channel shows the installations its followers see

Status SHALL answer, with each channel it shows, the installations its
followers see as the policy's channels answer them at the landed head,
in that order, and none where it names none
(`a-follow-carries-where-the-publisher-runs-each-version`). It SHALL
show every installation the policy declares whether a channel's
followers see it or not, since status is the publisher's own read.

#### Scenario: Stable's followers see production

- **WHEN** the policy at the landed head declares `production` and `staging`, and `stable` names `production` as the installation its followers see
- **THEN** status answers `stable` with `production` as the installation its followers see, and both installations in its installations part

### Requirement: The installations a channel's followers see on the command line

`timber status` SHALL print the installations a channel's followers see
on the channel's line, after its policy, binding and prereleases, as
`followers see` then the names joined by `and`, and nothing of it for a
channel whose followers see none; `--json` SHALL carry them with the
channel as `followers_see`, as the policy's channels answer writes it,
and no `followers_see` for a channel that names none (57).

#### Scenario: Two channels, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json`, and the policy's `stable` names `production` and `staging` as the installations its followers see while `beta` names none
- **THEN** the text prints `followers see production and staging` on `stable`'s line and nothing of it on `beta`'s, and the JSON carries `stable`'s `followers_see` as `["production", "staging"]` and no `followers_see` for `beta`
