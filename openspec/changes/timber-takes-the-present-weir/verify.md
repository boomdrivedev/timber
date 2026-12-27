# Verify report

Read at `a20ff01e1`. **The work goes back to the apply stage.** The change
is not archived.

## Finding: the branch holds neither main nor its bolt

`a20ff01e1` holds neither timber's main, `c95ba7fcf`, nor
`bolt/timber-next`, `c481108a9`, which holds that main. The branch parts
from the bolt at `6d92c8a2b`. So what main brought since, Jira's telling
and a channel's required checks among it, was never built against the
present weir. A trial merge by `git merge-tree` names one conflict,
`Cargo.toml`.

What the apply stage does:

1. `git merge bolt/timber-next`, no rebase. In `Cargo.toml` this branch's
   pins win, and main's new entries stay.
2. Build and mend the code that main brought for the present weir as the
   rest was: each event that it writes goes through the named fields
   (design 5), each opening of the store lets go as design 1 says, and
   nothing of main's goes out because it is in the way. Look at Jira's
   teller, checks-at and ask-checks on the landing, and the channel's old
   moves.
3. Run format, types, OpenSpec, and all tests of `timber-command`,
   `timber-core` and `timber-conformance` once, one `sluice exec` at a
   time. No Linux archive.
4. Name in the last message each place of main's that needed a change.

## The checks

`sluice exec bolt/timber-next` was started once and stopped before its
end, once this finding was known. It gives no verdict. No failure stood in
its output when it was last read.

## OpenSpec

Not run: `openspec instructions apply` and `openspec validate --strict`.
`tasks.md` shows every task ticked.

## The specs against the work

A reading of the code, not finished, found no requirement of the delta
spec unmet at `a20ff01e1`. It covers nothing that main brought.
