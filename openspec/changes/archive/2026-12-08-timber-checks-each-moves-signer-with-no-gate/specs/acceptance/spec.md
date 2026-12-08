## REMOVED Requirements

### Requirement: The gate judges a version by its index's digest

**Reason**: The gate goes, and no act judges a version on its own
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: Each check of a move resolves the version's name first:
`move-checks`, "A check resolves the version's name to its index first".

### Requirement: The policy is read at the governed branch's landed head

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `move-checks`, "A check reads the policy at the governed
branch's landed head".

### Requirement: The gate judges only a landed revision's version

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `move-checks`, "A check judges a landed revision's
version by its claims alone".

### Requirement: Each artifact is judged against each required claim in order

**Reason**: The gate goes, and the policy for acceptance is now the
claims each version requires, which each check asks before the
channel's own (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `move-checks`, "Each artifact is judged against the
claims each version requires, then the channel's".

### Requirement: An expired signer's claim does not count at acceptance

**Reason**: timber signs no acceptance, so no claim counts "at
acceptance" (`timber-signs-under-the-public-catalogue-of-claim-kinds`).

**Migration**: `move-checks`, "An expired signer's claim does not
count": a claim that counted when a channel moved to the version keeps
counting.

### Requirement: A version is accepted or refused whole

**Reason**: timber signs no acceptance, and each check of a move counts
or refuses the version whole
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

**Migration**: `move-checks`, "A version is counted or refused whole".

### Requirement: Acceptance attaches one claim and changes no bytes

**Reason**: timber signs no acceptance
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

**Migration**: `move-checks`, "A check writes nothing, and timber signs
no acceptance": no check attaches a claim or changes a byte, and a move
writes only its own promotion.

### Requirement: Nothing accepted is un-accepted

**Reason**: timber signs no acceptance, so no acceptance already
attached answers a version accepted
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

**Migration**: The behaviour goes. An acceptance already attached
counts for no claim and no check (`move-checks`, "A check writes
nothing, and timber signs no acceptance"); a version a channel leaves
keeps every claim attached to it (`promotion`, "A wrong move is undone
by a promotion back").

### Requirement: The gate signs only under the accepting credential

**Reason**: The gate and its accepting credential go
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: The policy's move signs as the host's signer, a key that
stands for main's CI job: `policy-moves`, "The policy's move is signed
by one of the channel's promoters".

### Requirement: The gate never accepts what it offered, but on the one host

**Reason**: The gate goes, and main's CI job both offers a version and
signs the policy's move of it
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: The refusal of a version as offered by the gate goes. A
key the policy names for no move still moves no channel: `move-checks`,
"S9, a stolen build credential moves no channel".

### Requirement: A one-host acceptance says so

**Reason**: timber signs no acceptance, so no acceptance says how it
was made (`timber-signs-under-the-public-catalogue-of-claim-kinds`).

**Migration**: The behaviour goes. A move's claim names its asker's
kind in its place: `move-checks`, "A move's claim names its asker's
kind".

### Requirement: An independent rebuild is counted, never made

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `move-checks`, "An independent rebuild is counted, never
made".

### Requirement: The gate moves each following channel after accepting what a publish told it of

**Reason**: The gate goes, and main's CI job runs `timber follow` as a
step of its own after its publish
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `policy-moves`, "The policy's move on a publish moves
each channel that follows each publish" and "The policy's move is
checked as every move is". The difference between a version the gate
was told of and one it was asked about goes.

### Requirement: A following channel moves through the ledger first

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `policy-moves`, "A following channel moves through the
ledger first", and "A move the policy has made already appends nothing"
for a channel already at the version.

### Requirement: S9, a stolen build credential moves no channel

**Reason**: The gate goes, and no claim of acceptance counts
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `move-checks`, "S9, a stolen build credential moves no
channel".

### Requirement: The channels that follow each publish come from the policy seam

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `policy-moves`, "The channels that follow each publish
come from the policy seam".

### Requirement: The gate moves a following channel only as its promoter

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `policy-moves`, "The policy's move is signed by one of
the channel's promoters".

### Requirement: A prerelease moves only the channels that take prereleases

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `policy-moves`, "A prerelease moves only the channels
that take prereleases".

### Requirement: The gate's move on a publish is no asking

**Reason**: The gate goes, and a move's claim names its asker's kind
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `policy-moves`, "The policy's move names main's CI job
and its cause".

### Requirement: The gate told by a publish judges the index the publish named

**Reason**: The gate goes, and no publish tells anything
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: The told index goes. The policy's move resolves the
version's name as every check does (`move-checks`, "A check resolves
the version's name to its index first"), and its cause names the index
the name resolved to (`policy-moves`, "The policy's move names main's
CI job and its cause").

### Requirement: The gate tells a rendered artifact by its publisher's provenance

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `move-checks`, "An artifact's making is told by its
publisher's provenance".

### Requirement: A rendered artifact still needs the claims asked of every artifact

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `move-checks`, "A rendered artifact still needs the
claims asked of every artifact".

### Requirement: A following channel judges each artifact by its making

**Reason**: The gate goes, and each check judges each artifact against
the claims each version requires and the channel's in one pass
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `move-checks`, "Each artifact is judged against the
claims each version requires, then the channel's".

### Requirement: A verdict counts only carried in the artifact's provenance

**Reason**: The gate goes (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `move-checks`, "A verdict counts only carried in the
artifact's provenance".

### Requirement: A version no publish told of is judged by what its name resolves to

**Reason**: The gate goes, and no publish tells anything, so no version
is told of or asked about apart
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: The difference between told and asked goes. Every check
judges what the version's name resolves to: `move-checks`, "A check
resolves the version's name to its index first".
