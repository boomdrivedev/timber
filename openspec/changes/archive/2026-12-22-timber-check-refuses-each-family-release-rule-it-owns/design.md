# Design

## Context

See proposal.md, Why. What the code gives today:

- `timber check` (`crates/timber/src/commands/check.rs`) reads
  `PolicyFile::stated_in(checkout)` and runs the core's `reading`, which
  `timber apply` runs too. Its lines all begin `.config/timber.toml: `.
- `timber init actions` makes the text of `timber.yml` in
  `crates/timber-core/src/actions.rs`. The function that makes the text is
  private, and its caller asks the landing first.
- sluice reads its policy with `sluice_core::policy::Policy::parse`, public
  in a library crate that does no I/O. At sluice's main 9804b334d it was
  built from outside sluice, and it read the policies of timber, sluice,
  weir, flume, boom, headwater, millpond, rollway, crew, boomdrive and
  boomdrive-cloud, with each gate and each pool's signer.
- sluice's reader of moon's tasks is private to the crate of its command,
  and it keeps no task's inputs.
- Each `timber.yml` of the family holds the line `registry`, by hand, which
  the current action requires and `timber init actions` does not write.
  Several name the action at a commit, with no `[workflow] action`.

## Goals / Non-Goals

**Goals:**

- Each refusal comes from a rule with an accepted claim, and names it.
- timber's own gate passes in the commit that adds the rules.

**Non-Goals: three rules of the claim's table are not checked yet.** A pass
of `timber check` says nothing of them:

| The rule | What it waits on |
|---|---|
| The task that `[build.outputs]` names is a task of the runner | a reader of the runner's tasks in a library crate of sluice's |
| A component's paths hold every file that its outputs, its flake and its plugins are built from | the same reader, with each task's inputs |
| The command for the end of each run is `timber push --left` | sluice's setting for that command |

Each is a later change. The guide and the skill name the three too, so that
nobody who reads a pass there takes it for more than it is. The rules that
the claim gives to sluice and to Boom are not timber's to check.

**Non-Goals, further:**

- To remove a `check-release.sh`. timber's keeps holding the first two of
  the three for timber.
- To judge whether a policy that names `nix` or `devenv` needed to. That
  asks what `.prototools` can pin, which a reader decides.

## Decisions

### 1. The rules are check's alone, beside the reading

`reading` stays what apply and check share. The rules are judged by
`commands/check/`, a folder of the command's: `release.rs` holds the rules
over plain values, `gates.rs` reads sluice's policy into them, and
`workflows.rs` reads the workflows. `check` runs both and prints the
reading's refusals first, then the rules', in the order of the spec.

Apply judges a landed policy, and stopping a deploy for a gate's list would
turn a finding for the author into an outage. Nor does an apply read
`.config/sluice.toml`.

Alternative: the rules in the core's `reading`. Then apply would need the
two files at the landed head, or an option to leave them out.

### 2. sluice's reader is taken whole, at a revision

`crates/timber` takes `sluice-core` and `sluice-seams` by git at
9804b334d12d52f03af71b92ecd9860b799c2f42, as the workspace takes weir's
crates. `sluice-seams` gives `Setting`, the type of a signer's identity.
`gates.rs` is the one file that names either, and it turns a `Policy` into
timber's own small struct: main's gate by `rules_for("main")`, each table
whose pattern begins `bolt/`, and the workflow and ref of each pool's
signer whose identity is `github`.

- They bring `sluice-setup`, and `weir-delivery`, `weir-capture`,
  `weir-cadence` and `weir-policy` at sluice's revision of weir. timber's
  lock holds none of those four names, so no crate is built twice, and
  `nix/git-crates.nix`, whose keys are name and version, takes them.
- sluice refuses a key it does not know. A repository that uses a newer key
  is refused until timber takes a newer sluice, which the claim accepts. So
  the refusal names the revision, a constant that a test holds to
  `Cargo.lock`.
- A checkout with no `.config/sluice.toml` has no gate and no verdict, so
  those rules have no subject there. timber serves repositories with no
  sluice.

Alternative: timber's own `toml` structs of the few keys. That is a second
reading of sluice's file, which `a-rule-two-tools-apply-has-one-owner`
refuses.

### 3. A gate names an output's task by its name

A gate may require a task through a tag, and which tasks a tag holds is the
runner's to say, so it waits on the same reader as the rules left out. Until
then a tag counts for no task. A gate that builds an output through a tag
is told to name the task beside the tag, which costs a line: sluice runs a
task that both name once.

Alternative: pass a gate that names any tag. Every gate names
`#check-static`, so the rule would refuse nothing.

### 4. timber.yml is compared by its meaning

`workflows.rs` parses both the file and the text that timber would write
into YAML trees, takes `jobs.timber.steps[0].with.registry` out of the
file's where it is `${{ vars.TIMBER_REGISTRY }}`, and compares. The refusal
names the first path that differs, what it holds and what timber writes.

- Bytes would refuse every file of the family for its comments.
  `timber init actions` keeps comparing bytes, since it writes the file.
- `registry` is let through because the action's current major requires it
  and a publish fails without it. The exception is one constant with that
  reason, and it goes when the action stops requiring it.
- The core gives a function that makes the workflow from what a policy
  states: the branch, the patterns, the installations with their targets
  and the action. `actions()` calls it after it asks the landing, and check
  calls it with the checkout's answers and the branch `main`, the default
  of `timber init actions`. Where a part of the policy it needs is refused,
  the comparison is passed over.
- `PolicyFile` gives `read_in(checkout)`: `Stated`, the channel patterns and
  the signers, each a `SeamResult`, from one reading of the file.
  `stated_in` becomes its `stated`.

`yaml-rust2` 0.11 reads YAML 1.2, where `on` is a word and not true.
`Cargo.lock` holds it already, and sluice takes the same.

### 5. What publishes, deploys or builds a site is a list

Nothing in a workflow says that a step publishes, so `workflows.rs` holds
one table of what does, seen in the family's workflows and in common use:

| Kind | What it names |
|---|---|
| Actions | `actions/upload-pages-artifact`, `actions/deploy-pages`, `peaceiris/actions-gh-pages`, `JamesIves/github-pages-deploy-action`, `cloudflare/wrangler-action`, `softprops/action-gh-release`, `ncipollo/release-action`, `docker/build-push-action`, `docker/login-action`, `pypa/gh-action-pypi-publish`, `boomdrivedev/timber-action` |
| Commands | `timber publish`, `push`, `promote`, `apply` and `follow`; `npm`, `bun`, `pnpm` and `yarn publish`, and each one's `run build`; `astro build`; `cargo publish`; `gh release create` and `upload`; `docker push` and `login`; `oras push`; `skopeo copy`; `wrangler deploy` and `pages deploy` |
| Nix | `cachix/install-nix-action`, `DeterminateSystems/nix-installer-action`, `DeterminateSystems/determinate-nix-action`, `nixbuild/nix-quick-install-action`; `nixos.org/nix/install` and `install.determinate.systems` in a script |

An action matches by its name before `@`, whatever its case. A script is
read line by line, a continued line joined, a comment dropped, and split
into words by `shlex`, or at spaces where a quote does not close. A command
matches where its words follow each other, options between them passed over.
So quoted words match nothing.

- The list is a net and no proof. A step that runs a script of the
  repository's which publishes, a composite action, and a workflow of
  another repository pass. The guide gives the list.
- `cachix push` is not in it: a job that builds Nix packages fills its
  cache.
- `boomdrivedev/timber-action/push` passes until each repository ends its
  runs with timber's push.
- `timber.yml` is left out of the first two rows, since decision 4 holds
  it whole.

Alternative: refuse each step that is no family tool's action. sluice owns
"a check by steps of its own", so timber would refuse what is sluice's to
refuse, in other words. Alternative: refuse a job granted a write
permission. The jobs that sign for sluice hold some, and a deploy to
Cloudflare needs none.

### 6. A refusal carries its file, its entry and its claim

`Broken { file, entry, words, claim }` prints
`<file>: <entry>: <words> (<claim>)`. It is refused, exit 1, since the file
was read and the answer is no. A file that cannot be read is unreadable,
exit 3. `--json` gives it in the form every command prints a refusal in,
with the members `file`, `entry` and `claim` beside, as
`timber init actions` sets `left`.

```console
$ timber check
.config/sluice.toml: [branches."bolt/*"]: requires no web:dist, which makes web.tar.gz, and a bolt's version carries each output that main's carries (a-bolts-merge-builds-the-same-files-as-a-merge-into-main)
```

### 7. The signers

The rule reads the signers that are workflows, by the listing's URL. The
claim lists a workflow with no ref, and a listing that ends in
`@refs/heads/main` counts for main alone, so both pass and another ref does
not. Which systems a signer claims, and a key such as the one that
boomdrive-cloud's verdicts are signed with, are the repository's choice.

A verdict's workflow is a pool's where the path is that of a pool's signer
and the repository is the one that the `timber.yml` signer names. With no
such signer, the path alone is compared: the checkout's own address is no
file of its tree.

### 8. timber's own files

`.config/timber.toml` gains `[workflow] action` with the commit that
`timber.yml` names by hand, 80a7b3ab2dbf9746b7fea6bd0ac36c1e24b8348b. The
timber that this action installs, built at e6edd1c, reads that table.
`timber.yml` becomes the text that timber writes from it, with the one line
`registry` and its comment. `cli:policy` gains `.config/sluice.toml` and
`.github/workflows/**/*` as inputs. The rules, the policy and the task land
in one commit, so no commit fails `#check-timber`.

## Risks / Trade-offs

- [A repository outside the family packs an output as npm, cargo or an
  image, which timber supports, and `timber check` refuses it] → The claim
  binds the whole system and says a file. Such a repository can leave the
  check out. If the rule is meant for the family alone, the claim needs a
  new version before timber's plugin reaches other accounts.
- [Repositories fail the check when they take this version] → Each takes
  the check in a chore of its own, and a refusal there is a finding on its
  file. Read at their mains today: every `timber.yml` that names a commit
  needs `[workflow] action`; boomdrive's `publish.yml`, `pages.yml` and
  `cache.yml` are refused, with its gates and its acceptance;
  boomdrive-cloud names no output's task in a gate, and its acceptance asks
  `control-plane:build-check` where the output's task is
  `control-plane:build`.
- [The list of decision 5 misses a way to publish] → Its table is one place
  to add a row.
- [`sluice-core` brings its whole core for one function] → It does no I/O
  itself, and the change adds seven git crates to `Cargo.lock`, three of
  sluice's and four of weir's. A smaller crate of sluice's could replace it later with one line.

## Migration Plan

One landing puts the rules, timber's own files and the task's inputs in
together. To go back, revert it: `[workflow] action` and `timber.yml` read
the same under the timber of before.
