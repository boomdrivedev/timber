# Tasks

Every command runs from the checkout's root as written, one at a time. A
check that names a test passes only when the test ran, never when its
filter matched none. Each new test begins its name with `unknown_key_`. No
test reaches the network or the host's own settings. Read design.md's "To
check again before building" first, and correct the design where the code
has moved.

## 1. The keys of each table

- [x] 1.1 Add `strsim = "0.11"` to the workspace's dependencies and to `crates/timber-verify/Cargo.toml`. Write `crates/timber-verify/src/policy/keys.rs`: the known keys of each table with its marks "read only to refuse" and "not read yet", the walk that gives the unknown keys and the table without them, the closest key, and the words (design 1, 2, 3). Move `CHANNEL_KEYS` and `INSTALLATION_KEYS` there, and the lists of `crates/timber/src/profiles/target/adapter/definition.rs`, which takes them from there. Give it a tests module: for every table in the policy-file spec's second requirement, a known key with one letter left out, its table and its closest key; each name that the writer chooses, free; `heldd`, `colour`, `approvals`, `[integrations]` and `[secrets]` in the words of the spec; two keys as close, the first taken. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::keys::tests::unknown_key_`.
- [x] 1.2 Add a property to that module: a file drawn from known keys alone has no unknown key and comes out of the walk as it went in, and one with an unknown key added in a drawn table comes out as the file without it. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::keys::tests::unknown_key_property_`.

## 2. The file in force and the older one

- [x] 2.1 In `crates/timber-seams/src/policy.rs`, add `UnknownKey` and the operations `older` and `unknown_keys` to `Policy`, with what each promises (design 5). Give both to the fake in `crates/timber-fakes/src/policy.rs`, with a setter for the unknown keys of a revision (seam-fakes spec). Every other implementor that is not the parser or `PolicyFile` hands both on. Test the fake at the two revisions of the spec's scenario. Verify with `sluice exec main -- moon run fakes:test-files -- unknown_key_`.
- [x] 2.2 In `crates/timber-verify/src/policy/mod.rs`, let `Parsed` walk the table, refuse in force and leave out for an older revision (design 4). Remove the refusals that the walk replaces. Test in `policy/tests.rs`: `aprovers` in a channel at a revision, in the checkout, and as an older revision; two keys in one answer; a file that does not parse; an older revision with an unknown key in each table that the parser holds raw, and with a misspelled verifier; `[adapters.fly]` that no installation names. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::tests::unknown_key_`.
- [x] 2.3 In `crates/timber/src/profiles/policy/file/mod.rs`, give `PolicyFile` its `older` and `unknown_keys`; `first_counted` reads each revision as older. Test in its `tests.rs` the first policy that holds an unknown key. Verify with `sluice exec main -- moon run cli:test-files -- --lib profiles::policy::file::tests::unknown_key_`.
- [x] 2.4 In the folder `crates/timber-verify/src/policy/wrong/`, add `aprovers-in-a-channel.toml`, `integrations-not-read-yet.toml` and `a-misspelled-verifier.toml`, and write again the snapshots of the cases whose words change, which are those of an unknown key alone. Read each changed snapshot: a case of a key read only to refuse it keeps its words. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::tests::each_wrong_policy_file_answers_as_its_snapshot`.
- [x] 2.5 Give the conformance group `crates/timber-conformance/src/seams/policy.rs` a scenario for each one of the seam-contracts spec, with a new rig operation that writes a revision whose policy holds one unknown key, and give that operation to the rig in `crates/timber/tests/end_to_end/policy_file.rs` and to the fake's in `crates/timber-conformance/src/fakes.rs`. Verify with `sluice exec main -- moon run cli:test-files -- --features tools --test end_to_end policy_file::`.
- [x] 2.6 Verify that the fake keeps the same scenarios with `sluice exec main -- moon run conformance:test-files -- the_fake_policy_keeps_the_policys_contract`.

- [x] 2.7 Lint the parser with `sluice exec main -- moon run verify:lint`, and mend what it names in `crates/timber-verify`.
- [x] 2.8 Lint the seam and its types with `sluice exec main -- moon run seams:lint`, and mend what it names in `crates/timber-seams`.
- [x] 2.9 Lint the fake with `sluice exec main -- moon run fakes:lint`, and mend what it names in `crates/timber-fakes`.
- [x] 2.10 Lint the conformance scenarios with `sluice exec main -- moon run conformance:lint`, and mend what it names in `crates/timber-conformance`.

## 3. timber check

- [x] 3.1 Give `PolicyFile` the unknown keys of a working tree apart from `InCheckout`, and in `crates/timber/src/commands/check.rs` answer each as a refusal of its own beside the others (policy-check spec). Test the misspelled key beside the bad installation, in text and in JSON, and a clean file. Verify with `sluice exec main -- moon run cli:test-files -- --lib commands::check::tests::unknown_key_`.
- [x] 3.2 In `site/src/content/docs/guides/self-hosting.mdx`, beside what `timber check` refuses, say that a key which timber does not know refuses the file, with the example of `aprovers`, which names stay free, and that an older revision still reads and its answer names the key. Verify with `sluice exec main -- moon run site:build`.
- [x] 3.3 In `plugins/claude-code/skills/setting-up-timber/SKILL.md`, section 4, say in two sentences that `timber check` names each unknown key and the key to write. Verify with `sluice exec main -- moon run root:format`.

## 4. The core's reads and their answers

- [x] 4.1 In `crates/timber-core/src/declared.rs`, add the function that gives the policy for the revision a command is asked for, plain at the branch's head or where the head cannot be read, `older()` otherwise (design 6), and let `declared` take the policy that its caller gives. Test the head, a revision below it and a head that cannot be read. Verify with `sluice exec main -- moon run core:test-files -- --test core unknown_key_landed_`.
- [x] 4.2 In `publish.rs` and `carry.rs`, read through it once and hand it down, and give `Publish` its `unknown_keys`. In `tests/core/publish.rs`, test a publish of the head, refused with nothing claimed, and one of an older revision, published with the key named. Verify with `sluice exec main -- moon run core:test-files -- --test core publish::unknown_key_`.
- [x] 4.3 In `record.rs`, `prune.rs` and `render.rs`, do the same for a rebuild, a prune, handing it the `History`, and a sync with its layouts. Test each at the head and below it in its own file of `tests/core/`, with names that begin `unknown_key_asked_`. Verify with `sluice exec main -- moon run core:test-files -- --test core unknown_key_asked_`.
- [x] 4.4 In `verify.rs` and `notes.rs`, read a version's own revision with `older()`, and give `Verified` and `Overview` their `unknown_keys`. Test an old version verified under a clean head, a changelog over such a version, and a head with an unknown key, with names that begin `unknown_key_version_`. Verify with `sluice exec main -- moon run core:test-files -- --test core unknown_key_version_`.
- [x] 4.5 In `counted.rs`, read each revision below the head with `older()`, and give `Counted` its `unknown_keys`, carried by the answers of a move, an apply and the policy in force beside `waits`. Test that the counted approvers stay those of an earlier policy with an unknown key, that the answers name it, and that a promotion under a head with an unknown key moves nothing. Verify with `sluice exec main -- moon run core:test-files -- --test core counted::unknown_key_`.
- [x] 4.6 In `crates/timber/src/render.rs`, add the text line of an unknown key, and call it from each command whose answer carries the list: `publish`, `rebuild`, `prune`, `sync`, `verify`, `status`, `policy`, `promote` and `apply`. Test the line and the JSON of `publish`, and that an answer with none holds no field and no line, with names that begin `unknown_key_answer_`. Verify with `sluice exec main -- moon run cli:test-files -- --lib unknown_key_answer_`.
- [x] 4.7 Over the built binary, in a scratch repository of `crates/timber/tests/end_to_end/`, land a policy with `aprovers`, land its mending, and publish both revisions: the older one is published and named in the JSON, and `timber check` refused it in the checkout. Verify with `sluice exec main -- moon run cli:test-files -- --features tools --test end_to_end unknown_key_`.

- [x] 4.8 Lint the core with `sluice exec main -- moon run core:lint`, and mend what it names in `crates/timber-core`.
- [x] 4.9 Lint the profile and the commands with `sluice exec main -- moon run cli:lint`, and mend what it names in `crates/timber`.

## 5. The files people wrote

- [x] 5.1 Build the binary with `sluice exec main -- cargo build --locked -p timber`. For each repository under `~/.local/share/boomdrive/repositories/` whose `origin/main` holds `.config/timber.toml`, write that revision with `git archive` into a new scratch folder outside every checkout, run `git init` there, and run `target/debug/timber check` in it. Change nothing in any of the repositories. Record in this change's `verify.md` each repository, its revision and each unknown key refused, with its file and line, and apart from them each other refusal. Verify that `verify.md` has a line for each such repository, and remove the scratch folders.
- [x] 5.2 Verify that the change's specs still archive with `sluice exec main -- moon run root:changes`.

## 6. What the checks and the specs found

- [x] 6.1 In `crates/timber-core/src/counted.rs`, give `PolicyHeld` its `unknown_keys`: those of the revision that the signed policy is over, and those of the counted policy of each channel that it moves (design 7). In `tests/core/counted.rs`, test a signed older policy with `aprovers`, counted from a first policy with one too. Verify with `sluice exec main -- moon run core:test-files -- --test core counted::unknown_key_`.
- [x] 6.2 In `held_text` of `crates/timber/src/commands/policy.rs`, print a line for each key through `render::left_out`. Test `timber policy --signed` over an older policy with `aprovers`, and over one with no such key, each in text and in JSON. Verify with `sluice exec main -- moon run cli:test-files -- --lib unknown_key_answer_`.
- [x] 6.3 In `crates/timber-conformance/src/core/record.rs`, allow `UnknownKeys` in the scenario of a rebuild, and in `core/verify.rs` count it apart from the policy for the audience, and hold each to the version's own revision. Say the second in a delta of `conformance-suite`. The spec says nothing of what a rebuild asks the policy, so its text stays. Verify with `sluice exec main -- moon run conformance:test`.
- [x] 6.4 Give the four scenarios of unknown keys in `crates/timber-conformance/src/seams/policy.rs` the clauses that they hold. Verify with `sluice exec main -- moon run conformance:coverage`.
- [x] 6.5 Lint what this group touched with `sluice exec main -- moon run core:lint`, `sluice exec main -- moon run conformance:lint` and `sluice exec main -- moon run cli:lint`, and mend what each names.
- [x] 6.6 Run the end-to-end tests of tasks 2.5 and 4.7 once more by the commands that those tasks name, and write here how many ran and passed.

  On 2026-12-24: task 2.5's `policy_file::`, 2 ran and 2 passed; task 4.7's
  `unknown_key_`, 1 ran and 1 passed.

- [x] 6.7 Look once at each read of an older policy in the core for a further answer that carries no `unknown_keys`, and write here what was looked at and found. Verify the change's specs with `sluice exec main -- moon run root:changes`.

  Looked at on 2026-12-24: each call of `older()` and of the policy seam in
  `crates/timber-core/src`, each caller of `counted`, `noted` and
  `AskedPolicy`, and the commands and the server's answers over them.

  - `Publish`, `Rebuilt`, `Pruned`, `CheckoutSynced`, `Verified`, `Overview`,
    `Counted`, a person's move, the policy's move, an apply and
    `PolicyHeld` carry the keys. The versions that the server answers take nothing from an older
    policy.
  - The policy's move of a channel (`moved` in `promotion.rs`, for
    `timber follow` and a publish's follow) names the keys of the counted
    policy that `kept` works out, where the drive store holds none of the
    channel's chain and the chain attached in the store holds a person's
    move (tasks 6.8 and 6.9). A move that waits names the claim of the
    head's policy that its version wants, and carries no list.
  - A served layout's miss (`miss` in `render.rs`) reads the policy as
    `AskedPolicy` gives it, and names no key: the server gives a package
    manager the layout in its own form, which has no place for the keys.
    The requirement leaves such an answer out (task 6.10).
  - A refusal or an unreadable answer carries no list, whichever policy it
    was read from.

- [x] 6.8 In `crates/timber-core/src/promotion.rs`, let `Kept` carry the keys of the counted policy that `kept` works out, and give them in both answers of `moved`, `Promoted::There` and `Promoted::Moved` (design 7). In `tests/core/promotion.rs`, test the policy's move where the drive store holds none of the channel's chain and an attached person's move is counted under a policy with `aprovers`, and under one with no such key, whose answer holds no `unknown_keys`. Verify with `sluice exec main -- moon run core:test-files -- --test core promotion::unknown_key_`.
- [x] 6.9 In `crates/timber/src/commands/follow.rs`, test that the move on a publish and the move on the reports each print a line for the key and hold it in their JSON, and neither where there is none. Verify with `sluice exec main -- moon run cli:test-files -- --lib unknown_key_answer_of_a_follow`.
- [x] 6.10 In the delta of `landed-policy`, say in "An answer names each key that it left out" that an answer which the server gives in a package manager's own form is outside it, and name a served layout's miss in design 7. Verify with `sluice exec main -- moon run root:changes`.
- [x] 6.11 Lint what tasks 6.8 and 6.9 touched with `sluice exec main -- moon run core:lint cli:lint`, and mend what it names.

## Workflow follow-up

- The planner takes `verify.md` to the owner of each file that is refused,
  and the files are mended before `boomdrivedev/timber-action` names a
  timber that holds this change.
