The cloud's dispatch of a CI job names the start that the job runs, and so does the broker's offer of a kind's launch. A host's apply names the start that it wrote. The run records its begin and its end in timber's store, and each names that start. The end gives timber's answer: converged, refused, unreadable or absent, with the source's own words (`absent-refused-and-unreadable-are-three-answers`). An end ends only the start that it names.

A dispatch that names no start leaves each report to end any start of its installation. Then a late report of an old version ends the start of the new version, and the cloud sends the new version a second time. A run that records no end leaves its start to wait out its time, and no reader learns that the deploy failed. So a converged run records its report and its end in one push, the report first, and the rule reads a converged end's version as what the installation runs.

Breaks it:

- a dispatch or a launch that names no start
- a report or a refusal that ends a start other than its own run's
- a run's end that the run does not record, such as an answer of unreadable
- a run that records its begin after it changed the target

Does not break it:

- a run lost with its machine, or one that cannot reach its store, which records no end, and whose start lapses
- a CI job that its dispatch names no start for, such as a run from GitHub's own page, which applies nothing and says why
- the report and the refusal that a run also records, beside its end

Source: boomdrive-design's brief for the elaboration of 2026-12-18 asked that a report or a refusal end only the start whose run wrote it. The mistake it prevents: on boomdrive-cloud's main of 2026-12-18, a report ended any start of its installation, and a move during a run sent the new version twice.
