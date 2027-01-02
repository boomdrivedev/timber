# Spec Delta

## MODIFIED Requirements

### Requirement: An apply gives back the start that its file names

`timber apply --params` SHALL run the apply under the file's `start`, as `--start`
does, and SHALL give it in its answer: in a line of its text, and as the member
`start` with `--json`, whether it applied, had nothing to do or was refused. A
`start` that is no UUID version 7 SHALL be unreadable, naming the file and
`start`.

#### Scenario: The start in the answer

- **WHEN** `timber apply --params p.json --json` runs with the start `019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90`, once where that start counts and once where it does not
- **THEN** each answer's `start` is `019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90`

#### Scenario: A start of another form

- **WHEN** the file's `start` is `019b2f1e`
- **THEN** the command exits 3 naming the file and `start`, and opens no store

## ADDED Requirements

### Requirement: An apply takes the start that it runs under

`timber apply --start <id>` SHALL run the apply under that start and write none, on
a host and in a CI job alike. The answer of each apply that had a start, given or its own, SHALL name
the start's id, and the run's where its begin was written, as a line of its text
with the version and the try, and as the members `start` and `run` with `--json`.

#### Scenario: A start given in a job

- **WHEN** a CI job runs `timber apply live --start <id> --json`, and the start counts
- **THEN** the answer's `start` is that id, and `run` is the id of the begin in the store

#### Scenario: An error after the start

- **WHEN** a host's apply wrote its start, and the store does not take the run's begin
- **THEN** the answer is unreadable with the store's words, and it names the start and no run

#### Scenario: An id of another form

- **WHEN** `--start` is given a value that is no UUID version 7
- **THEN** the command exits 2 naming `--start`, and opens no store

### Requirement: An apply that has nothing to start says why

Where an apply applies nothing and exits 0, `timber apply` SHALL print one line that
begins with `nothing:` and gives the reason, and with `--json` give the reason in
the member `nothing` of the one answer form. Where it applies nothing and exits 1,
3 or 4, the reason SHALL be its answer's error.

#### Scenario: A deploy that runs elsewhere

- **WHEN** another computer's run of `live` goes on
- **THEN** `timber apply live` prints a line that begins with `nothing:` and names the run, and exits 0

#### Scenario: A deploy waiting for its next try

- **WHEN** the newest start of `live` ended `unreadable`, and its wait ends at 14:15
- **THEN** `timber apply live --json` answers `unreadable` with words that name 14:15, holds no `nothing`, and exits 3

### Requirement: A person asks for a deploy once more

`timber apply <installation> --again` SHALL record an ask that names the
installation's newest start that counts, where that start lapsed or ended, a
converged one too, and then apply the channel's head as it stands then, its start
carrying the ask (`a-refused-apply-starts-again-only-on-a-new-fact`). Where that
start is out it SHALL record no ask and say so.

#### Scenario: Once more after a refusal

- **WHEN** `live`'s newest start ended `refused`, and `timber apply live --again` runs on a host
- **THEN** the store holds the ask, then a start at try 1 whose `asked` is the ask's id, then its begin

#### Scenario: Once more after the target lost the version

- **WHEN** `live`'s newest start converged, its target runs another version since, and `timber apply live --again` runs on a host
- **THEN** the channel's version is judged anew and applied, and the store holds the ask, a start, its begin and its end

#### Scenario: Once more while a run goes on

- **WHEN** `live`'s newest start is out
- **THEN** `timber apply live --again` names that start, exits 0, and records no ask

### Requirement: An ask with no start held is refused

Where the store holds no start of the installation that counts, `timber apply
<installation> --again` SHALL apply as without `--again` where the rule makes a
start or the store's policy lacks the installation, and name a run that another
branch's policy started. Otherwise it SHALL record nothing, exit 1 and say to move
the channel or wait for the next version. Under a pattern it SHALL say to name the
version by a move, or start the preview from its bolt.

#### Scenario: Once more where no start is held

- **WHEN** the store holds a report that `production-eu` runs its channel's version and no start of it, and `timber apply production-eu --again` runs on a host
- **THEN** it exits 1 with `No deploy of production-eu is recorded yet. Move its channel, or wait for the next version.`, and the store holds no new event

#### Scenario: Once more under a pattern

- **WHEN** `preview` follows `alpha/*`, no start of it is held, and `timber apply preview --again` runs on a host
- **THEN** it exits 1 with `Name the channel's next version by a move, or start its preview from its bolt.`, and the store holds no new event

### Requirement: An ask is made at a computer and names no start

`--again` in a CI job SHALL be refused, since a person asks at a computer or in the
inbox. `--again` beside `--start` SHALL be arguments that timber can't read.

#### Scenario: In a job, and beside a start

- **WHEN** `timber apply live --again` runs in a CI job, and `timber apply live --again --start <id>` on a host
- **THEN** the first exits 1 and the second exits 2 naming both options, and neither writes an event
