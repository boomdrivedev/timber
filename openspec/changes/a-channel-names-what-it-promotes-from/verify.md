# Verify: a-channel-names-what-it-promotes-from

## Outcome

Read on 2026-12-25 at `e8404b19c`, for what changed since `f2c87897b`,
against main at `84d49ec5f`. The checks pass, and OpenSpec finds the change
valid with every task done. Two sentences of the change do not hold of the
code, so it goes back to its apply stage and is not archived. Neither
touches a policy file that one of our repositories holds.

## Found work

1. **A followed policy whose `[layout]` names `bound_to` reads, and the spec
   says that it does not.** `followed-moves` says that any key but a renamed
   one "that a policy in force is refused for SHALL leave the policy
   unreadable". Design 3 says "Each other key found refuses it, as in
   force", and the comment of `Of::Followed` in
   `crates/timber-verify/src/policy/mod.rs` says "any other is unreadable".
   In force, `[layout] bound_to` refuses the whole policy. Followed, it does
   not: `Of::refuses` asks `Found::left_out`, which is none for
   `Found::Refused`, and nothing in the followed check reads the layout. In a
   test of a followed channel, `stable`'s move counted under such a file. The
   same file with `promotes_from` in `[layout]` was unreadable. With
   `bound_to` in `[acceptance]`, the acceptance alone is unreadable.

   Main's reader answers the same of `[layout] bound_to`, so the code agrees
   with main and the words do not agree with the code. Narrowing the words
   keeps main's reading: a key that only a channel's table names is refused
   where its own table is read. No test holds either way today.
2. **An access past what the reader can count is not told why.** Design 5
   says that past the hour the words also say that a yes grants temporary
   access for at most one hour. `9223372036854775808s`, and a number of 40
   digits with `m`, are told `is over the greatest time, 1h: write a time
   from 1m to 1h` and no more, while `9223372036854775807s` is told both.
   `past_the_hour` in `crates/timber-seams/src/policy.rs` reads the text again
   with no limit of its own, and the reader refuses it there too. Main
   answered such a text as past the hour. What it says to write is right.

## What holds

"Main" is a build of `84d49ec5f`. Both builds were given the same files.

- **`timber check` over our policy files.** The 15 repositories whose main
  holds one, each checked out at the main that this computer holds, with and
  without `--strict-workflows`. For 14 the output and the exit code are
  main's, byte for byte. `staging-lib` is told of `bound_to` as well, and with
  `promotes_from` written there the one refusal left is the one that main
  gives of its `timber.yml`. No file is newly refused for anything but a
  renamed key. The refusals that both builds give are of those repositories'
  own files.
- **Those 15 files read as a followed policy and as an older revision**
  answer every part as on main.
- **A followed policy.** `bound_to` and `keep_days` read as on main. An
  unknown key refuses the policy. Both names in one table refuse it, as on
  main, in other words. A file that names `promotes_from` or `expire_after`
  alone reads, which main refuses as unknown. Over main's own wrong policy
  files, only words differ.
- **`[acceptance]` and `[layout]`.** At an older revision `bound_to` is
  refused in main's words, but where its value is no text, which main refused
  by its type. `promotes_from` there is left out and the claims are answered.
  In force each is refused, and both in one answer.
- **The followed channels.** Main's ten examples, whose policies name
  `bound_to`, answer byte for byte as main wrote them, and so do this
  change's eleven. `a-channel-bound-by-the-old-name` is main's
  `a-bound-channels-move`, byte for byte.
- **The words of a length of time.** `0m`, `60m`, `1h0m`, `0h60m`, `1h60m`,
  `00m`, `90`, `3600`, `61s`, `3599s`, `1m30s`, `0090s`, `1.5m`, texts of 40
  digits and others: each value that a refusal says to write is one that the
  key takes. `1h0m` says to write `1h`.
- **The merge of the bolt** at `24dad0027` is git's own merge of its two
  parents, with nothing written by hand.
- **The page.** `self-hosting.mdx` says what the check reads and how a
  followed policy and an older revision read, as the code does.

What the verify at `44a785683` held was not read again.

## The checks

The repository's checks for this head, run once, exited 0: `passed: 35 tasks
(33 replayed)`. A replayed task's result stands for the same inputs. They
leave out the archives and the site's release, which run on the pool, and the
`end_to_end` programs, whose passing rests on tasks.md.

## OpenSpec

- `openspec instructions apply --json`: 53 of 53 tasks done.
- `openspec validate --strict`: the change is valid.

## The specs

| spec | finding |
|---|---|
| `followed-moves` | short of its one requirement, by found work 1; both of its scenarios are met |
| `policy-check` | met |
| `policy-file` | met; found work 2 is of design 5, and no scenario names such a number |
| `channel-movement`, `policy-moves`, `cache-keeping`, `seam-contracts`, `command-line` | met, as the verify before this one found, and unchanged since |
