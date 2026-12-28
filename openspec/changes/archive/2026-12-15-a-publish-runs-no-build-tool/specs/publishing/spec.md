## ADDED Requirements

### Requirement: A publish with verdicts asks the build to make nothing

Where the landing carries verdicts, a publish SHALL ask the build seam no
ensure and no report. It SHALL ask the build to restore each output,
handed its task and the build identity of its passing verdict, from the
entry rendered from the store, and pack what the build answers. Any other
answer of a restore SHALL be the publish's whole answer, before the name
is claimed (`a-publish-runs-no-build-tool@425b9e23a77d`).

#### Scenario: Each output restored

- **WHEN** a landing whose verdicts pass on both outputs' tasks is published and the store holds both entries
- **THEN** the fake build records a restore of each output with its task and its verdict's build identity, and no ensure and no report, and each provenance claim names that build identity

#### Scenario: An entry that restores nothing

- **WHEN** the fake build answers absent to the restore of one of two outputs
- **THEN** the publish answers that absent, no tag of the version is claimed, and the store records no put

### Requirement: A component that declares no outputs asks the build nothing

A publish of a component that declares no outputs SHALL ask the build
seam nothing, and SHALL resolve and render no cache entry, whatever
verdicts the landing carries; it SHALL offer the version with its notes
(`a-publish-runs-no-build-tool@425b9e23a77d`).

#### Scenario: No outputs and no verdicts

- **WHEN** the one component declares no outputs, and a revision landed with no verdicts is published
- **THEN** the fake build records no call, and the version is offered

#### Scenario: No outputs and passing verdicts

- **WHEN** the one component declares no outputs, and a revision landed with passing verdicts whose entries the store holds is published
- **THEN** the fake build records no call, no cache name is resolved, and the version is offered

## MODIFIED Requirements

### Requirement: Every output is ensured in one asking and its outcome read

Where the landing carries no verdicts for the revision, a publish SHALL
ask the build seam to ensure every output the component declares in one
asking, then read each output's build identity, outcome and files,
before anything is packed. An output the build could not make SHALL
refuse the version whole, naming each such output (74, 75, 16). Where
the landing carries verdicts, the publish SHALL ask no ensure and no
report.

#### Scenario: One asking for every output

- **WHEN** a component declaring two outputs is published from a landing with no verdicts
- **THEN** the fake build records one ensure naming both outputs, then a report of each, before any pack

#### Scenario: An output the build could not make

- **WHEN** the landing carries no verdicts, and the fake build cannot make one of a component's two outputs
- **THEN** the publish is refused naming that output, and nothing is packed or put

#### Scenario: The cache filled before the asking

- **WHEN** a landing with verdicts is published and the store holds the cache entry of each output's build identity
- **THEN** each entry's render into the checkout precedes the restore of its output, and the fake build records no ensure and no report

### Requirement: An output is a pass only by the build and the landing together

Where the landing carries no verdicts for the revision, an output SHALL
be a pass only where the build reports a pass. Where it carries verdicts,
an output SHALL be a pass only where a verdict of its task, the check the
policy names for it, passes, and its build identity SHALL be that
verdict's (111). A version any of whose outputs is not a pass SHALL be
refused whole, naming the output, with nothing offered (16).

#### Scenario: The build reports a failure

- **WHEN** the landing carries no verdicts and the fake build reports one output's outcome as a failure
- **THEN** the publish is refused naming that output and its outcome, and the store records no put

#### Scenario: Only a failing verdict names the build

- **WHEN** the landing carries verdicts and the only verdict of an output's task failed
- **THEN** the publish is refused naming that output and the failed verdict's build identity, and nothing is offered

#### Scenario: A landing with no verdicts

- **WHEN** the landing carries no verdicts for the revision and the build reports every output a pass
- **THEN** the publish offers the version, and each provenance claim carries no verdict (S13)

#### Scenario: Two passing verdicts of one task

- **WHEN** the landing carries two passing verdicts of an output's task, naming two build identities
- **THEN** the output's build identity is the one the first of them names, in the landing's order

### Requirement: An output no verdict names is refused naming both

Where the landing carries verdicts for the revision, an output whose task
no verdict of the landing is of, or that the policy names no task for,
SHALL be refused, naming the output, its task where it has one, and every
check the verdicts are of, and nothing of the version SHALL be offered
(15, I3).

#### Scenario: A build the landing never checked

- **WHEN** the landing's verdicts are of `test` alone, and an output's task is `site:make`
- **THEN** the publish is refused naming the output, `site:make` and `test`, and the store records no put

#### Scenario: An output with no task

- **WHEN** the landing carries verdicts, and the policy names no task for an output
- **THEN** the publish is refused naming the output and the checks the verdicts are of, and the store records no put

### Requirement: The name is claimed after the outputs are judged and before anything is packed

A publish SHALL claim the version's name only after every output is
ensured or restored and judged, and before any output is packed, so a
version refused for its outputs claims no name, and no build is handed
the version (22, core.12, core.13).

#### Scenario: A refused version claims nothing

- **WHEN** a publish is refused because an output is not a pass
- **THEN** no tag of the version's name exists in the local or the shared history

#### Scenario: The claim before the first pack

- **WHEN** a version is published
- **THEN** the tag of its name exists before the first pack is asked, and no ensure, report or restore the fake build records names a version

### Requirement: Where the landing carries verdicts, the outputs come from the store

Where the landing carries verdicts, a publish SHALL resolve the cache
entry of each output's build identity, once each, and render each the
store holds into the checkout through every bound projection that renders
cache entries, before the build is asked to restore it (52, 135). It
SHALL ask the store only to resolve and read for this, write nothing to
it, and a render's refusal or unreadable answer SHALL be the publish's
whole answer.

#### Scenario: Entries rendered from the store

- **WHEN** a landing whose verdicts pass on the two outputs' tasks with two build identities is published, and the store holds both entries
- **THEN** both are resolved and rendered into the checkout, and the store records no put and no name for them

#### Scenario: A failed verdict's build identity

- **WHEN** a landing's verdicts fail on one build identity, and pass on the outputs' tasks and on a check that is no output's task
- **THEN** only the entries of the outputs' build identities are resolved

#### Scenario: A landing with no verdicts fills nothing

- **WHEN** the landing carries no verdicts for the revision
- **THEN** no cache name is resolved and nothing is rendered before the build is asked (C.6)

### Requirement: An output whose entry the store lacks refuses the version

Where the landing carries verdicts, an output whose build identity's
cache entry was not rendered from the store SHALL refuse the version
whole, naming the output and its build identity, before the version's
name is claimed and with nothing packed or offered (15, 16, 58, I3). A
publish SHALL never offer bytes a build made on its own host in place of
the landing's.

#### Scenario: One output's entry missing from the store

- **WHEN** a component's two outputs' tasks pass in the landing's verdicts on two build identities, and the store holds the entry of only one
- **THEN** the publish is refused naming the other output and its build identity, no tag is claimed, and the store records no put

#### Scenario: Every entry held

- **WHEN** the store holds the entry of every output's build identity
- **THEN** the publish offers the version, and each artifact's bytes are packed from what the build restored from the output's entry

#### Scenario: A plain branch builds on the publishing host

- **WHEN** the landing carries no verdicts and the store holds no cache entry
- **THEN** the publish offers what the build left on the host, and is not refused for an entry missing (135, S13)
