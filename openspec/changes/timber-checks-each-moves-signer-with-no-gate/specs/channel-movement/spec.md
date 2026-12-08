## ADDED Requirements

### Requirement: A given channel's promoters sign the policy's moves of it

The policy for a channel the givens hold and the table in force lists
SHALL name as its promoters, who sign the policy's moves of it, the
signers `[signers]` lets claim a promotion, a key among them standing
for main's CI job (`a-channel-move-is-signed-by-whoever-makes-it`),
whatever a line under the channel names; a policy's move of it signed by
any other signer SHALL be refused naming the promotion and those signers
(9, 116).

#### Scenario: Main's CI job moves beta

- **WHEN** the policy file names `main` with kinds `promotion` alone and writes no channel, and `timber follow` signing as `main` runs on a published version
- **THEN** `beta` moves, and its promotion claim is made by `main`, naming `ci` as its asker's kind

#### Scenario: A line naming another signer

- **WHEN** `[signers]` lets `main` alone claim a promotion, `[channels.beta]` requires a verdict signed by `laptop`, and `timber follow` signing as `laptop` runs on a published version
- **THEN** `beta`'s move is refused naming the promotion and `main`, and nothing is appended

### Requirement: The policy's move and the ledger learn a channel through the answer

The policy's move SHALL find the channels that follow each publish, and
each move the channel, its binding and who may sign it, only through
the policy seam's channels answer and policy for each channel, reading
no key of the policy file themselves (131, core.1, core.2).

#### Scenario: The policy's move over a fake policy

- **WHEN** `timber follow` runs on a published version over a fake policy that lists `edge` moving on each publish, and a repository whose history holds no policy file
- **THEN** `edge` moves, and nothing of the repository's history but its landed head and its tags is read

## MODIFIED Requirements

### Requirement: Each channel says how it moves

The policy SHALL answer, of every channel it lists, exactly one of
three ways it moves: on each publish, by the policy's move
(`timber follow`) once the version carries every claim the policy
requires (`a-channel-move-is-signed-by-whoever-makes-it`); by a
promotion alone; or bound, naming the channel of the same component it
is bound to (37, 83, 125, 131). A channel that moves on each publish
SHALL never be bound, and SHALL say whether it takes prereleases as
well as releases (C.10).

#### Scenario: Three channels, three ways

- **WHEN** a repository's policy lists `beta` moving on each publish, `edge` moving by promotion alone and `stable` bound to `beta`
- **THEN** the channels answer says so of each, and only `stable` names a channel it is bound to

#### Scenario: A following channel that takes prereleases

- **WHEN** a repository's policy lists `beta` moving on each publish and `alpha` moving on each publish with prereleases
- **THEN** the channels answer says `alpha` takes prereleases and `beta` takes releases alone

#### Scenario: A following channel that is bound

- **WHEN** a policy file declares a channel both moving on each publish and bound to another
- **THEN** the channels answer is unreadable naming the channel's table, and no channel of it is listed

### Requirement: The givens are a fragment beneath the file

The given channels SHALL be a policy fragment in the policy file's own
form, shipped with timber as data in the policy profile's directory
and laid beneath the repository's file, the two read as one table in
force by every answer the profile gives (C.10). The fragment SHALL hold
the channels "The given channels the fragment holds" names, and declare
those "Every component has the givens not held, with no line written"
names.

#### Scenario: A repository that writes no channel

- **WHEN** the policy file at a revision declares the components `lib` and `web` and no channel
- **THEN** the channels answer is `beta` of `lib` and of `web`, each moving on each publish, and `stable` of each, bound to its component's `beta`, and neither `alpha` nor `lts`

#### Scenario: A given's policy with no line written

- **WHEN** the policy file writes no channel and names `main` as a signer that may claim a promotion, and the policy for `beta` and for `stable` is asked
- **THEN** each answers no claim of its own, with `main` as its promoter, `stable` naming `beta` as the channel it is bound to, and neither is absent

#### Scenario: A repository with no policy file

- **WHEN** the revision holds no policy file
- **THEN** the channels answer is `beta` and `stable` of the one component, `stable` bound to `beta`

#### Scenario: Another fragment

- **WHEN** the profile is given, in place of the shipped fragment, one holding only `edge` moving on each publish, and the revision holds no policy file
- **THEN** the channels answer is `edge` alone, and the policy's move moves `edge` on a publish with nothing else changed

### Requirement: One line switches a held given on

A repository SHALL switch on a channel the fragment holds by writing
that channel's table, `[channels.<name>]` or
`[channels.<component>.<name>]`, empty or with lines, since its keys
are already written beneath (C.10). Writing the table SHALL be the only
switch: no key switches a channel on or off, and nothing SHALL turn
`beta` or `stable` off. A held channel the repository does not write
SHALL not be listed, SHALL have no policy, and SHALL be named by no
binding or environment.

#### Scenario: alpha switched on

- **WHEN** the file declares no component and holds `[channels.alpha]` and nothing under it
- **THEN** the channels answer lists `alpha` moving on each publish with prereleases beside `beta` and `stable`, and the policy for `alpha` names the signers `[signers]` lets claim a promotion as its promoters

#### Scenario: lts of one component

- **WHEN** the file declares `lib` and `web` and holds `[channels.lib.lts]`
- **THEN** `lts` of `lib` is listed bound to `stable` of `lib`, and no `lts` of `web` is listed

#### Scenario: A held channel not written

- **WHEN** the file writes no `alpha`, and an environment names `channel = "alpha"`
- **THEN** the channels are unreadable naming the environment's table and `alpha`, and the policy for `alpha` alone is absent naming the channel

#### Scenario: A key that would switch a given off

- **WHEN** `[channels.beta]` names `on = false`
- **THEN** the channels are unreadable naming `[channels.beta]` and `on`, and saying that writing a channel's table is the switch and that `beta` and `stable` stay on

### Requirement: The same line overrides a given

A key the repository writes in a given channel's table SHALL replace
the fragment's key: `on_each_publish` or `bound_to` SHALL replace how
the channel moves, both keys together; `prereleases` SHALL replace
whether a following channel takes prereleases; `require` SHALL add
claims, asked after those each version requires; and `approvers` SHALL
narrow who may sign a person's move of it (C.10). No line SHALL widen
who signs (`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: A line that adds a claim

- **WHEN** `[channels.stable]` requires a rebuild claim from `verifier`
- **THEN** the policy for `stable` requires the rebuild alone, which a check of a move asks after the claims each version requires, and `stable` is still bound to `beta`

#### Scenario: stable bound to alpha

- **WHEN** `[channels.alpha]` is written and `[channels.stable]` names `bound_to = "alpha"`
- **THEN** `stable` is listed bound to `alpha`, and its policy names `alpha` as the channel it is bound to

#### Scenario: beta made a promotion alone

- **WHEN** `[channels.beta]` names `on_each_publish = false`
- **THEN** `beta` is listed moving by a promotion alone, and no channel follows each publish

#### Scenario: beta taking prereleases

- **WHEN** `[channels.beta]` names `prereleases = true`
- **THEN** `beta` is listed moving on each publish with prereleases, and `stable` is still bound to `beta`

#### Scenario: A cycle of bindings

- **WHEN** `[channels.beta]` names `bound_to = "stable"` while `stable` is bound to `beta`
- **THEN** the channels are unreadable naming a table of the cycle

### Requirement: Who may ask for a channel

A channel moved by an asking, one that moves by a promotion alone, is
bound, or is made by a manual environment, SHALL be moved by a person's
move signed by any signer `[signers]` lets claim a promotion, a key
standing for the person, unless its table names `approvers`, signers
the policy names, and then only by one of them (C.10). The same key
under a given SHALL narrow who may ask for it, and SHALL never widen
who signs (`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: stable narrowed to one asker

- **WHEN** `[signers.ops]` and `[signers.desk]` may both claim a promotion, `[channels.stable]` names `approvers = ["ops"]`, and the host signing as `desk` promotes to `stable` a version `beta` has held
- **THEN** the promotion is refused naming `desk` as the asker and `ops` as who may ask, and nothing is signed or appended

#### Scenario: The approver asks

- **WHEN** the same policy, and the host signing as `ops` promotes to `stable` a version `beta` has held
- **THEN** `stable` moves, its claim made by `ops`, naming `ops` as who asked and `person` as its asker's kind

#### Scenario: lts moves only at an asking

- **WHEN** `[channels.lts]` is written, and `timber follow` runs on a published version
- **THEN** `beta` moves and `lts` does not, and `lts` moves only at a person's move of it

### Requirement: An environment's channel is read as any channel

A channel an environment's words make SHALL be listed, judged and moved
like a given channel: its policy requires the claims its line adds,
then, for one an `after` makes, a report of each environment it comes
after, and its promoters are the signers `[signers]` lets claim a
promotion (131, C.10). A line under it naming another way it moves
SHALL be unreadable naming its table, since the environment's words say
how it moves (C.10).

#### Scenario: Promoting prod

- **WHEN** `prod` is made by a manual environment bound to `stable`, and the host signing as a signer `[signers]` lets claim a promotion promotes to `prod` a version `stable` has held
- **THEN** `prod` moves, and its chain holds the promotion

#### Scenario: The policy of a channel an after makes

- **WHEN** `us` names `stable` with `policy = "manual"`, `eu` names `stable` with `after = ["us"]`, and the policy for `eu` is asked
- **THEN** it requires a report of `us` and no acceptance, and names the signers `[signers]` lets claim a promotion as its promoters

#### Scenario: A line under prod that rebinds it

- **WHEN** `[channels.prod]` names `bound_to = "beta"` while the manual environment `prod` names `stable`
- **THEN** the channels are unreadable naming `[channels.prod]`

### Requirement: The core knows no channel's name

The core, the seams and the fakes SHALL treat no channel apart by its
name, and the policy file profile SHALL take every given's name and
how it moves from the fragment alone, no Rust source of it naming one;
the core SHALL know only the three ways a channel moves (C.10, 131).

#### Scenario: Channels of no given name

- **WHEN** the fake policy lists only `edge`, moving on each publish, and `next`, bound to `edge`, and the policy's move runs on a published version
- **THEN** `edge` moves, and a person's move moves `next` to that version, as `beta` and `stable` would move

#### Scenario: A fragment of other names

- **WHEN** the policy file profile is given a fragment holding `nightly` moving on each publish and `release` bound to it, and a file holding `[channels.release]` with a `require`
- **THEN** the channels answer `nightly` and `release` as the fragment and the line say, and the policy for `release` names the signers `[signers]` lets claim a promotion as its promoters

### Requirement: A repository that declares no channel still has the givens

A repository that declares no channel, as 102 lets it, SHALL be one
that writes no channel line: its versions are offered and accepted as
102 says, and it still has the givens, which the fragment declares (as
ruled at boomdrivedev/blueprints b64d367).

#### Scenario: A repository that declares no channel publishes

- **WHEN** a repository whose policy file writes no channel line publishes a version that carries every claim each version requires
- **THEN** the version is offered and accepted as 102 says, and `beta` and `stable` of its component are listed

## REMOVED Requirements

### Requirement: The gate's signer promotes a given channel

**Reason**: No gate signs a move. Main's CI job signs the policy's moves
of a given channel as one of its promoters, the signers `[signers]` lets
claim a promotion, and a person signs a move they ask for
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `channel-movement`, "A given channel's promoters sign the
policy's moves of it" and "Who may ask for a channel"; `move-checks`,
"A move's signer is one the channel's policy names for its kind".

### Requirement: The gate and the ledger learn a channel through the answer

**Reason**: No gate moves a channel. The policy's move, `timber follow`,
finds the channels that follow each publish.

**Migration**: `channel-movement`, "The policy's move and the ledger
learn a channel through the answer"; `policy-moves`, "The channels that
follow each publish come from the policy seam".
