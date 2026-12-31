# branch-landing Specification

## Purpose
The landing seam bound to a plain git branch (C.6), for a repository
that runs no landing gate: a revision is landed when the branch holds
it, and no landing records verdicts.

## Requirements

### Requirement: A revision is landed when the branch's history holds it

The branch landing SHALL answer that a branch has landed a revision
when the revision is the branch's head or one of its ancestors, the
branch read from the remote where one is bound and from the repository
otherwise (77, C.6). A revision the branch does not hold SHALL be
answered not landed, as an answer and not a refusal.

#### Scenario: Landed and not

- **WHEN** landed is asked of the branch's head, of an ancestor of it, and of a commit on another branch only
- **THEN** it answers landed, landed and not landed

#### Scenario: The remote's branch

- **WHEN** the branch is bound to a remote whose branch holds a revision the local branch does not
- **THEN** landed answers landed

### Requirement: There are no verdicts

Verdicts-of SHALL answer an empty set for every revision the repository
holds, which is neither absent nor unreadable (78, C.6).

#### Scenario: A landed revision's verdicts

- **WHEN** verdicts-of is asked of a landed revision
- **THEN** it answers an empty set

### Requirement: A branch that cannot be read is unreadable

Where the repository cannot be read, landed and verdicts-of SHALL
answer unreadable naming the landing, carrying git's words verbatim
(58, 59, core.19). Where the bound remote does not answer, they SHALL
answer from the host's copy as last fetched (77, C.6), and SHALL answer
unreadable with the remote's words only where the copy holds nothing to
answer from, never not landed and never an empty set.

#### Scenario: The repository is gone

- **WHEN** the repository is removed and landed and verdicts-of are asked
- **THEN** both answer unreadable carrying git's words unchanged, and verdicts-of does not answer an empty set

#### Scenario: A remote never fetched

- **WHEN** the bound remote is removed before landed or verdicts-of was ever answered from it, and both are asked
- **THEN** both answer unreadable carrying git's words unchanged

### Requirement: The branch's landing group passes, and S13 against it

The conformance suite's landing group SHALL pass over the branch
landing with no remote bound and with one (93, C.6). In both, its
scenarios of verdicts and of the judging revision SHALL be named not
applicable, since the branch records and names none; a landing read as
last fetched SHALL be so only with no remote, since the repository is
then the landing itself. S13 SHALL play against it as "S13 plays over
the branch landing and the moon build" says.

#### Scenario: The landing group over a branch

- **WHEN** the suite's landing group runs over a rig binding the branch landing with no remote
- **THEN** the report names the profile `branch`, names verdicts as the landing recorded them, a landing read as last fetched and the judging revision as the landing named it not applicable with their reasons, and every other scenario passed

#### Scenario: The landing group over a branch on a remote

- **WHEN** the suite's landing group runs over a rig binding the branch landing to a remote
- **THEN** the report names the profile `branch`, names verdicts as the landing recorded them and the judging revision as the landing named it not applicable with their reasons, and every other scenario, a landing read as last fetched among them, passed

#### Scenario: S13 over a plain branch and moon

- **WHEN** a scratch repository's branch, which no landing gate runs, holds a revision whose output moon makes and passes, and the revision is published and then verified under each of two policies
- **THEN** the publish offers the version with no verdict carried; verify under the policy requiring a verdict reports no verdict counted, and under the policy requiring provenance alone reports the provenance counted

### Requirement: The branch is read on the remote, and from the copy where it does not answer

With a remote bound, every read of the branch from the remote SHALL
fetch it into the host's copy, which then says when it was fetched;
where the remote does not answer, landed SHALL answer from the copy of
the branch, saying when it was fetched and carrying git's words, and
verdicts-of SHALL answer an empty set for a revision the repository
holds, saying when the remote was last fetched (77, 78, C.6). With no
remote bound, the repository is the landing and every answer says so.

#### Scenario: Landed as last fetched

- **WHEN** landed is answered for a revision from the remote, the remote is removed, and landed is asked again
- **THEN** it answers landed from the copy, with a fetch time no earlier than the first answer and git's words unchanged

#### Scenario: Landed on the remote after the fetch

- **WHEN** a revision reaches the remote's branch after the host last fetched it, by timber or by git, the remote is then removed, and landed is asked of the revision
- **THEN** it answers not landed from the copy, saying when the copy was fetched, never landed

#### Scenario: No remote bound

- **WHEN** landed and verdicts-of are answered with no remote bound
- **THEN** each says it was read from the landing itself

### Requirement: A branch that changes while it is read is read as listed

Where the branch changes or goes on the remote between the landing's
listing of it and its fetch, the landing SHALL answer it as it was
listed, and its copy SHALL hold what was listed. Where the remote does not give an object that
it listed, the landing SHALL list and fetch again, three times at most,
and SHALL then answer as where the remote does not answer
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A branch deleted while it is read

- **WHEN** the remote's branch is deleted, or replaced by an unrelated commit, after the landing listed it and before it fetches, and landed is asked of the head it listed
- **THEN** it answers landed, read from the landing itself, and the copy holds the head it listed

#### Scenario: A branch swept away while it is read

- **WHEN** the remote's branch is deleted and its commits are swept away after the landing listed it and before it fetches
- **THEN** the landing lists the remote a second time and answers not landed, read from the landing itself

#### Scenario: An object the remote never gives

- **WHEN** the remote lists the branch at a commit that it never gives, and landed is asked
- **THEN** the landing lists the remote three times, and answers from the copy with its fetch time and git's words, or unreadable with git's words where the copy holds no such branch

### Requirement: S13 plays over the branch landing and the moon build

S13 SHALL play over the branch landing and the moon build: a revision
on a branch sluice does not run is published with no verdict carried;
verify under a policy that requires a verdict counts none, and under
one that requires provenance alone counts the provenance (S13, 15,
111).

#### Scenario: S13 published with no verdict

- **WHEN** S13 plays over a rig binding the branch landing and the moon build, and publishes a revision of a branch no landing gate runs
- **THEN** the version is offered with no verdict carried; verify under a policy requiring a verdict counts none, and under one requiring provenance alone counts the provenance

### Requirement: Newest is each branch's head

The branch landing SHALL answer newest with each branch the remote
holds where one is bound, and the repository's otherwise, at its head,
since the branch's history holds each revision it landed (77, C.6).
Read from the copy, it SHALL answer each branch the copy holds, as last
fetched.

#### Scenario: Two branches

- **WHEN** the repository holds `main` and `bolt/x`, and newest is asked
- **THEN** it answers `bolt/x` and `main`, each at its head

#### Scenario: A branch deleted

- **WHEN** `bolt/x` is deleted on the remote, and newest is asked
- **THEN** it does not answer `bolt/x`

### Requirement: A plain branch holds no results at a revision

Checks-at SHALL answer an empty set for every revision the repository
holds, and SHALL answer as verdicts-of does where the repository or its
remote cannot be read (58, 59, 78, C.6).

#### Scenario: A landed revision's results

- **WHEN** checks-at is asked of a landed revision
- **THEN** it answers an empty set

#### Scenario: The repository gone

- **WHEN** the repository is removed and checks-at is asked
- **THEN** it answers unreadable carrying git's words unchanged, and no empty set

### Requirement: The branch landing names no judging revision

The branch landing SHALL answer every revision with no judging revision,
landed or not, whatever trailers its message carries: on a plain branch
a commit's author writes its message, so no trailer there names the
revision whose gate judged it
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`). A landed
revision is then published and judged under its own revision's policy.

#### Scenario: A commit that carries sluice's trailer

- **WHEN** a commit on the plain branch carries `Sluice-Submission` and `Sluice-Judged-At` trailers naming its parent, and landed is asked of it
- **THEN** it answers landed with no judging revision

### Requirement: The branch landing names no signed result

The landing over a plain branch SHALL answer that no landing of the branch
says anything of signed results, whatever lines its message carries: on a plain branch a
commit's author writes its message. Asked to read a result or for the
command that makes one, it SHALL answer absent.

#### Scenario: A commit that carries sluice's line

- **WHEN** a commit on a plain branch carries `Sluice-Signed-Result: app:build@linux-x64 sha256:` and 64 hex digits
- **THEN** the landing answers that none says anything of results

### Requirement: A plain branch runs no check when asked

The branch landing SHALL refuse every ask for checks, naming the revision
and each check and saying that it runs none when asked, whether a remote
is bound or not and with nothing read.

#### Scenario: An ask

- **WHEN** `shop:accessibility` is asked for at a landed revision
- **THEN** it is refused naming the landing `branch`, the revision and `shop:accessibility`, and git is not run

### Requirement: A plain branch has no recent landing that names a result

Asked for the recent landings that name results, the landing over a plain
branch SHALL answer none, whatever lines a message carries. It SHALL refuse
a shallow clone, a partial clone and one that lacks a branch of its remote
as the landing over sluice does, and be unreadable where the remote does not
answer.

#### Scenario: A commit that carries sluice's line

- **WHEN** a commit of today on a plain branch carries a `Sluice-Signed-Result` line
- **THEN** the answer is empty

#### Scenario: A shallow clone

- **WHEN** the clone was made with a depth of one
- **THEN** the answer is refused, saying that the clone is shallow
