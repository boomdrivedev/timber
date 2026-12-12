# Tasks

Every command runs from the place's root. The headings are for reading;
each task's check is its own. No task changes a crate, a moon file, the
flake, a workflow or the gate: each requirement of `scaffold` held over
the tree at `8fd95c4b` (design, Context). Group 1 reads each one again
over the tree the place holds. No moon task can run these checks: no
task reads the scaffold (design 2), and no task reads a Markdown file
(`no-task-reads-markdown`). So each check is a command run by hand.

Where a check of group 1 finds the tree other than the requirement says,
change no file to make it agree. Stop short with `flume needs --found`,
naming the requirement and what the tree holds, since the spec was
written over another tree.

## 1. The tree against the scaffold

- [x] 1.1 Read the workspace's members against `scaffold`'s "The workspace has six crates". Check: `devenv shell -- sh -c 'cargo metadata --no-deps --offline --format-version 1 | jq -r ".packages[] | [.name, .manifest_path] | @tsv"'` prints six lines, `timber-seams`, `timber-verify`, `timber-core`, `timber-fakes`, `timber-conformance` and `timber`, each with a manifest at `crates/<its name>/Cargo.toml` under the place.
- [x] 1.2 Read each crate's moon project against `scaffold`'s "Each crate is a moon project with a task for each check". Check: `devenv shell -- sh -c 'for p in seams verify core fakes conformance cli; do moon project "$p" --json | jq -c "{id, source, language, typecheck: .tasks.typecheck.tags, lint: .tasks.lint.tags, test: .tasks.test.tags}"; done'` prints, for each of the six, the crate's folder as its source, `rust` as its language, `check-fast` and `check-static` among the tags of `typecheck` and of `lint`, and `check-fast` among the tags of `test`.
- [x] 1.3 Read the crates' dependencies against `scaffold`'s "The crates' dependencies run one way" and "Only tests take the fakes and the conformance suite". Check: `devenv shell -- sh -c 'cargo metadata --no-deps --offline --format-version 1 | jq -c ".packages[] | {name, timber: [.dependencies[] | select(.name | startswith(\"timber\")) | [.name, (.kind // \"normal\")]]}"'` prints the normal dependencies the requirement lists for each crate and no other, `timber-fakes` as a `dev` dependency alone of `timber-verify`, `timber-core` and `timber`, and `timber-conformance` as a `dev` dependency alone of `timber`.
- [x] 1.4 Read CI and the gate against `scaffold`'s "CI builds the flake and runs the fast layer". Check: `git grep -n -e 'branches: \[main\]' -e 'pull_request:' -e 'os: \[ubuntu-latest, macos-latest\]' -e 'nix build .#default' -e "moon run ':#check-fast'" -- .github/workflows/ci.yml` finds each line, the `nix build` line in the job `build` and the `moon run` line in the job `fast`, each job with the `os` matrix; and `git grep -n -e 'required' -- .config/sluice.toml` prints `required = ["#check-static"]` for `bolt/*` and for `main`, and nothing else.

## 2. The docs

- [x] 2.1 In `README.md`, make the row of `crates/` read `` | `crates/` | timber's six crates: the command line, the core, the seams, the check of a drive's export, the fakes and the conformance suite | `` (design, Context). Change no other row: `timber-is-versioned-by-timbers-publish` edits the rows of `set-version.sh` and `release-commit.sh`. Check: `git grep -n -e "five crates" -e "timber's six crates: the command line, the core, the seams, the check of a drive's export, the fakes and the conformance suite" -- README.md` prints the new row alone.
- [ ] 2.2 In `CLAUDE.md`, make the paragraph that opens "The code takes sluice's shape" say that the code has six crates under `crates/`, the sixth the check of a drive's export, which the page runs as WebAssembly, with sluice's gate and flake. It names no release workflow, and keeps its citation of `the-scaffold-is-sluices-and-the-binary-names-its-revision` and its sentences on Rust and `devenv shell` (design 4). Check: `git grep -n -e five -e 'release workflow' -- CLAUDE.md` prints nothing, and `git grep -n -e 'six' -e 'WebAssembly' -- CLAUDE.md` prints the paragraph's lines.

## 3. The claim

- [ ] 3.1 Load the skill `boom:proposing-claims`, and propose to Boom a new version of `the-scaffold-is-sluices-and-the-binary-names-its-revision` that amends `7ab4b3d4b850`, as design 3 gives it. Keep its statement, its sources and every word of its body but the gate's bullet. That bullet reads: "The gate is sluice, on `main` and on the branches that merge into it, with `check-static` required, as sluice's own gate requires it. These branches live on GitHub." Name as its provenance this place's apply stage and session, design 3 of the OpenSpec change `timbers-code-takes-sluices-shape`, and the person's ruling of 2026-12-03, "We still want Crew, Flume, and Sluice running but we do not want the slow tests running anywhere." Where a newer accepted version stands, amend that one with the same bullet. Leave the version proposed: the person accepts it in Boom. Check: `boom show the-scaffold-is-sluices-and-the-binary-names-its-revision` lists the new version as proposed and amending the version it names, and `boom show the-scaffold-is-sluices-and-the-binary-names-its-revision@<the new version>` gives the bullet as written above and every other line as the version it amends gives it.
