# Spec Delta

## MODIFIED Requirements

### Requirement: An event that timber does not read is no row of timber's

The store SHALL hold each event of its schema that the cloud writes and
timber reads nothing of, a closed channel, a policy's
landing, a carried run and a signed policy offered, and its materializer
SHALL write no row
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: A start of an apply committed

- **WHEN** the first example of `v1.ApplyStarted` is committed with a publish, a policy and a refusal
- **THEN** the commit is taken, and the tables hold the start's row in `starts` beside the rows of the publish, the policy and the refusal

#### Scenario: A landing of a policy committed

- **WHEN** the first example of `v1.PolicyLanded` is committed with a publish, a policy and a refusal
- **THEN** the commit is taken, and the tables hold the rows of the publish, the policy and the refusal alone

## ADDED Requirements

### Requirement: Each start, run, lapse and ask is an event of the published form

The drive store SHALL write a start as `v1.ApplyStarted`, a run's begin as
`v1.ApplyJobStarted`, its end as `v1.ApplyFinished`, a lapse as `v1.ApplyTimedOut`
and an ask at a computer as `v1.ApplyRetryRequested` with `member` null, each with
every field of its published form
(`timber-records-each-apply-start-in-its-own-store`).

#### Scenario: A run that could not read its key

- **WHEN** a start, its run's begin and an end `unreadable` are recorded for `live` of `site`
- **THEN** the store holds a `v1.ApplyStarted`, a `v1.ApplyJobStarted` and a `v1.ApplyFinished` whose `answer` is `{"type": "unreadable", "source": …, "words": …}`, the last two with one `run` and the start's id

#### Scenario: An ask at a computer

- **WHEN** an ask of `live` is recorded on a host
- **THEN** the store holds a `v1.ApplyRetryRequested` with its own `id`, the start that it names and `member` null

### Requirement: The table of starts keeps each of the five events

The table `starts` SHALL hold a row for each of the five events, by its sequence,
naming the repository, the component, the installation, the start and the event as
the store holds it, whoever wrote it. It SHALL say of no row that it counts, since
only the rule of when says that.

#### Scenario: The cloud's start and a host's run

- **WHEN** the cloud's start of `live` syncs to a host, and the host's run records its begin
- **THEN** `starts` holds two rows of `live`, the start's sequence the smaller

### Requirement: What ends a run together is one commit

The drive store SHALL commit the report of a converged run and its end together,
the report first, and the refusal of a refused run with its end, so no reader sees
one without the other.

#### Scenario: A commit that the store refuses

- **WHEN** the store refuses the commit of a report and its end
- **THEN** the tables hold neither, and the record answers unreadable with the store's words

### Requirement: The socket's protocol names the records of a run

The protocol of the drive store's socket SHALL have a later number once its serving
process takes the records of a start and a run and answers an installation's
events, so no command hands them to a process that can't read them.

#### Scenario: A serving process of the version before

- **WHEN** `timber apply` reads the `hello` of a serving process of the protocol before
- **THEN** it treats it as any older process, and hands it no start
