# Design

## Context

See proposal.md for why. It is built by the points of this path, 1 to 24,
of which 16 to 24 stand above the others. Today `push_folder` goes on after
a file that fails, and the sluice landing reads verdicts from
`refs/sluice/runs/<signer>`, by the combination in `Sluice-Tested`.

```mermaid
flowchart LR
  push["timber push &lt;folder&gt;"] -->|"1. files, each read back"| moon[("cache/moon")]
  push -->|"2. signed-result.json"| runs[("cache/runs<br/>sha256-&lt;64 hex&gt;")]
  commit["landing commit<br/>Sluice-Signed-Result: check@system sha256:…"] --> release["timber publish"]
  runs -->|"by the hash in the commit"| release
  moon -->|"by the digest in the result"| release
```

## Goals / Non-Goals

**Goals:** one pure function decides whether a named result is taken. After
it, a named result is a `Verdict` as any other, so the provenance, the link
and the checks of a move stay as they are.

**Non-Goals:** a push that reads the result, whose form is sluice's; a
search for another result where the named one is gone.

## Decisions

1. **The result's file is `signed-result.json`.** It can be no build
   identity, so one name tells it apart. Not a name with the hash, which the
   bytes give already.
2. **The push stops at the first failure and keeps the result last.** Where
   a name is at the same digest already, it is named again from that digest,
   which gives it the new moment: no new operation of the store. The JSON
   gets `result`.
3. **The landing seam gets three questions**, since the core names no
   outside program: `results_of(revision)`, `read_result(bytes)` and
   `again(branch, revision, check)`, the repair's command. The first answers
   `Named(results)`, empty for `none`; `Before`, where no landing up to it
   says anything of results; or `Silent { earlier }`. It reads commits alone.
4. **The sluice profile** parses the lines in `commit.rs`, with no git in it,
   and looks below the commit only where that has no line. A result's
   digests count whatever `pushed` says; under a ref, only where it is true.
   `again` leaves `--branch` out only where `refs/remotes/<remote>/HEAD`
   names the branch, since a job's clone often has no such ref.
5. **`crates/timber-core/src/results.rs` takes the results.** The pure `said`
   holds the bytes to the hash, the system, and a pass of the check with a
   file. `read` gets the bytes. `verdicts` asks `tell` for the signer, whose
   id in the policy the verdict takes. A result that only a root left holds
   is copied once every result of the landing is taken, its files first. An
   older root's mark names the root after it, so `Roots::left` takes both.
   `publish` and `sync` ask
   `verdicts`; `push <revision>`, and prune ask `read`, with no signer, as
   they do now. A result that is not taken refuses the publish and the
   prune; sync answers it on its own and goes on. `moved.rs` stays as it is:
   the `named` that it asks names nothing for a landing with a line.
6. **The publish asks before it claims a name**, for a component with no
   output too, since the link names each verdict. `Silent` refuses each
   version. `Named` with nothing in it is a landing with no verdicts.
7. **`cache/runs/` is a place of its own.** Its tag has the shape that
   `tag::of` refuses, a subject's referrers tag; the repository holds no
   attestation, so the registry takes it there. No listing of a build's
   entries has it, or a prune would take a result for one.
8. **`timber check` knows a check's files by `[build.outputs]`.** A
   provenance carries only the verdicts of its output's build, so no release
   meets a verdict of another task. A channel's verdict is refused only
   where a gate requires that check by its name: a suite asked for later is
   none of these. The keeping time is judged in days, and the refusal names
   the policy's own key, `keep_days` in this tree.
9. **Tried without the new sluice:** the tests make results from sluice's
   own example without `pushed`, bare and in a bundle. One test of the
   binary tier goes the whole way with a real signature, a bundle as a pool's
   run has one, since timber counts no other signature of sluice's.

## Risks / Trade-offs

- [sluice writes another file name] → The push refuses the folder before it
  writes, naming the file.
- [A lost result stops every component of its landing] → The refusal has the
  command. A link that left a verdict out would say less than the landing.
- [A host's own SSH key signed the result] → The release is refused as signed
  by no signer that the policy names: sluice signs in its own SSH namespace,
  and `host-key-signer` counts a signature in timber's alone. Until a result
  was named, such a landing's files were found by the build's identity. Each
  check that makes an output has to run on a pool that signs as a workflow,
  before its repository's sluice writes a line.
- [A bolt's result stands only in a root left] → Prune refuses until that
  bolt publishes again. The prune change decides whether that stays.

## Migration Plan

timber releases this before sluice writes a line. Until then each landing is
read the old way. An older timber is safe to go back to until the first
landing with a line.
