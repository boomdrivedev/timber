# Spec Delta

## MODIFIED Requirements

### Requirement: The policy's move is checked as every move is

Before it signs anything for a channel, the policy's move SHALL make the
check of a move (`move-checks`): its signer checked for its kind, the
version's build record, the version judged against the claims each
version requires and then the channel's own, and the index it moves
from. A claim found wanting SHALL refuse that channel naming the claim,
with nothing signed or appended for it
(`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: A channel's own policy refuses

- **WHEN** `beta` follows each publish and requires a review that `0.2.0` does not carry, and `timber follow 0.2.0` runs
- **THEN** `beta` does not move, and the answer for `beta` is refused naming the required review

#### Scenario: A claim each version requires is wanting

- **WHEN** the claims each version requires are a verdict of `test` from `landing`, `0.2.0`'s first output carries none, and `timber follow 0.2.0` runs
- **THEN** `beta` does not move, its answer is refused naming the first output and the required verdict, and nothing is signed or appended

#### Scenario: A version main's workflow did not build

- **WHEN** `0.2.0` was published from a laptop whose key the policy lets claim provenance, and `timber follow 0.2.0` runs in a run of main's workflow
- **THEN** `beta` does not move, its answer is refused naming the first artifact and its build record, and nothing is signed or appended

### Requirement: The policy's move is signed by one of the channel's promoters

The policy's move SHALL be signed by the host's signer, main's CI job's
workflow identity in a run on the governed branch, which SHALL be among
the channel's promoters (9, C.9,
`a-channel-move-is-signed-by-whoever-makes-it`). Where it is not, that
channel's answer SHALL be refused naming the host's signer and the
channel's promoters, before anything is signed, and nothing SHALL be
appended for it. A policy that lets no signer claim a promotion moves no
channel.

#### Scenario: A following channel the host may not promote

- **WHEN** the hand-declared `edge` moves on each publish and its policy names `release` as its one promoter, and the host signing as `main` runs `timber follow 0.2.0`
- **THEN** `beta` moves, `edge` does not, and the answer for `edge` is refused naming `main` and `release`

#### Scenario: A host that is no promoter of a channel an after makes

- **WHEN** the host running `timber follow` signs as a signer that is not among `second`'s promoters
- **THEN** the answer for `second` is refused naming the host's signer and the promoters, and nothing is appended

#### Scenario: A policy that lets no signer claim a promotion

- **WHEN** `[signers]` lets no signer claim a promotion, and `timber follow 0.2.0` runs
- **THEN** the answer for `beta` is refused naming the host's signer and that `beta` has no promoter, and no channel moves

#### Scenario: main's workflow signs beta's move

- **WHEN** the policy lists `main` by `https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main` among `beta`'s promoters, and `timber follow 0.2.0` runs in a run of that workflow on `main` whose host binds `[signing]` to the job's workflow identity as `main`
- **THEN** `beta`'s promotion is signed with a certificate for that identity, carries its certificate and the log's entry, names `ci` as its asker's kind, and counts at an apply of an environment on `beta`
