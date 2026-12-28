# Design

## Context

See proposal.md for why. What stands at the head that this change starts from:

- `printable` (`crates/timber-seams/src/printed.rs`) escapes each control
  character and the second character of every `::` and `##`. `render::not` runs
  each reason through it, so `[::1]` prints as `[:\u{3a}1]`.
- `crates/timber-command/src/commands/status.rs` prints the version raw in
  four places: `channel` (`head.to.version`), `promoted` (`f.version`, the
  version moved from), `head` (what an installation should run or waits for)
  and `installation` (`runs.version`). `promoted` runs the version moved to
  through `printable` already.
- A landing answers what it could not read as `UnreadRecord`s beside its
  verdicts. sluice's profile makes one in two places of
  `profiles/landing/sluice/records.rs`: for a file that is no record, and for a
  signer's ref that points at no commit. Nothing tells the two apart.
- `Run::component` in `crates/timber-core/src/publish.rs` builds
  (`recorded_none`) where there is no verdict and nothing unread, or where the
  policy lists no signer of results. Otherwise it restores, and `by_task`
  refuses for want of a verdict.

What binds the work:

- `every-tool-prints-an-error-in-one-json-form@964c1dff6018`: with `--json` an
  error is one object, whose `message` is the reason for a person and holds a
  refusing source's own words. This change alters text alone: no member, no
  `kind` and no exit code changes, and no JSON writer calls `printable` anew.
- `absent-refused-and-unreadable-are-three-answers@828b967a760f`: a ref that
  points at no commit stays unreadable and is named as such. It is never
  dropped, and never turned into an absent record.
- `the-core-names-no-outside-system`: the core and the seams say "revision",
  never a ref of sluice's.
- `publish-offers-only-what-the-verdicts-name-and-moves-nothing@bcf096144d17`:
  it governs a landing that has verdicts. The build that this change lets
  through is of a landing that has none.
- `a-rule-over-every-input-is-one-property-test`: what `printable` keeps is a
  property over every text.
- The repository is public: no test name, comment or commit names a private
  repository, a person or a computer. Test data uses the names that the tests
  hold already, such as `studio`, `box` and `forge`.

## Goals / Non-Goals

**Goals:**

- One function decides what is escaped, and every caller gets the mend.
- The landing alone says what a record that it could not read is about.

**Non-Goals:**

- A change to what a required check of a channel asks (`timber-verify`'s
  `checks.rs`), or to a sync, which no such record stops.
- A change to how a source's own words are printed: they stay unchanged.

## Decisions

### 1. `printable` escapes a `::` only where nothing but whitespace is before it

GitHub's runner trims a line's leading whitespace and reads a command only
where the rest begins with `::`. Its older form, `##[`, it finds anywhere in a
line. So `printable` escapes the second character of a `::` where every
character before the pair is whitespace that is no control character, and
keeps every other `::`. A control character is printed as its escape, which is
no whitespace, so a `::` after a line's end within a name is within the
printed line and is kept: `a`, a line's end and `::error::b` print as the one
line `a\n::error::b`, whose `\n` is two characters. Each control character and
each `##` stay escaped as they are. Printing a printed text again still changes
nothing.

A text that begins with a bare `::1` is still escaped, since `printable`
cannot know whether its caller puts words before it. Every reason that names an
address has words or a scheme before it.

Not taken: escaping no `::` between brackets. A name from outside can hold
brackets, and the rule would guess what an address is. Not taken: a second
function for reasons. Each caller would choose, and a wrong choice is the fault
that this change mends.

### 2. Status runs each version through `printable`

The four raw places of Context call `printable(….version.as_str())`. The
brief names the first two; the other two print the same move's version, or a
report's, by the same fault. The versions of `between` and of a channel's
checks come from git tags, whose names can hold no control character and no
`:`, so they stay as they are.

### 3. `UnreadRecord` says whether it was found under the revision

`UnreadRecord` in `crates/timber-seams/src/landing.rs` gets
`of_revision: bool`: true where the landing found it under the revision asked
for, false where what it found holds nothing under any revision. `held` in
sluice's profile gives false for a ref that points at no commit and true for a
file that is no record. The member takes no serde default, since no kept
document holds the type.

Not taken: leaving such a ref out of `unread`. A required check that names the
ref's signer would then read as missing in place of unreadable. Not taken: the
core matching the reason's words, since a program reads no reason.

### 4. A publish builds where nothing unread is of the revision

`recorded_none` becomes: no verdict, and either no unread record with
`of_revision`, or a policy that lists no signer of results. `Run::unread`, the
words of a refusal, goes on naming every unread record of both kinds, so a
refusal beside a pass that does not count still names a stray ref. The command
names the ref in either case, since `tell_passed_over` prints what the landing
passed over.

The build is no weaker for it. The version carries no verdict, so a channel
that requires one refuses the version, and a check that names the ref's signer
stays unreadable.

## Risks / Trade-offs

- [A CI service other than GitHub's reads a `::` within a line] → none that
  timber writes a workflow for does, and `##` stays escaped everywhere.
- [A ref that once held the landing's passes is overwritten to point at no
  commit, and the publish builds in place of taking the tested bytes] → the
  command names the ref, the version carries no verdict, and no channel that
  requires one takes it.
- [Tests hold the old form of a `::` within a line] → task 1.2 names each.
