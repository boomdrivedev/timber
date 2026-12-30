# Spec Delta

## MODIFIED Requirements

### Requirement: A publish refused for an entry names the pass that did not count

Where an output's cache entry is not found, and a pass of its build names
files and does not count, the refusal SHALL also name the signer it was
recorded under, what the policy at the judging revision lacks, and the line
of `[signers]` that would name it.

#### Scenario: A pass by a key not listed

- **WHEN** the store holds the entry only under the digest that `studio`'s pass of `cli:dist` names, and no entry of the policy lists `studio`'s key
- **THEN** the publish is refused naming the output and its build identity, and its words name `studio` and give its `[signers.studio]` lines

#### Scenario: Every pass counts

- **WHEN** the pass that names the files counts, and the store holds no entry at their digests
- **THEN** the refusal names the output, its build identity and the store asked, and no signer

## ADDED Requirements

### Requirement: A publish refused for what its store lacks names the store

Where a publish is refused since its store holds no cache entry of an output, or
no signed result that the landing names, the refusal SHALL name the store asked,
as a publish records it, and say that the run of the checks pushed to another
store or did not push. It SHALL offer nothing, and build nothing in the entry's
place (`a-publish-with-verdicts-asks-the-build-seam-for-nothing`).

#### Scenario: A computer that did not run the checks

- **WHEN** one computer's run pushed its files and its result to a layout on its own disk, and a second computer, bound to a layout of its own, publishes the landing
- **THEN** the publish is refused, its words name the second computer's layout by its path, and nothing is offered

#### Scenario: Two computers of one store

- **WHEN** one computer's run pushed to a store, and a second computer, bound to the same store, publishes the landing
- **THEN** the version is offered from the entries that the first pushed, and the second builds nothing
