# timber

Delivers what the merge queue lands: versions, packages, signs and pushes
the build's output as OCI artifacts with attestations into a registry the
user owns, keeps channels and installations, and serves consumers under a
policy. The design is in Boom: the narrative `timbers-delivery` and the
claims that it includes, which `boom query --repository timber` gives.
The statement of invariants in boomdrivedev/blueprints,
`design/timber/requirements.md`, holds the clauses that the specs and the
code cite by number. Nothing new goes into the statement
(`new-design-goes-into-boom-not-blueprints`).

The code takes sluice's shape
(`the-scaffold-is-sluices-and-the-binary-names-its-revision`): eight
crates under `crates/`, with sluice's gate and flake. `timber-verify` is
the check of a drive's export, the check of a move and the policy file's
reading, which the page runs as WebAssembly. `timber-starts` is the rule of
when an apply starts, pure, for the binary, the cloud and the page. Its cases
stand in one table and, as files, in `tests/cases`, which bun replays against
the WebAssembly module: after a change of a case or an answer,
`sluice exec main -- cargo run -p timber-starts --example write_cases` writes
them, and the diff is read.
`timber-command` is the whole command line, and `timber` the program, which
holds the id of its files and nothing else, so a commit compiles no library
again: put no code there. The language is Rust. Every cargo and moon command
that builds, checks or tests runs as `sluice exec main -- <command>`, which
gives it the devenv shell's tools; any other runs inside `devenv shell`.

## The family

**The family.** This tool works with the others of the Boomdrive family:
sluice (the merge queue), Flume (places and their agents), Boomdrive (the
runner), timber, weir and boom. Each tool's claims are in Boom:
`boom query --repository <tool>`. Before designing or fixing a behavior
here, look at how the related tools do the same thing, in their code and
their claims: readiness, configuration,
credentials, retries, what a place is. Where two tools do one thing,
reconcile them into one design with one owner the others call or cite,
and say so in the design. Never fix one tool alone when the cause is that
the tools differ.

## Specs

**Specs.** A change, new behaviour designed as one, alters
`openspec/specs/` through an OpenSpec change: a proposal, a delta spec,
and tasks, validated with
`sluice exec main -- check-openspec` and archived with
`openspec archive`, so the spec reconciles. A fix or a chore that
changes what a spec states edits that spec's text in the same commit as
the fix, and writes no OpenSpec change: no proposal, no design, no tasks
and no archive. `sluice exec main -- moon run root:openspec` holds the edited
spec to the same strict validation. The person's direction, 2026-12-18:
"It just seems ridiculous to write an OpenSpec change for what amounts to
one tiny config version fix".

## Rules and decisions

**Rules and decisions.** timber's rules and decisions are claims in
Boom, and this repository keeps none of its own. Before you change a
file, read the claims that bind it: `boom query --path timber:<file>`.
`boom query --repository timber` gives every claim that stands for
timber, and `boom search <words>` finds a claim by its words. Only an
accepted version binds work. A design or a commit that relies on a claim
names it. One that departs from a claim names it and says why. Where a
claim and any other document disagree, the claim wins.

A new rule or decision that guides other work in its scope (the whole
system, a context or this repository) is proposed to Boom as a claim,
with `boom propose` and its provenance; what one change builds stays in
its OpenSpec change
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
A change to one is a new version of
the claim that covers it. A claim cites another claim by its name, never
by a number (`claims-cite-claims-by-name`). The claim stays proposed
until the person accepts it in Boom. No one writes a rule or a decision
as a file.

## Builds are the scarce thing

An edit runs only the checks of its own part. That is a goal of this
repository, as much as a passing gate.

- Moon reuses a result when no input of the task changed, and every
  worktree of a clone shares those results. So a task names as inputs
  only the files that it reads, and a slow test or lint that names
  nearly every crate is a fault to mend, not a fact to live with. Here
  `command:lint` and `command:test` name every crate but `timber`.
- Before you add a crate, a dependency between crates, or an input: ask
  which slow checks each later edit will then run. Put logic where few
  others depend on it, but none in `timber`.
- See what an edit costs: `sluice exec main -- moon run <project>:<task>
  --summary`. A check of more than 30 seconds that ran though your edit
  can't change its answer goes into your report, with its input that is
  too wide.
- Run a build in the background and go on working.

When to run tests:

- Not after each edit. Finish a piece that can work, then test it once.
- Commit the piece, then run `sluice exec <branch>`, the branch your
  work lands on, and change nothing until it ends. It asks Moon for what
  your change affects, saves each pass, and the merge reuses it. A
  `moon run` by hand saves nothing, and the merge runs it again. On a
  branch that lands on a bolt, write the test and run none: the bolt's
  whole tests run on another computer before it goes to main.
- After a failure, run the failed test alone until it passes.
- Start tests through Moon, not `cargo test`: a run past Moon reuses
  nothing and saves nothing. One test while you debug is the exception.

## Layers

Every build, check or test you run, however quick or narrow, a
`cargo test` of one crate among them, runs as
`sluice exec main -- <command>`, which counts it in the computer's one
count of cores and memory and makes it wait for room
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). Run it
outside the devenv shell, whose sluice is older than the host's. A
repository tool that builds, checks and tests nothing runs through the
shell per command, `devenv shell -- <command>`.

Every branch's gate requires `check-static` and `check-openspec`, for the
projects a candidate affects. Main's alone requires `check-unit` and
`check-subcutaneous` too, as the preset that `.config/policy.toml` extends
asks, and `check-contract` and `check-e2e`, which the preset asks of stable,
until GitHub runs them after each merge. Once they are on again, it requires the archives too,
`check-binary`, each built on its own system on timber's pool, the two
Linux ones on its Linux runners and the macOS one on its Mac, the rule of
when as WebAssembly, `starts:dist-wasm`, and the
site's archive `site:release` on the pool. A bolt's gate requires none of
these. Once deneb's Sluice is the one that checks after a merge, the five
archives come back to it, as checks that run after the merge
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`).
Three tests of `command:tools` wait for a Sluice that holds its commit
b1af29aaf, which the pin of `devenv.nix` does not: a run names them as
ignored and says which Sluice it was given. To run them, give the absolute
path of a Sluice built at that commit or later, the program itself and no
script around it:
`sluice exec main -- env TIMBER_TOOLS_SLUICE=<sluice> moon run command:test-files -- --features tools --test end_to_end -- --ignored`.
When the pin holds that commit,
`newer_sluice::no_test_waits_for_a_sluice_that_the_shell_pins` fails until
their marks are gone.
No gate requires `nix:build`, the flake's package
(`nix-users-take-each-tool-from-the-boomdrive-flake`), or
`check-timber`, `timber check` over timber's own checkout: `timber.yml`
hands its credentials through the action's input, which the installed
timber reads, and `timber check` asks for the form that `timber init
actions` writes. Run the gate's layers before a submit with
`sluice exec main`. Each live check's tag is run by hand, through
`sluice exec` too.

| layer | what | about |
|---|---|---|
| `check-static` | each project's format, lint and typecheck, a crate's lint, Clippy, being its type check too, the root's read of each crate's license by cargo-deny, the flake's evaluation against no store and the commit messages since the newest tag, the specs and the open changes, the plugins' manifests, the files of a release, the compile server, and the site's build, which checks its links, among them: `sluice exec main -- moon run ':#check-static'` | each branch's gate |
| `check-unit` | logic alone: each crate's `test` but the program's, the WebAssembly modules' cases, the flake's modules and the site's tests: `sluice exec main -- moon run ':#check-unit'` | main's gate |
| `check-subcutaneous` | timber's parts together over stand-ins: `test` of `core`, `conformance` and `command`, `nix:test`, herdr's scripts and the cases of the compile server's check: `sluice exec main -- moon run ':#check-subcutaneous'` | main's gate; a task that runs unit tests too carries both tags |
| `check-contract` | timber's side against another tool's real program: `command:tools`, and the cases of the checks that run treefmt and moon: `sluice exec main -- moon run ':#check-contract'` | main's gate, on a host |
| `check-e2e` | the whole program from outside: `command:tools`, the `end_to_end` program, which runs the binary, git, moon, sluice, OpenSSH, npm, Nix and registries in scratch repositories, `cli:test` and the Claude Code plugin's guard: `sluice exec main -- moon run ':#check-e2e'` | main's gate, on a host |
| `check-openspec` | `root:openspec`: plugin-openspec's program `check-openspec`, pinned in `devenv.yaml`, over the specs and each open change as it would archive: `sluice exec main -- moon run root:openspec` | each branch's gate; its one task carries `check-static` too |
| `check-timber` | `timber check --strict-workflows`, built from the tree, over timber's own `.config/timber.toml` and every workflow: `sluice exec main -- moon run cli:policy` | by hand; it refuses `timber.yml`'s credentials today |
| `check-binary` | the release's archives, `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux` and `cli:dist-aarch64-darwin`, each on its own system, the macOS one on the pool's Mac, `pool-macos-arm64`: deneb builds no archive | main's gate, on the pool, once it is on again |
| `check-flake` | the flake's `default` package built, its binary held to the commit, and its log held to timber's own crates, since `libraries`, a Nix build of its own, holds every other one compiled: `sluice exec main -- moon run nix:build`, on a clean tree | by hand |

## The site

`site/` is the Starlight site at https://timber.dev, the component `site`
of timber's policy: main's gate builds its archive, and timber's
apply deploys each version `beta` takes to the Worker
`timber-site` through `cloudflare_workers`, in
`.github/workflows/timber.yml`. `site/README.md` says where its pages and diagram live.

## Structure

The drawing of the structure, in C4, is `structure/timber.c4`, over the shared part that the shell lays in `.structure/`.
A box or an arrow changes in the commit that changes its code, and `root:lint-structure` checks the drawing.

## The workflows

`.github/workflows/` holds three files: sluice's pool, `sluice.yml` and
`sluice-pr.yml`, and timber's one workflow, `timber.yml`, which publishes
and follows each landing of main and applies each installation the cloud
dispatches. `root:release` fails on any other file there. `sluice init
actions --force` writes the pool's two from `.config/sluice.toml`,
keeping timber's push step and the checks job's `packages: write`; each
step of sluice's action names the commit that `[pools.forge]`'s `action`
gives, so a new version of the action moves that key and the command
writes the steps. `sluice.yml`'s one sign job signs a dispatched run and
a pull request's head alike, holds no secret and records nothing: the
host that leads the branch reads the signed result from the workflow run
and records it
(`the-leading-host-records-a-pools-signed-result@3b73ff3c3f21`). `timber
init actions` writes `timber.yml`, at the commit of timber's action that
the policy's `[workflow] action` names while timber's release is stuck;
the step's `registry` line is the one written by hand.

## Claude Code

**Claude Code.** The MCP servers are `devenv.nix`'s
(`claude.code.mcpServers`), devenv's hosted `mcp.devenv.sh` among them,
each approved by name, so a session in a trusted folder starts them
unasked. devenv writes `.mcp.json` and `.claude/settings.json` on
entering the shell, and as a place's readiness sources it, and the tree
tracks both (`timbers-shell-declares-and-approves-its-mcp-servers`): a
Claude Code setting of the repository's goes into devenv's options, never
into those files by hand. OpenSpec's skills and
commands under `.claude/` are tracked as the pinned OpenSpec writes them
(`openspec init --tools claude --profile custom`), and written again
when its pin moves.

## License

**License.** timber is licensed MIT OR Apache-2.0, of which each user
takes one, `LICENSE-MIT` and `LICENSE-APACHE`, and its copyright line
names MadSwan LLC; a contribution comes in under the same licenses with
a Developer Certificate of Origin sign-off on each commit, as
`CONTRIBUTING.md` says (`each-tool-is-licensed-mit-or-apache-2-0`,
`each-tools-copyright-line-names-madswan-llc`,
`a-contribution-comes-in-with-a-dco-sign-off`). `root:lint-cargo-deny`
reads the license of each crate of the workspace's build with cargo-deny
against `deny.toml`, and fails a crate with none or with one that
`deny.toml` does not allow
(`a-tools-dependencies-leave-its-license-free`).

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched.
