# Verify

The change `timbers-own-publish-runs-the-timber-it-landed` on
`change/timbers-own-publish-runs-the-timber-it-landed` at `938c1e3e`,
cut from `bolt/a-publish-runs-no-build-tool` at `def3e451`.

Verdict: the checks pass and the work holds.

## The checks

`sluice exec bolt/a-publish-runs-no-build-tool`, run once with the
host's sluice (0.133.0), on the head as it stood: exit 0.

| task | outcome |
|---|---|
| `root:lint-actionlint` | passed |
| `root:lint-shellcheck` | passed |
| `root:format` | passed, 543 files, 0 changed |
| `cli:schema-generated` | passed |

sluice recorded the 4 results under their keys for `938c1e3`.

The delta's scenarios name `root:release` and `root:release-cases`, which
`sluice exec` did not select. Each was run once, through
`devenv shell -- moon run root:release root:release-cases`: exit 0.
`root:release` printed "timber, its archives, the gates, the signers,
the publish and the GitHub release are wired as the releases spec has
them", and `root:release-cases` printed "every case holds".

## OpenSpec

- `openspec instructions apply --change timbers-own-publish-runs-the-timber-it-landed --json`:
  state `all_done`, 6 of 6 tasks done (1.1, 2.1–2.4, 3.1).
- `openspec validate timbers-own-publish-runs-the-timber-it-landed --strict`:
  "Change 'timbers-own-publish-runs-the-timber-it-landed' is valid".

## The tasks against the work

- 1.1: `boom show timbers-own-publish-runs-the-timber-it-landed` prints
  the decision proposed at `1420fe17ec5a` (entry 5700), binding timber.
  It has the sources `a-publish-runs-no-build-tool@425b9e23a77d` and
  `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`, and
  the change's design as its origin. It gives options 2–5 as the paths
  not taken and three departures, each with why. No version is accepted
  yet; it waits on the person in Boom.
- 2.1: `ci.yml`'s `publish` job sets
  `TIMBER: github:boomdrivedev/timber/${{ github.sha }}` as an `env:`
  value, and both `nix run "$TIMBER" -- publish "$GITHUB_SHA"` and
  `nix run "$TIMBER" -- follow "$version"` read it. The job's comment
  says that timber runs at the commit it publishes, and names the claim
  and the three departures.
- 2.2: `sluice.yml`'s run job sets
  `TIMBER: github:boomdrivedev/timber/${{ inputs.combination }}` in its
  push step's `env:`. The step's comment names the claim. Both changed
  hunks are between `# sluice: your own steps` and
  `# sluice: end of your own steps`.
- 2.3: `check-release.sh` holds each job to its own `TIMBER` with the
  two findings the task names. It keeps "names no TIMBER" for each job,
  drops the finding that compared the two jobs, and renames
  `release_of` to `timber_of`, whose comment calls the line a flake
  reference. The header's two lines say which timber each job runs.
- 2.4: `check-release-cases.sh`'s "Two timbers" plants `v0.16.1` in
  `sluice.yml` and expects the run job's finding alone. The new case
  "A publish at a release", after "A test job given the identity",
  plants it in `ci.yml` and expects `publish`'s finding.
- 3.1: the delta matches what was built. Each modified requirement keeps
  every scenario of `openspec/specs/releases/spec.md`, and the second
  requirement adds "A publish at a release".

## The specs against the work

`releases`, "The pool's run job pushes each archive's cache entry":

- The run job's own steps: `root:release` reads `push --left`,
  `working-directory: ${{ env.SLUICE_CHECKOUT }}` and the combination's
  `TIMBER` in the run job's own steps. Met.
- Two timbers: the case plants `v0.16.1` in the run job, and
  `root:release` fails with a finding that names the run job, `v0.16.1`
  and `${{ inputs.combination }}`. Met.

`releases`, "Main's publish job publishes and follows each landing":

- The workflow: `root:release` reads `needs: landing`, the
  `Sluice-Tested` condition, publish before follow, `id-token: write`
  on `publish` alone, the group `timber-publish` with
  `cancel-in-progress: false`, and `TIMBER` at `${{ github.sha }}`.
  Met.
- A test job given the identity: unchanged, and its case holds. Met.
- A publish at a release: the case plants `v0.16.1` in `publish`, and
  `root:release` fails with a finding that names `publish`, `v0.16.1`
  and `${{ github.sha }}`. Met.

## Notes

- The claim's source `a-publish-runs-no-build-tool@425b9e23a77d` is out
  of date: Boom shows `@7a55a947d341` accepted. Task 1.1 named
  `@425b9e23a77d`, so the work does what it asked. Moving the source to
  the accepted version is a new version of the proposed claim, and it
  needs no change to the code or the specs.
- Neither workflow can run here: whether `nix run` of
  `github:boomdrivedev/timber/<sha>` reaches a combination's ref on a
  hosted runner is shown first by the pool run and the publish of this
  landing.
