//! The core: what timber does with its seams, and what holds of timber
//! whichever profile each seam binds. Code here names no registry, task
//! runner, merge queue, key service, package manager, deploy target or
//! forge (the-core-names-no-outside-system); it reaches each through the
//! one trait of `timber_seams`, and the repository's history through git.
//!
//! | module | what it keeps | claims |
//! |---|---|---|
//! | [`landed`] | a revision is read only once the landing seam says its branch landed it, and the policy for an audience only at such a revision or at the judging revision its landing names | publish-refuses-a-revision-that-has-not-landed, the-policy-is-read-from-a-landed-revision |
//! | [`governed`] | the default branch's policy governs every channel and installation but another branch's own channel and preview, and each act that goes by a branch asks it here | the-policy-is-read-from-a-landed-revision, each-bolt-moves-an-alpha-channel-of-its-own |
//! | [`history`] | the files, commits and tags of a landed revision, from the local history and the shared one; the record of the roots the repository published under, read from the shared history into a copy that only moves forward and written without force; each component's mark, made once and read from the shared history ever after; a commit's message, and the commit as the rule's tool reads it, from the local history alone; a remote's address as written; a branch's head and the newest revision of it a checkout descends from, a revision resolved to its commit, the working tree's root, the common directory every worktree shares, and each worktree's own git directory | the-version-is-derived-from-history-after-the-landing, the-version-is-derived-and-claimed-before-anything-is-packed, every-record-is-readable-with-no-timber-process-running, the-policy-is-read-from-a-landed-revision, one-serving-process-answers-a-host, a-version-belongs-to-a-declared-component, a-versions-notes-are-rendered-by-the-version-rules-tool, every-act-resolves-a-name-to-a-digest-first, each-version-carries-the-path-of-what-caused-it |
//! | [`declared`] | the components, each output's build task, the version rule and the projection each output is packed by, as the policy seam answers them at the landed revision, or for a publish at the revision whose gate judged its landing | the-policy-is-read-from-a-landed-revision, a-version-belongs-to-a-declared-component |
//! | [`version`] | a version per component from the history alone, the commits it is derived from, the components a landing touched, and the claim of the version's name | the-version-is-derived-from-history-after-the-landing, the-version-is-derived-and-claimed-before-anything-is-packed, a-version-is-derived-for-one-declared-component, a-versions-notes-are-rendered-by-the-version-rules-tool, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`notes`] | a version's notes, the commits it is derived from rendered by the rule's own tool under the template the version's revision holds, the tool's own default where it holds none, and the ecosystem reserved for them; the commits a tagged version's notes were rendered from, derived again at its landed revision under the declarations its publish read | the-version-is-derived-from-history-after-the-landing, every-record-is-readable-with-no-timber-process-running, a-versions-notes-are-rendered-by-the-version-rules-tool |
//! | [`provenance`] | the claim each artifact carries: what the host observed of its build, and the landing's verdicts carried as made | timber-signs-only-what-its-own-party-observed, every-claim-names-its-revision-and-its-build |
//! | [`publish`](mod@publish) | a landed revision offered as a version per component: where the landing carries verdicts its outputs replayed from the cache entries the store holds and one it lacks refused, judged before the name is claimed, each artifact put and attested, the index last and carrying the layout line the publisher's file writes, a repeat ending where the first did, and the answer a program reads | bytes-are-written-only-under-their-own-digest, an-attestation-is-kept-only-beside-its-digest, publish-refuses-a-revision-that-has-not-landed, publish-offers-only-what-the-verdicts-name-and-moves-nothing, every-outputs-outcome-is-read-before-anything-is-offered, a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim, a-version-is-derived-for-one-declared-component, a-host-pushes-only-the-cache-entries-of-its-own-tasks, a-name-moves-only-from-the-digest-it-is-expected-at, timber-signs-only-what-its-own-party-observed, every-claim-names-its-revision-and-its-build, the-version-is-derived-and-claimed-before-anything-is-packed |
//! | [`published`] | the host's record of the versions it published, a file per version a reader opens, naming the commits each version's notes were rendered from and never their text | every-record-is-readable-with-no-timber-process-running, timber-keeps-no-credential, a-versions-notes-are-rendered-by-the-version-rules-tool |
//! | [`served`] | the one address the host's serving process answers at, the core's and moved by no setting, a repository's owner and name in its path from its landing's remote, and a served layout's address under them | an-address-a-client-records-names-no-host-and-no-owner, one-serving-process-answers-a-host |
//! | [`status`](mod@status) | every channel the policy declares at the branch's landed head, at its version or empty with the chain that put it there, read from the drive store alone, and the notes of every version the chain moved it to, rendered again from the repository's own history as a rebuild recovers them; beside which versions this host published, answered from the drive store's publishes alone, each with its notes rendered again from the repository's own history; and every installation the policy declares, of the component asked, with what it should run, its channel's head as the channels read it, what it runs, its newest counted report read from the drive store, its state and what its channel moves on, beside one that is behind the versions between with their notes rendered as the channels' are, and the four counts; the landed head, the policy and each chain read once for both parts, the bound store asked nothing, and nothing written; each part, each channel, each installation and each version's notes its own answer; and a repository's row of every channel's head and its installations' counts | a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, a-channel-moves-only-from-the-version-it-is-at, an-environment-that-waits-converges-only-by-a-promotion, every-surface-renders-the-one-cores-answer, absent-refused-and-unreadable-are-three-answers, a-read-of-what-timber-holds-reaches-no-signer-and-no-target, every-record-is-readable-with-no-timber-process-running, status-reads-what-an-environment-runs-from-its-reports, a-claim-counts-only-through-a-signer-the-policy-names, a-channel-is-its-component-and-its-name, a-versions-notes-are-rendered-by-the-version-rules-tool, every-act-resolves-a-name-to-a-digest-first, a-channels-head-is-read-from-its-chain |
//! | [`in_force`](mod@in_force) | the policy in force at the branch's landed head: what acceptance and a layout require, and every channel the policy's channels answer lists with how it moves and its policy, each part and each channel its own answer | absent-refused-and-unreadable-are-three-answers, a-read-of-what-timber-holds-reaches-no-signer-and-no-target, a-channel-is-its-component-and-its-name, every-surface-renders-the-one-cores-answer |
//! | [`record`] | the host's record rebuilt from the store and git: an entry per tag the branch landed whose name the store resolves to its component's index at that version, its notes' commits derived again at the tag's revision, every read before any write, nothing rewritten or deleted | the-version-is-derived-and-claimed-before-anything-is-packed, absent-refused-and-unreadable-are-three-answers, a-read-of-what-timber-holds-reaches-no-signer-and-no-target, every-record-is-readable-with-no-timber-process-running, a-versions-notes-are-rendered-by-the-version-rules-tool, every-act-resolves-a-name-to-a-digest-first |
//! | [`copy`](mod@copy) | a version copied from one store to another through the store seam, every attestation going with its digest, the index last and the name made from nothing, and no channel | bytes-are-written-only-under-their-own-digest, every-act-resolves-a-name-to-a-digest-first, an-attestation-is-kept-only-beside-its-digest, a-name-moves-only-from-the-digest-it-is-expected-at, every-outputs-outcome-is-read-before-anything-is-offered |
//! | [`carry`] | a move read once per publish, from the root the store is bound for and the record's last root: none bound reading nothing, a bound root marked left refused naming where it went, an empty record given the bound root, and a moved repository's history carried from the root it left to the one its store is bound for, the bound root recorded after: the root left marked with where it went first, each version the record claims copied with every claim on it, each channel's name made at its chain's head and the bound chain checked to go on from it, writing only what is missing and nothing of the cache | the-version-is-derived-and-claimed-before-anything-is-packed, every-record-is-readable-with-no-timber-process-running, a-promotion-is-appended-only-after-its-predecessor-is-the-head, a-name-moves-only-from-the-digest-it-is-expected-at, a-channels-head-is-read-from-its-chain |
//! | [`repair`] | a channel's name moved in the store to the version the chain's head promotion is about, and a race lost on it reported and repaired from the promotion chain | a-store-profile-declares-whether-its-names-take-a-condition, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`verify`](mod@verify) | which signer the policy names made each attestation on a version, and whether each counts, and the notes its index names | every-act-resolves-a-name-to-a-digest-first, a-claim-counts-only-through-a-signer-the-policy-names, the-policy-is-read-from-a-landed-revision, a-lapsed-signers-signature-is-made-and-expired, a-versions-notes-are-rendered-by-the-version-rules-tool |
//! | [`export`](mod@export) | timber-verify's, which the page runs as WebAssembly too: a drive's export checked by itself under a trusted root it is given: each store's document read in its form, its chain of events without a gap, each event's leaf the family's one form, each signed head a checkpoint of its own store signed by a given head key and held to the tree's root or by a proof to a head that holds, each event held alone by its inclusion proof, each step of timber's store held to its digests and its predecessor and told by the given signer that made it, another tool's steps not checked here, each store answered on its own and the export holding only where every check does, and nothing opened, no file, no clock and no seam but the signer seam | a-drives-export-is-verified-by-timbers-verify, verify-a-drives-export-with-timbers-open-verifier, a-bundle-is-verified-under-a-given-root-with-no-service, a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments, each-stores-log-is-proved-by-a-hash-tree, a-claim-counts-only-through-a-signer-the-policy-names, a-lapsed-signers-signature-is-made-and-expired, a-listed-signer-that-cannot-be-read-is-unreadable |
//! | [`cache`](mod@cache) | a cache entry under its build identity in the store, written by packing with no version and named from nothing, never an artifact; a checkout's cache filled from a landed revision's passing verdicts, an entry gone answered and refusing nothing | only-a-publish-makes-an-artifact-of-a-cache-entry, a-name-moves-only-from-the-digest-it-is-expected-at, publish-refuses-a-revision-that-has-not-landed |
//! | [`push`](mod@push) | the step after a landing: the cache entry of each build identity a landed revision's passing verdicts name that the checkout it runs in left with a pass, written with the files that run left, and every other answered absent naming the checkout; and the push before a landing: the cache entry of each build identity a checkout's run left with a pass, asking no landing; and the push of a folder: each file a run hands over, written under its build identity and digest, and read back; each offering nothing and keeping nothing | a-run-ends-with-the-push-of-its-cache-entries, only-a-publish-makes-an-artifact-of-a-cache-entry, a-host-pushes-only-the-cache-entries-of-its-own-tasks, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`qualify`](mod@qualify) | a version compared with the checks that a channel requires of it, the one named or the newest the channel can take, and the landing asked in one ask for each one missing, never for one that failed; nothing signed, recorded or stored | timber-asks-for-the-checks-that-a-channel-requires-of-a-version, absent-refused-and-unreadable-are-three-answers, an-apply-runs-wherever-the-operator-binds-it |
//! | [`prune`](mod@prune) | a repository's cache entries removed once the keeping time the policy gives at a landed revision has passed since their push, an entry with no push moment removed, an entry a branch's newest landing names kept however old, the store asked nothing where the newest landings cannot be read, each entry answered on its own, the landing, the policy and the store's two cache operations asked alone, nothing removed but cache entries and nothing kept | publish-refuses-a-revision-that-has-not-landed, each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store, the-version-is-derived-and-claimed-before-anything-is-packed, a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, prune-removes-each-cache-entry-once-its-keeping-time-has-passed, the-policy-is-read-from-a-landed-revision, the-core-starts-nothing-after-an-offer-or-a-landing |
//! | [`moved`](mod@moved) | the carry after a move of the store: the first publish whose store is another than the drive's newest record names puts into the bound store each cache entry a passing verdict of a branch's newest landing names, read from the store left, before any component is derived; an entry the bound store holds answered held already with the store left unread, one neither store holds not held, an entry its bytes and then its name made from nothing, and any other answer the publish's, so the next publish carries again | each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store, a-change-of-registry-takes-effect-at-the-next-publish, a-name-moves-only-from-the-digest-it-is-expected-at, bytes-are-written-only-under-their-own-digest |
//! | [`named`](mod@named) | the cache entries each branch's newest landing names: the build identity of each passing verdict of the newest revision the landing landed on each branch it lands on and the repository holds, and the digest of each file such a verdict names, a failing verdict and an older landing's naming nothing, the first answer that is not one the whole answer | each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store, prune-removes-each-cache-entry-once-its-keeping-time-has-passed |
//! | [`render`](mod@render) | a consumer layout: each version a checkout's lockfile pins, found by its ecosystem, name and version through the version's index, a name the store does not hold absent, judged under the consumer's layout line, else its publisher's through a signer the host trusts, else the given, rendered at `.timber/layouts/<ecosystem>/` holding only what the policy admits, every read before any write, a layout that cannot be refreshed answered from the host's record of it under the checkout's own git directory; a checkout synced, its cache filled and then each layout its lockfiles pin | a-claim-counts-only-through-a-signer-the-policy-names, a-layout-holds-only-versions-its-policy-satisfies, an-address-a-client-records-names-no-host-and-no-owner, absent-refused-and-unreadable-are-three-answers, every-record-is-readable-with-no-timber-process-running, a-lapsed-signers-signature-is-made-and-expired, a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim, the-host-binds-its-seams-in-one-file, an-artifacts-name-points-at-its-versions-index, every-act-resolves-a-name-to-a-digest-first, the-policy-is-read-from-a-landed-revision |
//! | [`cause`] | what caused a version and the way each cause came: the component's last version, the nearest published one on the landed branch's own line; the causes of each version a bump took, back to the one its pin left, each index read once for a publish in the store the commit names; and one pure function that merges the paths, adds the component's mark, keeps a private repository's mark out of a public version and names no cause where it is not sure | each-version-carries-the-path-of-what-caused-it |
//! | [`check`](mod@check) | the one check of a move, which the policy's move, a person's move and each apply call: a version, by its name resolved first or by the index a chain or reports moved to, its tag's revision landed, judged artifact by artifact against the claims each version requires and then the channel's own at the branch's landed head, each artifact's making told once from its counted provenance, an expired signer's claim counting only where a move counted it, nothing written and no acceptance signed | a-channel-move-is-signed-by-whoever-makes-it, a-claim-counts-only-through-a-signer-the-policy-names, a-version-with-one-refused-artifact-is-refused-whole, the-policy-is-read-from-a-landed-revision, every-act-resolves-a-name-to-a-digest-first, a-versions-notes-are-rendered-by-the-version-rules-tool, a-lapsed-signers-signature-is-made-and-expired, timber-signs-under-the-public-catalogue-of-claim-kinds |
//! | [`checks`] | how each check a channel requires of a version stands: the signed results the landing recorded at the version's own revision, asked once and only where a check is required, each told by the signer seam, a failure that counts standing beside any pass, an expired signer's pass meeting none and a pass the channel's move counted counting still, and results answered as last fetched proving no absence to an act | timber-asks-for-the-checks-that-a-channel-requires-of-a-version, a-claim-counts-only-through-a-signer-the-policy-names, a-lapsed-signers-signature-is-made-and-expired, absent-refused-and-unreadable-are-three-answers |
//! | [`release`] | `timber publish` with no revision: the branch's newest landing published, refused where the landing answers it as last fetched, then the policy's move on each version that the publish answered and on the reports and the requirements of each component, each an act of its own at its own moment; a start again at one commit makes a move that failed and undoes none that a person made | a-publish-names-what-runs-it-as-an-apply-does, mains-ci-job-runs-timber-follow-after-its-publish, publish-offers-only-what-the-verdicts-name-and-moves-nothing, the-core-starts-nothing-after-an-offer-or-a-landing |
//! | [`follow`](mod@follow) | the policy's move on a publish, which a host that signs as one of a channel's promoters runs as a step of its own: each auto channel of the version's component that the policy's channels answer lists coming after no installation, one bound to none for a release or where it takes prereleases, and one bound to another after the channel it is bound to and only where that channel's chain held the version, left unanswered otherwise, moved to the index the version's name resolved to by the one move every move makes, judged by the one check, signed by the host's signer as one of the channel's promoters naming `ci` and the publish as its cause, the promotion appended to its chain before the name moves, each channel answered and its refusal recorded on its own | a-channel-move-is-signed-by-whoever-makes-it, every-tools-policy-spells-a-gate-with-require-policy-and-approvers, publish-offers-only-what-the-verdicts-name-and-moves-nothing, a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause, a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, a-channel-moves-only-from-the-version-it-is-at, a-promotion-is-appended-only-after-its-predecessor-is-the-head, the-policy-is-read-from-a-landed-revision, a-channel-is-its-component-and-its-name, every-act-resolves-a-name-to-a-digest-first, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`counted`] | each channel's counted policy at the landed head: from the repository's first policy, the first on the head's first-parent line that lets a member claim a promotion, moved on by each signed policy the drive store holds that a member among the counted approvers made over a later landed revision the head reaches, in the order recorded; a channel a policy does not declare taking its members as approvers; the head's change of a channel's approvers waiting, with the statement to sign, until a counted approver signs it | a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it, a-channels-line-narrows-who-asks-and-never-widens-who-signs, the-policy-is-read-from-a-landed-revision |
//! | [`promotion`](mod@promotion) | a channel the policy lists for its component moved by a promotion the host's signer makes, where the channel's policy names it a promoter, judged under the channel's policy and its binding, held in the promotion chain before the store is written and undone by a promotion back; the store rewritten from the promotion chain; and a channel read from its chain alone | a-claim-counts-only-through-a-signer-the-policy-names, offering-is-never-trusting, a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, a-channel-moves-only-from-the-version-it-is-at, a-channel-is-its-component-and-its-name, absent-refused-and-unreadable-are-three-answers, a-promotion-is-appended-only-after-its-predecessor-is-the-head, a-store-profile-declares-whether-its-names-take-a-condition, every-act-resolves-a-name-to-a-digest-first, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`after`](mod@after) | an installation's newest report: the reports of it the drive store holds, read apart from counting them, and counted through the signers the policy lets claim a report, the one whose apply came last told first and none older than the first that counts; absent where none counts, saying so where the policy lets no signer report, and unreadable naming the chain, the index or the report that could not be read or told; and each channel an `after` makes that comes after an installation, answered on its own: held naming each installation's newest report where they name two indexes or one cannot be found, refused naming the host's signer and the promoters where the host is none of them, and otherwise moved to the one index by the move a promotion makes, as the gate's own act | offering-is-never-trusting, a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, a-channel-is-its-component-and-its-name, a-channel-moves-only-from-the-version-it-is-at, an-environment-that-waits-converges-only-by-a-promotion, absent-refused-and-unreadable-are-three-answers, status-reads-what-an-environment-runs-from-its-reports, a-claim-counts-only-through-a-signer-the-policy-names, the-asker-of-a-promotion-is-a-signer-the-gate-verified, a-promotion-is-appended-only-after-its-predecessor-is-the-head, a-listed-signer-that-cannot-be-read-is-unreadable, a-channels-head-is-read-from-its-chain, the-core-starts-nothing-after-an-offer-or-a-landing |
//! | [`soak`](mod@soak) | the one reading of a soak, which every check asks: as of a moment, an installation's counted reports made by then, its failed applies the target gave and the moves back of the channel it follows, and the first counted report after the last of these naming the version or a later one, timed by the time its target says it converged; holding once the soak time has run since, met by that report, wanting with the time run or none, and unreadable naming a report whose time does not parse, or naming the drive store where the policy's move reads its reports as last read | a-soak-counts-the-versions-after-it, a-soak-names-an-installation-and-a-duration-in-timber-and-weir, a-claim-counts-only-through-a-signer-the-policy-names, nothing-acts-on-a-chain-read-as-last-read |
//! | [`apply`](mod@apply) | one installation the policy declares at the branch's landed head converged on its channel's head, read from the drive store's chain: the target bound for its profile handed that head as desired, nothing applied where it runs it already, and the head's move checked before the target is asked anything, its signer for its kind, where it moves from and the claims its version carries, then the version handed to the target, verified; its report after, and what it ran before, each its own answer; once the report names the index applied, a report claim the host signs attached beside it, made again where the installation's newest report names another index or none and never twice; no name moved and nothing else written | timber-signs-only-what-its-own-party-observed, a-channel-moves-only-from-the-version-it-is-at, a-reconciler-verifies-before-every-apply, the-host-binds-its-seams-in-one-file, every-act-resolves-a-name-to-a-digest-first, every-claim-names-its-revision-and-its-build, absent-refused-and-unreadable-are-three-answers, an-attestation-is-kept-only-beside-its-digest, a-channels-head-is-read-from-its-chain |
//! | [`actions`](mod@actions) | the installations of a policy that a CI service runs, by component and then name, each with what runs it and the credentials its target names, parted into the keys its place holds and those that what runs it gives; no text of a workflow, which the service's profile writes; nothing written | the-core-names-no-outside-system, timber-gets-each-credential-through-secretspec, timber-keeps-no-credential |
//! | [`place`](mod@place) | an installation's place: the name that joins its component's and its own, the address of its keys filled with it, and the refusal of two installations whose joined names are one | a-repository-names-once-where-its-deploys-keys-are, timbers-setup-makes-each-installations-github-environment | <!-- boom: allow environment -->
//! | [`setup`](mod@setup) | what `timber init` sets up at the branch's landed head: where the keys are, and each installation with what runs its deploy, the address of its place, its keys and the credentials that are the job's own token, a target's failure its installation's own answer; nothing written | timbers-setup-makes-each-installations-github-environment, the-policy-is-read-from-a-landed-revision, every-surface-renders-the-one-cores-answer | <!-- boom: allow environment -->
//! | [`machines`](mod@machines) | the listings of one machine's standing keys, read from the host's copy of the pinned trust domain's ledger, replayed from its first entry, in the place of a signer of every machine of that domain, for a count of a report of that machine's instance; none for a revoked key, a key whose entry counts for nothing, an owner's key or another machine's; unreadable naming the signer, the root and the domain where the host's copy cannot be read, holds no entry or is another domain's | a-policy-signer-names-every-machine-of-its-domain-for-reports, a-key-event-counts-only-with-its-domains-proof, only-an-owner-adds-or-revokes-a-machines-key, a-listed-signer-that-cannot-be-read-is-unreadable, who-signed-is-read-from-the-key |
//! | [`domain`](mod@domain) | the host's local trust domain, read from its ledger's entries from the first, each counted only with the domain's proof, its digest the leaf of its first entry, and a signed entry held to the same rules before its append; and `timber init`, which makes the domain or answers it, every refusal of the owner's keys before any key signs, and registers this computer's own key right after the owner's, each owner key asked to sign through weir-sign's signer, each signed entry checked and appended after the head it read | a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign, a-key-event-counts-only-with-its-domains-proof, a-trust-domain-keeps-two-keys-that-sign-as-an-owner, no-one-adds-a-key-for-another-person, each-principals-key-events-form-their-own-chain, a-policy-pins-its-trust-domain-by-its-first-entry |
//! | [`given`](mod@given) | the head of another tool's store on this computer, signed by timber with the host's own standing machine key and written into the host's own ledger once its form and its events since the ledger's newest head of that store are checked; a head that the ledger holds is not written again, and one not taken says why and which head is the newest | a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself, each-store-writes-its-signed-head-into-the-ledger, timber-signs-only-what-its-own-party-observed |
//! | [`heads`](mod@heads) | a store's head written into the host's trust domain's ledger after each write to timber's store for a drive: its tree's size and root, a C2SP checkpoint of its origin signed by the host's machine key, the host named by that key, appended after the head read and read again where the ledger moved; nothing where no domain is or the ledger holds the head, and a warning naming why where none is written | each-store-writes-its-signed-head-into-the-ledger, only-an-owner-adds-or-revokes-a-machines-key, a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen |
//!
//! Every read and the claim take a [`Landed`], which only the landing
//! seam's yes makes, and answer a `SeamResult`: absent, refused and unreadable
//! kept apart, with the source's own words
//! (absent-refused-and-unreadable-are-three-answers). Deriving and claiming
//! ask nothing of the build seam, so no build learns its version
//! (the-version-is-derived-from-history-after-the-landing). Publish never
//! accepts, promotes, moves a channel or reaches a target
//! (publish-offers-only-what-the-verdicts-name-and-moves-nothing); status
//! asks the landing, the policy, the drive store and the history, and the store
//! only to fetch a chain or an installation's reports into the host's copy,
//! and writes nothing but that copy, and the policy in force asks the
//! landing and the policy alone and, as verify does, writes nothing
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target); apply
//! hands a target a version only once its claims are judged, moves no name,
//! and writes only the report claim it signs beside the index applied
//! (a-reconciler-verifies-before-every-apply,
//! a-channel-moves-only-from-the-version-it-is-at,
//! an-attestation-is-kept-only-beside-its-digest). Every surface renders an
//! answer through [`answer_json`]'s one form
//! (every-surface-renders-the-one-cores-answer).

pub mod actions;
pub mod after;
pub mod apply;
pub mod attached;
pub mod cache;
pub mod carry;
pub mod cause;
pub mod check;
pub mod copy;
pub mod counted;
pub mod declared;
pub mod domain;
pub mod follow;
pub mod given;
pub mod governed;
pub mod heads;
pub mod history;
pub mod in_force;
pub mod issues;
pub mod machines;
pub mod moved;
pub mod moves;
pub mod named;
pub mod names;
pub mod notes;
mod output_settings;
pub mod place;
pub mod previews;
pub mod promotion;
mod proof;
pub mod prune;
pub mod publish;
pub mod publisher;
pub mod push;
pub mod qualify;
pub mod reading;
pub mod record;
pub mod refused;
pub mod release;
pub mod render;
pub mod repair;
mod results;
pub mod runs;
pub mod served;
pub mod setup;
pub mod shared;
pub mod shown;
pub mod standing;
pub mod status;
pub mod stored;
mod telling;
pub mod verify;
pub mod version;
pub mod versions;
pub mod waiting;

pub use actions::*;
pub use after::*;
pub use apply::*;
pub use cache::*;
pub use cause::{last_version, Brought, Last, Takers, Unsaid, Visibility};
pub use copy::*;
pub use counted::{Counted, Waits};
pub use declared::*;
pub use export::{verify_export, ExportDocument, ExportVerified, HeadKey, StoreVerified};
pub use follow::{follow_publish, follow_publish_at, following, FollowPublish, PublishFollowed};
pub use governed::{default_decides, takes_a_bolts_version, Governed};
pub use history::*;
pub use in_force::*;
pub use moved::{Moved, MovedEntry};
pub use named::*;
pub use place::{address_of, joined_name};
pub use previews::{previews, PreviewOf, Previews};
pub use promotion::*;
pub use prune::*;
pub use publish::*;
pub use publisher::Publisher;
pub use push::*;
pub use qualify::*;
pub use reading::{
    reading, AskedFor, FoundTarget, ReadFor, ReadInstallation, Reading, Stated, Targets,
};
pub use record::*;
pub use refused::*;
pub use render::*;
pub use repair::*;
pub use served::*;
pub use setup::*;
pub use shared::*;
pub use shown::{ApplyShown, BuiltBy, ChangedLine, PolicyShown, RunsBefore, Yes};
pub use standing::Stands;
pub use status::*;
pub use verify::*;
pub use version::*;
pub use waiting::{NotBuilt, Unversioned, Waiting};

// The one JSON form of an answer, and the profile that an answer the core
// makes names, are the seams', which timber-verify writes too; the core
// names them where it always has.
pub use timber_seams::{answer_json, BOUND};

/// An error that an answer names beside its value, in the one form of an
/// error (every-tool-prints-an-error-in-one-json-form).
pub(crate) fn one_error<S: serde::Serializer>(
    not: &timber_seams::SeamError,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serde::Serialize::serialize(&answer_json(&Err::<(), _>(not.clone())), serializer)
}

/// [`one_error`] of an error that may be none, which is null.
pub(crate) fn an_error<S: serde::Serializer>(
    not: &Option<timber_seams::SeamError>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match not {
        Some(not) => one_error(not, serializer),
        None => serializer.serialize_none(),
    }
}

// The check of a drive's export is timber-verify's, which the page runs as
// WebAssembly too; the core names it where it always has, so every surface
// asks the core.
pub use timber_verify::entries::{Names, SignerEntries, Vouchers};
pub use timber_verify::export;

// The one judgment of a move and what it stands on are timber-verify's
// too, which a follower's check runs over signed records; the core names
// each where it always has.
pub use timber_verify::checks;
pub use timber_verify::landed::{
    self, also, as_of, channels_at, policy_at, policy_channels_at, At, Judging, Landed,
};
pub use timber_verify::provenance::{self, *};
pub use timber_verify::reports::*;
pub use timber_verify::run;
pub use timber_verify::soak::{self, Soak, Soaking};
pub use timber_verify::told::*;

// A layout and a move each judge a version under a policy; the root
// names the layout's, and every move's is `check::judge`.
pub use render::judge;

// The root's `render` is a consumer layout's; a version's notes are
// rendered by `notes::render`.
pub use notes::{noted_of, Noted, NOTES};
