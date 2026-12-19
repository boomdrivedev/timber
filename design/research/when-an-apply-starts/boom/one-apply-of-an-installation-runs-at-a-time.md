An apply changes a system. Two applies of one installation at once can leave the system with parts of two versions. The concurrency group of `timber.yml` keeps two CI runs of an installation apart. It does not keep a host's apply apart from a CI run, or a run that outlasts its start's wait apart from the next try.

So each run records its begin, naming its start, before it changes anything. While a run has begun and has not ended, timber's rule makes no start of its installation, and a move of its channel waits for the run's end. A run whose start ended or was replaced before its begin applies nothing. A run holds its start for one hour at most: the CI job's timeout and a host's apply both end the run at that hour, and the start then lapses.

Breaks it:

- a run that applies with no start of its own
- a run that applies under a start that ended or that another start replaced
- a start of an installation made while a run of that installation goes on
- a run that goes on for more than one hour after its begin

Does not break it:

- a move that replaces a start whose run has not begun
- a CI run that GitHub cancels while it waits in its group, which never began
- the applies of two installations at once

Source: `an-apply-runs-wherever-the-operator-binds-it` and `timber-runs-in-a-ci-job-by-its-own-action` each ask for one apply of an installation at a time. sluice's pool keeps the same shape: the start of a job is the claim of its run, and a lost job lapses (`a-pools-job-start-is-its-claim-and-a-lost-job-lapses`).
