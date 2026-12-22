## MODIFIED Requirements

### Requirement: Follow takes a version, or none for the reports

`timber follow <version>` SHALL take the version, bare of its
component's prefix, `--component` (needed only where more than one is
declared), `--branch` (by default `main`), `--drive` and `--json`, and
ask the core for the policy's move on that version's publish. With no
version it SHALL ask for the policy's move on the reports and the
requirements, `--component` narrowing it to one component's channels.
It SHALL take no channel, and compute no channel, signer or version
(56, core.31).

#### Scenario: A move on a publish as JSON

- **WHEN** `timber follow 0.2.0 --json` runs over the fakes after 0.2.0 is published, `beta` following each publish and the host's signer among its promoters
- **THEN** the printed JSON is the core's answer value for value, naming `beta` moved to 0.2.0's index and the promotion claim's digest, and the exit is 0

#### Scenario: A move on reports as JSON

- **WHEN** `timber follow --json` runs over the fakes, `second` coming after `first` and `first`'s newest report naming 0.4.0's index
- **THEN** the printed JSON is the core's answer value for value, naming `second` moved to 0.4.0's index, and the exit is 0

#### Scenario: A channel named to follow

- **WHEN** `timber follow 0.2.0 --to beta` is run
- **THEN** it exits 2 naming the argument it cannot read, and the core is not asked

#### Scenario: A move on requirements as JSON

- **WHEN** `timber follow --json` runs over the fakes, `stable` auto, bound to `beta` and requiring a soak of `staging` for `48h` that holds for `1.4.1`
- **THEN** the printed JSON is the core's answer value for value, naming `stable` moved to 1.4.1's index, and the exit is 0

### Requirement: Follow exits 0 where every channel moved, was there or was held

`timber follow` SHALL exit 0 where every channel its answer names moved,
was there already, was held or waits, and otherwise with the worst of
the channels' answers, a refusal 1, unreadable 3 and absent 4, as
promote and apply exit (58). An answer made before any channel, as for
a version whose name resolves to nothing, SHALL exit with its own code.

#### Scenario: Every channel there already

- **WHEN** `timber follow 0.2.0` runs a second time
- **THEN** each channel's line says it is there already, nothing is appended, and the exit is 0

#### Scenario: A channel held

- **WHEN** `timber follow` holds `eu`, whose installations disagree, and answers no other channel
- **THEN** the exit is 0

#### Scenario: One of two channels refused

- **WHEN** two channels follow each publish, and the host's signer is among the promoters of the first alone
- **THEN** the first moves, the second's line is refused, and the exit is 1

#### Scenario: A version never published

- **WHEN** `timber follow 0.9.0` runs, and the version's name resolves to nothing
- **THEN** it exits 4 naming the name, and no channel is answered

#### Scenario: No channel takes the prerelease

- **WHEN** `timber follow 1.3.0-pre.2` runs, and no channel of the component takes prereleases
- **THEN** it answers no channel, and the exit is 0

#### Scenario: A channel that waits

- **WHEN** `timber follow` answers `stable` waiting on a soak of `staging`, and answers no other channel
- **THEN** the exit is 0

### Requirement: Follow prints one line for each channel its answer names

`timber follow` SHALL print one line for each channel the core's answer
names, in its order: moved, naming the version and index it moved from
and to and the promotion claim's digest; there already; held, naming
each installation it comes after and what that one last reported;
waiting, naming the version and the requirement it wants; or refused,
absent or unreadable, naming why with the source's words verbatim (57,
58). An answer made before any channel SHALL be printed whole in their
place.

#### Scenario: Two channels follow a release

- **WHEN** `timber follow 1.3.0` runs, and `alpha` and `beta` follow each publish of the component
- **THEN** it prints one line for `alpha` and one for `beta`, each naming the version and index it moved from and to and its claim's digest

#### Scenario: A channel whose installations disagree

- **WHEN** `timber follow` runs, and `eu` comes after `us` and `asia`, which last reported 0.4.0 and 0.3.0
- **THEN** `eu`'s line says it is held, naming `us` at 0.4.0 and `asia` at 0.3.0

#### Scenario: A signer that may not move the channel

- **WHEN** `timber follow 0.2.0` runs on a host whose signer is not among `beta`'s promoters
- **THEN** `beta`'s line is refused naming the host's signer and `beta`'s promoters, and nothing is appended

#### Scenario: stable waits on its soak

- **WHEN** `timber follow` runs, and `stable` waits for `1.4.3` on a soak of `staging` for `48h` that has run `20h`
- **THEN** `stable`'s line says it waits, naming `1.4.3`, the soak of `staging`, `48h` and `20h`

## ADDED Requirements

### Requirement: Policy words each requirement in its kind's words

`timber policy` SHALL word each claim a channel requires by its kind
and what it names: a verdict of its check, a test of its suite on its
installation, a report of its installation, and a soak as `soak of
<installation> for <soak time>`, each by its signers; and with `--json`
SHALL print each with its suite, installation and soak time as the
core answers them (57, C.10).

#### Scenario: stable's suite and soak

- **WHEN** `timber policy` runs at a head whose `[channels.stable]` requires a test of `e2e` on `staging` by `qa` and a soak of `staging` for `48h` by `deployer`
- **THEN** `stable`'s lines show `test of e2e on staging by qa`, then `soak of staging for 48h by deployer`

#### Scenario: eu's report of us

- **WHEN** `timber policy` runs at a head whose `eu` comes after `us` and names no `soak_time`
- **THEN** `eu`'s lines show `report of us` by the signers that may claim a report
