An apply changes a system. Two applies of one installation at once can leave the system with parts of two versions. The concurrency group of `timber.yml` keeps two CI runs of an installation apart. It does not keep a host's run or a kind's run apart from a CI run.

So each run records its begin, naming its start, and applies only once its begin counts in the store's order. A begin counts where its start counts and is out, and where no other run of the installation holds a start. A run holds its start from its begin to its end, for one hour at most. A run whose begin does not count applies nothing.

The cloud's object records a lapse where no run began by a start's wait's end, and where a run has not ended one hour after the object took its begin. It decides each lapse by its own clock, never by a time that a host wrote. A run ends itself sooner. The CI job's timeout counts 60 minutes from the job's own start. A host's apply counts one hour from its begin on a clock that counts the host's sleep, and then ends its adapter's program.

Breaks it:

- a run that applies with no begin that counts
- a begin that counts while another run of the installation holds a start
- a run that goes on for more than one hour after its begin
- on a drive with the cloud, a lapse that a host's clock decides

Does not break it:

- a move that replaces a start whose run has not begun
- a CI run that GitHub cancels while it waits in its group, which never began
- the applies of two installations at once
- on a drive with no cloud, a lapse that the host's clock decides, since the host is the store's one writer

Source: `an-apply-runs-wherever-the-operator-binds-it` and `timber-runs-in-a-ci-job-by-its-own-action` each ask for one apply of an installation at a time. sluice's pool keeps the same shape: the start of a job is the claim of its run, and a lost job lapses (`a-pools-job-start-is-its-claim-and-a-lost-job-lapses`). A run holds its start for a fixed hour, not while it shows a sign of life as a lease does: no target refuses a run that wakes after its lapse, so the run ends itself.
