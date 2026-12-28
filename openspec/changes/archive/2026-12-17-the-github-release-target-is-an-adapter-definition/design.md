## Context

See proposal.md for why. What is built that this change stands on:

- `profiles/target/adapter/` holds the one reader of definitions
  (`definition.rs`), the reader of an installation's table against a
  definition (`table.rs`), the runs of an operation (`runs.rs`: the
  `{{scratch}}` folder, the credentials read at `begin`, `drop`, `env`,
  the `TIMBER_*` of an apply, the checkout or `folder`), and `Adapter`,
  the target over a definition. A setting is a string, and an
  installation maps each credential's variable to a host credential
  under `credentials` (`an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version`).
- `profiles/target/mod.rs` binds four profiles in code, `clan`, `dash0`,
  `github_release` and `nix_cache`, then each definition timber ships
  (`SHIPPED`, today `alchemy.toml`), then the host's definitions. The
  repository's definitions reach the core through `adapter::Made`.
- `profiles/target/github_release/` is the target in code: `table.rs`
  reads `credential`, `assets` and `draft`; `mod.rs` holds the reconcile
  of apply, current and report; `gh.rs` holds `Backend`, GitHub as the
  target asks it, and `Gh`, which builds every `gh` command line, its
  folder and its variables; `scripted.rs` is a GitHub in memory that
  implements `Backend` for the tests, among them the target group run
  twice, over a table without `draft` and one with `draft = true`.
- Installations name the target as
  `target.github_release = { credential = "…", assets = […] }`, with
  `draft = true` for an Action: timber's own `.config/timber.toml`,
  sluice's, and the site's examples, timber-action's among them.
- A version's file artifacts are named by their outputs, so an output's
  file is `{{files}}/<output>` in an apply.

## Goals / Non-Goals

**Goals:**

- `github_release` is a definition timber ships and the one reader
  reads, naming every program, argument, variable and credential that
  reaches GitHub.
- timber's code for it reads GitHub where one run does not say enough,
  and picks the runs those reads call for, and nothing else.
- Every installation table written today reads as it does, and every
  behaviour of the GitHub release target's spec holds.
- The form serves the later changes that make `dash0`, `nix_cache` and
  `clan` definitions over code of their own.

**Non-Goals:**

- A definition language with conditions or loops. Where an apply needs a
  read to decide, that is code (D2).
- Renaming `TargetProfile`, the policy's `profile` key or the
  github_release spec's Purpose.

## Decisions

### D1. timber ships `github_release.toml`

`crates/timber/src/profiles/target/adapter/github_release.toml`,
embedded and listed in `SHIPPED` beside `alchemy.toml`, so it is read by
the one reader with the origin `timber's own github_release`, and a
host's or a repository's `[adapters.github_release]` stands over it
whole. `mod.rs`'s `code()` binds three profiles.

```toml
[adapters.github_release]
code = "github_release"
credentials = "value"
credential = "GH_TOKEN"
drop = ["GH_*", "GITHUB_*"]
env = { GH_CONFIG_DIR = "{{scratch}}", GH_PROMPT_DISABLED = "1", GH_NO_UPDATE_NOTIFIER = "1" }

[adapters.github_release.settings]
assets = { type = "outputs" }
draft = { type = "boolean", default = false }

[adapters.github_release.runs]
tag = ["gh", "api", "--hostname", "github.com", "repos/{{repository}}/git/ref/tags/{{ref}}"]
tag_object = ["gh", "api", "--hostname", "github.com", "repos/{{repository}}/git/tags/{{object}}"]
latest = ["gh", "api", "--hostname", "github.com", "repos/{{repository}}/releases/latest"]
releases = ["gh", "api", "--hostname", "github.com", "--paginate", "--slurp", "repos/{{repository}}/releases"]
tags = ["gh", "api", "graphql", "--hostname", "github.com", "--paginate", "--slurp",
        "-f", "query=<TAGS>", "-f", "owner={{repository_owner}}", "-f", "name={{repository_name}}"]
release = ["gh", "release", "view", "{{tag}}", "--repo", "github.com/{{repository}}",
           "--json", "tagName,isDraft,isPrerelease,assets"]
create = ["gh", "release", "create", "{{tag}}", "--repo", "github.com/{{repository}}",
          "--verify-tag", "--draft", "--title", "{{tag}}", "--notes-file", "{{notes}}"]
upload = ["gh", "release", "upload", "{{tag}}", "--repo", "github.com/{{repository}}",
          "--clobber", "{{lacking}}"]
publish = ["gh", "release", "edit", "{{tag}}", "--repo", "github.com/{{repository}}",
           "--verify-tag", "--draft=false", "--prerelease=false", "--latest",
           "--title", "{{tag}}", "--notes-file", "{{notes}}"]
write = ["gh", "release", "edit", "{{tag}}", "--repo", "github.com/{{repository}}",
         "--verify-tag", "--title", "{{tag}}", "--notes-file", "{{notes}}"]
reference = ["gh", "api", "graphql", "--hostname", "github.com", "-f", "query=<REFERENCE>",
             "-f", "owner={{repository_owner}}", "-f", "name={{repository_name}}",
             "-f", "ref=refs/tags/{{major}}"]
set = ["gh", "api", "graphql", "--hostname", "github.com", "-f", "query=<SET>",
       "-f", "repository={{repository_id}}", "-f", "name=refs/tags/{{major}}",
       "-f", "before={{before}}", "-f", "after={{after}}"]
```

`<TAGS>`, `<REFERENCE>` and `<SET>` are `gh.rs`'s GraphQL documents of
today, moved as written. Their braces are written apart, `} }`, as
they are now, since `{{` opens a placeholder. Each run is today's
command line: the arguments `gh.rs`'s tests assert carry over as the
definition's.

- The runs run in the checkout, where `gh.rs` ran each in a folder of
  its own. Every run names its host and repository, `--hostname` or
  `--repo`, so `gh` reads nothing of the checkout's remote.
- `GH_CONFIG_DIR` is `{{scratch}}`, the operation's own empty folder,
  removed after it (record 0033). Nothing else is written there: the
  notes go to `{{notes}}` and the assets are in `{{files}}`.
- Not taken: the reads' command lines left in code, beside a definition
  of the writes alone. The definition would then not say how timber
  reads what runs, and a host could change a write and not the read it
  pairs with.

### D2. A definition names timber's code, and its runs by role

A definition may name `code`, the name of a part of timber's own code
(`timber-meets-each-system-through-an-adapter`, point 4; C.12). Such a
definition names `runs`, a table of runs by role, and no `apply` or
`read`; one that names no `code` names `apply`, may name `read`, and
names no `runs`.

Each code declares, in `adapter/code.rs`'s list of timber's codes:
its name; each role it asks for, with the placeholders the code alone
fills in that role and whether the role is run in an apply alone; and
the settings it reads, each by its name and type. The one reader
refuses a definition whose `code` names none of timber's, whose `runs`
lacks a role the code asks for or names one it does not, whose roles
name a placeholder neither given, nor a setting, nor the role's own,
whose role run outside an apply names a placeholder of the version, or
whose settings lack one the code reads or give it another type.

The target over such a definition hands current, report and apply to
the code, with the table as read, the installation, a store binding of
its own, the checkout's repository and the operation. desired and
credentials stay the adapter's. An apply reads the table, begins the
operation (credentials read), reads the index, checks `at_revision`
where named, writes `{{files}}` and `{{notes}}`, checks each `outputs`
setting against the index, and then hands over. The code runs a role
through the operation, which fills it as every run is filled, runs it
through `Tool` with `drop`, `env` and the credentials, and answers its
exit, standard output and standard error. The code reads the answer.

- `github_release`'s roles: `tag` (`{{ref}}`), `tag_object`
  (`{{object}}`), `latest`, `releases` and `tags`, run outside an apply
  too; `release`, `create`, `publish`, `write`, `upload` (`{{lacking}}`),
  `reference` (`{{major}}`) and `set` (`{{major}}`, `{{repository_id}}`,
  `{{before}}`, `{{after}}`), run in an apply alone. It reads `assets`,
  of type `outputs`, and `draft`, of type `boolean`.
- A code placeholder that answers a list, `{{lacking}}` alone today,
  stands as a whole argument and fills one argument for each item; the
  reader refuses it inside a longer argument.
- The code holds what one run does not say: the tag peeled through its
  tag objects, the release's assets compared with the version's bytes,
  `v<major>` moved from the object read, the latest release's tag or the
  highest major tag resolved in the store, `release not found` and
  `gh: Not Found (HTTP 404)` read as none, and the publishing
  repository and revision of the index checked before the tag is read.
- Not taken: a static `apply` list. `gh release create` fails where a
  release exists, every apply would upload every asset, and nothing
  could move `v<major>` from the object read
  (`a-name-moves-only-from-the-digest-it-is-expected-at`) or refuse a
  tag at another revision (`a-github-release-is-made-only-for-its-versions-tag`).
- Not taken: conditions in the definition, such as a run's `when`. They
  make a definition a program, and every condition here rests on a read
  that the code makes anyway.
- Not taken: the code keeps the whole target and the definition only
  names it. It is the profile of today under a new name.

### D3. A setting has a type

A setting's table holds at most `type` and `default`. `type` is
`string`, where it is not written, `boolean` or `outputs`. A default is
of its setting's type: text, which may name `{{component}}` and
`{{installation}}`, true or false, or a list of output names. An
`outputs` setting is a list of names, possibly empty, each once, each
letters, digits, `.`, `-` and `_`, neither beginning nor ending with
`.`, a name every system keeps as given, GitHub among them. An apply
refuses, before any run, an output of an `outputs` setting that the
version's index holds no file of, naming the output and the version. A
placeholder names a string setting alone; the code reads the others
from the table.

- `assets` and `draft` keep their form and their refusals: the cases of
  `github_release/wrong/` carry over as cases of the table against
  timber's own definition, their snapshots in the adapter's words.
- Not taken: `assets` as one string and `draft = "true"`. Every table
  written today would be refused.
- Not taken: any TOML type. The 12-08 design kept settings to strings
  since a list has no one way into an argument; a typed setting still
  goes into no argument.

### D4. A definition may name its one credential's variable

A definition that names `credentials` may name `credential`, the
variable its one credential is handed in. Its installations then name
the host's credential by `credential`, a name with no whitespace, and no
`credentials`; the definition's variable is refused, when the definition
is read, where it is `PATH`, `HOME`, `TMPDIR`, one `env` sets, or one
beginning `TIMBER_`. desired reads it as it reads the table, and
credentials answers it.

- This departs from `an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version`,
  point 1, where the installation names each variable. `GH_TOKEN` is
  `gh`'s plumbing, the same for every installation, and timber's and
  sluice's tables, and the site's examples, name `credential` today. A
  task proposes a new version of that claim.
- Not taken: `credentials = { GH_TOKEN = "timber-releases" }` in every
  installation. It breaks three repositories' tables and the site's, and
  puts a program's variable in the installation.

### D5. What timber gives a run

- `{{repository}}`, `{{repository_owner}}` and `{{repository_name}}`:
  the checkout's repository as the binding reads it from its remote,
  `owner/name`, and each part. Current, report and apply of a definition
  that names one are unreadable with the reason, before any run, where
  the checkout's repository is unread. `Adapter` and `Made` take the
  checkout's repository, as the code profiles do.
- `{{notes}}`, in an apply's runs and a role run in an apply alone: the
  path of `notes.md` in a folder of the apply's own, holding the
  version's notes read by digest through `file_artifact::notes_of`,
  removed after the apply. An apply of a definition that names it is
  refused before any run where the index names no notes, or they are not
  UTF-8.

### D6. The code of `github_release`

`profiles/target/github_release/` keeps `mod.rs`'s reconcile as it is,
over `Backend`. `table.rs` goes. `gh.rs` keeps `Backend` and its types;
`Gh` runs each operation's role through the operation and parses its
answer, and builds no command line, folder or variable. `scripted.rs`
stays the GitHub of the tests, and reads the token that the operation
hands `GH_TOKEN`, so the tests of the token carry over. `Adapter` takes
a code's implementation in place of timber's own for a test, so
`tests.rs` and the target group run over the adapter on timber's own
definition with the scripted GitHub. `gh.rs`'s tests run the
definition's runs against `StandIn`s, asserting each role's arguments,
`GH_TOKEN`, `GH_PROMPT_DISABLED`, an empty `GH_CONFIG_DIR` and no host
`GH_*` or `GITHUB_*`.

The live run, `cli:github-release`, reads timber's own definition with
each run's program replaced by the `gh` that `TIMBER_TOOLS_GH_CLI`
names, read as a host's definition, as `timbers-binary-tests-key-each-program-by-its-store-path`
keeps it from the `gh` on `PATH`.

### D7. Claims

Two tasks propose to Boom: a decision that a definition names timber's
code by `code` and each run it asks for by its role, the code reading
and picking and holding no program, argument, variable or credential,
with typed settings; and a new version of
`an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version`
for D4. `a-github-release-target-runs-gh-with-a-token-read-at-use` and
`a-github-release-is-made-only-for-its-versions-tag` hold as written.

## Risks / Trade-offs

- [A host's definition naming `code = "github_release"` changes a read's
  arguments, and the code cannot parse the answer.] → The answer is
  unreadable naming the run, as today where `gh` answers otherwise;
  nothing is written before the reads.
- [Every file artifact of the version is now written to `{{files}}`,
  where the target read only its assets.] → The core verified the
  version, so its store holds them; the bytes are read by digest.
- [The credential is read before the index, where the target read it
  after.] → A table with two faults names another first; each is still
  refused before `gh` runs.
- [The runs run in the checkout.] → Each names its host and repository,
  and `GH_*` and `GITHUB_*` are dropped.

## Migration Plan

Nothing moves for an installation: `github_release` names timber's own
definition, its table reads as today, and its runs are today's. A host
or a repository that defines `github_release` today has its definition
stand over timber's, as before. Rollback is a revert.
