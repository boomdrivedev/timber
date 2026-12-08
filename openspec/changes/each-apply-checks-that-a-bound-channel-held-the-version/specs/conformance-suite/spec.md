## MODIFIED Requirements

### Requirement: Apply over the fakes

A core group, apply, SHALL run the core's apply over the fakes, a
scenario for each requirement of `environment-apply`: the head's move
checked, its signer, where it moves from, a bound channel's history
and its claims, before the target is asked anything; each check that
fails; an empty channel; an unbound profile; an environment already at
the head. They SHALL cite 9, 31, 35, 37, 40, 42, 88, 90 and 136 as each
exercises them (`a-reconciler-verifies-before-every-apply`; rules
core.29, core.33).

#### Scenario: The head applied after its claims are judged

- **WHEN** an environment follows `beta`, whose head was signed by one of `beta`'s promoters asking `ci` for a publish, moves from where its predecessor moved to, and names an index carrying every claim each version requires and every claim the policy for `beta` requires, and the fake target runs another digest
- **THEN** the fake target records one apply of that index and version, after the claims were read, the answer names them, and no chain is appended to

#### Scenario: A wanting claim stops the apply

- **WHEN** the policy for the channel requires a claim the head's index lacks, and in another world the head's index lacks a claim each version requires
- **THEN** each apply is refused naming that claim, and the fake target records no apply

#### Scenario: S9, a stolen build key's move stops the apply

- **WHEN** the head of `beta`'s chain is a promotion asking `ci` signed by `box`, a build host's key the policy lets claim provenance alone
- **THEN** the apply is refused naming `box` and `beta`'s promoters, the fake target is asked nothing, and the fake keeper records a refusal of the act `apply`

#### Scenario: A head that moves from elsewhere stops the apply

- **WHEN** the head of `beta`'s chain names an index it moves from other than the one its predecessor moved to
- **THEN** the apply is refused naming the index the head should move from and the one it names, the fake target is asked nothing, and the fake keeper records a refusal of the act `apply`

#### Scenario: A head its bound channel never held stops the apply

- **WHEN** an environment follows `stable`, bound to `beta`, and the head of `stable`'s chain, signed by a signer its kind names and moving from where its predecessor moved to, moves it to an index no promotion in `beta`'s chain moved to
- **THEN** the apply is refused naming `stable` and `beta`, the fake target is asked nothing, and the fake keeper records a refusal of the act `apply`
