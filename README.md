# timber

**Phase 1 is built: v0.6.0 holds its six bolts.** It publishes a
landing as a signed version in a store you own, replays what the
landing's checks built from the same store, moves each channel by a
move whoever makes it signs, held in the channel's promotion chain, serves npm and
Cargo from it under a policy, and pushes a version to a Nix fleet. The design is settled in
[boomdrivedev/blueprints](https://github.com/boomdrivedev/blueprints); the
[roadmap](https://timber.dev/roadmap/) says what each
bolt delivered and what phases 2 and 3 add.

**Build once, sign everything, promote with proof, in your own account.**

timber delivers what the merge queue lands. After
[sluice](https://github.com/agentplot/sluice) lands a change, timber
versions, packages, signs and pushes what the build left as OCI artifacts
into a registry you own: ECR, GHCR, Harbor, zot, or a file-based OCI
layout on disk. To each artifact's digest it attaches attestations as OCI
referrers: the build's provenance, sluice's signed check verdicts for the
landed commit, and the test results. The same content-addressed store is
a build cache, an artifact repository and a release system, and the bytes
each move was checked against are the bytes that run. Your artifacts, in
your account.

- **The site:** https://timber.dev
- **The design book:** https://boomdrivedev.github.io/blueprints/timber/
- **The statement**, timber's invariants as numbered clauses, is
  `design/timber/requirements.md` in boomdrivedev/blueprints.
- **The rules and decisions** are claims in Boom, which
  `boom query --repository timber` gives. The narrative
  `timbers-delivery` explains them whole.

## What it does

- **publish.** Offers a landed revision's outputs as a version of each
  component it publishes: the version derived from history and claimed
  before anything is packed, each artifact with its provenance beside
  it, the index last. It moves no channel. Where the landing has
  verdicts it builds nothing: a host that holds none of the outputs
  offers the cache entries they name.
- **verify.** Says which signer the policy names made each claim on a
  version, and whether each counts. It also checks a download from a GitHub
  release, which carries `timber-proof.json` where its table says
  `proof = true`, with no account and no store:

  ```sh
  timber verify --proof timber-proof.json --file shop-x86_64-linux.tar.gz \
    --signer https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main \
    --repository https://github.com/acme/shop --component shop \
    --policy channel:beta --first
  ```
- **push.** Writes cache entries to the store. The merge queue ends each
  run with it, by `[cache] push = "timber push {folder}"` in
  `.config/sluice.toml`, and hands it the files that the run's passed
  checks made. It needs a sluice whose landing commits carry the line
  `Sluice-Signed-Result`. By hand, `timber push <revision>` writes those a landing's
  build left in this checkout, and `--left` those its run left before a
  landing.
- **sync.** Renders into a checkout the cache entries a landed
  revision's verdicts name, where moon reads them, and each layout of
  the versions its lockfiles pin that the policy admits, refusing the
  rest with the reason.
- **serve.** The host's one serving process, at one fixed address: npm
  and Cargo read the checkout's layouts from it, and every repository
  the host knows is a page with its JSON beside it.
- **follow.** The policy's move, which a host that signs as one of the
  channel's promoters, a computer or a workflow, runs as a step of
  its own after a publish: each auto channel, such as `beta`, moved to
  the version, one bound to another after it and only where it held the
  version, or, with no version, each channel an `after` makes moved to
  what its installations last reported, each signed by a
  promoter that the channel's policy names.
- **promote.** A person's move: a channel such as `stable` moved to a
  version by a claim the person's key signs, one the channel's
  approvers name, appended to its chain in timber's store for the
  drive; a rollback is a promotion back.
- **apply.** Converges one installation on its channel's head, checking
  the move first, its signer, where it moves
  from and the claims the version carries: a policy's move counts only
  where one of the channel's promoters signed it, a workflow in a run on
  the governed branch, and one of them built each artifact of the landed
  version, a person's move never comes
  from a CI job, and each move was told so before it was appended. It
  converges a Nix binary cache through attic, or one machine of a clan
  fleet, whose report is a claim beside the version. It moves no
  channel.
- **status.** Where each channel is and the chain that put it there,
  and what each installation runs and should run, read on any machine.
- **policy.** The policy in force at the branch's landed head.
- **init.** With no cloud, makes the host's local trust domain: its
  first entry registers the owner's key, a security key or a plain SSH
  key, signed by that key, and it registers the owner's second key,
  signed by the first and by itself. It prints the `[roots]` table that
  pins the domain in the policy, which the owner lands through the merge
  gate, and warns while one key signs as an owner.
- **keys.** Lists every key of every principal of the host's local trust
  domain, the owner's and each machine's, and beneath each key its
  registration and any revocation, each change with its entry, its time
  and the key that signed it, each entry counted only with the domain's
  proof. `keys add --me` registers the owner's next key, signed by a
  standing owner key and by itself, and `keys add --machine` a machine's
  SSH key or key in AWS KMS, signed by an owner's key; one of the two
  flags is always given. `keys revoke` revokes a key by its
  fingerprint. It warns while fewer than two keys sign as an owner.
- **ledger stores.** Lists each store whose signed head the host's
  trust domain's ledger holds: after each write to its store for a
  drive, timber writes the store's head there, signed by the host's
  machine key, and the command shows each store's newest head, its size,
  root, entry, time and the machine that signed it, and each head that
  counts for nothing with why. It binds nothing and writes nothing.
- **rebuild.** Makes the host's record of what it published again from
  the store and git.

Beside the command line, a Claude Code plugin refuses an ecosystem's
own publish command in a timber repository and names `timber publish`,
and a herdr pane shows every repository the host knows.
On nix-darwin and NixOS, the flake's module `services.timber` writes the
host's bindings file from options named as the file names them, and
installs timber.

One store at three levels of trust: a cache hit says someone built it, an
artifact says the merge queue built and signed it, and a release says a
move signed by whoever made it reached it, checked at every apply. Installations subscribe to a channel and a
reconciler converges them, push or pull. Trust is centralized only as a
thin layer of identity, policy and a signed ledger; execution stays on
the machines the agents run on.

timber is written in Rust, as sluice is.

timber is one of a family: headwater reports releases, eddy lists
meetings, millpond keeps the inbox, flume launches the work, sounding
works a question, sluice lands each change, and
[Boomdrive](https://github.com/agentplot/boomdrive-web) runs the teams
that make them. Headwater and eddy feed millpond, millpond feeds flume,
flume's agents submit to sluice, sluice lands, and timber delivers to
the installations. timber reads sluice's refs and moon's task hashes;
neither of them knows timber exists.

## This repository

| path | what |
|---|---|
| `crates/` | timber's eight crates: the program, the command line, the core, the seams, the check of a drive's export, the rule of when an apply starts, the fakes and the conformance suite |
| `plugins/` | the Claude Code plugin and the herdr pane |
| `nix/` | the flake's `services.timber` modules for nix-darwin and NixOS, and their checks, evaluated against no store |
| `openspec/specs/` | what each built part must do, changed only through an OpenSpec change |
| `site/` | the site, Astro with Starlight (`site/README.md`) |
| `devenv.nix` | the shell: moon through proto, bun, and Playwright with its Chromium |
| `LICENSE-MIT`, `LICENSE-APACHE` | timber's two licenses, of which each user takes one |
| `deny.toml` | the licenses that a crate of timber's build may carry, which `root:lint-cargo-deny` reads each crate's license against with cargo-deny |
| `CONTRIBUTING.md` | how a contribution comes in: its license and its sign-off |

```sh
devenv shell -- moon run site:build   # the site, with every internal link checked
devenv shell -- site-dev              # http://localhost:4321/
```

timber's publish names each version of timber from the Conventional
Commits that main landed, under `cliff.toml`, and tags the commit main
landed. timber's tree names no version, and its binary names the
files it was built from, by git's id of their tree, and no commit, so two
commits of the same files give the same binary. Main's gate builds the four archives, the
Linux ones `timber-x86_64-linux.tar.gz` and `timber-aarch64-linux.tar.gz`
and the macOS one `timber-aarch64-darwin.tar.gz`, each on its own system
on timber's pool of GitHub runners, timber's rule of when an apply starts as WebAssembly,
`timber-starts-wasm.tar.gz`, and the site's archive. These builds are off in main's gate since 28 December
2026, until a Sluice that gives the new address of moon's plugins runs in
GitHub's jobs. The one job of `.github/workflows/timber.yml` publishes each
landing of `main` from those builds and follows the version, which moves
`beta`, and deploys the site to its Worker. timber's GitHub release
follows `beta`, so each beta version has its GitHub release, with the four
archives as its assets (`.config/timber.toml`). An archive
holds no version, so an install from a release writes the tag's version
to `timber.version` beside `timber`, as the flake's `withVersion
"<version>"` does beside the package's binary.
`devenv shell -- release-preview` shows the notes since the newest tag.

## License

timber is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT license ([LICENSE-MIT](LICENSE-MIT)),

at your option. Copyright (c) 2026 MadSwan LLC.

A contribution comes in under the same two licenses, with a Developer
Certificate of Origin sign-off on each of its commits
([CONTRIBUTING.md](CONTRIBUTING.md)).
