# Verify: the-nix-cache-target-makes-the-lists-paths-before-it-pushes

This report checks the work on
`change/the-nix-cache-target-makes-the-lists-paths-before-it-pushes` at
`2157e27` against this change's proposal, design, delta spec of
`nix-cache-target` and tasks. The branch was cut from
`bolt/the-nix-cache-target-builds-the-versions-list`, whose head,
`5438db1`, it holds.

**The work holds, and the change is archived.** The checks that the
repository names for what the branch touched pass. Every task is done,
the change is valid under `--strict`, and every requirement and scenario
of the delta is met in the code, each scenario with a test that
exercises it.

## The checks

| check | answer |
|---|---|
| `sluice exec bolt/the-nix-cache-target-builds-the-versions-list`, run once, outside `devenv shell`, with the host's sluice 0.133.0 | exit 0. It read the bolt at `5438db1` and ran the checks the branch's changes affect: `root:format`, `cli:lint`, `cli:typecheck`, `nix:typecheck` and `cli:schema-generated`. All 5 passed, and their results were recorded under their keys for `2157e27`. |
| `openspec instructions apply --change the-nix-cache-target-makes-the-lists-paths-before-it-pushes --json` | `state: all_done`. Tasks 1.1 to 5.1 are done, 9 of 9. |
| `openspec validate the-nix-cache-target-makes-the-lists-paths-before-it-pushes --strict` | valid |
| `boom show the-nix-cache-target-makes-the-lists-paths-at-the-versions-revision` | the decision is proposed at `75207e12af41`, and no version is accepted. It cites the six claims that task 4.1 names, and `each-seam-is-reached-through-one-interface` and `the-set-reaches-a-host-from-the-familys-cache` too. |

The verify stage ran only the checks that `sluice exec` names. These
are the bolt gate's `check-static` for the affected projects, and they
run no test. The verify stage ran no unit test, no seam test and no
tools-layer test. The test of each scenario is read below against its
scenario. It was not run here.

## The tasks

- 1.1: `profiles/target/worktree.rs` holds `worktree::at`, and
  `ClanPush::apply` calls it with `fleet`. The module's comment names
  both targets and the two claims. `profiles/target/mod.rs` names the
  module beside `nix_closure` and `token`. The clan push tests take
  `Ran` and `Revision` from their own imports, and they do not change
  otherwise.
- 2.1: `table.rs` reads `build` (`BUILD`, `KEYS` of five,
  `Table.build`, `build_of`, `build_problem`).
  `a_build_is_read_beside_cachix_and_beside_attic` reads the two
  scenarios' tables and a table with no `build` as `None`.
- 2.2: the four wrong tables, each with its comment line, and their
  snapshots. The snapshot of `a-key-it-does-not-read.toml` now names
  `build`.
- 3.1: `NixCache::new` and `with_programs` take the checkout and `nix`,
  and run `git` from `PATH`. `profiles/target/mod.rs` binds the target
  with `code()`'s checkout, and `bound`'s comment says so. The unit
  tests, `end_to_end/nix_cache.rs` and `end_to_end/live/cachix.rs` each
  pass a checkout.
- 3.2: `apply` follows design 5 where `table.build` is `Some`. The
  module's comment describes both applies and names the two claims.
  The nine `build_` tests are in `nix_cache/tests.rs`, under
  `// Requirement:` lines, with stand-ins for `git` and `nix`.
- 3.3: `a_closure_made_at_the_revision_is_realised_from_the_cache_alone`
  and the paragraph of the file's comment about it.
- 3.4: the targets page's key table, the `aarch64-darwin` installation,
  the unreadable forms, the six steps under "Apply", and the paragraph
  on releasing for several systems.
- 4.1: the claim is proposed. It waits on the person in Boom.
- 5.1: the delta says in "Every package made for the machine's system"
  that each nix run enables `nix-command` and `flakes`.

## The spec: nix-cache-target

- **The target's table names the cache, the closures and a build, and
  nothing else** (RENAMED and MODIFIED). `Table::read` takes `build`
  beside `attic` and beside `cachix`. Any other key is unreadable, and
  the words name `build`. Apply reads the table before it does anything
  else, so an unreadable table runs no program. The five earlier
  scenarios keep their snapshots. "A build beside attic" is tested by
  `a_build_is_read_beside_cachix_and_beside_attic`.
- **Apply pushes only from the host that holds the closure**
  (MODIFIED). `held` runs only in the `None` arm of `table.build`. The
  test of "A root this host does not hold" is unchanged.
- **The table's build is one attribute of the flake.** `build_of`
  accepts a string of letters, digits, `_`, `-` and `'` that begins
  with a letter or `_`. It refuses a string with a `.` and says that
  the system is the applying machine's own. It refuses any other form
  and says that `build` is the name of one attribute of the flake.
  "Boomdrive's cache for one system" is in the read test. "A build
  naming a system" and "A build that is no name" are in the snapshots
  of `wrong/`, with `an-empty-build.toml` and
  `a-build-beginning-with-a-digit.toml` beside them.
- **Apply with a build makes the flake at the version's revision.**
  `made` refuses an index with no revision and names the index and the
  version. `worktree::at(…, "cache", …)` answers absent and names the
  revision and the checkout. In both cases no program runs except git.
  The tests are `build_refuses_an_index_naming_no_revision` (no program
  runs) and `build_answers_absent_for_a_revision_the_checkout_lacks`
  (git runs twice and nothing else runs). For "The checkout at another
  commit", `build_makes_the_flake_of_the_revisions_worktree_and_not_the_checkouts_own`
  shows a worktree made under `<checkout>/.git/timber/cache/<commit>`
  and both flake arguments of nix under it, never under the checkout's
  own folder.
- **Apply with a build makes every package of the attribute for the
  machine's system.** The order in the code is as follows. First the
  table, then the credential's path (`push_of`), then every closure,
  then the revision, the worktree, the system, the names, and one
  `nix build`. Each nix run starts with
  `--extra-experimental-features "nix-command flakes"`. Each run on the
  flake takes `--accept-flake-config --no-update-lock-file`. Each run
  drops the variables that point git at another repository.
  `build_runs_one_nix_build_of_every_package_for_the_machines_system`
  checks the three nix command lines exactly.
  `build_refuses_an_attribute_with_no_package_for_the_system` names
  `packages.aarch64-darwin` and the revision, and nix build and cachix
  do not run. `build_answers_nixs_words_on_a_failed_make` carries the
  builder's words unchanged, as unreadable, and cachix does not run.
- **Apply with a build pushes only the version's list, made.**
  `the_list` compares the paths as sets. It names the first root that
  Nix did not make before the first made path that the list does not
  name, with the revision and the system. Apply reads the token and
  pushes only after `made` answers. No `nix-store` check runs on this
  path. `build_pushes_the_made_list_to_cachix_after_the_token_with_no_nix_store_check`
  checks the order of the runs (`git`×3, `nix`×3, `cachix`), the
  arguments of `cachix push`, the token in `CACHIX_AUTH_TOKEN`, no
  nix-store run, and `Ok`.
  `build_refuses_a_root_nix_did_not_make_and_reads_no_token` names a
  token file that is not there, so a read would have answered
  unreadable. The refusal shows that the file was not read.
  `build_refuses_a_made_path_the_list_does_not_name` covers the other
  side.
- **The list's paths are made at the revision and realised from the
  cache alone.**
  `end_to_end/nix_cache.rs::a_closure_made_at_the_revision_is_realised_from_the_cache_alone`
  commits a flake with no inputs in a scratch repository under the
  scratch home. It reads the root through `nix eval` and does not
  build it. It publishes a version whose index names the commit. It
  applies with `build = "packages"` to the test's atticd, and then a
  fresh store realises the root and its leaf from the cache alone.
  This test is in the tools layer. The verify stage did not run it.

## Left after the archive

- The person accepts
  `the-nix-cache-target-makes-the-lists-paths-at-the-versions-revision`
  in Boom.
- The tasks' workflow follow-up lists boomdrive's lists `set-<system>`,
  `runs` and `setup = "nix"` in timber and timber-action, and the nine
  cache installations. All of these are outside this change.
