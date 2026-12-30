# landed-policy Specification

## Purpose
What timber reads of a repository at a revision its branch has landed:
the authors' components and version rule from the policy file at that
revision, and the policy for an audience, never from a checkout.

## Requirements

### Requirement: Nothing is read at a revision the branch has not landed

The core SHALL ask the landing seam whether the branch has landed the
revision before it reads anything of the repository at that revision,
or at the judging revision the landing names for it. When the branch has
not landed it, the answer SHALL be a refusal naming the branch and the
revision, and nothing else SHALL be read (14, 65, 77).

#### Scenario: A revision the branch has not landed

- **WHEN** the core is asked to read the policy at a revision the landing seam says the branch has not landed
- **THEN** the answer is refused, naming the branch and the revision, and no file, commit, tag or policy is read, at the revision or at any revision it names

#### Scenario: The landing seam cannot be read

- **WHEN** the landing seam answers unreadable for a branch and revision
- **THEN** the answer is that same unreadable answer, carrying the landing's own words, and never a refusal or an absence

### Requirement: The policy file is read at the landed revision, never from a checkout

The policy file SHALL be read from the repository's history at the
landed revision and never from a working tree, so the file a checkout
holds, edited or not, changes nothing (65, C.10, core.22). One answer
alone SHALL be read from a working tree: what the policy declares for
timber's workflow (`the-policy-is-read-from-a-landed-revision`). `timber
check` reads a checkout's beside it, and what it reads governs nothing.

#### Scenario: A checkout's edit is not read

- **WHEN** a checkout's working tree holds a policy file that differs from the one at the landed revision
- **THEN** the components and rule read are those of the file at the landed revision

#### Scenario: A file committed after the revision is not read

- **WHEN** the branch holds a later commit that changes the policy file
- **THEN** the components and rule read at the earlier landed revision are those of the file at that revision

### Requirement: The authors declare components

Each component the policy file declares SHALL carry its name, its
outputs, the paths whose changes version it and the prefix its tags
carry (123). A file that gives two components one name or one prefix
SHALL be refused naming both components.

#### Scenario: Two components declared

- **WHEN** the policy file at the landed revision declares two components with their outputs, paths and prefixes
- **THEN** both are read, each with its own outputs, paths and prefix

#### Scenario: Two components with one prefix

- **WHEN** the policy file declares two components that carry the same tag prefix
- **THEN** the answer is refused, naming both components and the prefix

### Requirement: A repository that declares no component is one component

When the repository holds no policy file at a landed revision read under
its own policy, or its file declares no component, the repository SHALL
be one component whose paths are the whole repository and whose prefix
is the rule's default (123). A judging revision that a landing names and
that holds no policy file declares no component.

#### Scenario: No policy file

- **WHEN** the landed revision holds no policy file, and its landing names no judging revision
- **THEN** the repository is one component over every path, with the default prefix and the default rule

#### Scenario: A file with no component

- **WHEN** the policy file at the landed revision sets the version rule and declares no component
- **THEN** the repository is one component over every path, under that rule

### Requirement: A policy file that cannot be read is unreadable

A policy file at the landed revision that cannot be parsed SHALL be
answered unreadable, naming the file and the revision and carrying the
parser's own words, and never treated as absent or as one component
(58, 59, core.19).

#### Scenario: A malformed file

- **WHEN** the policy file at the landed revision is not well formed
- **THEN** the answer is unreadable, naming the file and the revision, with the parser's words verbatim

### Requirement: The policy for an audience is asked only at a landed revision

The core SHALL ask the policy seam for an audience's requirements only
for a revision the landing seam has said is landed, and SHALL answer
what the policy seam answers (65, 82, 83).

#### Scenario: The policy asked after the landing

- **WHEN** the core is asked the acceptance policy at a revision the branch has landed
- **THEN** the landing seam is asked first, the policy seam is asked for acceptance at that revision, and its answer is returned as given

#### Scenario: The policy not asked before the landing

- **WHEN** the core is asked a policy at a revision the branch has not landed
- **THEN** the policy seam is never asked

### Requirement: The core takes the declarations from the policy seam

The core SHALL take a repository's components, outputs, build tasks,
version rule and projections from the policy seam's declarations at a
landed revision, SHALL ask for them only at a revision the landing seam
has said is landed, and SHALL read no policy file itself
(`the-policy-seam-answers-the-repositorys-declarations`,
`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).

#### Scenario: The policy's answer is the one used

- **WHEN** the history's policy file at a landed revision declares the component `web`, the policy seam answers declarations at that revision with the component `lib` alone, and the core is asked to publish that revision
- **THEN** the version published is of `lib`, and nothing of `web` is derived, claimed or packed

#### Scenario: Declarations not asked before the landing

- **WHEN** the core is asked to publish a revision the branch has not landed
- **THEN** the policy seam's declarations are never asked

#### Scenario: A policy whose declarations cannot be read

- **WHEN** the policy seam answers declarations unreadable with the words `the policy is not well formed`, and the core is asked to publish
- **THEN** the answer is that unreadable answer with those words, and nothing is claimed or packed

#### Scenario: The core names no policy file

- **WHEN** the sources of the core are searched for `.config/timber.toml`
- **THEN** it appears in none of them

### Requirement: A judging revision that a landed revision names is read as landed

The core SHALL read the repository at the judging revision that the
landing named with its yes for a landed revision, as at a landed
revision, though the branch never landed the judging revision itself,
and SHALL read at no other revision the branch has not landed
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`,
`timber-reads-each-landing-from-its-landing-commit-alone`).

#### Scenario: A bolt's opening landing

- **WHEN** a bolt's first landing names the revision of `main` it was cut from as its judging revision, and the landing is published on the bolt
- **THEN** the policy seam's declarations are asked at that revision of `main`, and the publish is not refused as not landed

#### Scenario: A landing that names no judging revision

- **WHEN** a landed revision whose landing names no judging revision is published
- **THEN** the policy seam's declarations are asked at the landed revision itself

### Requirement: A publish's declarations are read at the judging revision

The core SHALL read the declarations of a landing's publish at its
judging revision, and at the landed revision where the landing names
none; and SHALL derive that landing's version again, for its notes or a
rebuild, under the same declarations
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`). The
declarations of the landing's own revision govern only the landings
after it.

#### Scenario: A landing that adds an output

- **WHEN** a landing adds the output `docs` to `lib` and its task to the gate, and its judging revision declares `lib` with `site` alone
- **THEN** the landing's version of `lib` carries `site` alone, and the next landing's version of `lib` carries `site` and `docs`

#### Scenario: Two entries of one push

- **WHEN** one push lands two entries over the revision `B`, the first changing `lib`'s paths in the policy, and the second landing commit is published
- **THEN** its declarations are read at `B`, not at the first landing commit

#### Scenario: Notes derived again

- **WHEN** a version published under its judging revision's declarations is rebuilt, and its notes are derived again
- **THEN** the declarations are read at the same judging revision, and the notes name the same commits

### Requirement: A judging revision with no policy file declares no component

Where the landing names a judging revision that holds no policy file,
the publish's declarations SHALL say that the judging revision declares
no component, naming the revision and the file it lacks as the policy
seam names it, and no component SHALL be derived, built or offered
(`a-publish-records-its-landings-policy-after-its-root-and-before-its-components@379bced4f93b`).
This SHALL be an answer, neither absent nor refused.

#### Scenario: A landing that adds the policy file

- **WHEN** a landing adds `.config/timber.toml`, its judging revision holds none, and the landing is published
- **THEN** no component is published, the declarations name the judging revision and the file it lacks, and the landing's own policy is recorded

#### Scenario: A landed revision with no file and no judging revision named

- **WHEN** a landed revision whose landing names no judging revision holds no policy file, and it is published
- **THEN** the repository is one component over every path, as for any revision with no policy file

### Requirement: A revision is in force while it is its branch's head

The core SHALL read the policy of a revision that a command is asked for as
the one in force where the revision is its branch's head in the host's
history, and where that head cannot be read. It SHALL read it as an older
revision's otherwise.

#### Scenario: A publish of the head

- **WHEN** a publish is asked for the branch's head, whose policy holds an unknown key and whose landing names no judging revision
- **THEN** its policy and its declarations are unreadable naming the key, and nothing is claimed or packed

#### Scenario: A landing that adds an unknown key

- **WHEN** a publish is asked for the branch's head, whose policy holds an unknown key, and its judging revision's policy holds none
- **THEN** each component is published, the answer's policy is unreadable naming the key, the drive store is handed no policy, and the exit is the unreadable answer's

#### Scenario: A publish of an older revision

- **WHEN** a publish is asked for a landed revision below the head, whose policy holds an unknown key
- **THEN** the version is published, and the answer names the key

#### Scenario: A publish under a judging revision with an unknown key

- **WHEN** a publish is asked for the branch's head, whose policy holds no unknown key, and its judging revision's policy holds one
- **THEN** each component is published under the judging revision's policy, and the answer names the key with that revision

### Requirement: What rests on an earlier policy reads it as an older revision's

The core SHALL read as an older revision's, below the branch's head: the
policy at a version's judging revision, for its publish, its checks, its
verify, its notes and its apply's settings; the signers at the revision
that a move names; and the policies that a channel's counted approvers
come from. A move, an apply and a status SHALL read the head's as the one
in force.

#### Scenario: Verifying an old version

- **WHEN** a version is verified whose judging revision's policy holds an unknown key, and the head's policy holds none
- **THEN** the version is verified under its judging revision's policy, and the answer names the key

#### Scenario: A claim counted through a move's revision

- **WHEN** a version is verified, and the revision that a move of it names as its policy's holds an unknown key
- **THEN** the claim counts through its signer's entry there, and the answer names the key

#### Scenario: A move and an apply under a judging revision with an unknown key

- **WHEN** a channel is moved to a version whose judging revision's policy holds an unknown key, the head's holds none, and the version is applied
- **THEN** the move and the apply are made, and each answer names the key

#### Scenario: The acceptance that timber policy shows

- **WHEN** `timber policy` runs, and the judging revision of the head holds an unknown key
- **THEN** the acceptance is shown, and the answer names the key

#### Scenario: A counted policy with an unknown key

- **WHEN** a channel's counted policy is an earlier revision that holds an unknown key, and the head's policy holds none
- **THEN** the counted approvers are those that revision names, as before the head changed

#### Scenario: A move under a head with an unknown key

- **WHEN** a promotion is asked, and the head's policy holds an unknown key
- **THEN** it is refused as unreadable naming the key, and no channel moves

### Requirement: An answer names each key that it left out

An answer that rests on an older revision's policy SHALL carry
`unknown_keys`, each key once for a revision, with `revision`, `table`,
`key`, and `instead` where one is close. The text SHALL say the same, a
line for each. Where nothing was left out, the field SHALL be absent and
the text unchanged. An answer that the server gives in a package manager's
own form is outside this requirement.

#### Scenario: The JSON of a publish

- **WHEN** a publish of an older revision leaves out `aprovers` of `[channels.stable]`
- **THEN** its JSON holds `unknown_keys` with that revision, `[channels.stable]`, `aprovers` and `approvers`

#### Scenario: The policy's move of a channel

- **WHEN** the policy's move of a channel counts a person's move, attached in the store, under an earlier policy that holds an unknown key
- **THEN** its answer names the key, where the channel moved and where it was there already

#### Scenario: A package manager's own form

- **WHEN** the server renders a layout for a package manager under an older revision's policy that holds an unknown key
- **THEN** the package manager gets the layout in its own form, which names no key

#### Scenario: Nothing left out

- **WHEN** no policy that an answer rests on holds an unknown key
- **THEN** its JSON holds no `unknown_keys`

### Requirement: The default branch's policy governs all but a branch's own channel and preview

The policy of the repository's default branch, at its newest landing, SHALL
govern every channel and installation. Another branch's SHALL govern its own
channel alone: with the pattern `alpha/*` of `bolt/*` in the default branch's
policy, `alpha/x` for `bolt/x`. One function SHALL decide it for every act that
goes by a branch (`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`).

#### Scenario: A bolt's own channel

- **WHEN** `main`'s policy has `bolt/*` move `alpha/*`, and `bolt/x`'s names `alpha/x`, `alpha/y` and `beta`
- **THEN** `bolt/x`'s policy governs `alpha/x`, and neither of the others

#### Scenario: A branch that no pattern names

- **WHEN** `release` matches no pattern of `main`'s policy, and its own policy names `beta`
- **THEN** its policy governs no channel and no installation

### Requirement: A pattern makes a branch's own channel

Each act that reads the channels in force at a revision of a branch SHALL read
there the own channel that each pattern of the policy at that revision gives the
branch, `alpha/x` for `bolt/x`, though no table names it. A table that names it
SHALL say how it moves; otherwise each publish of the branch moves it, and it
takes prereleases (`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A bolt that no table names

- **WHEN** the policy at `bolt/x`'s head has `bolt/*` move `alpha/*` and names no `alpha/x`, and `bolt/x` publishes 0.3.0-bolt.x.1
- **THEN** `timber follow 0.3.0-bolt.x.1 --branch bolt/x` moves `alpha/x` to it

#### Scenario: The same policy on main

- **WHEN** the channels in force are read at `main`'s head, with the same file
- **THEN** no channel that the pattern makes is among them

### Requirement: A branch whose name a shell could run gets no channel

Where a pattern names a branch, and the channel that it would give holds more
than ASCII letters, digits, `.`, `_`, `-` and `/`, no channel SHALL be made. Each
act that goes by the branch's channels SHALL be refused, naming the branch, the
channel, the signs allowed and the way on. The name SHALL never be cleaned or
quoted, since an adapter's run may hand the channel to a shell
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A command in a branch's name

- **WHEN** `main`'s policy has `bolt/*` move `alpha/*`, and `timber follow` or `timber apply preview` runs for the branch `bolt/x$(id);id|sh`
- **THEN** it is refused naming that branch and the signs allowed, no channel moves, and no program is run

#### Scenario: A plain name

- **WHEN** the branch is `bolt/Reads_its-store/1.2`
- **THEN** its own channel is `alpha/Reads_its-store/1.2`

### Requirement: A bolt whose policy lacks the pattern is told

Where the default branch's policy gives a branch a channel of its own and the
policy at the branch's head does not, a publish of the branch and a follow SHALL
warn, naming the channel, the pattern and the branch to merge.

#### Scenario: A bolt cut before the pattern landed

- **WHEN** `main` landed the pattern `alpha/*` after `bolt/x` was cut, and `bolt/x` publishes
- **THEN** no channel moves, and a warning names `alpha/x` and `alpha/*` and says `Merge main into bolt/x.`

### Requirement: A branch that is not the default one is told which decides

For a branch that is neither the remote's default one nor a bolt, and that no
pattern gives a channel, a publish, which is refused, and a follow SHALL warn
with the channels that its policy moves on a publish. That warning, and
the refusal of any act on a channel or an installation of the default branch's,
SHALL say that the remote's default branch decides, naming it, and how to make
this branch the one.

#### Scenario: A team that releases from main

- **WHEN** the remote's default branch is `develop`, `main`'s policy has `beta` move on a publish, and `timber publish` runs for `main`
- **THEN** its warnings name `beta` and hold `develop is the remote's default branch, so its policy decides. To release from main, make main the remote's default branch.`

#### Scenario: A move of the channel

- **WHEN** `timber promote 0.3.0 --to beta` runs for `main` there
- **THEN** it is refused with `beta is develop's channel. main may only put out its own preview.` and the same advice

#### Scenario: A bolt

- **WHEN** `bolt/x` publishes, and `main`'s policy gives it no channel, or one that its own policy has too
- **THEN** no warning names a channel that it leaves out

### Requirement: A version moves the channels of its own branch alone

The policy's move, on a publish, on reports or on requirements, SHALL by the
default branch move no channel that a pattern makes, though its file writes one
by hand, and by a bolt none of the default branch's or another bolt's, whatever
a policy says of prereleases. A bolt's own channel SHALL take each version of
that bolt, though its table does not name `prereleases`
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A bolt's version on main

- **WHEN** `beta` takes prereleases, and `timber follow 0.3.0-bolt.x.1` runs for `main`, which reaches that version's tag
- **THEN** no channel moves

#### Scenario: Main's version on a bolt

- **WHEN** `timber follow 0.3.0 --branch bolt/x` runs, and `bolt/x`'s policy has `alpha/x` move on a publish
- **THEN** no channel moves

#### Scenario: A bolt's channel that main's file writes

- **WHEN** `main`'s policy writes `[channels."alpha/x"]` with `promotes_from = "beta"`, and `timber follow` runs for `main`
- **THEN** `alpha/x` is not moved and not answered, and each other channel moves as it would

#### Scenario: A bolt's own channel

- **WHEN** `alpha/x` moves on a publish and names no `prereleases`, and `bolt/x` publishes 0.3.0-bolt.x.1
- **THEN** `alpha/x` moves to it

### Requirement: A gate on the default branch's pattern holds for every bolt

A move of a bolt's own channel SHALL be refused where the default branch's policy
for that channel cannot be read, in the words of that policy, though the bolt's
own file lacks what makes it so
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A bolt cut before the gate

- **WHEN** `main`'s `[channels."alpha/*"]` names `policy = "manual"`, `bolt/x`'s does not, and `timber follow` runs for a version of `bolt/x`
- **THEN** `alpha/x` is not moved, and the refusal names `[channels."alpha/*"]` and `policy`

### Requirement: The default branch's policy places each preview

The preview of a branch SHALL be the installation that the default branch's
policy has follow the branch's pattern, on the branch's own channel. That policy
alone SHALL give its target, its address, its settings but those that name
outputs, where its keys are and the tools told of its deploys
(`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`,
`each-bolt-moves-an-alpha-channel-of-its-own`).

#### Scenario: A bolt's policy with another place for its preview

- **WHEN** `main`'s policy has `preview` follow `alpha/*`, and `bolt/x`'s gives it the target, the address and the keys of `live`
- **THEN** the preview of `bolt/x` is at the place that `main`'s policy gives `preview`
