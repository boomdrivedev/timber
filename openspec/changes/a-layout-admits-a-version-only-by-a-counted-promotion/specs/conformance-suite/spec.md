## ADDED Requirements

### Requirement: The layouts' group holds a promotion counted as its move

The layouts' group SHALL hold over the fakes, below its marker, citing
47 and 9, that a promotion satisfies a promotion a layout's policy
requires only as each apply counts its move: a `ci` move made in a run
on the branch the sync runs for, with the version's build record, and a
`person` move signed by a member. Each promotion the group attaches to
admit a version SHALL so count
(`a-given-layout-admits-what-a-counted-move-reached`).

#### Scenario: A ci promotion counted as its move over the fakes

- **WHEN** the fake policy answers a given policy for layouts requiring a promotion by `main`, the clone is synced for `main`, and four pinned versions' indexes each carry a promotion by `main` naming `ci`: the first made in a run on `main` with `main`'s provenance made in that run on each artifact, the second the same with its artifact carrying no such provenance, the third made in no run, and the fourth made in a run on `dev`
- **THEN** the first is held under the consumer's given, and the other three are each refused naming the promotion as the claim found wanting, the words naming the artifact with no build record, the move made in no run, and the run on `dev`

#### Scenario: A person promotion counted as its move over the fakes

- **WHEN** the fake policy answers a given policy for layouts whose file names `chuck`, a member under `acme`, and `desk`, listed by a host key, for promotion, the fake signer tells `chuck`'s signatures as a member's, and two pinned versions' indexes carry a promotion naming `person`, one by `chuck` and one by `desk`, neither version's artifact carrying a provenance made in a run
- **THEN** the first is held under the consumer's given, and the second is refused naming the promotion as the claim found wanting, the words naming `desk` and that a person's move is signed by a member
