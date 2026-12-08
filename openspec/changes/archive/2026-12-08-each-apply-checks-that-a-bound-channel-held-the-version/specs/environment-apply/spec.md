## ADDED Requirements

### Requirement: Apply checks that a bound channel held the head's version

Where the environment's channel is bound to another, the core SHALL
check, before the target is asked anything, once the head's signer and
where it moves from are checked and before its version is judged, that
the bound channel's chain holds a promotion to the index the head moved
to (37, `move-checks`, `a-reconciler-verifies-before-every-apply`). A
head it never held SHALL refuse the apply naming the channel and the
channel it is bound to, recorded as a refusal of the act `apply`.

#### Scenario: A head stable's bound channel never held

- **WHEN** `stable` is bound to `beta`, and the head of `stable`'s chain, signed by a signer the policy names for its kind and moving from where its predecessor moved to, moves it to an index no promotion in `beta`'s chain moved to
- **THEN** the apply is refused naming `stable` and `beta`, the target is asked nothing, and the fake keeper records one refusal of the act `apply` naming the environment, the version and the refusal's words

#### Scenario: A head beta held and has since left

- **WHEN** `stable` is bound to `beta`, `beta`'s chain moved to `i1` and then to `i2`, the head of `stable`'s chain moves it to `i1` and counts for its kind, and every claim the policy requires is held
- **THEN** the target is handed `i1`

#### Scenario: The head of a channel an after makes

- **WHEN** `second` comes after `first`, and the head of `second`'s chain is a policy's move to an index no promotion in `first`'s chain moved to
- **THEN** the apply of `second` is refused naming `second` and `first`, and the target is asked nothing

#### Scenario: Where the head moves from is checked first

- **WHEN** `stable` is bound to `beta`, and the head of `stable`'s chain both names an index it moved from other than the one its predecessor moved to and moves to an index `beta`'s chain never held
- **THEN** the apply is refused naming the index the head should move from and the one it names, and `beta`'s chain is not read

#### Scenario: A channel bound to none reads no other chain

- **WHEN** the environment follows `beta`, which moves on each publish, and its head counts
- **THEN** the apply reads no chain but `beta`'s

## MODIFIED Requirements

### Requirement: Apply judges the head's claims before it hands over the version

The core SHALL judge (`move-checks`) the claims each version requires
and then those the policy for the environment's channel requires, at
the landed head, of the head's index, once every other check of its
move is made and before the target is handed anything; a claim found
wanting SHALL refuse the apply naming that claim, the target asked to
apply nothing (42, 58, rule core.29,
`a-reconciler-verifies-before-every-apply`). No apply path SHALL skip
the judgment.

#### Scenario: A head whose claim is wanting

- **WHEN** the policy for `stable` requires a rebuild by `box`, and the index `stable`'s head names carries none
- **THEN** the apply is refused naming the rebuild and `box`, and the target was asked to apply nothing

#### Scenario: A head wanting a claim each version requires

- **WHEN** `[acceptance]` requires provenance by `laptop` of each version, and the index `stable`'s head names carries an acceptance the gate signed before and no provenance by `laptop`
- **THEN** the apply is refused naming the provenance and `laptop`, and the target was asked to apply nothing

### Requirement: Apply checks the head moves from where its predecessor moved to

Before the target is asked anything, the core SHALL check that the head
promotion moves from the index the claim before it in the chain moved
to, or from nothing where it is the chain's first (35, 105,
`move-checks`). A head that names another SHALL refuse the apply naming
the index it should move from and the one it names, the target asked
to apply nothing.

#### Scenario: A head that moves from elsewhere

- **WHEN** `beta`'s chain holds a move to `i1` and then a head that names `i0` as the index it moved from
- **THEN** the apply is refused naming `i1` and `i0`, and the target is asked nothing

#### Scenario: A first move that names where it moved from

- **WHEN** `beta`'s chain holds one claim, which names `i0` as the index it moved from
- **THEN** the apply is refused naming nothing as where it should move from, and `i0`, and the target is asked nothing

#### Scenario: A first move from nothing

- **WHEN** `beta`'s chain holds one claim, moving it from nothing to `i1`, its signer counts and every claim the policy requires is held
- **THEN** the target is handed `i1`
