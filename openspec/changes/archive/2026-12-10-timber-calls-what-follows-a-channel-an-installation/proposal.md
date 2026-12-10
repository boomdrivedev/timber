# Proposal

## Why

timber calls what follows a channel an environment, and what a target's
roster answers the instances of an environment kind. The person ruled
that what follows a channel is an installation: one running copy of a
component that follows one channel and runs the version that channel
names. An environment is a place, such as a Switchboard environment,
that holds several installations of one component, each on its own
channel and with its own address. The accepted term `installation`
replaces environment and environment kind in timber, and leaves the old
word only for a place that holds installations, marked
`boom: allow environment` on its line.

timber's policy, store, commands and documents still say environment.
The bolt's next change gives each installation an address
(`an-installations-address-is-declared-in-its-policy`), which needs the
thing it addresses to carry its own name first.

Source: `installation@f721298b59c3`.

## What Changes

- **BREAKING. The policy file declares installations.** An installation
  is `[installations.<name>]`, or `[installations.<component>.<name>]`
  where components are declared, with the same keys as before; `after`
  lists installations. A file that still writes the table of before is
  unreadable, naming the table and `[installations]` as the form to
  use, as a channel's table of a form timber no longer reads is.
- **BREAKING. The store's version 1 names installations.** `Declared`
  holds `installations`, each naming its `installation`, and a
  channel's `after` lists installations; `Reported` and `Refused` name
  their `installation`; the shared definition is `installation`. Only
  beta releases carry version 1, so it changes in place
  (`a-released-schema-version-never-changes`), and the events a store
  holds under the key of before are cleaned up by hand. The store's
  tables take the same column names.
- **BREAKING. The commands name installations.** `timber apply
  <installation>`; `timber status` heads its part `installations`, and
  its words, the serving page's and the herdr pane's say installation;
  every answer's JSON names `installations` and `installation` where it
  named the old word: status, apply, follow, rebuild, verify and the
  serving process's pages and JSON.
- **BREAKING. An adapter's definition names `{{installation}}`.** timber
  gives every run `{{component}}`, `{{installation}}` and
  `{{scratch}}`, and a setting's default may name `{{installation}}`. A
  definition that names the placeholder of before is refused as any
  placeholder naming nothing is.
- **A report names its installation.** A report claim's body names
  `installation`. A report signed before, whose body names the key of
  before, is read as made and counts as it did: nothing changes a claim.
- **A Dash0 marker names its installation.** The marker's record names
  `installation`. A marker written before is read as made, and the next
  apply writes it in the new form.
- **The host's bindings refuse `[installations]`** as the repository's
  to bind, in its policy file.
- **The specs.** `environment-apply`, `environment-reports` and
  `environment-status` are retired into `installation-apply`,
  `installation-reports` and `installation-status`, each requirement
  moved whole with the new word. Every other requirement that names the
  old word takes the new one; one whose scenarios are renamed is removed
  and added anew, since OpenSpec keeps a modified requirement's scenario
  names, under a name of its own where its name held no old word. The
  six Purposes that no delta carries take the new word too.
- **The code and the documents.** Each identifier, comment, test name,
  wrong case and snapshot of the five crates; the herdr plugin; the
  site's pages and diagrams; `README.md`, `CLAUDE.md` and the bindings
  module's option descriptions.
- **The decision** that timber reads a renamed key as made where it
  signed it or keeps it outside its store, and refuses it where a person
  writes it, is proposed to Boom.

Out of scope, each waiting on a change of its own:

- The claims in Boom whose names or words hold the old word, among them
  `an-after-channel-moves-only-to-what-every-environment-last-reported`,
  `status-reads-what-an-environment-runs-from-its-reports`,
  `an-environment-that-waits-converges-only-by-a-promotion` and
  `an-environment-kinds-instances-are-the-targets-roster`. This change
  cites each by the name Boom gives it
  (`claims-cite-claims-by-name`); their new versions are the design's.
- boomdrive-cloud's copy of timber's version 1: the cloud writes its
  `timber/v1` again from this schema and reads `installation`, in its
  own change, landed with the release that carries this one. Until
  both have landed, the cloud and a host on the other side of the
  rename refuse each other's renamed events.
- timber-action's words, and the input that names what it applies, in
  timber-action's own change.
- An installation's address,
  `an-installations-address-is-declared-in-its-policy`: the bolt's next
  change.
- The statement, `design/timber/requirements.md` in blueprints, keeps
  its vocabulary: the term wins where the two disagree, and nothing new
  goes into the statement (`new-design-goes-into-boom-not-blueprints`).
- Another system's environment, a process's or a shell's, NixOS's
  `environment.*` and GitHub's deployment environment, is that system's
  word, and this change touches none of it.
- The archived changes keep the words they were written in.

## Capabilities

### New Capabilities

- `installation-apply`: `timber apply` of one installation, each
  requirement of `environment-apply` with the new word.
- `installation-reports`: what an apply says of an installation, each
  requirement of `environment-reports` with the new word, and a report
  signed before the rename read as made.
- `installation-status`: what `timber status` answers of a branch's
  installations, each requirement of `environment-status` with the new
  word.

### Modified Capabilities

- `environment-apply`, `environment-reports`, `environment-status`:
  retired, each requirement moved to the capability of the new name.
- `policy-file`: installations' tables, their words and channels, and
  the table of before refused naming `[installations]`.
- `drive-store`: version 1's events and tables name installations.
- `dash0-target`: the marker names its installation, and a marker of
  before reads as made.
- `adapter-definitions`, `alchemy-adapter`, `channel-movement`,
  `channel-status`, `clan-push-target`, `clause-coverage`,
  `command-line`, `conformance-suite`, `github-release-target`,
  `herdr-plugin`, `host-bindings`, `host-record`, `move-checks`,
  `nix-cache-target`, `policy-moves`, `promotion`, `publishing`,
  `seam-contracts`, `seam-fakes`, `serving-process`: each requirement
  that names the old word takes the new one, and keeps what it says.

## Impact

- Code: `timber-seams`, `timber-fakes`, `timber-core`,
  `timber-conformance` and `timber`, each identifier, comment and test
  that names the old word; the generated events under
  `crates/timber/src/profiles/ledger/drive/events/`; the wrong cases
  and snapshots of the policy file named for it.
- Files: `schema/v1/`, `plugins/herdr/`, the site's pages, diagrams
  and mocks, `site/README.md`, `README.md`, `CLAUDE.md` and
  `nix/modules/options.nix`.
- Repositories that declare installations in `.config/timber.toml`
  under the table of before, or name the placeholder of before in an
  adapter's definition, write the new form when they take the release;
  the release's notes name that step, and the store's clean-up, as
  steps a host takes by hand
  (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
- Hosts and the cloud: each store's `Declared`, `Reported` and
  `Refused` events written before are cleaned up by hand; a running
  serving process answers in the words of before until it is started
  again.
- Readers of timber's JSON, the herdr pane among them, read
  `installations` and `installation`.
