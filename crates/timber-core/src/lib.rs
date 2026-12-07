//! The core: what timber does with its seams, and what holds of timber
//! whichever profile each seam binds. Code here names no registry, task
//! runner, merge queue, key service, package manager, deploy target or
//! forge (the-core-names-no-outside-system); it reaches each through the
//! one trait of `timber_seams`, and the repository's history through git.
//!
//! | module | what it keeps | claims |
//! |---|---|---|
//! | [`landed`] | a revision is read only once the landing seam says its branch landed it, and the policy for an audience only at such a revision | publish-refuses-a-revision-that-has-not-landed, the-policy-is-read-from-a-landed-revision |
//! | [`history`] | the files, commits and tags of a landed revision, from the local history and the shared one; the record of the roots the repository published under, read from the shared history into a copy that only moves forward and written without force; a commit's message, and the commit as the rule's tool reads it, from the local history alone; a remote's address as written; a branch's head and the newest revision of it a checkout descends from, a revision resolved to its commit, the working tree's root, the common directory every worktree shares, and each worktree's own git directory | the-version-is-derived-from-history-after-the-landing, the-version-is-derived-and-claimed-before-anything-is-packed, every-record-is-readable-with-no-timber-process-running, the-policy-is-read-from-a-landed-revision, one-serving-process-answers-a-host, a-version-belongs-to-a-declared-component, a-versions-notes-are-rendered-by-the-version-rules-tool, every-act-resolves-a-name-to-a-digest-first |
//! | [`declared`] | the components, each output's build task, the version rule and the projection each output is packed by, as the policy seam answers them at the landed revision | the-policy-is-read-from-a-landed-revision, a-version-belongs-to-a-declared-component |
//! | [`version`] | a version per component from the history alone, the commits it is derived from, the components a landing touched, and the claim of the version's name | the-version-is-derived-from-history-after-the-landing, the-version-is-derived-and-claimed-before-anything-is-packed, a-version-is-derived-for-one-declared-component, a-versions-notes-are-rendered-by-the-version-rules-tool, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`notes`] | a version's notes, the commits it is derived from rendered by the rule's own tool under the template the version's revision holds, the tool's own default where it holds none, and the ecosystem reserved for them; the commits a tagged version's notes were rendered from, derived again at its landed revision | the-version-is-derived-from-history-after-the-landing, every-record-is-readable-with-no-timber-process-running, a-versions-notes-are-rendered-by-the-version-rules-tool |
//! | [`provenance`] | the claim each artifact carries: what the host observed of its build, and the landing's verdicts carried as made | timber-signs-only-what-its-own-party-observed, every-claim-names-its-revision-and-its-build |
//! | [`publish`](mod@publish) | a landed revision offered as a version per component: where the landing carries verdicts its outputs replayed from the cache entries the store holds and one it lacks refused, judged before the name is claimed, each artifact put and attested, the index last and carrying the layout line the publisher's file writes, a repeat ending where the first did, and the answer a program reads | bytes-are-written-only-under-their-own-digest, an-attestation-is-kept-only-beside-its-digest, publish-refuses-a-revision-that-has-not-landed, publish-offers-only-what-the-verdicts-name-and-moves-nothing, every-outputs-outcome-is-read-before-anything-is-offered, a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim, a-version-is-derived-for-one-declared-component, a-host-pushes-only-the-cache-entries-of-its-own-tasks, a-name-moves-only-from-the-digest-it-is-expected-at, timber-signs-only-what-its-own-party-observed, every-claim-names-its-revision-and-its-build, the-version-is-derived-and-claimed-before-anything-is-packed |
//! | [`published`] | the host's record of the versions it published, a file per version a reader opens, naming the commits each version's notes were rendered from and never their text | every-record-is-readable-with-no-timber-process-running, timber-keeps-no-credential, a-versions-notes-are-rendered-by-the-version-rules-tool |
//! | [`served`] | the one address the host's serving process answers at, the core's and moved by no setting, a repository's owner and name in its path from its landing's remote, and a served layout's address under them | an-address-a-client-records-names-no-host-and-no-owner, one-serving-process-answers-a-host |
//! | [`status`](mod@status) | every channel the policy declares at the branch's landed head, at its version or empty with the chain that put it there, read from the ledger alone, and the notes of every version the chain moved it to, rendered again from the repository's own history as a rebuild recovers them; beside which versions this host published, answered from the record alone, each with its notes rendered again from the repository's own history; and every environment the policy declares, of the component asked, with what it should run, its channel's head as the channels read it, what it runs, its newest counted report read through the host's copy of its reports, its state and what its channel moves on, beside one that is behind the versions between with their notes rendered as the channels' are, and the four counts; the landed head, the policy and each chain read once for both parts, the store reached only to fetch a chain or the reports into the host's copy, and nothing written but that copy; each part, each channel, each environment and each version's notes its own answer; and a repository's row of every channel's head and its environments' counts | a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, a-channel-moves-only-from-the-version-it-is-at, an-environment-that-waits-converges-only-by-a-promotion, every-surface-renders-the-one-cores-answer, absent-refused-and-unreadable-are-three-answers, a-read-of-what-timber-holds-reaches-no-signer-and-no-target, every-record-is-readable-with-no-timber-process-running, status-reads-what-an-environment-runs-from-its-reports, a-claim-counts-only-through-a-signer-the-policy-names, a-channel-is-its-component-and-its-name, a-versions-notes-are-rendered-by-the-version-rules-tool, every-act-resolves-a-name-to-a-digest-first, a-channels-head-is-read-from-its-chain |
//! | [`reports`](mod@reports) | the host's copy of each environment's reports as status last fetched them: the claims of each index its channel's chain moved to asked of the store once per status, the environment's report claims kept with their indexes and uncounted once every index is read, written beside and renamed, and answered from the copy saying when where the store does not answer; unreadable naming the reports where there is no copy, the index the store holds none of, and the file that cannot be read or written | absent-refused-and-unreadable-are-three-answers, a-read-of-what-timber-holds-reaches-no-signer-and-no-target, every-record-is-readable-with-no-timber-process-running, status-reads-what-an-environment-runs-from-its-reports, an-attestation-is-kept-only-beside-its-digest |
//! | [`in_force`](mod@in_force) | the policy in force at the branch's landed head: what acceptance and a layout require, and every channel the policy's channels answer lists with how it moves and its policy, each part and each channel its own answer | absent-refused-and-unreadable-are-three-answers, a-read-of-what-timber-holds-reaches-no-signer-and-no-target, a-channel-is-its-component-and-its-name, every-surface-renders-the-one-cores-answer |
//! | [`record`] | the host's record rebuilt from the store and git: an entry per tag the branch landed whose name the store resolves to its component's index at that version, its notes' commits derived again at the tag's revision, every read before any write, nothing rewritten or deleted | the-version-is-derived-and-claimed-before-anything-is-packed, absent-refused-and-unreadable-are-three-answers, a-read-of-what-timber-holds-reaches-no-signer-and-no-target, every-record-is-readable-with-no-timber-process-running, a-versions-notes-are-rendered-by-the-version-rules-tool, every-act-resolves-a-name-to-a-digest-first |
//! | [`copy`](mod@copy) | a version copied from one store to another through the store seam, every attestation going with its digest, the index last and the name made from nothing, and no channel | bytes-are-written-only-under-their-own-digest, every-act-resolves-a-name-to-a-digest-first, an-attestation-is-kept-only-beside-its-digest, a-name-moves-only-from-the-digest-it-is-expected-at, every-outputs-outcome-is-read-before-anything-is-offered |
//! | [`carry`] | a move read once per publish, from the root the store is bound for and the record's last root: none bound reading nothing, a bound root marked left refused naming where it went, an empty record given the bound root, and a moved repository's history carried from the root it left to the one its store is bound for, the bound root recorded after: the root left marked with where it went first, each version the record claims copied with every claim on it, each channel's name made at its chain's head and the bound chain checked to go on from it, writing only what is missing and nothing of the cache | the-version-is-derived-and-claimed-before-anything-is-packed, every-record-is-readable-with-no-timber-process-running, a-promotion-is-appended-only-after-its-predecessor-is-the-head, a-name-moves-only-from-the-digest-it-is-expected-at, a-channels-head-is-read-from-its-chain |
//! | [`repair`] | a channel's name moved in the store to the version the ledger's head promotion is about, and a race lost on it reported and repaired from the ledger | a-store-profile-declares-whether-its-names-take-a-condition, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`verify`](mod@verify) | which signer the policy names made each attestation on a version, and whether each counts, and the notes its index names | every-act-resolves-a-name-to-a-digest-first, a-claim-counts-only-through-a-signer-the-policy-names, the-policy-is-read-from-a-landed-revision, a-lapsed-signers-signature-is-made-and-expired, a-versions-notes-are-rendered-by-the-version-rules-tool |
//! | [`cache`](mod@cache) | a cache entry under its build identity in the store, written by packing with no version and named from nothing, never an artifact; a checkout's cache filled from a landed revision's passing verdicts, an entry gone answered and refusing nothing | only-a-publish-makes-an-artifact-of-a-cache-entry, a-name-moves-only-from-the-digest-it-is-expected-at, publish-refuses-a-revision-that-has-not-landed |
//! | [`push`](mod@push) | the step after a landing: the cache entry of each build identity a landed revision's passing verdicts name that the checkout it runs in left with a pass, written with the files that run left, and every other answered absent naming the checkout; and the push before a landing: the cache entry of each build identity a checkout's run left with a pass, asking no landing; each offering nothing and keeping nothing | only-a-publish-makes-an-artifact-of-a-cache-entry, a-host-pushes-only-the-cache-entries-of-its-own-tasks, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`prune`](mod@prune) | a repository's cache entries removed once the keeping time the policy gives at a landed revision has passed since their push, an entry with no push moment removed, each entry answered on its own, the landing, the policy and the store's two cache operations asked alone, nothing removed but cache entries and nothing kept | publish-refuses-a-revision-that-has-not-landed, the-version-is-derived-and-claimed-before-anything-is-packed, a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, prune-removes-each-cache-entry-once-its-keeping-time-has-passed, the-policy-is-read-from-a-landed-revision, the-core-starts-nothing-after-an-offer-or-a-landing |
//! | [`render`](mod@render) | a consumer layout: each version a checkout's lockfile pins, found by its ecosystem, name and version through the version's index, a name the store does not hold absent, judged under the consumer's layout line, else its publisher's through a signer the host trusts, else the given, rendered at `.timber/layouts/<ecosystem>/` holding only what the policy admits, every read before any write, a layout that cannot be refreshed answered from the host's record of it under the checkout's own git directory; a checkout synced, its cache filled and then each layout its lockfiles pin | a-claim-counts-only-through-a-signer-the-policy-names, a-layout-holds-only-versions-its-policy-satisfies, an-address-a-client-records-names-no-host-and-no-owner, absent-refused-and-unreadable-are-three-answers, every-record-is-readable-with-no-timber-process-running, a-lapsed-signers-signature-is-made-and-expired, a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim, the-host-binds-its-seams-in-one-file, an-artifacts-name-points-at-its-versions-index, every-act-resolves-a-name-to-a-digest-first, the-policy-is-read-from-a-landed-revision |
//! | [`gate`](mod@gate) | an offered version judged under the policy for acceptance at the governed branch's landed head: accepted whole with one claim of the gate's own on its index, no byte changed, or refused whole naming the artifact and the claim found wanting; the gate never accepting what it offered but on the one host; and each channel of the component that the policy's channels answer says follows each publish promoted by the gate, where the channel's policy names it a promoter, the ledger appended before the name moves | a-claim-counts-only-through-a-signer-the-policy-names, every-claim-names-its-revision-and-its-build, only-the-gate-accepts-or-promotes, offering-is-never-trusting, a-version-with-one-refused-artifact-is-refused-whole, a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, a-channel-moves-only-from-the-version-it-is-at, a-promotion-is-appended-only-after-its-predecessor-is-the-head, the-policy-is-read-from-a-landed-revision, a-channel-is-its-component-and-its-name, every-act-resolves-a-name-to-a-digest-first, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`ledger`] | a channel the policy lists for its component moved by a promotion the host's signer makes, where the channel's policy names it a promoter, judged under the channel's policy and its binding, held by the ledger before the store is written and undone by a promotion back; the store rewritten from the ledger; and a channel read from the ledger alone | a-claim-counts-only-through-a-signer-the-policy-names, offering-is-never-trusting, a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, a-channel-moves-only-from-the-version-it-is-at, a-channel-is-its-component-and-its-name, absent-refused-and-unreadable-are-three-answers, a-promotion-is-appended-only-after-its-predecessor-is-the-head, a-store-profile-declares-whether-its-names-take-a-condition, every-act-resolves-a-name-to-a-digest-first, a-name-moves-only-from-the-digest-it-is-expected-at |
//! | [`after`](mod@after) | an environment's newest report: the reports of it attached to each index its channel's chain moved to, read apart from counting them, and counted through the signers the policy lets claim a report, the one whose apply came last told first and none older than the first that counts; absent where none counts, saying so where the policy lets no signer report, and unreadable naming the chain, the index or the report that could not be read or told; and each channel an `after` makes that comes after an environment, answered on its own: held naming each environment's newest report where they name two indexes or one cannot be found, refused naming the host's signer and the promoters where the host is none of them, and otherwise moved to the one index by the move a promotion makes, as the gate's own act | offering-is-never-trusting, a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved, a-channel-is-its-component-and-its-name, a-channel-moves-only-from-the-version-it-is-at, an-environment-that-waits-converges-only-by-a-promotion, absent-refused-and-unreadable-are-three-answers, status-reads-what-an-environment-runs-from-its-reports, a-claim-counts-only-through-a-signer-the-policy-names, the-asker-of-a-promotion-is-a-signer-the-gate-verified, a-promotion-is-appended-only-after-its-predecessor-is-the-head, a-listed-signer-that-cannot-be-read-is-unreadable, a-channels-head-is-read-from-its-chain, the-core-starts-nothing-after-an-offer-or-a-landing |
//! | [`apply`](mod@apply) | one environment the policy declares at the branch's landed head converged on its channel's head, read from the ledger's chain: the target bound for its profile handed that head as desired, nothing applied where it runs it already, and the claims the channel's policy requires judged of the head's index before the target is handed the version, verified; its report after, and what it ran before, each its own answer; once the report names the index applied, a report claim the host signs attached beside it, made again where the environment's newest report names another index or none and never twice; no name moved and nothing else written | timber-signs-only-what-its-own-party-observed, a-channel-moves-only-from-the-version-it-is-at, a-reconciler-verifies-before-every-apply, the-host-binds-its-seams-in-one-file, every-act-resolves-a-name-to-a-digest-first, every-claim-names-its-revision-and-its-build, absent-refused-and-unreadable-are-three-answers, an-attestation-is-kept-only-beside-its-digest, a-channels-head-is-read-from-its-chain |
//!
//! Every read and the claim take a [`Landed`], which only the landing
//! seam's yes makes, and answer a `SeamResult`: absent, refused and unreadable
//! kept apart, with the source's own words
//! (absent-refused-and-unreadable-are-three-answers). Deriving and claiming
//! ask nothing of the build seam, so no build learns its version
//! (the-version-is-derived-from-history-after-the-landing). Publish never
//! accepts, promotes, moves a channel or reaches a target
//! (publish-offers-only-what-the-verdicts-name-and-moves-nothing); status
//! asks the landing, the policy, the ledger and the history, and the store
//! only to fetch a chain or an environment's reports into the host's copy,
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

pub mod after;
pub mod apply;
pub mod cache;
pub mod carry;
pub mod copy;
pub mod declared;
pub mod gate;
pub mod history;
pub mod in_force;
pub mod landed;
pub mod ledger;
pub mod notes;
pub mod provenance;
pub mod prune;
pub mod publish;
pub mod published;
pub mod push;
pub mod record;
pub mod refused;
pub mod render;
pub mod repair;
pub mod reports;
pub mod served;
pub mod shared;
pub mod status;
pub mod verify;
pub mod version;

pub use after::*;
pub use apply::*;
pub use cache::*;
pub use copy::*;
pub use declared::*;
pub use gate::*;
pub use history::*;
pub use in_force::*;
pub use landed::*;
pub use ledger::*;
pub use provenance::*;
pub use prune::*;
pub use publish::*;
pub use published::*;
pub use push::*;
pub use record::*;
pub use refused::*;
pub use render::*;
pub use repair::*;
pub use reports::*;
pub use served::*;
pub use shared::*;
pub use status::*;
pub use verify::*;
pub use version::*;

// The record and the cache each answer a write with a `Written`; the
// root names the record's, and the cache's is `cache::Written`. The
// record of published versions and a layout left as it was are each a
// `Kept`; the root names the record's, and the layout's is
// `render::Kept`.
pub use published::{Kept, Written};

// A layout and a promotion each judge a version under a policy; the root
// names the layout's, and a promotion's is `ledger::judge`.
pub use render::judge;

// A channel's name in the store follows its chain, and a channel an
// `after` makes follows its environments' reports; the root names the
// store's, and the gate's move on reports is `after::follow`.
pub use repair::follow;

// The root's `render` is a consumer layout's; a version's notes are
// rendered by `notes::render`.
pub use notes::NOTES;
