# Verify

Outcome at 421ffe28f: the change goes back to apply, with the five findings
below. It is not archived.

## Checks

- `sluice exec bolt/timber-reaches-the-clouds-registry`: no outcome. It was
  stopped while it waited for room on its host, before any check ran.
- `openspec instructions apply` and `openspec validate --strict`: not run.
  `tasks.md` has every task ticked, as read.
- The specs, the code and the tests were compared by reading. Findings 1 to 4
  were confirmed in the text and the code; no test was run for them.

## Findings

1. **Each good line of a landing counts, though another line of it cannot be
   read**, on the newest landing of another branch too.
   `crates/timber-core/src/named.rs`, near 188 to 192, takes no result from
   such a landing, so what its good lines name goes once the landing is older
   than the keeping time. `stores.mdx` says that it stays however old. The
   good lines are to be taken as `recent` takes them
   (`profiles/landing/sluice/commit.rs`, near 308).
2. **A line that cannot be read is said**, on an older landing of the pruned
   branch, with its commit and the line, as a lost result is. `recent` passes
   over it with no word. Where the line has a form that this timber does not
   know, as a newer one can, the prune removes no signed result and says why.
   A line that is plainly broken names nothing, and is only said.
3. **Another branch stops no prune.** `LandedResults::Silent` (`named.rs`,
   near 197) refuses for any branch, and `commit.rs`, near 313, answers
   unreadable for a commit of any branch with no readable date. Both are to
   hold for the pruned branch alone, as the comment at `named.rs` 154 to 156
   says, and what the other branch's landing could name is kept.
4. **The design says one thing of a bad line.** `design.md` line 124 says
   that one in a recent landing stops the prune; line 59 and the code say that
   it names nothing and that the commit's other lines count.
5. **`proposal.md`, lines 5 to 9, says the rule that holds**, in place of a
   description of the behavior before the change.

Findings 1 to 3 each need a test.

## Specs that the findings touch

- `cache-keeping`, "Another branch's words stop no prune", in the standing
  spec: it says that another branch's landing with a line in another form
  names no entry, which finding 1 changes, so the delta has to modify it.
- `cache-keeping`, "A named result tells which entries a newest landing
  names": it refuses a prune for any newest landing that says nothing of its
  results where an earlier one does, which finding 3 holds to the pruned
  branch.
- `sluice-landing`, "A recent landing is read from every branch and tag", and
  `command-line`, "The text of a prune says why each entry stays": finding 2
  adds what is said of a line, and the form that is not known.

## For the apply stage

- The repository is public. A commit message, a spec, a test and a document
  say the rule that holds, never that something was wrong before, and name no
  private repository, person, computer or agent.
- Checks: format, lint and type check of each crate or project changed, and
  the tests of what changed, one `sluice exec` at a time. A test that fails on
  a busy computer runs once more alone. The whole gate is the merge queue's.
