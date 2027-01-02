# installation-reports Specification

## Purpose
What an apply says of an installation: one report claim of timber's own
kind, signed as the host that ran a converged apply and attached beside
the index applied, counted only through a signer the policy lets claim
one, and an installation's newest report read from its channel's chain,
absent or unreadable and never guessed (11, 43, 91, 116, 141, rules
core.8, core.27, core.71).

## Requirements

### Requirement: A converged apply signs one report

When an apply converges and the target's report names the index that
was applied, the core SHALL sign one report claim as the host's signer:
what the host observed the target answer (11, 43, 91, rule core.8).
When the report is unread, or names another digest, no report SHALL be
signed, and apply's answer SHALL carry the target's answer in its
place.

#### Scenario: srv converged

- **WHEN** apply converges `srv` on index `sha256:aa…` and the clan push profile's report answers `sha256:aa…`
- **THEN** one report claim about `sha256:aa…` is signed by the host's signer, and apply's answer names its digest

#### Scenario: A report that names another digest

- **WHEN** the target converges but its report answers `sha256:bb…` for an apply of `sha256:aa…`
- **THEN** no report is signed, and apply's answer is unread naming both digests

### Requirement: An installation already running the head is reported once

Where apply was not asked because the installation already runs the
head, the core SHALL ask the target's report, and sign one only where
the installation's newest report names another index or none. A report
the drive store holds that the store lacks beside its index SHALL be attached
again, and none SHALL be made twice.

#### Scenario: Already running the head, reported

- **WHEN** current already answers the channel's head, and the installation's newest report names that head
- **THEN** no report is signed

#### Scenario: Already running the head, its report lost

- **WHEN** current already answers the channel's head, and the attach of the report of the apply that converged it was refused
- **THEN** no report is signed, and the report the drive store holds is attached beside the head's index, byte for byte

### Requirement: A report claim says what runs where, and when

A report claim SHALL be about the index digest applied, and name the
revision the index names (13, rule core.9). Its body SHALL name the
installation and its component, the channel it follows, the version, the
digest the target reported, the time the target says it converged,
the moment of the apply that made it, read from the asker as a
promotion's is, and the fingerprint of each credential the apply used.

#### Scenario: The report's body

- **WHEN** the host reports `srv` of `swancloud-srv` on `srv`'s channel at `0.4.0`
- **THEN** its body names `srv`, `swancloud-srv`, the channel, `0.4.0`, the digest, the convergence time and the apply's moment

### Requirement: A report is of timber's own kind

A report claim SHALL be of timber's own kind, `report`, since the
in-toto catalogue carries no claim that an installation runs a digest
(141, rule core.57, section 9).

#### Scenario: The report's type

- **WHEN** a report claim is read
- **THEN** its predicate type is timber's `report`

### Requirement: A report is attached beside its index

The report claim SHALL be recorded through the drive store, then attached to
the index digest it is about, through the store, and kept by no other
store (91, rule core.27). A drive store that cannot record it SHALL leave it
unattached, with apply's answer for the report carrying the drive store's
words, and with the convergence reported as made (59).

#### Scenario: Read back from the store

- **WHEN** a second machine with the same store asks claims-of `sha256:aa…`
- **THEN** the report claim is among the attestations, as signed

#### Scenario: Recorded before it is attached

- **WHEN** apply converges `srv` and signs its report
- **THEN** the drive store records the report before the store is asked to attach it

### Requirement: A recorded report whose copy the store does not take is a success

Where the drive store holds the report, and the store refuses its copy beside
the index or doesn't answer, apply's answer for the report SHALL be the
report's digest, with the store's words beside it, verbatim, so the exit is 0.
Only another apply of the same version attaches the copy, and timber starts
none by itself (`timber-records-a-report-before-it-attaches-it`). That apply
SHALL answer alike. Where the drive store did not record the report, the exit
SHALL be that answer's.

#### Scenario: A job that the cloud started

- **WHEN** a job that may not upload to the version's registry deploys `0.4.0`, and the drive store records the report and the run's end
- **THEN** the exit is 0, the text and the JSON name the report's digest and the registry's refusal of its copy, and the run's end is `converged`

#### Scenario: A registry that is silent

- **WHEN** the version's registry answers 503, or nothing in time, as the copy is attached, and the drive store holds the report
- **THEN** the exit is 0, the text gives the registry's words and says that the copy is made only when the version is applied again, that timber does not start that by itself, and that `timber apply srv --component lib` at a computer does it while the channel names the version, the JSON names the registry's words as `unreadable` under `unattached`, and that command attaches the same report once the registry answers

#### Scenario: A job whose run has no recorded end

- **WHEN** the version's registry refuses the copy of the report in a job, and the cloud never takes the run's end
- **THEN** the answer names the refusal, and the job exits 5, with the line that `apply-runs` has it say last on standard error

#### Scenario: An older version after a change of the registry

- **WHEN** an attached host applies a version again whose registry the account left, and the report that the drive store holds is refused there
- **THEN** no report is signed, the exit is 0, and the answer names the refusal

#### Scenario: A report recorded nowhere

- **WHEN** the drive store refuses the record of the report
- **THEN** the store is asked to attach nothing, and the exit is the refusal's

### Requirement: A report counts only through a signer the policy lets claim one

A report SHALL count toward a verdict only where its signer is listed
in the policy with `report` among the kinds it may claim (116, rule
core.7), and, where that signer names installations, only where the
installation and the component that the report's body names are among
them (`a-report-signer-that-names-installations-counts-only-for-them`).
A report signed by any other signer SHALL be kept attached and never
counted.

#### Scenario: A host the policy does not let report

- **WHEN** the host `desk`, whose `kinds` lack `report`, signs a report of `srv`
- **THEN** the report stays attached, and no policy counts it

#### Scenario: A report of an installation its signer does not name

- **WHEN** `job` names `staging` alone, and signs a report of `production`
- **THEN** the report stays attached beside its index, `production`'s newest report is read without it, and `timber verify` lists it as made by `job` and not counted

#### Scenario: The same installation of another component

- **WHEN** `job` names `web.staging` alone, and signs a report of `staging` of `api`
- **THEN** the report does not count

### Requirement: No newest report is absent or unreadable, never a guess

Where no report of the installation counts, its newest report SHALL be
absent naming the installation, saying so where the policy lets no
signer claim a report of it. Reports that cannot be read SHALL make it
unreadable naming what could not be read (58).

#### Scenario: No report yet

- **WHEN** the drive store holds no counted report of `srv`
- **THEN** its newest report is absent naming `srv`

#### Scenario: No signer counts for the installation

- **WHEN** the policy's one report signer names `staging` alone, and `production`'s newest report is read
- **THEN** it is absent naming `production`, saying the policy lets no signer claim a report of it

### Requirement: Verify lists reports as it lists every claim

`timber verify` of a version SHALL list each report claim attached to
its index, with the signer that made it and the installation it names,
as it lists every attestation (69, 80).

#### Scenario: Verify after an apply

- **WHEN** a version applied to `srv` is verified
- **THEN** the answer lists the report claim, its signer and `srv`

### Requirement: Each reader reads the newest report from the chain it reads

The policy's move and apply SHALL read an installation's newest report
from the drive store read from its source, and reports answered as last read
SHALL make it unreadable naming the drive store (rule core.45). Status SHALL
read it from the drive store as last read included, saying when (60, 61,
98).

#### Scenario: Apply on a chain as last read

- **WHEN** apply reads `srv`'s newest report while the drive store answers `srv`'s reports as last read
- **THEN** `srv`'s newest report is unreadable naming the drive store, with its words

#### Scenario: Status with the reports fetched

- **WHEN** status is asked while the drive store holds two reports of `srv` on two indexes
- **THEN** status reads `srv`'s newest report from the drive store, and the store is asked no claim

### Requirement: An installation's newest report is its last counted apply's

The core SHALL read an installation's newest report from the reports the
drive store holds of that installation and its component: those that count
under the policy, and of those the one whose apply came last by the
moment each names, the later recorded where two name one moment. The
target's convergence time SHALL order nothing (40, rule core.50). The
reports SHALL be told newest first, and none older than the first that
counts SHALL be told.

#### Scenario: srv rolled back

- **WHEN** `srv` reported 0.4.0 from an apply at 10:00 and 0.3.0 from one at 11:00
- **THEN** its newest report names 0.3.0

#### Scenario: The policy's move on a chain as last read

- **WHEN** the policy's move, `timber follow`, reads `srv`'s newest report while the drive store answers `srv`'s reports as last read
- **THEN** `srv`'s newest report is unreadable naming the drive store, with its words, and the channel after `srv` is held

#### Scenario: Status on a chain as last read

- **WHEN** status is asked while the drive store answers `srv`'s reports as last read
- **THEN** status answers `srv`'s newest report from them, saying when they were read

### Requirement: Each reader counts an installation's reports through its own signers

Status, apply, the policy's move and a soak SHALL each count the reports
of one installation through one set of signers: the report signers that
name it, and the report signers that name none. A signer that names only
other installations SHALL not be asked of those reports.

#### Scenario: Staging by the job, production by the Mac

- **WHEN** `job` names `staging`, `mac` names `production`, and each has signed a later report of the other's installation
- **THEN** status and apply read `staging`'s newest report from `job`'s and `production`'s from `mac`'s

#### Scenario: A channel after an installation nobody may report

- **WHEN** `eu` comes after `us`, and the one report signer names `eu` alone
- **THEN** `timber follow` holds `eu`'s channel, saying the policy lets no signer claim a report of `us`

#### Scenario: A soak started by a counted report

- **WHEN** `stable` requires a soak of `staging` by `job`, which names `staging`, and `mac`, which names `production`, signed an earlier report of `staging`
- **THEN** the soak starts at `job`'s report

### Requirement: A report names a fingerprint of each credential, never the credential

A report's body SHALL name, under `credentials`, each key that the apply
used by its SecretSpec name, with its keyed fingerprint
(`installation-credentials`), and no `credentials` where it used none. The
job's own token SHALL not be among them. No report, answer or event SHALL
hold a credential, a sign-in or the fingerprint's key
(`each-report-names-a-fingerprint-of-each-credential-it-used@d7b5525be1e4`).

#### Scenario: The site's report

- **WHEN** apply converges `live` of `site` with the credential `CLOUDFLARE_SITES`
- **THEN** the signed body's `credentials` maps `CLOUDFLARE_SITES` to `hmac-sha256:` and 64 hexadecimal digits, and neither the body nor the answer holds the credential

#### Scenario: A target of no credential

- **WHEN** apply converges `srv`, whose target names no credential
- **THEN** the body holds no `credentials`

#### Scenario: A GitHub release in a job

- **WHEN** a job converges `github` with the job's own token as `TIMBER_RELEASES`
- **THEN** the body holds no `credentials`

### Requirement: A machine's report counts by its standing key for its instance

Where a roster gives an installation a machine, a report of it SHALL
count through a signer of every machine only where the key that signed
it stands for that machine in the host's copy of the pinned domain's
ledger. A key revoked, or held for an owner or another machine, SHALL
count it for nothing, and the report stays attached. A ledger with a key
entry that fails a check SHALL answer the count unreadable
(`a-policy-signer-names-every-machine-of-its-domain-for-reports`).

#### Scenario: The machine's own key

- **WHEN** a roster gives the installation `mac-1` the machine `mac-1`, the policy lets `machines` report for every machine of the pinned domain, and `mac-1`'s standing `ssh-ed25519` key signs a report of `mac-1`
- **THEN** `mac-1`'s newest report is that report, counted through `machines`

#### Scenario: Another machine's key

- **WHEN** a roster gives `mac-1` the machine `mac-1`, and the standing key of the machine `mac-2` signs a report of `mac-1`
- **THEN** that report counts for nothing, and it stays attached

#### Scenario: A revoked key

- **WHEN** a roster gives `mac-1` the machine `mac-1`, `mac-1`'s key signs a report of `mac-1`, and an owner's entry then revokes that key
- **THEN** that report counts for nothing, and it stays attached

#### Scenario: A key whose entry fails a check

- **WHEN** a roster gives `mac-1` the machine `mac-1`, and the entry that registers `mac-1`'s key carries no owner's signature that verifies, and that key signs a report of `mac-1`
- **THEN** the count is unreadable, naming the entry

#### Scenario: An owner's key

- **WHEN** a roster gives `mac-1` the machine `mac-1`, and the owner's security key signs a report of `mac-1`
- **THEN** that report counts through no signer of every machine

#### Scenario: A machine's key in a key service

- **WHEN** a roster gives `mac-1` the machine `mac-1`, the ledger holds `mac-1`'s KMS key with its public half, that key signs a report of `mac-1`, and status counts the reports
- **THEN** the report counts through `machines`, and no request reaches KMS

### Requirement: A report counted through every machine names its machine

A report counted through a signer of every machine SHALL be answered
with that signer and the machine whose key made it, by the machine's
name and its id, read from the key through the ledger
(`who-signed-is-read-from-the-key`).

#### Scenario: The machine named

- **WHEN** `mac-1`'s newest report counts through `machines` by `mac-1`'s key
- **THEN** the answer names the signer `machines` and the machine `mac-1` with its id, the leaf of its first key event

### Requirement: An installation no roster gives a machine counts no machine's report

A report of an installation that no roster gives a machine SHALL count
through no signer of every machine, and the ledger SHALL not be read for
it. No target answers a roster yet, so this holds of every installation.
Where such signers are the policy's only reporters, the newest report
SHALL be absent naming the installation, saying that no roster gives it
a machine (126).

#### Scenario: A machine's report of srv

- **WHEN** the policy's only signer that may report is `machines`, every machine of the pinned domain, and the standing key of the machine `delta` signs a report of `srv`
- **THEN** `srv`'s newest report is absent naming `srv`, saying no roster gives `srv` a machine, and the host's ledger is not read

#### Scenario: Another reporter beside every machine

- **WHEN** `deployer` and `machines` may each report, and `deployer` signed `srv`'s report
- **THEN** `srv`'s newest report is that report, counted through `deployer`, and the host's ledger is not read

### Requirement: A count with no copy of the pinned domain's ledger is unreadable

Where the host's copy of its trust domain's ledger holds no entry, is
of another domain than the root pins, or cannot be read, a count of a
report of an installation that a roster gives a machine SHALL be
unreadable naming the signer, the root and the pinned domain's digest,
with the ledger's words where it gave any
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A host of another domain

- **WHEN** a roster gives `mac-1` the machine `mac-1`, the root `local` pins `sha256:9be0…`, and the host's ledger is of the domain `sha256:4c1f…`
- **THEN** `mac-1`'s newest report is unreadable naming `machines`, `local`, `sha256:9be0…` and `sha256:4c1f…`

#### Scenario: A host with no ledger

- **WHEN** a roster gives `mac-1` the machine `mac-1`, and the host's ledger holds no entry
- **THEN** `mac-1`'s newest report is unreadable naming `machines`, `local` and `sha256:9be0…`, saying the host holds no copy of that domain's ledger

### Requirement: Every other check passes over a signer of every machine

A check of any claim but a report of an installation that a roster
gives a machine SHALL pass over a signer of every machine, and tell the
claim by the policy's other signers as before, never unreadable for it
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: Acceptance beside every machine

- **WHEN** the policy names `[signers.machines]` for every machine of `local` and `[signers.laptop]` with `kinds = ["provenance"]`, and acceptance requires provenance by `laptop`
- **THEN** a version whose provenance `laptop` made is accepted, as with no `machines`

#### Scenario: An after channel that only every machine may report for

- **WHEN** `eu` names `after = ["us"]`, and the only signer that may report is `machines`
- **THEN** each check of a version under `eu`'s policy refuses it naming the report of `us`, as where no signer may report

### Requirement: A report is signed only with a time of convergence

A report's `converged_at` SHALL be the moment the target gave, in UTC.
Where the target's text is no RFC 3339 time, no report SHALL be signed,
and the report's answer SHALL be unreadable, naming the installation,
the text and an example of the form to write.

#### Scenario: A target's time in another zone

- **WHEN** a target says that it converged at `2026-11-06T20:04:11+02:00`
- **THEN** the report's `converged_at` is `2026-11-06T18:04:11Z`

#### Scenario: A target's text that is no time

- **WHEN** a target says that `web.staging` converged at `yesterday`
- **THEN** no report is signed, and the answer names `web.staging`, `yesterday` and `2026-11-06T18:04:11Z` as an example
