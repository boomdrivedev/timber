# Tasks

Every command runs from the place's root, inside `devenv shell --`. The
headings are for reading; each task's check is its own. No unit test
reaches a provider, GitHub, this machine's keychain or its own SecretSpec
file. Each task leaves the workspace building, with the callers of what it
changed following it; what the older scope left goes in 7.2, once nothing
calls it. A line that holds GitHub's word for its set of secrets carries Boom's
marker on the same line: `// boom: allow environment` in Rust and
`{/* boom: allow environment */}` in MDX.

## 1. The code to start from

- [x] 1.1 Pick `5a2f6cf5f`, `d7c598d6b`, `cea639b9f`, `37e81dab0`, `1bd8c8f23` and `60dedc222` in that order with `git cherry-pick -n`, and before each commit put `openspec/` back as HEAD has it (`git reset -q -- openspec`, `git checkout -q -- openspec`, and remove the files that the pick left in `openspec/changes/timbers-setup-makes-each-installations-github-environment`, and nothing else). Each is a commit of its own with its own subject. Verify: `git diff --stat 1b17818bd HEAD -- openspec ':!openspec/changes/timber-init-sets-up-each-place-from-its-settings'` prints nothing, and `moon run cli:typecheck` passes <!-- boom: allow environment -->
- [x] 1.2 In the workspace's `Cargo.toml`, pin `secretspec` to `=0.22.0` with no default feature and the features of the list in `git show origin/bolt/timber-reads-each-credential-through-secretspec:Cargo.toml`, every store's but `keyring` and `cli`, and say why beside it (design 9). Verify: `moon run root:lint-cargo-deny` passes

## 2. What the policy says of the keys

- [x] 2.1 In `crates/timber-seams`, add `Secrets { store, sign_in }` with its form checked where it is made (the policy-file delta: `<scheme>://<rest>`, `{installation}` alone in braces, no password, each name's form, no two equal ignoring case), and `Policy::secrets(revision)`, with the answer's machine-readable form. An address with a password is refused in words that hold none of it. Unit tests beside it, one for each refusal and one for each accepted form of the delta. Verify: `moon run seams:test-files -- secrets` passes, running each
- [x] 2.2 In `crates/timber-fakes`, let the fake policy answer the `Secrets` a test sets, record the call and script it unreadable, and make each other `Policy` in the workspace answer it. Verify: `moon run fakes:test-files -- secrets` passes, running a test of a set answer, of none and of an unreadable one
- [x] 2.3 In `crates/timber/src/profiles/policy/file/mod.rs`, read `[secrets]`, both keys required and no other, each wrong form unreadable naming the file, the revision, `[secrets]` and the key, and say so in the module's account of the tables. Add a wrong case with its snapshot for another key, no `sign_in`, another word in braces, two names that differ by case, and a password, and a test of the accepted forms and of no table. Verify: `moon run cli:test-files -- policy::file::tests` passes, running each

## 3. What each installation needs

- [x] 3.1 In `crates/timber-core`, add `joined_name`, `<component>-<installation>` through `ChannelId::component_name`, and the address of an installation's place, the store filled with it. Tests: a component's, one of no component, a store with no `{installation}`. Verify: `moon run core:test-files -- place::address` passes, running each
- [x] 3.2 In `credentials_of` of `crates/timber-core/src/actions.rs`, part a `github_release` target's credential as the job's own token only where `github-actions` runs the installation, and as a key elsewhere. Verify: `moon run core:test-files -- setup::` passes, a release that a kind runs among its tests
- [x] 3.3 In `crates/timber-core/src/setup.rs`, answer the policy's `Secrets` or none beside the installations, and each installation's place address, and refuse two installations whose joined names are equal ignoring case, in one function that `actions` calls too for those that run in CI. Take out the check of the bare name. Tests: `b-c` of `a` with `c` of `a-b`, `live` of two components accepted, no `[secrets]`. Verify: `moon run core:test-files -- setup::` passes, running each

## 4. The workflow

- [x] 4.1 In `text` of `crates/timber-core/src/actions.rs`, name the job's place by component and installation, and give the job the `env` line `SECRETSPEC_PROVIDER` (design 8), with the header saying what the variable is. Update the snapshots, and the tests of the refusal of two equal names. Verify: `moon run core:test-files -- actions::` passes
- [x] 4.2 Hold the command's own tests of `init actions` to the new text. Verify: `moon run cli:test-files -- init_actions` passes

## 5. The names that the setup writes and an apply reads

- [ ] 5.1 In `crates/timber/src/profiles/setup/mod.rs`, add the names of design 5 beside the older ones: `sign_in_variable(name)`, `TIMBER_SIGN_IN_` and the name in capitals, and weir's names for a sign-in and an address. Make the mark `repository/<installation>` where no component is declared, and have `check_key` refuse `TIMBER_FINGERPRINT_KEY` too. Tests: each name, that weir's `SecretName::of` takes each, two repositories apart, two sign-ins apart. Verify: `moon run cli:test-files -- profiles::setup::names` passes, running each

## 6. The place, GitHub and this machine

- [ ] 6.1 In `profiles/setup/secretspec.rs`, take the place's address as the policy gives it, answer which keys are there with the fingerprint key among them, and add the act that makes the fingerprint key through `Generation::hex()` where it is missing (design 7). Tests over a `dotenv://` file in a scratch folder, sealed as the tests there are: a missing fingerprint key reads as missing, one made is 64 hexadecimal digits, a second make leaves it, a place that cannot be read is unreadable naming the address. Verify: `moon run cli:test-files -- profiles::setup::secretspec` passes, running each
- [ ] 6.2 In the same module, add the hidden ask of a sign-in: its question names the sign-in and the place's address, and its help says to give one that reads that place alone. It takes no empty answer and answers none where it is cancelled. Verify: `moon run cli:test-files -- profiles::setup::secretspec::ask` passes, running a test of each
- [ ] 6.3 In `profiles/setup/github.rs`, find an installation's place by its joined name ignoring case, refuse an unmarked one, and list as unneeded each marked one whose name and mark are not those of one installation in `github-actions`. Take out the vault's names. Tests: `Site-Live` unmarked, `sluice` and `github-pages` left, `site-preview` gone, `a-b-c` marked `a/b-c` where the policy has `a-b/c`, one that a kind now runs. Verify: `moon run cli:test-files -- profiles::setup::github` passes, running each
- [ ] 6.4 In `profiles/setup/host.rs`, add what weir's store keeps for an installation, beside the older token: each sign-in and the address, kept and read back, over a `SecretStore` that the caller gives. Tests over a store in memory: a sign-in and an address kept and read, none there, a store that gives back another, two repositories apart. Verify: `moon run cli:test-files -- profiles::setup::host` passes, running each, with no run of `/usr/bin/security`

## 7. The setup

- [ ] 7.1 Rewrite the order in `crates/timber/src/commands/init/setup.rs` as design 6 gives it: the removals first; then for each installation its names and `[secrets]`, where its deploy runs, the read of its place, each missing key and the fingerprint key, the place on GitHub, each sign-in, and last the address. A sign-in given for an address serves each installation of that address in the run. Tests over the fakes that record their calls: a first run on GitHub, a second with no write, a changed address, a changed address with the ask cancelled, a run cut short before the address, `sign_in = []`, two installations of one place asked once, no terminal, an unmarked one refused before an ask, no `[secrets]`, a place that cannot be read, another secret named, a sign-in no longer named, a kind's installation, `buildkite`, no key, one refused of three. Verify: `moon run cli:test-files -- commands::init::setup::order` passes, running each
- [ ] 7.2 Take out what the older scope left: `profiles/setup/one_password.rs`, the traits and names of a vault (`Vaults`, `VaultName`, `VaultId`, `item_title`, `TOKEN_VARIABLE`), the vault's token and SecretSpec's own file in `host.rs`, and their tests and fakes. Put `host_name` back in `crates/timber/src/profiles/signer/mod.rs`, its one caller now, as `1b17818bd` has it, and out of `profiles/run.rs`. Verify: `git grep -nE 'OP_SERVICE_ACCOUNT_TOKEN|one_password|OnePassword|VaultName|item_title' -- crates/timber/src` prints nothing, `git diff 1b17818bd -- crates/timber/src/profiles/signer/mod.rs` prints nothing, and `moon run cli:typecheck` passes with the binary tier's stand-in `op` still there
- [ ] 7.3 Hold the removals and `TIMBER_DRIVE` to the same order in the same module's tests: a place gone from the policy, a name taken over, a policy that cannot be read, the variable missing, another drive's, `local`. Verify: `moon run cli:test-files -- commands::init::setup::repository` passes, running each
- [ ] 7.4 Render the answer as text and as JSON as the command-line delta says: where each deploy runs, its keys, where its sign-in is, each missing key and sign-in, each changed address with the one before, each place removed. Exit as the worst of its parts. Snapshot the delta's three installations in both forms, and test each exit and that no output holds a value. Verify: `moon run cli:test-files -- commands::init::setup::answer` passes, running each
- [ ] 7.5 In `commands/init.rs` and `lib.rs`, hold the help of `timber init` to what it now does, with no provider's name. Verify: `moon run cli:test-files -- commands::command_line::init` passes, a test that the help names no provider among them

## 8. An apply holds its place to the kept address

- [ ] 8.1 In `crates/timber-seams`, add the trait `KeptAddresses`, whose one act answers the address kept for an installation or none, and in `crates/timber-fakes` its fake, which answers what a test sets, records its calls and can be scripted unreadable. Verify: `moon run fakes:test-files -- kept` passes, running a test of each answer
- [ ] 8.2 Add `crates/timber/src/profiles/setup/kept.rs`, `KeptAddresses` over both: in a job, the variable `SECRETSPEC_PROVIDER`, an empty one being none; elsewhere what 6.4 keeps in weir's store. Tests over given variables and a store in memory: a job, a job with an empty one that asks no store, a host with the variable set, a host that keeps one, a store that cannot be read. Verify: `moon run cli:test-files -- profiles::setup::kept` passes, running each
- [ ] 8.3 Add `Seams::kept`, filled wherever the workspace makes a `Seams`, by 8.2's in `crates/timber/src/bindings/mod.rs`, which opens neither source until it is asked. In `crates/timber-core`, add `place::checked` and call it in `apply` after desired answered the head and before current (design 4): nothing asked where the target names no key, nothing to check where the policy names no store, and otherwise refused where the kept address differs or is none, in words that name the installation, both addresses, `timber init` and where to run it. Tests: the same address, another, none, unreadable, no credential, a release in a job, a release that a kind runs, no `[secrets]`; each refusal leaves current, apply and report unasked and no report signed. Verify: `moon run core:test-files -- apply::place` passes, running each, and `moon run cli:typecheck` passes

## 9. The built binary

- [ ] 9.1 Hold `crates/timber/tests/end_to_end/init_setup.rs` to the new scope: a `dotenv://` place in the scratch folder, `sign_in = []`, a stand-in `gh` on `PATH`, home and XDG folders sealed. A first run makes the GitHub place and the fingerprint key, keeps the address and names the missing key; with the key in the file a second exits 0 and writes nothing; a policy without the installation removes the place. No output and no logged argument holds a value. Verify: `moon run cli:test-files -- --features tools --test end_to_end init_setup` passes
- [ ] 9.2 Hold `tests/end_to_end/live/setup_github.rs` to the same, its place a `dotenv://` file in place of the stand-in `op`, delete `tests/end_to_end/scratch/op.rs` with its line in `scratch/mod.rs`, and hold the comment of `cli:setup-github` in `crates/timber/moon.yml` to what it runs. Verify: `moon run cli:setup-github` with `TIMBER_TOOLS_SETUP_GITHUB` unset fails naming it

## 10. The guide and the skill

- [ ] 10.1 In `site/src/content/docs/guides/self-hosting.mdx`, rewrite the section on `timber init`: `[secrets]` and its two lines, what the command does for each installation, its output, a deploy on GitHub and one on a host, what an apply refuses and what to run, how to change provider, and that a person makes each place and its sign-in. In "Each installation's credentials", name GitHub's set of secrets `<component>-<installation>`. Verify: `moon run site:build` passes
- [ ] 10.2 Add `plugins/claude-code/skills/setting-up-places/SKILL.md`: when to use it; the lines of `[secrets]`; for 1Password, Bitwarden Secrets Manager, Vault and AWS Secrets Manager, each checked against the provider's own current documentation, how to make a place, how to make a sign-in that reads that place alone and SecretSpec's name for it; to delete an item with no value before `timber init`; to run `timber init` at a terminal for the person; and never to ask for a key or a sign-in in the conversation. Say in the plugin's `README.md` that it holds the skill. Verify: `moon run plugin-claude-code:validate` passes

## 11. The specs

- [ ] 11.1 Hold this change's specs to what was built, editing a requirement here where the code had to differ. Verify: `moon run root:changes` passes
