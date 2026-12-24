# Verify: timber-refuses-a-key-that-it-does-not-know

## Outcome

Not archived. Verified on 2026-12-24 at `004e0809b`: two checks fail, and
one answer does not name the keys that it left out. All of it is for the
apply stage.

## The checks

`sluice exec bolt/timber-refuses-a-misspelled-setting`, run once, exited 1:
`failed: conformance:coverage, conformance:test`. Every other task that it
ran passed.

**`conformance:test`**: 40 passed and 2 failed.

- `fakes::the_core_rebuilds_the_record_over_the_fakes`, the scenario `a
  rebuild records only publishes and reports` (clause 63), at
  `crates/timber-conformance/src/core/record.rs:218`: `the policy was asked
  [Declarations, Installations, Declarations, UnknownKeys, Declarations,
  UnknownKeys, Declarations, UnknownKeys]`. The scenario allows
  `Declarations` and `Installations` alone.
- `fakes::the_core_verifies_over_the_fakes`, the scenario `the policy read
  at the landed revision` (clause 65), at
  `crates/timber-conformance/src/core/verify.rs:430`: `the policy was asked
  2 times`, `left: 2`, `right: 1`. The scenario leaves out `Declarations`
  alone. `openspec/specs/conformance-suite/spec.md:514` says too that the
  policy is asked once, and this change has no delta for that spec.

**`conformance:coverage`**: four new scenarios of the `policy` group cite
nothing: `a revision with an unknown key`, `a revision with no unknown key`,
`one key left out` and `the unknown keys of no policy`.

## OpenSpec

- `openspec instructions apply --json`: 26 of 26 tasks done, `all_done`.
- `openspec validate --strict`: the change is valid.

## The specs

Read against the code and its tests. The tests under `end_to_end`, those of
tasks 2.5 and 4.7 among them, are not in the checks' run, and were read and
not run here.

| spec | finding |
|---|---|
| `policy-file` | met |
| `policy-check` | met |
| `seam-contracts` | met; its four scenarios cite nothing, as above |
| `seam-fakes` | met |
| `landed-policy` | met, but for one answer of `An answer names each key that it left out` |

**The record of a signed policy names no key that it left out.**
`counted::record` in `crates/timber-core/src/counted.rs` reads the policy at
the revision that the signed policy is over, through `older()` where that
revision is below the head. Its answer, `PolicyHeld`, has no
`unknown_keys`, and `held_text` in `crates/timber/src/commands/policy.rs`
prints none. The requirement holds each answer that rests on an older
revision's policy to carry them. So a member's signature over an older
policy with `aprovers` is held, and nothing says that the key was left out.
This was found by reading; no test covers it. Design 7 does not list this
answer.

## The files people wrote

`timber check`, built from this change, over `.config/timber.toml` as each
repository's `origin/main` holds it in this computer's copy, read on
2026-12-24, in a scratch checkout of its own. Nothing was changed in any
repository.

**No file has a key that timber does not know.** One file is still to
mend, the one whose table `[installations]` replaced:

| repository | file and line | the line now | the line in its place |
|---|---|---|---|
| `madswan-dev/dashboards` | `.config/timber.toml:32` | `[environments.dashboards.deneb]` | `[installations.dashboards.deneb]` | <!-- boom: allow environment -->

Its lines 33 and 34 stay as far as this change goes. With line 32 mended in
the scratch checkout, no key of the file is unknown.

`boomdrivedev/timber-action`'s `action/release.json` names `v0.24.6`.

### Each repository

| repository | revision | unknown keys | other refusals |
|---|---|---|---|
| `boomdrivedev/boom` | `3bb46257449058be571a6d7382c2f776c6efe6ff` | none | 2 |
| `boomdrivedev/boomdrive-cloud` | `fb52d63d8c7c61772e825bda78348a697013ceb1` | none | 5 |
| `boomdrivedev/boomdrive` | `ae5227a35cf669fad5e546272369a6ef369888db` | none | 1 |
| `boomdrivedev/crew` | `2268edffa367a76e82375621817651316c864fbc` | none | 1 |
| `boomdrivedev/flume` | `bd768dfbb5c629d2e88bb711477d2def5ae9c8e5` | none | 2 |
| `boomdrivedev/headwater` | `53b672178ea70ade509545ac09386d27f3588caa` | none | 2 |
| `boomdrivedev/millpond` | `4ee73b804ac5d218a6a7721e5323aa5a082247da` | none | 1 |
| `boomdrivedev/plugin-openspec` | `f09d61f93728215542d95fbf2b86366aa0e12994` | none | 1 |
| `boomdrivedev/rollway` | `b12e0f7d29f78ebcb2951fa8f5c23fea4ee590a3` | none | 1 |
| `boomdrivedev/sluice-action` | `ff54019730dd69f547d2e74c9b384a7a5dbaf6b1` | none | 1 |
| `boomdrivedev/sluice` | `f5228ce55672d5144526035f283a9b5fd3514ba9` | none | 2 |
| `boomdrivedev/staging-lib` | `4ed32b28067a599ac92314ca38602a777c60a7ca` | none | 1 |
| `boomdrivedev/timber-action` | `c77a558a8c102c098098c98a2acc7a5147aa7c46` | none | 1 |
| `boomdrivedev/timber` | `b037dae9bc723528c6d6c7a0238a56f543fcc10b` | none | 1 |
| `boomdrivedev/weir` | `3577fc4c32929a93a616813032f5a7821c195f85` | none | 1 |
| `madswan-dev/dashboards` | `45587591812b54d517150ae478addbb03bc04dae` | none | 5 |

### The other refusals

Each stands by a rule that timber's main already held; this change adds
none of them.

**A credential's name that SecretSpec does not take**, a name being
letters, digits and underscores. In `.config/timber.toml`:

| repository | lines |
|---|---|
| `boomdrivedev/boom` | 60 and 72 |
| `boomdrivedev/boomdrive` | 90 |
| `boomdrivedev/crew` | 52 |
| `boomdrivedev/flume` | 63 and 75 |
| `boomdrivedev/headwater` | 56 and 67 |
| `boomdrivedev/millpond` | 62 |
| `boomdrivedev/sluice-action` | 29 |
| `boomdrivedev/sluice` | 100 and 112 |
| `boomdrivedev/timber-action` | 23 |
| `boomdrivedev/weir` | 70 |
| `madswan-dev/dashboards` | 34, refused once line 32 is mended |

**`.github/workflows/timber.yml` holds no `env` on its job**, which
`timber init actions` writes from the policy
(`every-merge-and-each-deploy-runs-one-timber-workflow`):

- `boomdrivedev/boomdrive-cloud`
- `boomdrivedev/plugin-openspec`
- `boomdrivedev/rollway`
- `boomdrivedev/staging-lib`
- `boomdrivedev/timber`

**An output's task that no gate or acceptance names**
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`,
`the-policy-names-the-artifacts-each-claim-is-asked-of`). In both
repositories `[branches.main]` and `[branches."bolt/*"]` of
`.config/sluice.toml` do not require the task, and `[acceptance]` of
`.config/timber.toml` requires neither its verdict nor provenance:

- `boomdrivedev/boomdrive-cloud`: `control-plane:build`, for `control-plane`
- `madswan-dev/dashboards`: `dash0:bundle`, for `dashboards`
