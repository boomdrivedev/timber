## REMOVED Requirements

### Requirement: The apply's host tells its own gate of a report

**Reason**: The gate goes, and a channel an `after` makes moves only at
main's CI job's `timber follow`
(`a-channel-move-is-signed-by-whoever-makes-it`,
`an-after-channel-moves-only-to-what-every-environment-last-reported`).

**Migration**: The behaviour goes: apply moves no channel and tells
nothing after its report. Main's CI job runs `timber follow`:
`policy-moves`, "The policy's move on reports moves each channel an
after makes".

### Requirement: A job named to tell the gate moves nothing after an apply

**Reason**: The gate and the host's binding of what tells it go
(`a-channel-move-is-signed-by-whoever-makes-it`,
`the-core-starts-nothing-after-an-offer-or-a-landing`).

**Migration**: The behaviour goes: no apply moves a channel, whatever
the host binds. Main's CI job runs `timber follow`: `policy-moves`,
"The policy's move on reports moves each channel an after makes".

### Requirement: A channel an after makes moves to what its environments last reported

**Reason**: The gate goes, and main's CI job makes the move
(`an-after-channel-moves-only-to-what-every-environment-last-reported`).

**Migration**: `policy-moves`, "The policy's move on reports moves each
channel an after makes".

### Requirement: A channel whose environments disagree is held

**Reason**: The gate goes
(`an-after-channel-moves-only-to-what-every-environment-last-reported`).

**Migration**: `policy-moves`, "A channel whose environments disagree
is held".

### Requirement: The channel is never moved ahead of what was last reported

**Reason**: The gate goes
(`an-after-channel-moves-only-to-what-every-environment-last-reported`).

**Migration**: `policy-moves`, "The channel is never moved ahead of
what was last reported".

### Requirement: An asked promotion of a channel an after makes is refused

**Reason**: The gate goes, and a promotion is a person's move
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `promotion`, "A person's move of a channel an after
makes is refused".

### Requirement: The channel follows its environments back

**Reason**: The gate goes
(`an-after-channel-moves-only-to-what-every-environment-last-reported`).

**Migration**: `policy-moves`, "The channel follows its environments
back".

### Requirement: The move is judged under the channel's own policy

**Reason**: The gate and its acceptance go, and the policy's move is
checked as every move is
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `policy-moves`, "The policy's move is checked as every
move is" and "A move on reports requires a counted report of each
environment".

### Requirement: The move is signed by one of the channel's promoters

**Reason**: The gate goes, and main's CI job signs the move
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: `policy-moves`, "The policy's move is signed by one of
the channel's promoters".

### Requirement: The move is the gate's act, not an asking

**Reason**: The gate goes, and a move's claim names its asker's kind
and cause
(`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`).

**Migration**: `policy-moves`, "The policy's move names main's CI job
and its cause".

### Requirement: Each channel is answered on its own

**Reason**: Apply moves no channel, so its answer carries no channel's
answer (`an-after-channel-moves-only-to-what-every-environment-last-reported`).

**Migration**: `policy-moves`, "Each channel is answered on its own",
for `timber follow`'s answer.
