//! The policy file, `.config/timber.toml`, read from its text at a revision
//! and from each root file that it names, apart from git: the binary's
//! policy file profile gives it both from the tree of the revision asked
//! (the-policy-is-read-from-a-landed-revision), or from a checkout's
//! working tree for what the policy declares for timber's workflow and for
//! `timber check`, and the check of a followed
//! channel's moves gives it both as bytes held to the digests that a signed
//! policy record names. It reads its own tables;
//! the repository's declarations, `outputs`, `[version]`, `[projections]`,
//! each `[[component]]` and each `[build.outputs.<output>]`'s `task`, which
//! it alone reads and answers the core
//! (a-version-belongs-to-a-declared-component;
//! `the-policy-seam-answers-the-repositorys-declarations`, the module
//! [`declarations`]); and of each installation its `channel`, `policy`,
//! `after`, `approvers`, the one key of its `target`, the adapter,
//! carrying that key's table to the target as written, with the
//! repository's definition of that adapter, its `[adapters.<name>]`, as
//! written, its keys judged and its values not
//! (timber-meets-each-system-through-an-adapter), `runs`, what runs
//! its apply (an-apply-runs-wherever-the-operator-binds-it), `setup`,
//! the setup of its job where its apply runs in CI
//! (an-installation-applied-in-ci-names-its-setup),
//! `address`, the one https URL where it answers
//! (an-installations-address-is-declared-in-its-policy), and `require`
//! and `soak_time`, what the channel it makes requires
//! (a-canary-waits-for-the-first-installations-smoke-check-and-soak); and of
//! each `[integrations.<name>]` the installations that its releases are, and
//! the deploys that its tool is told of, the module [`integrations`]
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys). Every key
//! of every table is held to the keys that timber knows ([`keys`]): the
//! policy in force ([`Parsed::new`]) is unreadable for a key that it does
//! not know, and an older revision's ([`Parsed::older`]) reads without it
//! and answers it
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
//! The file is parsed once at a revision, and
//! that one parse serves every operation, what a member's signature over
//! the policy is about among them: the SHA-256 of the file's bytes and of
//! each root file's, with the members that may claim a promotion
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it):
//!
//! ```toml
//! [[component]]
//! name = "web"
//! outputs = ["site"]
//! paths = ["site/**"]
//! prefix = "web-v"
//!
//! [[component]]
//! name = "cli"
//! outputs = ["cli"]
//! paths = ["crates/**"]
//! prefix = "cli-v"
//!
//! [signers.main]                  # main's CI job's key
//! ssh = "ssh-ed25519 MMMM… ci@main"
//! kinds = ["promotion"]
//!
//! [signers.laptop]
//! ssh = "ssh-ed25519 AAAA… host@laptop"
//! kinds = ["provenance"]
//!
//! [signers.box]
//! ssh = "ssh-ed25519 BBBB…"
//! kinds = ["verdict", "rebuild"]
//! checks = ["cli:test"]
//!
//! [signers.deployer]              # its reports count for these alone
//! ssh = "ssh-ed25519 DDDD… deployer@box"
//! kinds = ["report"]
//! installations = ["web.staging", "web.prod"]
//!
//! [signers.qa]                    # the key staging's suites run under
//! ssh = "ssh-ed25519 QQQQ… qa@staging"
//! kinds = ["test"]
//!
//! # A person, by the id of their principal in the trust domain that acme
//! # pins: any key its ledger holds for them signs a person's move, and
//! # they promote nothing.
//! [roots.acme]
//! domain = "sha256:4c1f…"
//!
//! [signers.casey]
//! key = "sha256:7c2f…@acme"
//! kinds = ["promotion"]
//!
//! [acceptance]
//! require = [
//!   { kind = "provenance", signers = ["laptop"] },
//!   { kind = "verdict", check = "cli:test", signers = ["box"] },
//! ]
//!
//! [layout]
//! require = [{ kind = "provenance", signers = ["laptop"] }]
//!
//! # A line under web's given stable: a rebuild after the claims each
//! # version requires, then the suite e2e passed on staging and a soak of
//! # staging for two days, stable still manual and bound to beta, and only
//! # a member of the team @release may sign a person's move of it.
//! [channels.web.stable]
//! require = [
//!   { kind = "rebuild", signers = ["box"] },
//!   { kind = "test", suite = "e2e", installation = "staging", signers = ["qa"] },
//!   { kind = "report", installation = "staging", soak_time = "48h", signers = ["deployer"] },
//! ]
//! approvers = ["@release"]
//!
//! # A channel of cli's own, auto: the policy's move moves it to each
//! # publish whose required checks pass, prereleases too.
//! [channels.cli.edge]
//! policy = "auto"
//! prereleases = true
//!
//! # staging follows beta, running each version beta takes.
//! [installations.web.staging]
//! channel = "beta"
//!
//! # prod waits on a yes: its own channel, prod, manual and bound to
//! # stable, which only a member of @release may move by hand. Its target
//! # is named by its profile, the one key of its target table, whose
//! # table is the target's own.
//! [installations.web.prod]
//! channel = "stable"
//! policy = "manual"
//! approvers = ["@release"]
//!
//! [installations.web.prod.target.pushed]
//! at = "a place of the target's own"
//!
//! # eu comes after prod: its own channel, eu, auto and bound to prod,
//! # moving to a version once prod has run it, or a later one, for an
//! # hour, a soak its reports show, which deployer may make, and the smoke
//! # check passed on prod. The repository's CI runs its apply, and it
//! # answers at its address.
//! [installations.web.eu]
//! channel = "stable"
//! after = ["prod"]
//! soak_time = "1h"
//! require = [{ kind = "test", suite = "smoke", installation = "prod", signers = ["qa"] }]
//! runs = { ci = "github-actions" }
//! address = "https://eu.acme.example"
//! ```
//!
//! A signer's table names exactly one key besides `kinds`, `checks` and
//! `installations`, whose text is what its signer profile verifies it by, handed on whole so
//! each signer profile reads its own
//! (a-claim-counts-only-through-a-signer-the-policy-names). `key` lists
//! a person as `<principal id>@<root>`, the id of their principal and the
//! name of a `[roots]` table that pins a trust domain, and the signer is
//! handed with that root's name and domain
//! (a-policy-pins-its-trust-domain-by-its-first-entry); one with no `@`,
//! an id of no digest's form, or a root that no table holds or that pins
//! no domain, is unreadable naming the signer's table.
//! `installations`, on a
//! signer whose `kinds` hold `report`, lists the installations its reports
//! count for, each one the file declares, written `<name>` where the file
//! declares no component and `<component>.<name>` where it declares some
//! (a-report-signer-that-names-installations-counts-only-for-them). It
//! narrows the signer's reports alone, its other kinds keeping their
//! reach, and a signer that names none counts for every installation. A
//! list that is no list of text, that is empty, that is on a signer that
//! may not report, or that holds an entry the file declares no
//! installation by makes the file unreadable in every answer, naming the
//! signer's table, `installations` and the entry. A file whose signers
//! name no list has its installations read by the channels and the
//! installations alone. No signer
//! claims an acceptance and no `require` names one: timber signs none, and
//! each check of a move works out from a version's claims whether it
//! carries what `[acceptance]` requires, so `acceptance` written in a
//! `kinds` or as a `require` entry's `kind` is unreadable naming its table
//! (a-channel-move-is-signed-by-whoever-makes-it). Each audience's
//! `require` keeps its order, which fixes the first claim found wanting
//! (absent-refused-and-unreadable-are-three-answers).
//!
//! A `[roots.<name>]` table names one of two, by its one key: a trusted
//! root by `trusted_root`, the path from the repository's top of a file
//! in Sigstore's trusted root form, which the reader takes from
//! the same tree as the policy file, never from a checkout, and checks
//! names a certificate authority and a log (143,
//! the-policy-is-read-from-a-landed-revision,
//! another-systems-root-counts-only-where-the-policy-names-it); or a
//! trust domain it pins by `domain`, the domain's digest, `sha256:` and
//! the lowercase hex of its first entry's leaf, answered among the
//! domains the policy pins, in order by the root's name
//! (a-policy-pins-its-trust-domain-by-its-first-entry,
//! a-policy-root-names-a-trusted-roots-file-or-pins-a-trust-domain):
//!
//! ```toml
//! [roots.local]
//! domain = "sha256:9be0c1…"
//! ```
//!
//! A table naming neither, both, a path that leaves the
//! repository, a file the tree does not hold or one that is no such
//! trusted root, or a `domain` of no digest's form, makes the file
//! unreadable naming the table.
//!
//! A `[signers.<name>]` table may name `machines`, a root that pins a
//! trust domain, in place of a key: its signer is every machine principal
//! of that domain, answered with the root's name and the domain's digest
//! as the revision read pins them, and it claims a report alone
//! (a-policy-signer-names-every-machine-of-its-domain-for-reports,
//! only-an-owner-adds-or-revokes-a-machines-key):
//!
//! ```toml
//! [signers.machines]
//! machines = "local"
//! kinds = ["report"]
//! ```
//!
//! A root no table names, a root of a trusted root's file, a kind but
//! `report`, a `checks`, or a `require` of `[acceptance]`, `[layout]` or
//! a channel that names the signer makes the file unreadable naming the
//! table and what it names.
//!
//! Each claim `[acceptance]` or a channel requires is answered with the
//! artifacts it is asked of, read from its kind alone
//! (a-versions-notes-are-rendered-by-the-version-rules-tool): a provenance,
//! a promotion and a report of every artifact, the
//! publisher's word and the claims about the version as a whole, which a
//! claim on the index satisfies; a verdict, a test, a review, a rebuild and
//! a carried claim of a built artifact alone, since a rendered artifact has
//! no build. `[layout]`'s claims are asked of every artifact. No form is
//! written for it, so the file gains no key: an entry naming any key
//! besides `kind`, `check`, `installation`, `suite`, `soak_time` and
//! `signers` is unreadable naming its table.
//!
//! An entry of the kind `check` requires a check of the version itself,
//! such as stable's slow tests, named by its task, which a signed
//! result at the version's revision meets, made before or after the
//! publish: `{ kind = "check", check = "cli:test-tools", signers = ["forge"]
//! }`. It is answered as asked of the version once and of no artifact, and
//! its signers are counted as a verdict's are, each by its own `kinds` and
//! `checks`, since what they make is a verdict
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version). One
//! naming no `check` is unreadable naming the table, the kind and the key;
//! and one whose `check` starts with `#`, a tag, naming the table and the
//! name, since a signed result names tasks and never a tag.
//! It is written in a channel's table, or an installation's `require`,
//! alone: in `[acceptance]`, `[layout]` or `[upstream]`, whose claims are
//! judged of a version's files, it is unreadable naming the table and the
//! kind; and an auto channel bound to no other, which takes each publish at
//! once, before a check of the version runs, never requires one, which is
//! unreadable naming the table and the check. No signer's `kinds` hold
//! `check`, which is unreadable naming the signer's table.
//!
//! An entry names `check` on a verdict or a required check alone, the
//! landing's name of it, and `check` on any other kind is unreadable naming
//! the table, the kind and `check`. A test may name `suite`, the suite it is of, text
//! of one character or more, and `installation`, the installation it
//! passed on; a report is required of an installation as a soak, naming
//! `installation` and `soak_time`: that the installation ran the version,
//! or a later one, for that long with no failed apply and no move back
//! (a-soak-names-an-installation-and-a-duration-in-timber-and-weir,
//! stable-moves-once-every-requirement-of-its-policy-holds). A soak time
//! is a length of time of `1s` or more, a whole number and one of `s`,
//! `m`, `h`, `d` and `w`, such as `48h`, answered as written; any other
//! value is unreadable naming the table, the key and the value, with what to
//! write (a-length-of-time-is-a-whole-number-and-one-unit). A report naming no
//! `soak_time` is unreadable naming the table, the report and
//! `soak_time`: a report of each installation an `after` names is
//! required by the channel it makes alone. A suite, an installation and a
//! soak time are written in a channel's table, or an installation's
//! `require`, alone: each in `[acceptance]`, `[layout]` or `[upstream]`,
//! whose claims are judged before any installation runs a version, is
//! unreadable naming the table and the key. A test on an installation, or
//! a soak, names an installation the file declares in the channel's
//! component, whichever channel it follows, and is never required by an
//! auto channel bound to no other, which takes each publish at once; either
//! makes the channels and the channel's policy unreadable naming the
//! table. A soak names only signers that count for its installation: one
//! naming a signer whose `installations` lack it makes the channel's
//! policy unreadable naming the table, the signer and the installation.
//!
//! The given channels are a fragment in this same form, `givens.toml`
//! beside this module, laid beneath the repository's file as one table in
//! force: `[channels.<name>]` of the fragment lies beneath the repository's
//! `[channels.<name>]`, or each component's
//! `[channels.<component>.<name>]`, each key the repository writes
//! replacing the fragment's alone, the fragment's `prereleases` left out
//! where the repository makes the channel manual or binds it and writes
//! no `prereleases` of its own. The fragment gives every component `beta`,
//! auto, and `stable`, manual and bound to `beta`
//! (beta-takes-each-landing-and-stable-waits-where-others-take-it). `held
//! = true` is the fragment's mark alone: a channel it marks is in force
//! only where the repository writes its table, so an empty
//! `[channels.<name>]` switches it on, and the same line rebinds a given or
//! adds claims to it. The fragment shipped holds no channel off: the held
//! givens are patterns, never a single `alpha` or `lts`
//! (a-channel-is-its-component-and-its-name). Writing the table is the one
//! switch: `held` or `on` written in the repository's file is unreadable,
//! and nothing turns a given the fragment does not hold off. No source of
//! this profile names a channel.
//!
//! The channels are resolved from the table in force in one pass, shared by
//! the channels listed and one channel's policy so the two never disagree
//! (a-channel-is-its-component-and-its-name). Each table spells its gate
//! with `require`, `policy` and `approvers`, beside `promotes_from` and
//! `prereleases`
//! (every-tools-policy-spells-a-gate-with-require-policy-and-approvers):
//! `policy` is `auto` or `manual`, and `auto` where the table in force
//! writes none, as an installation's is, any other word unreadable naming
//! the table and the word; a table is bound with `promotes_from`; and
//! `prereleases = true` takes prereleases too on an auto channel bound to
//! none alone, `prereleases` on a manual channel or one bound to another
//! being unreadable naming the table and the key, since it takes no
//! version from a publish of its own choosing (37).
//! An installation whose `policy` is `manual`, or that names `after`, is
//! given a channel named for it, bound to the channel it names or to the
//! one the installations it comes after follow, and taking its
//! installation's policy: manual for a manual installation, and auto for
//! one an `after` makes
//! (an-environment-that-waits-converges-only-by-a-promotion). A table under
//! it is a line that adds claims and may restate its policy and its
//! binding; another policy, another binding or `prereleases` is
//! unreadable naming the table, as a line never changes how a made
//! channel moves. Every binding is within its component and none is a
//! cycle. Installations
//! are `[installations.<name>]` or `[installations.<component>.<name>]`
//! alike, each holding the file's own words and no others: `channel`,
//! `policy`, `after`, `target`, `runs`, `setup`, `address`, `approvers`
//! where it is manual, `require` where it makes a channel, the claims that
//! channel requires before its line's, in a channel's form, and `soak_time`
//! where it names `after`, in a soak time's form
//! (a-canary-waits-for-the-first-installations-smoke-check-and-soak), a
//! target's own settings sitting in the target's table. `target` is a
//! table of exactly one key, the profile of the installation's target, whose
//! value is a table, that target's own settings, which this profile carries
//! as written, a date or a time as its text, and reads nothing of
//! (timber-keeps-no-credential). `runs` is a table of exactly one key,
//! `ci`, `kind`, `schedule` or `preview`, which says how the apply is run,
//! and whose value is the name of what runs it: a CI service, which is
//! `github-actions` or `codebuild`, a build in the team's own AWS account; a
//! kind, a scheduler, or what runs a preview on a host that a member picks,
//! each carried as written and judged by no list. It names no workflow, token or host, and
//! an installation that writes none names nothing that runs its apply
//! (an-apply-runs-wherever-the-operator-binds-it). `setup` is one name or a
//! list of names in the order of their install, each named once, `[]`
//! naming none, carried as written and judged by its form alone, and only
//! an installation that `github-actions` applies names one, since a kind's
//! host and a scheduler's machine keep their own tools and a build's image
//! holds its own
//! (an-installation-applied-in-ci-names-its-setup). `address` is text, one
//! https URL with a host and no user or password, carried as written and
//! never put into another form; an installation that writes none has none
//! (an-installations-address-is-declared-in-its-policy). A file that breaks
//! any of it is unreadable naming the table, a `target` of no key, of two,
//! or whose key names no table naming `target` too, a `runs` outside its
//! form naming `runs` or its key, a `setup` outside its form or on an
//! installation that `github-actions` does not apply naming `setup`, an `address` outside its
//! form naming
//! `address` and never repeating it, as a password written there would be
//! a credential (no-credential-in-the-repository), `approvers` on an
//! installation whose policy is auto, which names no one who could be
//! asked, naming the field too, and `require` on an installation that makes
//! no channel, whose channel names what a move into it requires, or
//! `soak_time` on one naming no `after`, naming the key.
//!
//! The installations are answered from the same pass, so the channels and
//! the installations never disagree and refuse a broken table alike: each
//! installation by component and then name, with the channel it follows, the
//! one made for it where it is manual or names `after`, whether it waits,
//! its approvers where it is manual, its target or none, what runs its
//! apply or none, its setup or none, and its address or none. A revision
//! with no file, or a file with no installation, answers an empty list.
//!
//! The policy for a given or made channel requires its installation's
//! `require` where it is made, then its line's claims, the claims each
//! version requires being asked by every check beside them, and names as
//! its promoters, who may sign the policy's move of it, every signer
//! `[signers]` lets claim a promotion, whatever the line names, a key as
//! well as a workflow, but a member (a-channel-move-is-signed-by-whoever-makes-it,
//! a-channels-line-narrows-who-asks-and-never-widens-who-signs). A channel
//! an `after` makes then requires a report of each installation it comes
//! after, in `after`'s order, a soak for its installation's `soak_time`
//! where it names one, by every signer `[signers]` lets claim a report of
//! that installation, and by no signer where it lets none, so no version is judged to carry one
//! and the channel never moves
//! (a-claim-counts-only-through-a-signer-the-policy-names). The channels
//! answer names that soak time on the channel, so it moves on its
//! requirements, its installations' soaks among them, and not on their
//! reports alone. A channel
//! declared by hand is promoted by the signers but members its `require`
//! names that may claim a promotion. A member is never a promoter: a
//! member signs a person's move alone (only-the-gate-accepts-or-promotes).
//! A manual channel's table may name `approvers`, teams of the account
//! each written `@<name>`, whose members alone may then sign a person's
//! move of it (every-gate-names-its-approvers-as-members); timber reads
//! no team's members, so none of them counts and a person's move of the
//! channel is refused naming its teams
//! (a-gate-counts-an-approval-only-from-its-teams). Where none is named,
//! every member `[signers]` lets claim a promotion may, answered as no
//! approvers named.
//! `approvers` in the table in force of an auto channel is unreadable
//! naming the table and the key, since only a manual channel waits for an
//! approval, as on an auto installation; the policy for an auto channel
//! names no approvers, and every member that may claim a promotion may
//! sign a person's move of it, the way a wrong move is undone (34). An
//! approver that is no team is unreadable naming the table and the name,
//! since a file names no person. A repository writes them on a manual
//! installation for the channel it makes, which takes its installation's,
//! and never under that channel. A policy that lets no signer claim a
//! promotion moves no channel.
//!
//! A file with no `[layout]` answers for a layout the given policy for one,
//! marked as given, a version a counted move reached and no other: a
//! promotion by every signer `[signers]` lets claim one, in the file's
//! order, and by no signer where it names none, so its reader reads the
//! promotion through its host's trusted signers
//! (the-host-binds-its-seams-in-one-file). A promotion is attached to the
//! index it moved a channel to, after the check of every claim the policy
//! requires. The mark lets a consumer stack
//! its publisher's layout policy above the given
//! (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
//! A `[layout]` written is answered as written, not marked, with nothing of
//! the given beneath it. Either answer carries every signer `[signers]`
//! names, in the file's order, each with what the file lets it claim, so a
//! consumer reads each claim through its file's signers alone where the
//! file names one for it. Only a revision holding no policy file is absent
//! for a layout.
//!
//! How long the repository keeps its cache entries is `[cache]`'s
//! `expire_after`, a length of time of `0s` or more, the repository's and
//! none of a component's; the fragment gives `expire_after = "30d"` beneath it, and
//! a revision whose file writes none, or that holds no file, answers the
//! fragment's, marked given
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
//! An `expire_after` that is no length of time is unreadable naming the key
//! and the file, with what to write, read when the keeping time is asked, as
//! an audience's table is
//! (a-length-of-time-is-a-whole-number-and-one-unit).
//!
//! Where the repository's keys are is `[secrets]`
//! (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42):
//!
//! ```toml
//! [secrets]
//! store = "onepassword+token://acme-{installation}"
//! sign_in = ["service_account_token"]
//! ```
//!
//! `store` is one address `<scheme>://<rest>`, `{installation}` the one word
//! in braces it takes, and `sign_in` the names of what opens it, `[]` for a
//! provider with a session of its own. Both are required. The reading knows
//! no scheme and no name of a provider's. A table outside its form is
//! unreadable naming `[secrets]` and the key, read when it is asked where the
//! keys are, and no answer repeats an address outside its form, which may
//! hold a password. A file with no `[secrets]`
//! answers none.
//!
//! What starts a publish after a merge is `[publish]`, for the whole
//! repository (a-publish-names-what-runs-it-as-an-apply-does):
//!
//! ```toml
//! [publish]
//! runs = { ci = "codebuild" }
//!
//! [ci.codebuild]
//! project = "acme-pool-release"
//! region = "us-west-2"
//! ```
//!
//! Its `runs` is an installation's but for `preview`, which it refuses, and
//! `[ci.codebuild]` names the project and the region of the one build that
//! every binding of `codebuild` names, each in AWS's own form. A file that
//! breaks either table, or whose `[publish]` names `codebuild` and that
//! holds no `[ci.codebuild]`, is unreadable whole, naming the table and the
//! key, so no command publishes by a policy whose word on it can't be read;
//! an installation that names `codebuild` without the table makes the
//! channels and the installations unreadable. A file with no `[publish]`
//! answers none.
//!
//! A fragment that cannot be read answers unreadable with the parser's
//! words before anything else is read
//! (absent-refused-and-unreadable-are-three-answers).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

use jiff::tz::TimeZoneDatabase;
use serde::Deserialize;
use sigstore_trust_root::TrustedRoot;
use timber_seams::{
    given_upstream, plain_name, AccessTime, ActionCommit, AgentRules, AppliedBy, Approvers,
    AskedOf, Audience, BranchPattern, ChannelId, ChannelName, ChannelPattern, Check, ClaimKind,
    CodeBuild, ComponentName, Declarations, DeclaredChannel, DeclaredInstallation, Digest,
    HeldChannel, InstallationAddress, InstallationName, Keeping, Machines, NamedSigner, OutputName,
    PinnedDomain, Policy, PolicyChannels, PromotionPolicy, ReleaseBinding, Required, RequiredClaim,
    Revision, RootFile, Seam, SeamError, SeamResult, Secrets, SetupName, SignedOver, SignerId,
    SoakTime, Source, StartedBy, Suite, TargetProfile, TargetTable, Team, ToolTold, UnknownKey,
    WorkflowPolicy,
};
use toml::Spanned;
use weir_cadence::Schedule;
use weir_duration::{parse_duration, DurationOptions};

use crate::profiles::signer::{self, public_key};
use crate::trust::Roots;
use crate::written::key;

use declarations::{BuildTable, RawComponent, RawProjection, RawRule};
pub use integrations::no_such_adapter;
use integrations::{Installed, Off, Turned};
use keys::{Keys, Unknown};
pub use keys::{
    DEFINITION_ASKING_KEYS, DEFINITION_KEYS, DEFINITION_READ_KEYS, DEFINITION_SETTING_KEYS,
};
pub use making::{
    is_shown, key_table, key_tables, key_words, makes_nothing, names_no_address, KeyWords, Unread,
    DEFINITION_KEY_KEYS, DEFINITION_KEY_MAKING_KEYS, DEFINITION_MAKING_KEYS, PAGES_PLACEHOLDER,
};
pub use pass_env::{pass_env, PASS_ENV, PASS_ENV_IN_PLACE_OF_DROP};
pub use site::{site_host, SITE_FORM};
pub use tell::{no_variable_of_a_credential, HOST_VARIABLES, TIMBER_VARIABLES};

mod declarations;
mod integrations;
mod keys;
mod making;
mod pass_env;
mod shown;
mod site;
mod tell;
#[cfg(test)]
mod tests;

/// The policy file, at the root of the revision's tree.
pub const POLICY_FILE: &str = ".config/timber.toml";

/// The key of a `[roots.<name>]` table that names a trusted root: the
/// path, in the repository, of its file (143).
const TRUSTED_ROOT: &str = "trusted_root";
/// The keys of a signer that the policy file of a proof's reader alone gives.
const PUBLIC_KEY: &str = "public_key";
const ENDS: &str = "ends";
const VOUCHES: &str = "vouches_for_landing";

/// The key of a `[roots.<name>]` table that pins a trust domain: the
/// domain's digest, the leaf of its first entry
/// (a-policy-pins-its-trust-domain-by-its-first-entry).
const DOMAIN: &str = "domain";

/// The key of a `[signers.<name>]` table that names every machine
/// principal of the trust domain a `[roots.<name>]` table pins, by that
/// table's name, in place of a key
/// (a-policy-signer-names-every-machine-of-its-domain-for-reports).
const MACHINES: &str = "machines";

/// What a `[roots.<name>]` table names: a trusted root's file, read, or
/// the trust domain it pins.
enum RootTable {
    Trusted(RootFile),
    Domain(Digest),
}

/// A file that the revision or the checkout read holds, by its path in
/// the repository, as its reader answers it: `None` where it holds none.
pub type Blob<'a> = &'a dyn Fn(&str) -> SeamResult<Option<Vec<u8>>>;

/// The given channels shipped with timber, a fragment in the policy
/// file's own form.
pub const GIVENS: &str = include_str!("givens.toml");

/// The fragment, as an answer that cannot read it names it.
const GIVENS_NAME: &str = "the givens' fragment givens.toml";

/// The keys a table of the givens' fragment may name, the gate's words
/// and the fragment's `held` mark
/// (a-channel-is-its-component-and-its-name,
/// every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
const GIVEN_KEYS: [&str; 6] = [
    "require",
    "policy",
    "promotes_from",
    "prereleases",
    "approvers",
    "held",
];

/// The fragment's channels' tables, by name, each as written there, and
/// the seconds it keeps cache entries, none where it gives none
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[derive(Clone, Debug)]
pub struct Givens {
    channels: toml::Table,
    expire_after: Option<u64>,
}

/// What this profile reads of the file: the signers, each name with
/// where it is written so they keep the file's order, each audience's
/// table as written, read when its audience is asked, so a key it does
/// not hold is unreadable naming the table, the channels' and the
/// installations' tables as written, read once the components are known,
/// the integrations' tables as written, read with the installations' into
/// the installations that their releases are, the repository's definitions of
/// adapters as written, carried with the
/// installations whose target names each, the repository's
/// declarations, judged when they are asked, `[workflow]` as
/// written, read when the commit of timber's action or the workflow's
/// policy is asked, `[secrets]` as written, read when it is asked where
/// the keys are or the workflow's policy, and `[publish]` and `[ci]` as
/// written, read with the file.
#[derive(Deserialize)]
struct File {
    #[serde(default)]
    signers: BTreeMap<Spanned<String>, toml::Table>,
    #[serde(default)]
    roots: BTreeMap<String, toml::Table>,
    acceptance: Option<toml::Table>,
    layout: Option<toml::Table>,
    upstream: Option<toml::Table>,
    cache: Option<toml::Table>,
    #[serde(default)]
    channels: toml::Table,
    #[serde(default)]
    installations: toml::Table,
    integrations: Option<toml::Value>,
    #[serde(default)]
    component: Vec<RawComponent>,
    #[serde(default)]
    outputs: Vec<OutputName>,
    #[serde(default)]
    version: RawRule,
    #[serde(default)]
    projections: BTreeMap<OutputName, RawProjection>,
    #[serde(default)]
    build: BuildTable,
    adapters: Option<toml::Value>,
    workflow: Option<toml::Value>,
    secrets: Option<toml::Value>,
    publish: Option<toml::Value>,
    ci: Option<toml::Value>,
}

/// `[acceptance]` or `[layout]`: the claims it requires, in order, and a
/// `promotes_from` read only to refuse it.
#[derive(Deserialize)]
struct AudienceTable {
    require: Vec<Entry>,
    promotes_from: Option<ChannelName>,
}

/// `[upstream]`: the claims a public package read through the
/// pull-through cache requires, in order, and no other key, a channel's
/// among them
/// (timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Deserialize)]
struct UpstreamTable {
    require: Vec<Entry>,
}

/// The table the policy for upstream packages is written in, and the one
/// table a fetch is required in.
const UPSTREAM: &str = "[upstream]";

/// A channel's table in force: the claims it requires, in order, none
/// where it names none, its promotion policy as written, the channel it
/// is bound to (a-channel-is-its-component-and-its-name), whether it
/// takes prereleases, who may ask for it, and `followers_see`, the
/// installations its followers see, as written until [`followers_of`]
/// reads it (a-follow-carries-where-the-publisher-runs-each-version);
/// `check_schedule` and `timezone`, when its checks are asked for, as
/// written until [`check_times_of`] judges them, which nothing else reads
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version);
/// `held` and `on` are read only to refuse them; and
/// `branches`, as written until [`pattern_of`] reads it, the branches
/// whose merges move a channel pattern, which only a pattern's table
/// names (each-bolt-moves-an-alpha-channel-of-its-own). Its other keys
/// are its readers'.
#[derive(Clone, Deserialize)]
struct ChannelTable {
    #[serde(default)]
    require: Vec<Entry>,
    policy: Option<String>,
    promotes_from: Option<ChannelName>,
    prereleases: Option<bool>,
    approvers: Option<Vec<String>>,
    held: Option<bool>,
    on: Option<bool>,
    followers_see: Option<toml::Value>,
    check_schedule: Option<toml::Value>,
    timezone: Option<toml::Value>,
    branches: Option<toml::Value>,
}

/// An installation's table, the file's own words and no others: the
/// channel it names, its policy, the installations it comes after, its
/// target, as written until [`target_of`] reads its one key, what runs its
/// apply, as written until [`applied_by_of`] reads it, its setup, as
/// written until [`setup_of`] reads it, its address, as
/// written until [`address_of`] reads it, its rules for agents' acts, as
/// written until [`agents_of`] reads them, where it is manual, who may say
/// yes to it, where it makes a channel, the claims that channel requires
/// first, and where it names `after`, the soak time of each installation
/// it comes after, as written until [`resolve`] reads it
/// (a-canary-waits-for-the-first-installations-smoke-check-and-soak).
#[derive(Deserialize)]
struct InstallationTable {
    channel: Option<ChannelName>,
    policy: Option<String>,
    #[serde(default)]
    after: Vec<String>,
    target: Option<toml::Value>,
    runs: Option<toml::Value>,
    setup: Option<toml::Value>,
    address: Option<toml::Value>,
    agents: Option<toml::Value>,
    approvers: Option<Vec<String>>,
    require: Option<Vec<Entry>>,
    soak_time: Option<toml::Value>,
}

/// The file at a revision, parsed whole, with its signers read, by name
/// and as written in the file's order, each member with its root, each
/// root file it names, by name, with its path and its digest, the trust
/// domains its roots pin, in order by the root's name, and what starts a
/// publish.
struct Read {
    file: File,
    release: ReleaseBinding,
    word: Word,
    signers: BTreeMap<String, NamedSigner>,
    written: Vec<NamedSigner>,
    domains: Vec<PinnedDomain>,
    roots: Vec<RootFile>,
}

/// What the reader of a proof says of the keys that their policy file lists
/// (what-a-proofs-reader-says-for-itself): whose word they take that a version
/// was built from a merged commit, and which are read from a file, so that no
/// service was asked whether they were disabled.
#[derive(Clone, Debug, Default)]
pub(crate) struct Word {
    pub vouching: Vec<SignerId>,
    pub unasked: Vec<SignerId>,
}

/// The words why a key whose word is taken for a merge is refused: another of
/// `written` lists the same one. Whoever holds it could then sign a version
/// and its checks, under two names.
fn apart(word: &Word, written: &[NamedSigner]) -> Result<(), String> {
    for vouches in written.iter().filter(|s| word.vouching.contains(&s.id)) {
        let mut others = written.iter().filter(|other| other.id != vouches.id);
        if let Some(other) = others.find(|other| signer::same_key(vouches, other)) {
            return Err(format!(
                "[signers.{}] names {VOUCHES}, and [signers.{}] lists the same key: whoever holds \
                 one key for both could sign a version and its checks; give each a key of its own",
                vouches.id, other.id
            ));
        }
    }
    Ok(())
}

/// What `[signers]` and `[roots]` hold: the signers in the file's order,
/// each trust domain a root pins, and each trusted root's file, each in
/// order by the root's name.
#[derive(Clone, Default)]
struct Signed {
    written: Vec<NamedSigner>,
    word: Word,
    domains: Vec<PinnedDomain>,
    roots: Vec<RootFile>,
}

/// One claim an audience requires, its signers by their names in
/// `[signers]`: its kind; the check a verdict is for, or the one a channel
/// requires of a version; the installation a
/// test ran on or a soak ran on; the suite a test is of; and the soak
/// time of a soak, a report naming its installation and a soak time, as
/// written until [`claims_of`] reads it
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
#[derive(Clone, Deserialize)]
struct Entry {
    kind: ClaimKind,
    check: Option<Check>,
    installation: Option<InstallationName>,
    suite: Option<String>,
    soak_time: Option<toml::Value>,
    signers: Vec<SignerId>,
}

impl Entry {
    /// What this entry asks of an installation, in its kind's words, where
    /// it asks anything: a test naming the installation it ran on, or a
    /// soak, a report naming its installation and a soak time; none for
    /// every other entry.
    fn of_installation(&self) -> Option<String> {
        let installation = self.installation.as_ref()?;
        match self.kind {
            ClaimKind::Test => Some(format!("a test on {installation}")),
            ClaimKind::Report if self.soak_time.is_some() => {
                Some(format!("a soak of {installation}"))
            }
            _ => None,
        }
    }
}

/// Where a `require` is written: an audience's table, `[acceptance]`,
/// `[layout]` or `[upstream]`, whose claims are judged before any
/// installation runs a version, or that of a channel of a component,
/// whose installations its soaks name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Within<'a> {
    Audience,
    Channel(&'a ComponentName),
}

/// The table in force, the repository's file as written with the
/// fragment's channels laid beneath its own, which [`resolve`] alone
/// reads: the channels' tables, the name of every channel the fragment
/// holds and of those it holds off, and each channel held off that the
/// repository has not written, with its table header and the fragment's
/// table.
struct InForce<'a> {
    file: &'a File,
    channels: toml::Table,
    givens: BTreeSet<String>,
    held: BTreeSet<String>,
    off: Vec<(ChannelId, String, toml::Table)>,
}

/// Where a channel comes from: held by the givens, made by an
/// installation's words, or declared by hand.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Given,
    Made,
    Declared,
}

/// How a channel moves, in the gate's words: its promotion policy, the
/// channel of its component it is bound to, the installations it comes
/// after, the soak time its installation names for each of them, and
/// whether it takes prereleases
/// (a-channel-is-its-component-and-its-name,
/// every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
#[derive(Clone)]
struct Movement {
    policy: PromotionPolicy,
    promotes_from: Option<ChannelName>,
    after: Vec<InstallationName>,
    soak_time: Option<SoakTime>,
    prereleases: bool,
}

impl Movement {
    /// `channel`, moving as this says.
    fn of(self, channel: ChannelId) -> DeclaredChannel {
        DeclaredChannel {
            channel,
            policy: self.policy,
            promotes_from: self.promotes_from,
            after: self.after,
            soak_time: self.soak_time,
            prereleases: self.prereleases,
            followers_see: vec![],
        }
    }
}

/// A channel as the table in force resolves it: how it moves, the
/// installations its followers see, which change nothing of how it moves,
/// where it comes from, the table that says so, the claims written for it,
/// each with the table that writes it, in order, and who may ask for it,
/// none where any asker may.
struct Resolved {
    moves: Movement,
    followers_see: Vec<InstallationName>,
    origin: Origin,
    table: String,
    require: Vec<(String, Vec<Entry>)>,
    approvers: Vec<Team>,
}

impl Resolved {
    /// `channel` as the channels answer lists it: moving as this says,
    /// with the installations its followers see.
    fn declared(self, channel: ChannelId) -> DeclaredChannel {
        DeclaredChannel {
            followers_see: self.followers_see,
            ..self.moves.of(channel)
        }
    }
}

/// A channel an installation's words make: the installation's table, the
/// channel it is bound to, who may ask for it, the installation's
/// approvers, the installations it comes after, in `after`'s order, none
/// where a manual installation makes it
/// (an-environment-that-waits-converges-only-by-a-promotion), the claims
/// its installation's `require` names, and the soak time its installation
/// names for each installation it comes after
/// (a-canary-waits-for-the-first-installations-smoke-check-and-soak).
struct Made {
    table: String,
    to: ChannelName,
    approvers: Vec<Team>,
    after: Vec<InstallationName>,
    require: Vec<Entry>,
    soak_time: Option<SoakTime>,
}

impl Made {
    /// The channel's promotion policy, its installation's: manual for a
    /// manual installation's, moved by a person's move alone, and auto
    /// for one an `after` makes, moved by the policy's move on its
    /// installations' reports alone
    /// (an-after-channel-moves-only-to-what-every-environment-last-reported).
    fn policy(&self) -> PromotionPolicy {
        if self.after.is_empty() {
            PromotionPolicy::Manual
        } else {
            PromotionPolicy::Auto
        }
    }
}

/// The table in force resolved in one pass: every channel by its
/// identity; every installation as the policy answers it, by component and
/// then name; and each tool told of deploys, by its integration's name.
struct Resolution {
    channels: BTreeMap<ChannelId, Resolved>,
    installations: Vec<DeclaredInstallation>,
    patterns: Vec<ChannelPattern>,
    /// Each pattern whose table writes a gate that no channel of it takes, or
    /// that it takes no prereleases, with
    /// the words that say so.
    gated: Vec<(ChannelPattern, String)>,
    tools: Vec<ToolTold>,
}

impl Resolution {
    /// `channel` as a pattern of the file makes it, moved by each publish of
    /// its branch and asking no claim of its own; none where no pattern makes
    /// it. Where the pattern's table writes a gate, which nothing would hold,
    /// the words that make the channel's policy unreadable
    /// (each-bolt-moves-an-alpha-channel-of-its-own).
    fn made_by_a_pattern(&self, channel: &ChannelId) -> Result<Option<Resolved>, String> {
        let Some(pattern) = self.patterns.iter().find(|p| p.makes(channel)) else {
            return Ok(None);
        };
        if let Some((_, said)) = self.gated.iter().find(|(gated, _)| gated == pattern) {
            return Err(said.clone());
        }
        let made = ChannelPattern::made(channel.clone());
        Ok(Some(Resolved {
            moves: Movement {
                policy: made.policy,
                promotes_from: made.promotes_from,
                after: made.after,
                soak_time: made.soak_time,
                prereleases: made.prereleases,
            },
            followers_see: made.followers_see,
            origin: Origin::Made,
            table: pattern_table(&pattern.component, &pattern.name),
            require: Vec::new(),
            approvers: Vec::new(),
        }))
    }
}

/// The policy seam and the policy file, as every answer of it names them.
pub fn source() -> Source {
    Source::new(Seam::Policy, "policy file")
}

/// Where a policy file was read: a revision's tree; the working tree of
/// the checkout, for the workflow's policy; or a working tree that `timber
/// check` reads, whose answers name no place and otherwise say an apply's
/// words of the same tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadFrom {
    Revision(Revision),
    Checkout,
    Checked,
    /// The file of a proof's reader, by the name that they gave it, which no
    /// repository holds as its policy.
    Reader(String),
}

impl ReadFrom {
    /// The tree the file was read from, as an answer's words name it.
    fn holder(&self) -> &'static str {
        match self {
            ReadFrom::Revision(_) | ReadFrom::Checked => "the revision",
            ReadFrom::Checkout => "the checkout",
            ReadFrom::Reader(_) => "the policy file's folder",
        }
    }

    /// The policy file as an answer names it, with where it was read.
    pub(crate) fn file(&self) -> String {
        match self {
            ReadFrom::Revision(revision) => format!("{POLICY_FILE} at {revision}"),
            ReadFrom::Checkout => in_the_checkout(POLICY_FILE),
            ReadFrom::Checked => POLICY_FILE.to_string(),
            ReadFrom::Reader(file) => file.clone(),
        }
    }
}

/// The file at `path` in the checkout, as an answer names it.
pub fn in_the_checkout(path: &str) -> String {
    format!("{path} in the checkout")
}

/// The policy file as one revision's tree or a working tree holds it,
/// parsed whole with its signers read, and the fragment beneath it: what
/// each operation of the seam, and `timber check`, answers from.
pub struct Parsed {
    source: Source,
    from: ReadFrom,
    givens: Givens,
    policy: Digest,
    /// The file as written, none where there is no file.
    text: Option<String>,
    read: Option<Read>,
    unknown: Vec<Unknown>,
}

/// What a reading makes of the keys that timber does not know: a policy in
/// force is unreadable for one, and any other reads without them
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
#[derive(Clone, Copy, PartialEq, Eq)]
enum UnknownKeys {
    Refused,
    LeftOut,
}

impl Parsed {
    /// The policy in force: `text`, the file the tree `from` names holds,
    /// `None` where it holds none, parsed whole, its signers read, each
    /// list of installations one names judged against those the file
    /// declares, and each root it names read from the same tree through
    /// `blob`; unreadable with the parser's words where it cannot be, so a
    /// file one operation cannot read no other reads either, and naming
    /// every key that timber does not know, a line for each, where it holds
    /// one
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub fn new(
        from: ReadFrom,
        givens: Givens,
        text: Option<Vec<u8>>,
        blob: Blob,
    ) -> SeamResult<Parsed> {
        let (at, signers) = Parsed::read(from, givens, text, blob, UnknownKeys::Refused)?;
        signers.map(|_| at)
    }

    /// The policy of an older revision, as [`Parsed::new`] reads one in
    /// force, but without its unknown keys, which it answers
    /// ([`Parsed::unknown_keys`]).
    pub fn older(
        from: ReadFrom,
        givens: Givens,
        text: Option<Vec<u8>>,
        blob: Blob,
    ) -> SeamResult<Parsed> {
        let (at, signers) = Parsed::parted(from, givens, text, blob)?;
        signers.map(|_| at)
    }

    /// `text` parsed whole without its unknown keys, and apart from it its
    /// signers in the file's order, each root it names read through `blob`,
    /// or why they cannot be read: the file is then held with none, and the
    /// caller answers what rests on a signer.
    pub fn parted(
        from: ReadFrom,
        givens: Givens,
        text: Option<Vec<u8>>,
        blob: Blob,
    ) -> SeamResult<(Parsed, SeamResult<Vec<NamedSigner>>)> {
        Parsed::read(from, givens, text, blob, UnknownKeys::LeftOut)
    }

    /// Each key of `text`, the file read from `from`, that timber does not
    /// know, in the words that refuse it, each an answer of its own; none
    /// where the text does not parse, which every reading of it answers.
    pub fn unknown_in(from: &ReadFrom, text: &[u8]) -> Vec<SeamError> {
        let parsed = std::str::from_utf8(text)
            .ok()
            .and_then(|text| toml::from_str::<toml::Table>(text).ok());
        keys::walk(&mut parsed.unwrap_or_default())
            .iter()
            .map(|unknown| SeamError::unreadable(&source(), from.file(), Some(unknown.to_string())))
            .collect()
    }

    fn read(
        from: ReadFrom,
        givens: Givens,
        text: Option<Vec<u8>>,
        blob: Blob,
        keys: UnknownKeys,
    ) -> SeamResult<(Parsed, SeamResult<Vec<NamedSigner>>)> {
        let mut at = Parsed {
            source: source(),
            from,
            givens,
            policy: Digest::of(text.as_deref().unwrap_or_default()),
            text: None,
            read: None,
            unknown: Vec::new(),
        };
        let Some(bytes) = text else {
            return Ok((at, Ok(vec![])));
        };
        let unreadable = |said: String| at.unreadable(said);
        let text = String::from_utf8(bytes).map_err(|e| unreadable(e.to_string()))?;
        let mut top: toml::Table = toml::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
        let unknown = keys::walk(&mut top);
        if keys == UnknownKeys::Refused && !unknown.is_empty() {
            let each: Vec<String> = unknown.iter().map(Unknown::to_string).collect();
            return Err(unreadable(each.join("\n")));
        }
        let mut file: File = toml::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
        file.walked(top);
        let release = release_of(&file).map_err(unreadable)?;
        at.unknown = unknown;
        at.text = Some(text);
        let signed = at.signers_of(&file, blob);
        let Signed {
            word,
            written,
            domains,
            roots,
        } = signed.clone().unwrap_or_default();
        at.read = Some(Read {
            file,
            release,
            word,
            signers: by_name(&written),
            written,
            domains,
            roots,
        });
        Ok((at, signed.map(|signed| signed.written)))
    }

    /// Each key of the file that timber does not know, as the policy at
    /// `revision` answers it; none for a policy read as in force.
    fn unknown_at(&self, revision: &Revision) -> Vec<UnknownKey> {
        self.unknown.iter().map(|key| key.at(revision)).collect()
    }

    /// The signers `file` names, in its order, each trust domain it pins,
    /// and each trusted root it names, its file read through `blob`.
    fn signers_of(&self, file: &File, blob: Blob) -> SeamResult<Signed> {
        let unreadable = |said: String| self.unreadable(said);
        let mut roots = Roots::new();
        let mut domains = Vec::new();
        let mut files = Vec::new();
        for (name, table) in &file.roots {
            match root(name, table, self.from.holder(), blob)?.map_err(unreadable)? {
                RootTable::Trusted(file) => {
                    files.push(file);
                    roots.insert(name.clone(), None);
                }
                RootTable::Domain(domain) => {
                    domains.push(PinnedDomain {
                        root: name.clone(),
                        domain: domain.clone(),
                    });
                    roots.insert(name.clone(), Some(domain));
                }
            }
        }
        let mut written = Vec::new();
        let mut word = Word::default();
        for (name, table) in &file.signers {
            let kept = self.of_a_reader(name.as_ref(), table, &mut word, blob)?;
            let kept = kept.map_err(unreadable)?;
            let table = kept.as_ref().unwrap_or(table);
            let named = match table.get(MACHINES) {
                Some(value) => every_machine(name.as_ref(), table, value, &roots),
                None => crate::trust::signer(name.as_ref(), table, &roots),
            }
            .map_err(unreadable)?;
            written.push((name.span().start, named));
        }
        written.sort_by_key(|(at, _)| *at);
        let written: Vec<NamedSigner> = written.into_iter().map(|(_, s)| s).collect();
        reporters_installations(file, &written).map_err(unreadable)?;
        apart(&word, &written).map_err(unreadable)?;
        Ok(Signed {
            word,
            written,
            domains,
            roots: files,
        })
    }

    /// `table`, `[signers.<name>]`, as every reader of one takes it, where it
    /// holds a key that a proof's reader alone gives, and none where it holds
    /// none: `public_key`, a file beside the policy, read through `blob`, with
    /// `ends`; and `vouches_for_landing`, which `word` keeps. The words why it
    /// cannot be read otherwise, and in a repository's own policy, whose
    /// landings are read from its history
    /// (what-a-proofs-reader-says-for-itself).
    fn of_a_reader(
        &self,
        name: &str,
        table: &toml::Table,
        word: &mut Word,
        blob: Blob,
    ) -> SeamResult<Result<Option<toml::Table>, String>> {
        let header = format!("[signers.{name}]");
        let Some(key) = [VOUCHES, PUBLIC_KEY, ENDS]
            .into_iter()
            .find(|key| table.contains_key(*key))
        else {
            return Ok(Ok(None));
        };
        if !matches!(self.from, ReadFrom::Reader(_)) {
            let why = match key {
                VOUCHES => {
                    "timber reads each landing from the repository's own history, and takes no \
                     key's word for one"
                }
                _ => {
                    "a repository's policy lists a key of AWS KMS by its ARN, as kms, and an SSH \
                     key's end as its valid-before"
                }
            };
            return Ok(Err(format!(
                "{header} names {key}, which the policy file of a proof's reader alone gives: \
                 {why}; remove it"
            )));
        }
        let mut kept = table.clone();
        let ends = match kept.remove(ENDS) {
            None => None,
            Some(toml::Value::String(ends)) if kept.contains_key(PUBLIC_KEY) => Some(ends),
            Some(_) => {
                return Ok(Err(format!(
                    "{header} {ENDS} is the time from which a {PUBLIC_KEY} counts no more, such \
                     as \"20270301Z\", and an ssh key's is its valid-before"
                )))
            }
        };
        if let Some(named) = kept.get(PUBLIC_KEY) {
            let Some(path) = named.as_str().and_then(inside) else {
                return Ok(Err(format!(
                    "{header} {PUBLIC_KEY} = {named} is no path of a file beside the policy"
                )));
            };
            let Some(pem) = blob(&path)? else {
                let holder = self.from.holder();
                return Ok(Err(format!(
                    "{header} names {PUBLIC_KEY} = {named}, and {holder} holds no file {path}"
                )));
            };
            let listing = match public_key::listing(&pem, ends.as_deref()) {
                Ok(listing) => listing,
                Err(said) => return Ok(Err(format!("{header} {PUBLIC_KEY} = {named}: {said}"))),
            };
            word.unasked.push(SignerId::new(name));
            kept.insert(PUBLIC_KEY.into(), listing.into());
        }
        match kept.remove(VOUCHES) {
            None | Some(toml::Value::Boolean(false)) => {}
            Some(toml::Value::Boolean(true)) => {
                let by_a_key = [PUBLIC_KEY, "ssh"]
                    .iter()
                    .any(|key| kept.contains_key(*key));
                let kinds = kept.get("kinds").and_then(toml::Value::as_array);
                let only = kinds.is_some_and(|kinds| {
                    let may = |kind: &toml::Value| {
                        matches!(kind.as_str(), Some("provenance" | "promotion"))
                    };
                    !kinds.is_empty() && kinds.iter().all(may)
                });
                if !by_a_key || !only {
                    return Ok(Err(format!(
                        "{header} names {VOUCHES}, which is for a signer listed by {PUBLIC_KEY} \
                         or ssh, and whose kinds are provenance and promotion alone: a workflow's \
                         certificate names its branch, and one key is not trusted for a version \
                         and for its checks"
                    )));
                }
                word.vouching.push(SignerId::new(name));
            }
            Some(other) => {
                return Ok(Err(format!(
                    "{header} {VOUCHES} = {other} is no true or false"
                )))
            }
        }
        Ok(Ok(Some(kept)))
    }

    /// What the reader of a proof says of the keys that their file lists.
    pub(crate) fn word(&self) -> Word {
        self.read
            .as_ref()
            .map_or_else(Word::default, |read| read.word.clone())
    }

    /// Each trust domain the file pins, in order by the root's name; none
    /// where there is no file
    /// (a-policy-pins-its-trust-domain-by-its-first-entry).
    pub fn domains(&self) -> Vec<PinnedDomain> {
        self.read
            .as_ref()
            .map_or_else(Vec::new, |read| read.domains.clone())
    }

    /// The signers of `[signers]`, in the file's order, each as every
    /// claim that names it carries it; none where there is no file
    /// (a-claim-counts-only-through-a-signer-the-policy-names).
    pub fn signers(&self) -> Vec<NamedSigner> {
        self.read
            .as_ref()
            .map_or_else(Vec::new, |read| read.written.clone())
    }

    /// What a member's signature over the policy at this revision is
    /// about: the SHA-256 of the file's bytes, of no bytes where the tree
    /// holds none; each root it names by name, with its path and the
    /// SHA-256 of its file's bytes; and each member that may claim a
    /// promotion, in the file's order
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    pub fn signed_over(&self) -> SignedOver {
        match &self.read {
            None => SignedOver {
                policy: self.policy.clone(),
                ..SignedOver::nothing()
            },
            Some(read) => SignedOver {
                policy: self.policy.clone(),
                roots: read.roots.clone(),
                members: may_claim(
                    read.written.iter().filter(|s| s.root.is_some()),
                    ClaimKind::Promotion,
                ),
            },
        }
    }

    /// `[workflow] action`: the commit of timber's action that
    /// `.github/workflows/timber.yml` names while timber's release is
    /// stuck; none where the file names no `[workflow]` or there is no
    /// file; unreadable naming the file, where it was read and
    /// `[workflow]` where the table breaks its form
    /// (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).
    pub fn workflow_action(&self) -> SeamResult<Option<ActionCommit>> {
        match self.read.as_ref().and_then(|r| r.file.workflow.as_ref()) {
            Some(workflow) => action_of(workflow)
                .map(Some)
                .map_err(|said| self.unreadable(said)),
            None => Ok(None),
        }
    }

    /// `[secrets]`: where the repository's keys are and what opens the
    /// place; none where the file names no `[secrets]` or there is no
    /// file; unreadable naming the file, where it was read, `[secrets]`
    /// and the key where the table breaks its form
    /// (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42).
    pub fn secrets(&self) -> SeamResult<Option<Secrets>> {
        match self.read.as_ref().and_then(|r| r.file.secrets.as_ref()) {
            Some(secrets) => secrets_of(secrets)
                .map(Some)
                .map_err(|said| self.unreadable(said)),
            None => Ok(None),
        }
    }

    /// What starts the repository's publish, `[publish]`, and the build in
    /// AWS that a binding of `codebuild` names, `[ci.codebuild]`; none of
    /// each where the file writes none or there is no file
    /// (a-publish-names-what-runs-it-as-an-apply-does).
    pub fn release(&self) -> ReleaseBinding {
        self.read
            .as_ref()
            .map_or_else(ReleaseBinding::default, |read| read.release.clone())
    }

    /// Each integration of the file that is on and is told of deploys, by its
    /// name; none where there is no file; unreadable with the words that the
    /// installations are unreadable with, where they are.
    pub fn tools_told(&self) -> SeamResult<Vec<ToolTold>> {
        let Some(Read { file, .. }) = &self.read else {
            return Ok(Vec::new());
        };
        resolve(&in_force(file, &self.givens))
            .map(|resolved| resolved.tools)
            .map_err(|said| self.unreadable(said))
    }

    /// What the file declares for timber's workflow: what starts a publish, its channel patterns,
    /// its installations, the tools told of each deploy, `[workflow] action` and `[secrets]`; refused or
    /// unreadable as its channels, its installations, its declarations,
    /// `[workflow]` or `[secrets]` are, so a file a landed read would not answer from writes no
    /// workflow.
    pub fn workflow(&self) -> SeamResult<WorkflowPolicy> {
        let patterns = self.channels()?.patterns;
        let installations = self.installations()?;
        self.declarations()?;
        Ok(WorkflowPolicy {
            publish: self.release().publish,
            patterns,
            installations,
            tools: self.tools_told()?,
            action: self.workflow_action()?,
            secrets: self.secrets()?,
        })
    }

    /// Unreadable naming the file and where it was read, with `said`.
    fn unreadable(&self, said: String) -> SeamError {
        SeamError::unreadable(&self.source, self.from.file(), Some(said))
    }
}

/// The audience as an answer names it.
fn audience_name(audience: &Audience) -> String {
    match audience {
        Audience::Acceptance => "acceptance".into(),
        Audience::Layout => "layout".into(),
        Audience::Channel(channel) => format!("the channel {channel}"),
        Audience::Upstream => "upstream packages".into(),
    }
}

/// The file's declared components, joined for an answer's words.
fn listed(components: &[ComponentName]) -> String {
    components
        .iter()
        .map(ComponentName::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The name a table of `section` takes for `name` in `component`:
/// `[<section>.<name>]` where no component is declared, and
/// `[<section>.<component>.<name>]` where one is, each as a file heads it: a
/// name that is no bare key, as a pattern's is, stands in quotes.
fn table_name(section: &str, component: &Option<ComponentName>, name: &str) -> String {
    let name = key(name);
    match component {
        None => format!("[{section}.{name}]"),
        Some(component) => format!("[{section}.{}.{name}]", key(component.as_str())),
    }
}

/// The words that a channel `name` is no channel in `component`, for the
/// table `table` naming it as `what`: held off by the givens where `off`.
fn unknown(
    table: &str,
    what: &str,
    name: &ChannelName,
    component: &Option<ComponentName>,
    off: bool,
) -> String {
    match (component, off) {
        (None, true) => format!(
            "{table} {what} {name}, which the givens hold off until [channels.{name}] is written, and a channel held off is no channel (C.10)"
        ),
        (Some(component), true) => format!(
            "{table} {what} {name}, which the givens hold off in {component} until [channels.{component}.{name}] is written, and a channel held off is no channel (C.10)"
        ),
        (None, false) => {
            format!("{table} {what} {name}, which the file neither declares, gives nor makes")
        }
        (Some(component), false) => format!(
            "{table} {what} {name}, which is no channel of {component}, and a channel is bound only within its component (125)"
        ),
    }
}

/// The article `noun` takes.
fn article(noun: &str) -> &'static str {
    if noun.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// The tables of `section` the file writes, each under the component it
/// is of: `[<section>.<name>]` where no component is declared,
/// `[<section>.<component>.<name>]` where some are, the component one
/// they declare (a-channel-is-its-component-and-its-name). A table of the
/// one form where the other is the file's, or under a component not
/// declared, is unreadable naming it and the form to use; `keys` are the
/// keys that mark a table as one of `section`'s own, `noun` what one is
/// called.
fn tables<T: serde::de::DeserializeOwned>(
    raw: &toml::Table,
    section: &str,
    noun: &str,
    keys: &Keys,
    components: &[ComponentName],
) -> Result<Vec<(Option<ComponentName>, String, String, T)>, String> {
    let read = |name: String, value: &toml::Value| -> Result<T, String> {
        let table = value
            .as_table()
            .ok_or_else(|| format!("{name} is not a table"))?;
        toml::Value::Table(table.clone())
            .try_into()
            .map_err(|e: toml::de::Error| format!("{name}: {}", e.message()))
    };
    let mut found = Vec::new();
    if components.is_empty() {
        for (key, value) in raw {
            if let Some(table) = value.as_table() {
                if let (false, Some(first)) = (keys::own(table, keys), table.keys().next()) {
                    return Err(format!(
                        "[{section}.{key}.{first}] names the component {key}, and {POLICY_FILE} declares no component: {} {noun} is declared as [{section}.<name>]",
                        article(noun)
                    ));
                }
            }
            let name = table_name(section, &None, key);
            found.push((None, key.clone(), name.clone(), read(name, value)?));
        }
        return Ok(found);
    }
    for (key, value) in raw {
        let named = ComponentName::new(key);
        let table = value
            .as_table()
            .ok_or_else(|| format!("[{section}.{key}] is not a table"))?;
        if components.contains(&named) {
            for (name, value) in table {
                let full = table_name(section, &Some(named.clone()), name);
                if !value.is_table() {
                    return Err(format!(
                        "[{section}.{key}] names {name}, which is no {noun}'s table: {} {noun} is declared as [{section}.<component>.<name>] where components are declared",
                        article(noun)
                    ));
                }
                found.push((
                    Some(named.clone()),
                    name.clone(),
                    full.clone(),
                    read(full, value)?,
                ));
            }
            continue;
        }
        if let Some(old) = table.get("component").and_then(toml::Value::as_str) {
            return Err(format!(
                "[{section}.{key}] names its component with component = \"{old}\", and {} {noun} of a component is declared as [{section}.{old}.{key}]",
                article(noun)
            ));
        }
        if table.is_empty() || table.keys().any(|key| keys.knows(key)) {
            return Err(format!(
                "[{section}.{key}] names no component, and {POLICY_FILE} declares {}: {} {noun} is declared as [{section}.<component>.<name>]",
                listed(components),
                article(noun)
            ));
        }
        let first = table.keys().next().map(String::as_str).unwrap_or_default();
        return Err(format!(
            "[{section}.{key}.{first}] names the component {key}, which {POLICY_FILE} does not declare; it declares {}",
            listed(components)
        ));
    }
    Ok(found)
}

/// The installations' tables `file` writes, as [`tables`] finds them, each
/// with its component, its name and its table's name, and after them each
/// release's table of an integration that is on, as an installation's; and
/// what else the integrations say
/// ([`integrations::turned`]).
fn installation_tables(
    file: &File,
    components: &[ComponentName],
) -> Result<(Vec<Installed>, Turned), String> {
    let mut found: Vec<Installed> = tables(
        &file.installations,
        "installations",
        "installation",
        &keys::INSTALLATION,
        components,
    )?;
    let (releases, turned) = integrations::turned(file, components, &found)?;
    found.extend(releases);
    Ok((found, turned))
}

/// Each list of installations a signer of `signers` names is in its form:
/// on a signer that may claim a report, not empty, and each entry an
/// installation `file` declares, written `<name>` where it declares no
/// component and `<component>.<name>` where it declares some
/// (a-report-signer-that-names-installations-counts-only-for-them);
/// otherwise the words that make the file unreadable, naming the signer's
/// table, `installations` and the entry. The installations' tables are
/// read only where a signer names a list, and one that breaks its form is
/// the words.
fn reporters_installations(file: &File, signers: &[NamedSigner]) -> Result<(), String> {
    let lists: Vec<(&NamedSigner, &Vec<String>)> = signers
        .iter()
        .filter_map(|s| Some((s, s.installations.as_ref()?)))
        .collect();
    if lists.is_empty() {
        return Ok(());
    }
    for (signer, list) in &lists {
        let at = format!("[signers.{}] installations", signer.id);
        if !signer.kinds.contains(&ClaimKind::Report) {
            return Err(format!(
                "{at} is on a signer whose kinds lack report, and the list narrows reports alone: name report among its kinds, or leave installations out"
            ));
        }
        if list.is_empty() {
            return Err(format!(
                "{at} is empty, and it would let the signer report nothing: name an installation, or leave the key out for every installation"
            ));
        }
    }
    let components = components(file);
    let (installed, turned) = installation_tables(file, &components)?;
    let declared: BTreeSet<String> = installed
        .into_iter()
        .map(|(component, name, ..)| match component {
            None => name,
            Some(component) => format!("{component}.{name}"),
        })
        .collect();
    let form = if components.is_empty() {
        "<name>, and the file declares no component"
    } else {
        "<component>.<name>, and the file declares components"
    };
    for (signer, list) in lists {
        if let Some(entry) = list.iter().find(|entry| !declared.contains(*entry)) {
            let (component, name) = match entry.split_once('.') {
                Some((component, name)) if !components.is_empty() => {
                    (Some(ComponentName::new(component)), name)
                }
                _ => (None, entry.as_str()),
            };
            if let Some(why) = turned.off.why(&component, name) {
                return Err(format!(
                    "[signers.{}] installations names {entry}, {why}",
                    signer.id
                ));
            }
            return Err(format!(
                "[signers.{}] installations names {entry}, which is no installation {POLICY_FILE} declares: an entry is written {form}",
                signer.id
            ));
        }
    }
    Ok(())
}

impl Givens {
    /// `text` read as the givens' fragment; unreadable naming the fragment
    /// with the words it could not be read with.
    pub fn read(text: &str) -> SeamResult<Givens> {
        Givens::parsed(text)
            .map_err(|said| SeamError::unreadable(&source(), GIVENS_NAME, Some(said)))
    }

    /// The fragment that timber ships.
    pub fn shipped() -> SeamResult<Givens> {
        Givens::read(GIVENS)
    }

    /// One given, `channel`: auto, bound to no other and in every component. A
    /// given channel is moved by each signer that may claim a promotion.
    pub(crate) fn one(channel: &ChannelName) -> Givens {
        let table = toml::Table::from_iter([("policy".to_string(), "auto".into())]);
        Givens {
            channels: toml::Table::from_iter([(channel.to_string(), table.into())]),
            expire_after: None,
        }
    }

    /// `text` read as the givens' fragment: only channels' tables,
    /// `[channels.<name>]`, each naming only the keys a given's table
    /// names, `held` among them, and `[cache]` as the file writes it
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed);
    /// otherwise the parser's words or the table that breaks it.
    fn parsed(text: &str) -> Result<Givens, String> {
        let mut top: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        if let Some(key) = top.keys().find(|key| *key != "channels" && *key != "cache") {
            return Err(format!(
                "the givens hold {key}, and they hold only channels' tables, [channels.<name>], and [cache]"
            ));
        }
        let expire_after = match top.remove("cache") {
            None => None,
            Some(toml::Value::Table(cache)) => {
                if let Some(key) = cache.keys().find(|key| *key != "expire_after") {
                    return Err(format!(
                        "the givens' [cache] names {key}, and [cache] holds expire_after alone"
                    ));
                }
                expire_after(&cache).map_err(|said| format!("the givens' {said}"))?
            }
            Some(_) => return Err("the givens' cache is not a table".into()),
        };
        let channels = match top.remove("channels") {
            None => toml::Table::new(),
            Some(toml::Value::Table(channels)) => channels,
            Some(_) => return Err("the givens' channels are not a table".into()),
        };
        for (name, value) in &channels {
            let table = value
                .as_table()
                .ok_or_else(|| format!("the givens' [channels.{name}] is not a table"))?;
            if let Some(key) = table.keys().find(|k| !GIVEN_KEYS.contains(&k.as_str())) {
                return Err(format!(
                    "the givens' [channels.{name}] names {key}, and a given's table names only {}",
                    GIVEN_KEYS.join(", ")
                ));
            }
            toml::Value::Table(table.clone())
                .try_into::<ChannelTable>()
                .map_err(|e| format!("the givens' [channels.{name}]: {}", e.message()))?;
        }
        Ok(Givens {
            channels,
            expire_after,
        })
    }

    /// Whether the fragment marks `name` held, so it is in force only
    /// where the repository writes its table.
    fn holds_off(&self, name: &str) -> bool {
        self.channels
            .get(name)
            .and_then(|t| t.get("held"))
            .and_then(toml::Value::as_bool)
            == Some(true)
    }
}

/// The seconds of `[cache]`'s `expire_after`, a length of time with no least
/// and no greatest, none where it writes none; otherwise the words that say
/// what to write
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
/// a-length-of-time-is-a-whole-number-and-one-unit).
fn expire_after(cache: &toml::Table) -> Result<Option<u64>, String> {
    let read = |text: &str| parse_duration(text, &DurationOptions::new());
    cache
        .get("expire_after")
        .map(|value| time_of("[cache]", "expire_after", value, read).map(|time| time.as_secs()))
        .transpose()
}

/// The table that names the commit of timber's action for its workflow.
const WORKFLOW: &str = "[workflow]";

/// `[workflow]`'s `action`, the full hash of a commit, 40 lowercase hex
/// digits; otherwise the words of what breaks it
/// (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).
fn action_of(workflow: &toml::Value) -> Result<ActionCommit, String> {
    let Some(table) = workflow.as_table() else {
        return Err(format!(
            "{WORKFLOW} is {workflow}, and it is a table that names action"
        ));
    };
    let full = |text: &str| {
        text.len() == 40
            && text
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    };
    match table.get("action") {
        None => Err(format!(
            "{WORKFLOW} names no action, the commit of timber's action by its full hash"
        )),
        Some(toml::Value::String(text)) if full(text) => Ok(ActionCommit::new(text.as_str())),
        Some(other) => Err(format!(
            "{WORKFLOW} action is {other}, and it is a commit's full hash of 40 lowercase hex digits"
        )),
    }
}

/// The table that says where the repository's keys are.
const SECRETS: &str = "[secrets]";

/// `[secrets]`, a table that holds `store` and `sign_in`, each in its form,
/// the walk having judged its keys ([`keys`]);
/// otherwise the words of what breaks it, which never repeat a value
/// of the wrong kind or an address, as either may hold a password
/// (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42,
/// no-credential-in-the-repository).
fn secrets_of(secrets: &toml::Value) -> Result<Secrets, String> {
    let Some(table) = secrets.as_table() else {
        return Err(format!(
            "{SECRETS} is no table, and it is one that names store and sign_in"
        ));
    };
    let store = match table.get("store") {
        None => {
            return Err(format!(
                "{SECRETS} names no store, the address where the repository's keys are"
            ))
        }
        Some(store) => store
            .as_str()
            .ok_or_else(|| format!("{SECRETS} store is no text, and it is one address"))?,
    };
    let sign_in = match table.get("sign_in") {
        None => {
            return Err(format!(
                "{SECRETS} names no sign_in, the names of what opens its store: a provider with a session of its own takes sign_in = []"
            ))
        }
        Some(names) => names
            .as_array()
            .and_then(|names| {
                names
                    .iter()
                    .map(|name| name.as_str().map(str::to_string))
                    .collect::<Option<Vec<_>>>()
            })
            .ok_or_else(|| format!("{SECRETS} sign_in is no list of names"))?,
    };
    Secrets::new(store, sign_in).map_err(|bad| format!("{SECRETS} {bad}"))
}

/// The components `file` declares, each by its name
/// (a-version-belongs-to-a-declared-component).
fn components(file: &File) -> Vec<ComponentName> {
    file.component.iter().map(|c| c.name.clone()).collect()
}

/// The components a channel may be of: each declared, or the one of the
/// repository where none is
/// (a-version-belongs-to-a-declared-component).
fn scopes(components: &[ComponentName]) -> Vec<Option<ComponentName>> {
    if components.is_empty() {
        vec![None]
    } else {
        components.iter().cloned().map(Some).collect()
    }
}

/// The fragment's table `given` laid beneath the table `written` the
/// repository writes for the same channel and component: each key the
/// repository writes replacing the fragment's alone, and the fragment's
/// key wherever it writes none; the fragment's `prereleases` left out
/// where the repository's `policy` makes the channel manual or its
/// `promotes_from` binds it, unless it writes its own, since only an auto
/// channel bound to none takes prereleases
/// (a-channel-is-its-component-and-its-name,
/// every-tools-policy-spells-a-gate-with-require-policy-and-approvers);
/// the fragment's `held` mark never in force.
fn laid(given: &toml::Table, written: Option<&toml::Table>) -> toml::Table {
    let mut table = given.clone();
    table.remove("held");
    let Some(written) = written else {
        return table;
    };
    let manual = written.get("policy").and_then(toml::Value::as_str) == Some("manual");
    if (manual || written.contains_key("promotes_from")) && !written.contains_key("prereleases") {
        table.remove("prereleases");
    }
    table.extend(written.clone());
    table
}

/// The table in force: `file` as written, with the fragment's table of
/// each channel `givens` holds laid beneath the repository's table of
/// that channel, `[channels.<name>]` where no component is declared and
/// `[channels.<component>.<name>]` in every component where some are; a
/// channel the fragment holds off laid only where the repository writes
/// its table, and kept aside as held otherwise. A table not of a
/// channel's form is left as written, for the resolution to name.
fn in_force<'a>(file: &'a File, givens: &Givens) -> InForce<'a> {
    let mut channels = file.channels.clone();
    let mut off = Vec::new();
    for scope in scopes(&components(file)) {
        let under = match &scope {
            None => Some(&mut channels),
            Some(component) => channels
                .entry(component.as_str())
                .or_insert_with(|| toml::Value::Table(toml::Table::new()))
                .as_table_mut(),
        };
        let Some(under) = under else {
            continue;
        };
        for (name, given) in &givens.channels {
            let Some(given) = given.as_table() else {
                continue;
            };
            let written = match under.get(name) {
                None => None,
                Some(toml::Value::Table(written)) => Some(written),
                Some(_) => continue,
            };
            let table = laid(given, written);
            if written.is_none() && givens.holds_off(name) {
                let id = ChannelId::new(scope.clone(), ChannelName::new(name));
                off.push((id, table_name("channels", &scope, name), table));
                continue;
            }
            under.insert(name.clone(), toml::Value::Table(table));
        }
    }
    InForce {
        file,
        channels,
        givens: givens.channels.keys().cloned().collect(),
        held: givens
            .channels
            .keys()
            .filter(|n| givens.holds_off(n))
            .cloned()
            .collect(),
        off,
    }
}

/// How the table `full` in force says its channel moves, in the gate's
/// words (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
/// a-channel-is-its-component-and-its-name): its `policy`, `auto` where
/// it writes none, as an installation's is; bound where it names
/// `promotes_from`; and, for an auto channel bound to no other, prereleases
/// too where it names `prereleases = true`. A policy word other than `auto` or `manual`, and `prereleases` on a
/// manual channel or one bound to another, which takes no version from a
/// publish of its own choosing (37), are the words that make the file
/// unreadable.
fn gate_of(full: &str, keys: &ChannelTable) -> Result<Movement, String> {
    let policy = match keys.policy.as_deref() {
        None | Some("auto") => PromotionPolicy::Auto,
        Some("manual") => PromotionPolicy::Manual,
        Some(other) => {
            return Err(format!(
                "{full} names the policy {other}, and a channel's policy is auto or manual (C.10)"
            ))
        }
    };
    if keys.prereleases.is_some() {
        let takes = match (&keys.promotes_from, policy) {
            (Some(to), _) => Some(format!(
                "this one is bound to {to} and takes only what {to} held"
            )),
            (None, PromotionPolicy::Manual) => {
                Some("this one is manual and takes no version from a publish".to_string())
            }
            (None, PromotionPolicy::Auto) => None,
        };
        if let Some(takes) = takes {
            return Err(format!(
                "{full} names prereleases, and only an auto channel bound to no other takes prereleases: {takes} (37, C.10)"
            ));
        }
    }
    Ok(Movement {
        policy,
        promotes_from: keys.promotes_from.clone(),
        after: vec![],
        soak_time: None,
        prereleases: keys.prereleases == Some(true),
    })
}

/// The approvers the table `full` names, each a team of the account
/// written `@<name>`, since a file names a gate's approvers as teams and
/// never a person (every-gate-names-its-approvers-as-members), and the
/// list never empty, since an empty one would read as naming no one; none
/// where it names none.
fn approvers_of(full: &str, approvers: &Option<Vec<String>>) -> Result<Vec<Team>, String> {
    let Some(approvers) = approvers else {
        return Ok(Vec::new());
    };
    if approvers.is_empty() {
        return Err(format!(
            "{full} names no approver, and an empty approvers would read as naming no one; leave it out for any member that may claim a promotion (C.10)"
        ));
    }
    approvers
        .iter()
        .map(|approver| {
            Team::parse(approver).ok_or_else(|| {
                format!(
                    "{full} names the approver {approver}, which is no team: approvers names teams of the account, each as @<name>, and never a person (C.10)"
                )
            })
        })
        .collect()
}

/// Every channel of the table in force, by its identity, and every
/// installation as the policy answers it, in one pass shared by the
/// channels listed, one channel's policy and the installations, in six
/// steps: the components; the channels' tables; how each table moves and
/// who may ask for it; the installations, their targets and the channels
/// their words make; a table under a made channel read as a line under
/// it; and every binding, and every installation's channel, within its
/// component and in no cycle (a-channel-is-its-component-and-its-name). A
/// channel held off is no channel. The first that breaks is the words
/// that make the file unreadable, naming its table.
fn resolve(table: &InForce) -> Result<Resolution, String> {
    // 1: the components, or none.
    let components = components(table.file);
    let scopes = scopes(&components);

    // 2: the channels' tables.
    let written: Vec<(Option<ComponentName>, String, String, ChannelTable)> = tables(
        &table.channels,
        "channels",
        "channel",
        &keys::CHANNEL,
        &components,
    )?;

    // 3: a table whose name ends in `/*` is a channel pattern, read for
    // its branches and never a channel, a gate that it writes kept to be told
    // (each-bolt-moves-an-alpha-channel-of-its-own); every other table
    // in force names no branches, moves as it says
    // (a-channel-is-its-component-and-its-name), names no key that would
    // switch a channel on or off, and names as approvers only teams
    // (every-gate-names-its-approvers-as-members).
    let stays: Vec<&str> = table
        .givens
        .iter()
        .filter(|n| !table.held.contains(*n))
        .map(String::as_str)
        .collect();
    let mut tables_of: Vec<(
        ChannelId,
        String,
        ChannelTable,
        Movement,
        Vec<InstallationName>,
    )> = Vec::new();
    let mut patterns: Vec<ChannelPattern> = Vec::new();
    let mut gated: Vec<(ChannelPattern, String)> = Vec::new();
    for (component, name, full, keys) in written {
        if name.ends_with(PATTERN_END) {
            let pattern = pattern_of(component, &name, &keys.branches)?;
            if let Some(key) = gate_key(&keys) {
                let said = format!(
                    "{full} names {key}, and a channel that a pattern makes has no gate of its own: it moves by each publish of its branch, once the version meets [acceptance] (C.10)"
                );
                gated.push((pattern.clone(), said));
            } else if keys.prereleases == Some(false) {
                let said = format!(
                    "{full} names prereleases = false, and each version that moves a channel of a pattern is a prerelease: write prereleases = true, or take the line out"
                );
                gated.push((pattern.clone(), said));
            }
            patterns.push(pattern);
            continue;
        }
        if keys.branches.is_some() {
            return Err(format!(
                "{full} names branches, and only a channel pattern, a table whose name ends in /*, names branches"
            ));
        }
        let key = match (keys.held, keys.on) {
            (Some(_), _) => Some("held"),
            (None, Some(_)) => Some("on"),
            (None, None) => None,
        };
        if let Some(key) = key {
            return Err(format!(
                "{full} names {key}, and writing a channel's table is the one switch that turns it on: no key turns a channel on or off, and nothing turns {} off (C.10)",
                stays.join(" or ")
            ));
        }
        let moves = gate_of(&full, &keys)?;
        approvers_of(&full, &keys.approvers)?;
        let followers_see = followers_of(&full, &keys.followers_see)?;
        tables_of.push((
            ChannelId::new(component, ChannelName::new(&name)),
            full,
            keys,
            moves,
            followers_see,
        ));
    }

    // 4: the repository's definitions of adapters, each carried as
    // written with the installations whose target names it
    // (timber-meets-each-system-through-an-adapter); then the
    // installations, and the channels their words make
    // (an-environment-that-waits-converges-only-by-a-promotion).
    let adapters = adapters_of(&table.file.adapters)?;
    let build = codebuild_of(&table.file.ci)?;
    let (installations, turned) = installation_tables(table.file, &components)?;
    let mut follows: Vec<(String, Option<ComponentName>, ChannelName)> = Vec::new();
    let mut made: BTreeMap<ChannelId, Made> = BTreeMap::new();
    let mut declared: Vec<DeclaredInstallation> = Vec::new();
    for scope in &scopes {
        let of: BTreeMap<&str, (&String, &InstallationTable)> = installations
            .iter()
            .filter(|(c, ..)| c == scope)
            .map(|(_, name, table, inst)| (name.as_str(), (table, inst)))
            .collect();
        for (name, (inst_table, inst)) in &of {
            let channel = inst
                .channel
                .clone()
                .ok_or_else(|| format!("{inst_table} names no channel"))?;
            let manual = match inst.policy.as_deref() {
                None | Some("auto") => false,
                Some("manual") => true,
                Some(other) => {
                    return Err(format!(
                        "{inst_table} names the policy {other}, and an installation's policy is auto or manual"
                    ))
                }
            };
            if !manual && inst.approvers.is_some() {
                return Err(format!(
                    "{inst_table} names approvers, and only a manual installation waits on a yes: no one says yes to an installation whose policy is auto (C.10)"
                ));
            }
            let target = target_of(inst_table, &inst.target, &adapters)?;
            let applied_by = applied_by_of(inst_table, &inst.runs)?;
            if let Some(AppliedBy::Ci(service)) = &applied_by {
                build_named(inst_table, service, &build)?;
            }
            let setup = setup_of(inst_table, &inst.setup, &applied_by)?;
            let address = address_of(inst_table, &inst.address)?;
            follows.push(((*inst_table).clone(), scope.clone(), channel.clone()));
            let approvers = approvers_of(inst_table, &inst.approvers)?;
            let agents = agents_of(inst_table, &inst.agents, &approvers)?;
            let bound = if !inst.after.is_empty() {
                Some(after(&of, name, inst_table, inst, scope, &turned.off)?)
            } else if manual {
                Some(channel.clone())
            } else {
                None
            };
            if bound.is_none() && inst.require.is_some() {
                return Err(format!(
                    "{inst_table} names require, and {name} makes no channel: the channel it follows, {channel}, names what a move into it requires (C.10)"
                ));
            }
            let soak_time = match &inst.soak_time {
                Some(_) if inst.after.is_empty() => {
                    return Err(format!(
                        "{inst_table} names soak_time, and names no after: a soak time is how long each installation an after names runs a version before {name}'s channel moves to it (C.10)"
                    ))
                }
                Some(written) => Some(time_of(
                    inst_table,
                    "soak_time",
                    written,
                    SoakTime::parse,
                )?),
                None => None,
            };
            let followed = match bound {
                None => ChannelId::new(scope.clone(), channel),
                Some(bound) => {
                    if table.givens.contains(*name) {
                        return Err(format!(
                            "{inst_table} makes a channel named {name}, which the givens hold, held off or not (C.10)"
                        ));
                    }
                    let own = ChannelId::new(scope.clone(), ChannelName::new(*name));
                    made.insert(
                        own.clone(),
                        Made {
                            table: (*inst_table).clone(),
                            to: bound,
                            approvers: approvers.clone(),
                            after: inst.after.iter().map(InstallationName::new).collect(),
                            require: inst.require.clone().unwrap_or_default(),
                            soak_time,
                        },
                    );
                    own
                }
            };
            declared.push(DeclaredInstallation {
                name: InstallationName::new(*name),
                channel: followed,
                waits: manual,
                approvers,
                target,
                applied_by,
                setup,
                address,
                agents,
            });
        }
    }

    // 5: a table under a made channel is a line under it, which may
    // restate its policy and its binding and never changes how it moves,
    // and names no approvers, its installation's words saying both, so it
    // takes its installation's policy and approvers, and carries its
    // claims and the installations its followers see, which change
    // nothing of how it moves; every
    // other is the channel it says, naming approvers only where it is
    // manual, since only a manual channel waits for an approval
    // (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
    let mut resolved: BTreeMap<ChannelId, Resolved> = BTreeMap::new();
    let off: BTreeSet<ChannelId> = table.off.iter().map(|(id, ..)| id.clone()).collect();
    let mut lines: BTreeMap<ChannelId, (String, Vec<Entry>, Vec<InstallationName>)> =
        BTreeMap::new();
    for (id, full, keys, moves, followers_see) in tables_of {
        if let Some(
            made @ Made {
                table: inst_table,
                to,
                ..
            },
        ) = made.get(&id)
        {
            let restates = keys.promotes_from.as_ref().is_none_or(|b| b == to);
            if !restates {
                return Err(format!(
                    "{full} would change how {} moves, and {} is bound to {to} by its installation's words: a line under a channel an installation makes never changes how it moves (C.10)",
                    id.name, id.name
                ));
            }
            if let Some(written) = keys.policy.as_deref() {
                if written != made.policy().to_string() {
                    return Err(format!(
                        "{full} names the policy {written}, and {} is {} by {inst_table}'s words: a line under a channel an installation makes never changes how it moves (C.10)",
                        id.name,
                        made.policy()
                    ));
                }
            }
            if keys.prereleases.is_some() {
                return Err(format!(
                    "{full} names prereleases, and {}, a channel {inst_table} makes, takes only what {to} held: a line under a channel an installation makes never changes how it moves (37, C.10)",
                    id.name
                ));
            }
            if keys.approvers.is_some() {
                return Err(format!(
                    "{full} names approvers, and who may ask for {}, a channel its installation makes, is written on {inst_table} and never on the channel it makes (C.10)",
                    id.name
                ));
            }
            check_times_of(&full, &id.name, &keys, Some(to))?;
            lines.insert(id, (full, keys.require, followers_see));
            continue;
        }
        if moves.policy == PromotionPolicy::Auto && keys.approvers.is_some() {
            return Err(format!(
                "{full} names approvers, and only a manual channel waits for an approval: no one approves a promotion of an auto channel, and any member that may claim a promotion signs a person's move of it (C.10)"
            ));
        }
        check_times_of(&full, &id.name, &keys, moves.promotes_from.as_ref())?;
        let origin = if table.givens.contains(id.name.as_str()) {
            Origin::Given
        } else {
            Origin::Declared
        };
        resolved.insert(
            id,
            Resolved {
                moves,
                followers_see,
                origin,
                approvers: approvers_of(&full, &keys.approvers)?,
                require: vec![(full.clone(), keys.require)],
                table: full,
            },
        );
    }
    for (id, made) in made {
        let policy = made.policy();
        let Made {
            table: inst_table,
            to,
            approvers,
            after,
            require: own,
            soak_time,
        } = made;
        // Its installation's claims first, then its line's.
        let mut require = vec![(inst_table.clone(), own)];
        let (table, followers_see) = match lines.remove(&id) {
            Some((line, written, followers_see)) => {
                require.push((line.clone(), written));
                (line, followers_see)
            }
            None => (inst_table, Vec::new()),
        };
        resolved.insert(
            id,
            Resolved {
                moves: Movement {
                    policy,
                    promotes_from: Some(to),
                    after,
                    soak_time,
                    prereleases: false,
                },
                followers_see,
                origin: Origin::Made,
                table,
                require,
                approvers,
            },
        );
    }

    // 6: every binding, and every installation's channel, names a channel
    // of its component in force
    // (a-channel-is-its-component-and-its-name), no binding is a
    // cycle, and every installation a channel's followers see is one of
    // its component the file declares, whichever channel it follows
    // (a-follow-carries-where-the-publisher-runs-each-version).
    for (id, entry) in &resolved {
        for seen in &entry.followers_see {
            let declares = declared
                .iter()
                .any(|d| d.name == *seen && d.channel.component == id.component);
            if !declares {
                if let Some(why) = turned.off.why(&id.component, seen.as_str()) {
                    return Err(format!(
                        "{} names {seen} in followers_see, {why}",
                        entry.table
                    ));
                }
                return Err(match &id.component {
                    None => format!(
                        "{} names {seen} in followers_see, which [installations] does not declare",
                        entry.table
                    ),
                    Some(c) => format!(
                        "{} names {seen} in followers_see, which is no installation of {c}",
                        entry.table
                    ),
                });
            }
        }
    }
    // A test on an installation, or a soak, is required of an installation
    // the file declares in the channel's component, whichever channel it
    // follows, and never by an auto channel bound to no other, which
    // takes each publish at once, before any installation runs the
    // version (C.10, stable-moves-once-every-requirement-of-its-policy-holds).
    // A check is never required by such a channel either, which takes the
    // publish before a check of the version runs
    // (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    for (id, entry) in &resolved {
        let takes_each_publish =
            entry.moves.policy == PromotionPolicy::Auto && entry.moves.promotes_from.is_none();
        for (table, entries) in &entry.require {
            for required in entries {
                if required.kind == ClaimKind::Check && takes_each_publish {
                    let named = match &required.check {
                        Some(check) => format!("the check {check}"),
                        None => "a check".into(),
                    };
                    return Err(format!(
                        "{table} requires {named}, and {} is auto and bound to no channel: it takes each publish at once, before a check of the version runs, so it requires none; a manual channel or one bound to another may",
                        id.name
                    ));
                }
                let (Some(asked), Some(installation)) =
                    (required.of_installation(), &required.installation)
                else {
                    continue;
                };
                if takes_each_publish {
                    return Err(format!(
                        "{table} requires {asked}, and {} is auto and bound to no channel: it takes each publish at once, before any installation runs the version, so it requires nothing of an installation (C.10)",
                        id.name
                    ));
                }
                let declares = declared
                    .iter()
                    .any(|d| d.name == *installation && d.channel.component == id.component);
                if !declares {
                    if let Some(why) = turned.off.why(&id.component, installation.as_str()) {
                        return Err(format!("{table} requires {asked}, {why}"));
                    }
                    return Err(match &id.component {
                        None => format!(
                            "{table} requires {asked}, and [installations] does not declare {installation}"
                        ),
                        Some(c) => format!(
                            "{table} requires {asked}, and {installation} is no installation of {c}"
                        ),
                    });
                }
            }
        }
    }
    let known = |id: &ChannelId| resolved.contains_key(id);
    for (inst_table, scope, channel) in &follows {
        let id = ChannelId::new(scope.clone(), channel.clone());
        // A preview follows the pattern that makes each bolt's channel
        // (a-bolts-preview-is-deployed-by-timber-or-run-by-sluice-as-its-installation-says).
        let of_a_pattern = patterns
            .iter()
            .any(|p| p.component == *scope && p.name == channel.as_str());
        if !known(&id) && !of_a_pattern {
            return Err(unknown(
                inst_table,
                "follows",
                channel,
                scope,
                off.contains(&id),
            ));
        }
    }
    for (id, entry) in &resolved {
        let Some(to) = &entry.moves.promotes_from else {
            continue;
        };
        let target = ChannelId::new(id.component.clone(), to.clone());
        if !known(&target) {
            return Err(unknown(
                &entry.table,
                "is bound to",
                to,
                &id.component,
                off.contains(&target),
            ));
        }
    }
    for (id, entry) in &resolved {
        let mut path = vec![id.name.to_string()];
        let mut at = id.clone();
        while let Some(to) = resolved
            .get(&at)
            .and_then(|r| r.moves.promotes_from.as_ref())
        {
            path.push(to.to_string());
            at = ChannelId::new(id.component.clone(), to.clone());
            if at == *id {
                return Err(format!(
                    "{} is bound in a cycle, {}, and no version could ever reach it (37)",
                    entry.table,
                    path.join(" to ")
                ));
            }
            if path.len() > resolved.len() {
                break;
            }
        }
    }
    // 7: a registry holds a declared component's channel `<name>` and
    // its version `<component>:<tag>` as tags of one repository, so no
    // channel's name reads as a tag of its component's versions, the
    // component's prefix and a version
    // (a-channels-store-name-is-made-by-the-seams-one-function).
    for (id, entry) in &resolved {
        let Some(component) = &id.component else {
            continue;
        };
        let Some(prefix) = table
            .file
            .component
            .iter()
            .find(|c| c.name == *component)
            .map(|c| c.prefix.as_str())
        else {
            continue;
        };
        let name = id.name.as_str();
        let Some(version) = name
            .strip_prefix(prefix)
            .and_then(|rest| semver::Version::parse(rest).ok())
        else {
            continue;
        };
        return Err(format!(
            "{} names a channel {name} of {component}, which reads as the tag {name} of version {version} of {component}, whose tags carry the prefix {prefix}: a registry holds a component's channel and its versions as tags of one repository, so a channel never shares a version's tag (C.1)",
            entry.table
        ));
    }
    declared.sort_by(|a, b| (&a.channel.component, &a.name).cmp(&(&b.channel.component, &b.name)));
    patterns.sort_by(|a, b| (&a.name, &a.component).cmp(&(&b.name, &b.component)));
    Ok(Resolution {
        channels: resolved,
        installations: declared,
        patterns,
        gated,
        tools: turned.tools,
    })
}

/// The end of a channel pattern's name, such as `alpha/*`, and of the
/// branches it names, such as `bolt/*`
/// (each-bolt-moves-an-alpha-channel-of-its-own).
const PATTERN_END: &str = "/*";

/// The form a channel pattern's `branches` takes, as an answer that
/// refuses one says it.
const BRANCHES_FORM: &str = "a channel pattern names in branches the branches whose merges move it, one string <prefix>/* such as \"bolt/*\", whose prefix is one or more segments of letters, digits, -, _ and ., none . or .., joined by /";

/// The channel pattern `name` of `component`, a name ending in `/*`, and
/// the branches its table's `branches` names: one string `<prefix>/*`
/// whose prefix is one or more segments of letters, digits, `-`, `_` and
/// `.`, none `.` or `..`, joined by `/`
/// (each-bolt-moves-an-alpha-channel-of-its-own). A name holding a `*`
/// before its `/*`, no `branches`, or `branches` of another form are the
/// words that make the file unreadable, naming the pattern's table.
fn pattern_of(
    component: Option<ComponentName>,
    name: &str,
    branches: &Option<toml::Value>,
) -> Result<ChannelPattern, String> {
    let full = pattern_table(&component, name);
    let stem = name.strip_suffix(PATTERN_END).unwrap_or(name);
    if stem.contains('*') {
        return Err(format!(
            "{full} names a channel pattern with a * before its /*, and a channel pattern's name is a name and /*, such as alpha/*"
        ));
    }
    let Some(branches) = branches else {
        return Err(format!("{full} names no branches, and {BRANCHES_FORM}"));
    };
    let text = branches
        .as_str()
        .filter(|text| branch_pattern(text))
        .ok_or_else(|| format!("{full} names branches = {branches}, and {BRANCHES_FORM}"))?;
    Ok(ChannelPattern {
        component,
        name: name.to_string(),
        branches: BranchPattern::new(text),
    })
}

/// The table of the channel pattern `name` of `component`, as a file heads it.
fn pattern_table(component: &Option<ComponentName>, name: &str) -> String {
    table_name("channels", component, name)
}

/// The first key of a pattern's table that would gate a channel, none where it
/// writes none. A pattern's channel takes none of them, and a gate that a file
/// writes and nothing holds would let through what its author stopped.
fn gate_key(keys: &ChannelTable) -> Option<&'static str> {
    let written = [
        ("require", !keys.require.is_empty()),
        (
            "policy",
            keys.policy.as_deref().is_some_and(|p| p != "auto"),
        ),
        ("promotes_from", keys.promotes_from.is_some()),
        ("approvers", keys.approvers.is_some()),
    ];
    written
        .into_iter()
        .find_map(|(key, is_written)| is_written.then_some(key))
}

/// Whether `text` is in a channel pattern's `branches` form: a prefix of
/// one or more segments of ASCII letters, digits, `-`, `_` and `.`, none
/// `.` or `..`, joined by `/`, and then `/*`.
fn branch_pattern(text: &str) -> bool {
    text.strip_suffix(PATTERN_END).is_some_and(plain_name)
}

/// The form an installation's `target` takes, as an answer that refuses
/// one says it.
const TARGET_FORM: &str = "an installation's target is a table of one key, the adapter it is reached through, whose value is that adapter's own table, its settings and its credentials (C.10)";

/// The form `[adapters]` takes, as an answer that refuses one says it.
const ADAPTERS_FORM: &str =
    "[adapters] is a table of tables, each the definition of the adapter it is named for";

/// The repository's definitions of adapters, by name, each its table as
/// written in its JSON form, judged here in what it says of keys alone, since
/// it may make nothing ([`makes_nothing`]): the target made from it reads the
/// rest (timber-meets-each-system-through-an-adapter). None where
/// the file writes no `[adapters]`. An `[adapters]` that is no table, or
/// an `[adapters.<name>]` that is no table, is the words that make the
/// file unreadable, naming that table.
fn adapters_of(
    adapters: &Option<toml::Value>,
) -> Result<BTreeMap<String, serde_json::Value>, String> {
    let Some(adapters) = adapters else {
        return Ok(BTreeMap::new());
    };
    let adapters = adapters
        .as_table()
        .ok_or_else(|| format!("[adapters] is no table, and {ADAPTERS_FORM}"))?;
    adapters
        .iter()
        .map(|(name, definition)| {
            let table = format!("[adapters.{name}]");
            let written = definition
                .as_table()
                .ok_or_else(|| format!("{table} is no table, and {ADAPTERS_FORM}"))?;
            makes_nothing(name, written).map_err(|not| format!("{} {}", not.table, not.said))?;
            let json = json_of(definition, &|n| {
                format!("{table} holds {n}, a number a definition cannot carry")
            })?;
            Ok((name.clone(), json))
        })
        .collect()
}

/// The target the installation's table `table` names in `target`: the
/// adapter its one key names, that key's table, the target's own
/// settings, carried as written and read nothing of here, since the
/// target alone reads them (timber-keeps-no-credential,
/// the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy),
/// and the repository's definition of that adapter among `adapters`,
/// where the file writes one (timber-meets-each-system-through-an-adapter);
/// none where it names no target. A `target` that is no table, that names
/// no adapter or several, or whose adapter's value is no table, is the
/// words that make the file unreadable, naming the table and `target`.
fn target_of(
    table: &str,
    target: &Option<toml::Value>,
    adapters: &BTreeMap<String, serde_json::Value>,
) -> Result<Option<TargetTable>, String> {
    let Some(target) = target else {
        return Ok(None);
    };
    let target = target
        .as_table()
        .ok_or_else(|| format!("{table} names target, which is no table, and {TARGET_FORM}"))?;
    let keys: Vec<(&String, &toml::Value)> = target.iter().collect();
    let (adapter, value) = match keys.as_slice() {
        [one] => *one,
        [] => {
            return Err(format!(
                "{table} names target with no adapter in it, and {TARGET_FORM}"
            ))
        }
        several => {
            let named: Vec<String> = several.iter().map(|(k, _)| format!("target.{k}")).collect();
            return Err(format!(
                "{table} names {}, and {TARGET_FORM}",
                named.join(" and ")
            ));
        }
    };
    if !value.is_table() {
        return Err(format!(
            "{table} names target.{adapter}, which is no table, and {TARGET_FORM}"
        ));
    }
    Ok(Some(TargetTable {
        profile: TargetProfile::new(adapter),
        settings: settings_of(table, adapter, value)?,
        definition: adapters.get(adapter).cloned(),
    }))
}

/// The keys that an installation's `runs` takes, and those of
/// `[publish]`'s: a preview runs a version and publishes none
/// (an-apply-runs-wherever-the-operator-binds-it,
/// a-publish-names-what-runs-it-as-an-apply-does).
const APPLIES: [&str; 4] = ["ci", "kind", "schedule", PREVIEW];
const STARTS: [&str; 3] = ["ci", "kind", "schedule"];

/// The key of a `runs` that names what runs a preview.
const PREVIEW: &str = "preview";

/// The CI service that is the repository's own GitHub Actions.
pub const GITHUB_ACTIONS: &str = "github-actions";

/// The CI service that is a build in the team's own AWS account, whose
/// project and region are `[ci.codebuild]`'s.
pub const CODEBUILD: &str = "codebuild";

/// The CI services that a `ci` binding names.
const CI_SERVICES: [&str; 2] = [GITHUB_ACTIONS, CODEBUILD];

/// The form of a `runs` that takes the keys `takes`, as an answer that
/// refuses one says it.
fn runs_form(takes: &[&str]) -> String {
    let (last, most) = takes.split_last().expect("a runs takes a key");
    format!(
        "a binding is runs with one of {} or {last}, whose value is a name, and names no workflow, token or host",
        most.join(", ")
    )
}

/// The one key of the `runs` that the table `table` names, one of `takes`,
/// with its name as written. A kind's
/// name is flume's to read, a scheduler's a person's, and a preview's the
/// program's that answers to it, so none is judged here but for being empty; a `ci` names a service in
/// [`CI_SERVICES`]
/// (an-apply-runs-wherever-the-operator-binds-it). A `runs` that is no
/// table, names a key but those of `takes`, names none or several, or whose
/// value is no name, is the words that make the file unreadable, naming
/// the table and `runs` or its key.
fn binding_of<'a>(
    table: &str,
    runs: &'a toml::Value,
    takes: &[&str],
) -> Result<(&'a str, &'a str), String> {
    let form = runs_form(takes);
    let runs = runs
        .as_table()
        .ok_or_else(|| format!("{table} names runs, which is no table, and {form}"))?;
    let keys: Vec<(&String, &toml::Value)> = runs.iter().collect();
    let (key, value) = match keys.as_slice() {
        [one] => *one,
        [] => {
            return Err(format!(
                "{table} names runs with no binding in it, and {form}"
            ))
        }
        several => {
            let named: Vec<String> = several.iter().map(|(k, _)| format!("runs.{k}")).collect();
            return Err(format!("{table} names {}, and {form}", named.join(" and ")));
        }
    };
    if !takes.contains(&key.as_str()) {
        return Err(format!("{table} names runs.{key}, and {form}"));
    }
    let name = value
        .as_str()
        .ok_or_else(|| format!("{table} names runs.{key}, which is no name, and {form}"))?;
    if name.is_empty() {
        return Err(format!(
            "{table} names runs.{key} with an empty name, and {form}"
        ));
    }
    if key == "ci" && !CI_SERVICES.contains(&name) {
        return Err(format!(
            "{table} names the CI service {name}, which nothing here starts: runs.ci names {}, a CI service that nothing here starts is bound as a schedule, and {form}",
            CI_SERVICES.join(" or ")
        ));
    }
    Ok((key, name))
}

/// What runs the apply of the installation whose table `table` names
/// `runs`, by [`binding_of`]; none where it names no `runs`, which nothing
/// starts.
fn applied_by_of(table: &str, runs: &Option<toml::Value>) -> Result<Option<AppliedBy>, String> {
    let Some(runs) = runs else {
        return Ok(None);
    };
    let (key, name) = binding_of(table, runs, &APPLIES)?;
    let name = name.to_string();
    Ok(Some(match key {
        "ci" => AppliedBy::Ci(name),
        "kind" => AppliedBy::Kind(name),
        PREVIEW => AppliedBy::Preview(name),
        _ => AppliedBy::Schedule(name),
    }))
}

/// The table that names what starts a publish, and its one key.
const PUBLISH: &str = "[publish]";

/// The table that names the build in AWS, and its keys.
const CI_CODEBUILD: &str = "[ci.codebuild]";
const PROJECT: &str = "project";
const REGION: &str = "region";
const CODEBUILD_KEYS: [&str; 2] = [PROJECT, REGION];

/// What starts a publish by `file`, and the build in AWS that it names, the
/// walk having judged the keys of both tables ([`keys`]); otherwise the
/// words of what breaks either
/// (a-publish-names-what-runs-it-as-an-apply-does).
fn release_of(file: &File) -> Result<ReleaseBinding, String> {
    let codebuild = codebuild_of(&file.ci)?;
    let Some(publish) = &file.publish else {
        return Ok(ReleaseBinding {
            publish: None,
            codebuild,
        });
    };
    let table = publish
        .as_table()
        .ok_or_else(|| format!("{PUBLISH} is no table, and it is one that names runs"))?;
    let runs = table
        .get("runs")
        .ok_or_else(|| format!("{PUBLISH} names no runs, and {}", runs_form(&STARTS)))?;
    let (key, name) = binding_of(PUBLISH, runs, &STARTS)?;
    let name = name.to_string();
    let publish = match key {
        "ci" => {
            build_named(PUBLISH, &name, &codebuild)?;
            StartedBy::Ci(name)
        }
        "kind" => StartedBy::Kind(name),
        _ => StartedBy::Schedule(name),
    };
    Ok(ReleaseBinding {
        publish: Some(publish),
        codebuild,
    })
}

/// The words that refuse the binding of the table `table` to the CI service
/// `service` where that is `codebuild` and the file names no `build`.
fn build_named(table: &str, service: &str, build: &Option<CodeBuild>) -> Result<(), String> {
    if service == CODEBUILD && build.is_none() {
        return Err(format!(
            "{table} names the CI service {CODEBUILD}, and the file holds no {CI_CODEBUILD}, the table that names the build's project and region"
        ));
    }
    Ok(())
}

/// `[ci.codebuild]`, the project and the region of a build in the team's own
/// AWS account, each as written and in AWS's own form; none where `ci`, the
/// file's `[ci]`, holds no such table; otherwise the words of what breaks
/// it. It alone knows the table's two keys and their forms.
fn codebuild_of(ci: &Option<toml::Value>) -> Result<Option<CodeBuild>, String> {
    let Some(ci) = ci else {
        return Ok(None);
    };
    let ci = ci
        .as_table()
        .ok_or_else(|| format!("[ci] is no table, and it is one that holds {CODEBUILD}"))?;
    let Some(build) = ci.get(CODEBUILD) else {
        return Ok(None);
    };
    let build = build.as_table().ok_or_else(|| {
        format!("{CI_CODEBUILD} is no table, and it is one that names {PROJECT} and {REGION}")
    })?;
    let named = |key: &str, form: &str, holds: fn(&str) -> bool| match build.get(key) {
        None => Err(format!("{CI_CODEBUILD} names no {key}, {form}")),
        Some(toml::Value::String(name)) if holds(name) => Ok(name.clone()),
        Some(other) => Err(format!("{CI_CODEBUILD} {key} is {other}, and it is {form}")),
    };
    Ok(Some(CodeBuild {
        project: named(
            PROJECT,
            "the build project's name of 2 to 150 letters, digits, - and _ that begins with a letter or a digit",
            is_project,
        )?,
        region: named(
            REGION,
            "the name of the project's AWS region, such as us-west-2",
            is_region,
        )?,
    }))
}

/// Whether `name` is of the form of a CodeBuild project's name.
fn is_project(name: &str) -> bool {
    (2..=150).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Whether `name` is of the form of an AWS region's name: two words or more
/// of lowercase letters and then a number, joined by `-`.
fn is_region(name: &str) -> bool {
    let parts: Vec<&str> = name.split('-').collect();
    let Some((number, words)) = parts.split_last() else {
        return false;
    };
    let of =
        |part: &str, holds: fn(&u8) -> bool| !part.is_empty() && part.as_bytes().iter().all(holds);
    words.len() >= 2
        && words.iter().all(|word| of(word, u8::is_ascii_lowercase))
        && of(number, u8::is_ascii_digit)
}

/// The form an installation's `setup` takes, as an answer that refuses one
/// says it, the form a sluice pool's `setup` takes
/// (a-pool-names-the-setup-of-its-machines).
const SETUP_FORM: &str =
    "a setup is one name or a list of names in the order of their install, each named once";

/// The setup of the installation whose table `table` names `setup`, the
/// names in the order of their install, each as written; none where it
/// names no `setup` or `setup = []`
/// (an-installation-applied-in-ci-names-its-setup). It judges a name by
/// its form alone, since timber's action, which installs each setup,
/// knows which it installs. A `setup` that is no name and no list, an
/// empty name, a list holding anything but a name, or one naming a setup
/// twice is the words that make the file unreadable, naming the table
/// and `setup`, and the name where it is named twice; and names on an
/// installation that `github-actions` does not apply are refused, as a
/// kind's host and a scheduler's machine keep their own tools and a build's
/// image holds its own.
fn setup_of(
    table: &str,
    setup: &Option<toml::Value>,
    applied_by: &Option<AppliedBy>,
) -> Result<Vec<SetupName>, String> {
    let Some(setup) = setup else {
        return Ok(vec![]);
    };
    let written: Vec<&str> = match setup {
        toml::Value::String(name) => vec![name.as_str()],
        toml::Value::Array(items) => items
            .iter()
            .map(|item| {
                item.as_str().ok_or_else(|| {
                    format!("{table} names setup holding what is no name, and {SETUP_FORM}")
                })
            })
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(format!(
                "{table} names setup, which is no name and no list of names, and {SETUP_FORM}"
            ))
        }
    };
    let mut names: Vec<SetupName> = Vec::new();
    for name in written {
        if name.is_empty() {
            return Err(format!(
                "{table} names setup with an empty name, and {SETUP_FORM}"
            ));
        }
        let name = SetupName::new(name);
        if names.contains(&name) {
            return Err(format!(
                "{table} names setup with {} twice, and {SETUP_FORM}",
                name.as_str()
            ));
        }
        names.push(name);
    }
    let in_a_job = matches!(applied_by, Some(AppliedBy::Ci(service)) if service == GITHUB_ACTIONS);
    if !names.is_empty() && !in_a_job {
        return Err(format!(
            "{table} names setup, and only an installation that {GITHUB_ACTIONS} applies names a setup: a kind's host and a scheduler's machine keep their own tools, and a build's image holds its own"
        ));
    }
    Ok(names)
}

/// The form an installation's `address` takes, as an answer that refuses
/// one says it (an-installations-address-is-declared-in-its-policy).
const ADDRESS_FORM: &str = "an address is one https URL with a host and no user or password";

/// The address of the installation whose table `table` names `address`:
/// the text as written, never the URL's own form of it, which would add a
/// `/` to a bare host and lower its case; none where it names no
/// `address` (an-installations-address-is-declared-in-its-policy). It is
/// read in order, the first that fails answering: it is text; it starts
/// `https://`, read from the text, since a URL's reader takes
/// `https:host` too; it holds no whitespace and no control character,
/// which a URL's reader would encode; `url` takes it, with a host; and it
/// names no user and no password. Each refusal is the words that make the
/// file unreadable, naming the table and `address`, and never holds the
/// text, so a password written there is never printed, logged or recorded
/// (no-credential-in-the-repository).
fn address_of(
    table: &str,
    address: &Option<toml::Value>,
) -> Result<Option<InstallationAddress>, String> {
    let Some(address) = address else {
        return Ok(None);
    };
    let refused = |why: &str| format!("{table} names address, which {why}, and {ADDRESS_FORM}");
    let text = address.as_str().ok_or_else(|| refused("is no text"))?;
    if !text.starts_with("https://") {
        return Err(refused("does not start https://"));
    }
    if text.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(refused("holds a space or a control character"));
    }
    let url = url::Url::parse(text).map_err(|e| match e {
        url::ParseError::EmptyHost => refused("names no host"),
        _ => refused("is no URL"),
    })?;
    if url.host_str().is_none_or(str::is_empty) {
        return Err(refused("names no host"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(refused("names a user or a password"));
    }
    Ok(Some(InstallationAddress::new(text)))
}

/// What an installation's `agents` holds, as an answer that refuses one
/// says it (an-agents-act-passes-its-installations-rules).
const AGENTS_FORM: &str = "the rules for agents' acts are a table of policy, approvers and access";

/// The length of time that the table `at` names as `key`, read by `parse`,
/// whose words say what to write in place of a value that is none
/// (a-length-of-time-is-a-whole-number-and-one-unit). A value that is no
/// text, as a bare number, is read as the file writes it, and the words end
/// with the quotes that it needs.
fn time_of<T, E: std::fmt::Display>(
    at: &str,
    key: &str,
    value: &toml::Value,
    parse: impl FnOnce(&str) -> Result<T, E>,
) -> Result<T, String> {
    let (read, quotes) = match value {
        toml::Value::String(text) => (parse(text), ""),
        other => (parse(&other.to_string()), ", in quotes"),
    };
    read.map_err(|said| format!("{at} {key}: {said}{quotes}"))
}

/// The rules for agents' acts of the installation whose table `table`
/// names `agents`, the installation's `approvers` being `own`
/// (an-agents-act-passes-its-installations-rules). They are read in
/// order, the first that fails answering: a table; each key `policy`,
/// `approvers` or `access`, `require` refused since an act carries no
/// artifact that a claim could be required of; `policy`, `auto` or
/// `manual`, and `manual` where it is unwritten, as where `agents` is,
/// since an act that no rule lets through waits for a person;
/// `approvers` and `access` under `manual` alone, since no one says yes
/// to an act that goes at once; `approvers`, teams of the account
/// (every-gate-names-its-approvers-as-members), `own` where unwritten, so
/// one set of approvers serves the installation's promotions and its
/// agents' acts; and `access`, at most one hour
/// (a-yes-grants-temporary-access-for-one-task), carried as written and
/// none where unwritten, which reads as one hour. Each refusal is the
/// words that make the file unreadable, naming the `agents` table and the
/// key or the word.
fn agents_of(
    table: &str,
    agents: &Option<toml::Value>,
    own: &[Team],
) -> Result<AgentRules, String> {
    let Some(agents) = agents else {
        return Ok(AgentRules {
            policy: PromotionPolicy::Manual,
            approvers: own.to_vec(),
            access: None,
        });
    };
    let full = format!("{}.agents]", table.strip_suffix(']').unwrap_or(table));
    let keys = agents
        .as_table()
        .ok_or_else(|| format!("{full} is no table: {AGENTS_FORM}"))?;
    if keys.contains_key("require") {
        return Err(format!(
            "{full} names require, and an agent's act carries no artifact that a claim is required of: {AGENTS_FORM}"
        ));
    }
    let policy = match keys.get("policy") {
        None => PromotionPolicy::Manual,
        Some(policy) => match policy.as_str() {
            Some("auto") => PromotionPolicy::Auto,
            Some("manual") => PromotionPolicy::Manual,
            Some(other) => {
                return Err(format!(
                    "{full} names the policy {other}, and the policy of agents' acts is auto or manual"
                ))
            }
            None => {
                return Err(format!(
                    "{full} names the policy {policy}, and the policy of agents' acts is auto or manual"
                ))
            }
        },
    };
    if policy == PromotionPolicy::Auto {
        if let Some(key) = ["approvers", "access"]
            .into_iter()
            .find(|key| keys.contains_key(*key))
        {
            return Err(format!(
                "{full} names {key}, and only a manual act waits for a yes: no one says yes to an act whose policy is auto"
            ));
        }
    }
    let approvers = match keys.get("approvers") {
        None => own.to_vec(),
        Some(approvers) => {
            let written = approvers
                .as_array()
                .and_then(|items| {
                    items
                        .iter()
                        .map(|item| item.as_str().map(str::to_string))
                        .collect::<Option<Vec<String>>>()
                })
                .ok_or_else(|| {
                    format!(
                        "{full} names approvers, which is no list of teams: approvers names teams of the account, each as @<name>"
                    )
                })?;
            if written.is_empty() {
                return Err(format!(
                    "{full} names no approver, and an empty approvers would read as naming no one; leave it out for the installation's own approvers"
                ));
            }
            approvers_of(&full, &Some(written))?
        }
    };
    let access = match keys.get("access") {
        None => None,
        Some(access) => Some(time_of(&full, "access", access, AccessTime::parse)?),
    };
    Ok(AgentRules {
        policy,
        approvers,
        access,
    })
}

/// The form a channel's `followers_see` takes, as an answer that refuses
/// one says it (a-follow-carries-where-the-publisher-runs-each-version).
const FOLLOWERS_FORM: &str =
    "followers_see is a list of installations of the channel's component, each by its name (C.10)";

/// The installations the channel's table `table` names in `followers_see`,
/// in the order written, each once, a name written again saying nothing
/// more; none where it names none
/// (a-follow-carries-where-the-publisher-runs-each-version). Whether each
/// is an installation of the channel's component is read once every
/// installation is known. A `followers_see` that is no list, or a list
/// with an item that is no text, is the words that make the file
/// unreadable, naming the table and `followers_see`.
fn followers_of(
    table: &str,
    followers_see: &Option<toml::Value>,
) -> Result<Vec<InstallationName>, String> {
    let Some(followers_see) = followers_see else {
        return Ok(Vec::new());
    };
    let items = followers_see.as_array().ok_or_else(|| {
        format!("{table} names followers_see, which is no list, and {FOLLOWERS_FORM}")
    })?;
    let mut seen: Vec<InstallationName> = Vec::new();
    for item in items {
        let name = item.as_str().ok_or_else(|| {
            format!("{table} names followers_see, which holds {item}, which is no name, and {FOLLOWERS_FORM}")
        })?;
        let name = InstallationName::new(name);
        if !seen.contains(&name) {
            seen.push(name);
        }
    }
    Ok(seen)
}

/// The form a channel's `timezone` takes, as an answer that refuses one
/// says it.
const ZONE_FORM: &str = "write an IANA name such as \"America/New_York\", or leave it out for UTC";

/// The times that the checks of the channel `name` are asked for, as its
/// table `table` writes them in `check_schedule` and `timezone`, held to
/// their form and to a channel that can have them, and then dropped:
/// nothing of how the channel moves reads them, and timber starts nothing
/// by them
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version). A
/// schedule is five-field cron, as weir's cadence reads it; a zone is one
/// that timber's own copy of the time zone database names, never the
/// machine's, so each host and the page answer one file alike, and
/// `Etc/Unknown`, which stands for no zone, is none; and a
/// channel that promotes from no other, `promotes_from` none, takes a version
/// before any channel holds it, so it has no version to check at a time.
/// Anything else is the words that make the file unreadable, naming the
/// table, the key and what was written.
fn check_times_of(
    table: &str,
    name: &ChannelName,
    keys: &ChannelTable,
    promotes_from: Option<&ChannelName>,
) -> Result<(), String> {
    if let Some(written) = &keys.check_schedule {
        let refused = match written.as_str() {
            Some(text) => Schedule::parse(text).err().map(|why| why.to_string()),
            None => Some("it is no text, such as \"0 2 * * *\" for 02:00 each day".into()),
        };
        if let Some(why) = refused {
            return Err(format!(
                "{table} names check_schedule = {written}, which is no five-field cron: {why}"
            ));
        }
        if promotes_from.is_none() {
            return Err(format!(
                "{table} names check_schedule, and {name} promotes from no other channel: name that channel in promotes_from, or take check_schedule out"
            ));
        }
    }
    if let Some(written) = &keys.timezone {
        let zone = written
            .as_str()
            .and_then(|text| TimeZoneDatabase::bundled().get(text).ok());
        if zone.is_none_or(|zone| zone.is_unknown()) {
            return Err(format!(
                "{table} names timezone = {written}, and no time zone has that name: {ZONE_FORM}"
            ));
        }
    }
    Ok(())
}

/// A target's settings as `target.<adapter>` of the table `table` writes
/// them, in the form the policy answers them, [`json_of`]'s. A float JSON
/// cannot hold, an infinity or not a number, is the words that make the
/// file unreadable.
fn settings_of(
    table: &str,
    adapter: &str,
    value: &toml::Value,
) -> Result<serde_json::Value, String> {
    json_of(value, &|n| {
        format!(
            "{table} names target.{adapter} holding {n}, a number a target's settings cannot carry"
        )
    })
}

/// `value` in its JSON form: each value as its JSON one, a date or a
/// time as the text TOML writes it. A float JSON cannot hold, an infinity
/// or not a number, is the words `refused` gives of it.
fn json_of(
    value: &toml::Value,
    refused: &dyn Fn(f64) -> String,
) -> Result<serde_json::Value, String> {
    use serde_json::Value as Json;
    let of = |value: &toml::Value| json_of(value, refused);
    Ok(match value {
        toml::Value::String(text) => Json::String(text.clone()),
        toml::Value::Integer(n) => Json::from(*n),
        toml::Value::Float(n) => serde_json::Number::from_f64(*n)
            .map(Json::Number)
            .ok_or_else(|| refused(*n))?,
        toml::Value::Boolean(b) => Json::Bool(*b),
        toml::Value::Datetime(at) => Json::String(at.to_string()),
        toml::Value::Array(items) => Json::Array(items.iter().map(of).collect::<Result<_, _>>()?),
        toml::Value::Table(keys) => Json::Object(
            keys.iter()
                .map(|(key, value)| Ok((key.clone(), of(value)?)))
                .collect::<Result<_, String>>()?,
        ),
    })
}

/// The channel an installation `name`, of the installations `of` of its
/// component, is bound to by its `after`: the one every installation it
/// names follows, their own where they have one and the one they name
/// otherwise (a-channel-is-its-component-and-its-name). A name no
/// installation of the component bears, a cycle back to `name`, or
/// installations that follow two channels is unreadable naming `table`.
fn after(
    of: &BTreeMap<&str, (&String, &InstallationTable)>,
    name: &str,
    table: &str,
    inst: &InstallationTable,
    scope: &Option<ComponentName>,
    off: &Off,
) -> Result<ChannelName, String> {
    let named = |other: &str| match (off.why(scope, other), scope) {
        (Some(why), _) => format!("{table} is after {other}, {why}"),
        (None, None) => format!("{table} is after {other}, which [installations] does not declare"),
        (None, Some(c)) => format!("{table} is after {other}, which is no installation of {c}"),
    };
    // A cycle through `after` back to `name`.
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut walk: Vec<&str> = inst.after.iter().map(String::as_str).collect();
    while let Some(next) = walk.pop() {
        if next == name {
            return Err(format!("{table} comes after itself through after"));
        }
        // A name no installation bears is its own table's to answer.
        let (true, Some((_, other))) = (seen.insert(next), of.get(next)) else {
            continue;
        };
        walk.extend(other.after.iter().map(String::as_str));
    }
    let mut channels: Vec<(String, ChannelName)> = Vec::new();
    for other in &inst.after {
        let (_, them) = of.get(other.as_str()).ok_or_else(|| named(other))?;
        let own = !them.after.is_empty() || them.policy.as_deref() == Some("manual");
        let followed = match (&them.channel, own) {
            (_, true) => ChannelName::new(other),
            (Some(channel), false) => channel.clone(),
            (None, false) => return Err(format!("{} names no channel", of[other.as_str()].0)),
        };
        channels.push((other.clone(), followed));
    }
    let first = channels[0].1.clone();
    if channels.iter().any(|(_, c)| *c != first) {
        let (names, followed): (Vec<String>, Vec<String>) = channels
            .iter()
            .map(|(n, c)| (n.clone(), c.to_string()))
            .unzip();
        return Err(format!(
            "{table} is after {}, which follow {}, and the installations one comes after follow one channel",
            names.join(" and "),
            followed.join(" and ")
        ));
    }
    Ok(first)
}

/// The claims `entries` require, written `within` `table`, each signer as
/// `[signers]` names it and each asked of the artifacts `asked` answers
/// for its kind: in a channel's table, a test with its suite and the
/// installation it ran on where it names them, and a report naming its
/// installation and a soak time as a soak
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir). The
/// words that make the file unreadable where one names a signer it does
/// not hold, or a signer of every machine, which claims a report alone; is
/// a check in an audience's table, judged of a version's files; names a
/// suite, an installation or a soak time in an
/// audience's table, judged before any installation runs a version; names
/// `check` on a kind but a verdict or a check, or none or a tag on a
/// check, a suite on a kind but a test or of no characters, an
/// installation on a kind but a test or a report, or a soak time on a kind
/// but a report; is a report naming no soak time, or no installation, or a
/// soak time outside its form; or is a soak naming a signer whose list of
/// installations lacks the soak's
/// (a-report-signer-that-names-installations-counts-only-for-them).
fn claims_of(
    table: &str,
    within: Within<'_>,
    entries: &[Entry],
    signers: &BTreeMap<String, NamedSigner>,
    asked: fn(ClaimKind) -> AskedOf,
) -> Result<Vec<RequiredClaim>, String> {
    let mut claims = Vec::new();
    for entry in entries {
        // No require names a change of the policy: a member signs one as
        // an approver of the counted policy
        // (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
        if entry.kind == ClaimKind::PolicyChange {
            return Err(format!(
                "{table} requires a policy_change, and no kind lets a signer sign a change of the policy: a member signs a change of the policy as an approver of the counted policy; remove it"
            ));
        }
        // Nor does one name the record of a policy's landing, which the
        // policy itself never judges
        // (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it).
        if entry.kind == ClaimKind::PolicyLanding {
            return Err(format!(
                "{table} requires a policy_landing, and the repository's timber workflow alone signs the record of a policy's landing; remove it"
            ));
        }
        // A check is asked of the version once, and an audience's claims
        // are judged of its files
        // (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
        if within == Within::Audience && entry.kind == ClaimKind::Check {
            return Err(format!(
                "{table} requires a check, and a check is required by a channel alone: {table} is judged of a version's files, and a check is of the version; name it in a channel's require"
            ));
        }
        if within == Within::Audience {
            let written = [
                ("installation", entry.installation.is_some()),
                ("suite", entry.suite.is_some()),
                ("soak_time", entry.soak_time.is_some()),
            ];
            if let Some((key, _)) = written.iter().find(|(_, named)| *named) {
                return Err(format!(
                    "{table} requires a {} naming {key}, and a suite, an installation and a soak time are named in a channel's require alone: no installation has run a version {table} judges (C.10)",
                    entry.kind
                ));
            }
        }
        let kind = entry.kind;
        let on = [
            (
                "check",
                entry.check.is_some(),
                matches!(kind, ClaimKind::Verdict | ClaimKind::Check),
                "a verdict or a required check alone: a check is the landing's name of a verdict",
            ),
            (
                "suite",
                entry.suite.is_some(),
                kind == ClaimKind::Test,
                "a test alone, the suite it is of",
            ),
            (
                "installation",
                entry.installation.is_some(),
                matches!(kind, ClaimKind::Test | ClaimKind::Report),
                "a test or a report alone, the installation a test ran on or a soak's",
            ),
            (
                "soak_time",
                entry.soak_time.is_some(),
                kind == ClaimKind::Report,
                "a report alone, a soak's",
            ),
        ];
        if let Some((key, _, _, alone)) = on.iter().find(|(_, named, fits, _)| *named && !fits) {
            return Err(format!(
                "{table} requires a {kind} naming {key}, and {key} is named on {alone}"
            ));
        }
        if kind == ClaimKind::Check && entry.check.as_ref().is_none_or(|c| c.as_str().is_empty()) {
            return Err(format!(
                "{table} requires a check naming no check: check is the task, by its project and its name, that the channel requires of a version"
            ));
        }
        // A tag read as a check would be missing for ever
        // (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
        if let (ClaimKind::Check, Some(check)) = (kind, &entry.check) {
            if check.as_str().starts_with('#') {
                return Err(format!(
                    "{table} requires the check {check}, and a name that starts with # is a tag: a check is named by its task, by its project and its name, since a signed result names tasks and never a tag"
                ));
            }
        }
        if entry.suite.as_deref() == Some("") {
            return Err(format!(
                "{table} requires a test naming a suite of no characters: suite is the name the suite's runner gives it"
            ));
        }
        if kind == ClaimKind::Report && entry.soak_time.is_none() {
            return Err(format!(
                "{table} requires a report naming no soak_time: a report is required of an installation as a soak, naming the installation and its soak_time, or by the channel an after makes, of the installations it names (C.10)"
            ));
        }
        if kind == ClaimKind::Report && entry.installation.is_none() {
            return Err(format!(
                "{table} requires a report naming a soak_time and no installation: a soak names the installation that ran the version"
            ));
        }
        let soak_time = match &entry.soak_time {
            Some(written) => Some(time_of(table, "soak_time", written, SoakTime::parse)?),
            None => None,
        };
        // A fetch is a public package's, which no version of the owner's
        // carries (timber-reads-public-packages-through-a-pull-through-cache).
        if entry.kind == ClaimKind::Fetch && table != UPSTREAM {
            return Err(format!(
                "{table} requires a fetch, and a fetch is required under {UPSTREAM} alone: only a public package read through the pull-through cache carries one; remove it"
            ));
        }
        let mut named = Vec::new();
        for id in &entry.signers {
            let held = signers.get(id.as_str()).ok_or_else(|| {
                format!(
                    "{table} requires a claim of the signer {id}, which [signers] does not name"
                )
            })?;
            if let Some(machines) = &held.machines {
                return Err(format!(
                    "{table} requires a claim of the signer {id}, every machine of the root {}, which claims a report alone, and no require names a report: a report is required of the installations an after names, by the channel it makes (C.10)",
                    machines.root
                ));
            }
            if let (Within::Channel(component), ClaimKind::Report, Some(installation), Some(list)) =
                (within, kind, &entry.installation, &held.installations)
            {
                if !held.may_report(component, installation) {
                    return Err(format!(
                        "{table} requires a soak of {installation} by {id}, whose reports count for {} alone: name {installation} in [signers.{id}] installations, or name a signer that counts for it",
                        list.join(", ")
                    ));
                }
            }
            named.push(held.clone());
        }
        claims.push(RequiredClaim {
            kind: entry.kind,
            check: entry.check.clone(),
            installation: entry.installation.clone(),
            suite: entry.suite.as_deref().map(Suite::new),
            soak_time,
            signers: named,
            asked_of: asked(entry.kind),
        });
    }
    Ok(claims)
}

/// The artifacts a claim of `kind` that acceptance or a channel requires
/// is asked of, read from its kind alone until the file writes a form for
/// it: the publisher's provenance, and the claims about the version as a
/// whole, which a claim on the index satisfies, of every artifact; a
/// build's claims, of a built artifact
/// alone, since a rendered artifact has no build
/// (a-versions-notes-are-rendered-by-the-version-rules-tool); a fetch,
/// about a kept public package's one artifact, of every artifact
/// (timber-reads-public-packages-through-a-pull-through-cache); and a
/// required check of no artifact, but of the version once
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
fn asked_of(kind: ClaimKind) -> AskedOf {
    match kind {
        ClaimKind::Provenance
        | ClaimKind::Promotion
        | ClaimKind::LayoutPolicy
        | ClaimKind::Report
        | ClaimKind::Link
        | ClaimKind::PolicyChange
        | ClaimKind::Fetch
        | ClaimKind::PolicyLanding => AskedOf::Every,
        ClaimKind::Verdict | ClaimKind::Test | ClaimKind::Review | ClaimKind::Rebuild => {
            AskedOf::Built
        }
        ClaimKind::Check => AskedOf::Version,
    }
}

/// A layout's claims, each asked of every artifact: a layout holds one
/// ecosystem's artifact and judges no artifact by how it was made.
fn of_every(_: ClaimKind) -> AskedOf {
    AskedOf::Every
}

/// The policy for upstream packages the file writes: `[upstream]`'s
/// claims, each signer as `[signers]` names it and each asked of the
/// package's artifact; with no `[upstream]`, the given, a fetch by every
/// signer `[signers]` lets claim one, in the file's order, by none where
/// none may, marked so; either carrying the file's signers in its order.
/// The words that make the file unreadable where `[upstream]` holds a key
/// but `require`, or a claim outside its form
/// (timber-reads-public-packages-through-a-pull-through-cache).
fn upstream_policy(file: &File, written: &[NamedSigner]) -> Result<Required, String> {
    let Some(table) = &file.upstream else {
        return Ok(given_upstream(written));
    };
    let table: UpstreamTable = toml::Value::Table(table.clone())
        .try_into()
        .map_err(|e: toml::de::Error| format!("{UPSTREAM}: {}", e.message()))?;
    Ok(Required::Upstream {
        claims: claims_of(
            UPSTREAM,
            Within::Audience,
            &table.require,
            &by_name(written),
            of_every,
        )?,
        given: false,
        signers: written.to_vec(),
    })
}

/// `signers` by name.
fn by_name(signers: &[NamedSigner]) -> BTreeMap<String, NamedSigner> {
    signers
        .iter()
        .map(|s| (s.id.as_str().to_string(), s.clone()))
        .collect()
}

/// `signers` but the members among them, who sign a person's move alone
/// and promote nothing (only-the-gate-accepts-or-promotes).
fn no_members<'a>(
    signers: impl Iterator<Item = &'a NamedSigner>,
) -> impl Iterator<Item = &'a NamedSigner> {
    signers.filter(|s| s.root.is_none())
}

/// The signers that may claim `kind` among `signers`, once each, in the
/// order first named (offering-is-never-trusting).
fn may_claim<'a>(
    signers: impl Iterator<Item = &'a NamedSigner>,
    kind: ClaimKind,
) -> Vec<NamedSigner> {
    let mut found: Vec<NamedSigner> = Vec::new();
    for signer in signers {
        if signer.kinds.contains(&kind) && !found.iter().any(|s| s.id == signer.id) {
            found.push(signer.clone());
        }
    }
    found
}

/// The policy for the channel `resolved` of `component`: for one given or made, its
/// installation's claims where it is made, then its line's, promoted by
/// every signer but a member that may claim a promotion, and for one an
/// `after` makes, then a report of each installation it comes after, a
/// soak for the soak time its installation names where it names one, in
/// `after`'s order, by every signer that may claim a report of that
/// installation, none where none may (a-claim-counts-only-through-a-signer-the-policy-names,
/// a-canary-waits-for-the-first-installations-smoke-check-and-soak); for one
/// declared by hand, its table's claims, promoted by the signers but
/// members they name that may claim a promotion; and for any, the
/// teams its table names as approvers, or for one made its
/// installation's, or, none named, every member that may claim a
/// promotion (a-channel-move-is-signed-by-whoever-makes-it,
/// only-the-gate-accepts-or-promotes).
fn channel_policy(
    component: &ComponentName,
    resolved: &Resolved,
    signers: &BTreeMap<String, NamedSigner>,
) -> Result<Required, String> {
    let mut claims = Vec::new();
    for (table, entries) in &resolved.require {
        claims.extend(claims_of(
            table,
            Within::Channel(component),
            entries,
            signers,
            asked_of,
        )?);
    }
    let (claims, promoted_by) = match resolved.origin {
        Origin::Given | Origin::Made => {
            let promoters = may_claim(no_members(signers.values()), ClaimKind::Promotion);
            let mut all = claims;
            if !resolved.moves.after.is_empty() {
                all.extend(resolved.moves.after.iter().map(|installation| {
                    RequiredClaim {
                        kind: ClaimKind::Report,
                        check: None,
                        installation: Some(installation.clone()),
                        suite: None,
                        soak_time: resolved.moves.soak_time.clone(),
                        signers: signers
                            .values()
                            .filter(|s| s.may_report(component, installation))
                            .cloned()
                            .collect(),
                        asked_of: asked_of(ClaimKind::Report),
                    }
                }));
            }
            (all, promoters)
        }
        Origin::Declared => {
            let promoters = may_claim(
                no_members(claims.iter().flat_map(|c| &c.signers)),
                ClaimKind::Promotion,
            );
            (claims, promoters)
        }
    };
    Ok(Required::Channel {
        claims,
        promotes_from: resolved.moves.promotes_from.clone(),
        promoted_by,
        approvers: if resolved.approvers.is_empty() {
            Approvers::NoneNamed(may_claim(
                signers.values().filter(|s| s.root.is_some()),
                ClaimKind::Promotion,
            ))
        } else {
            Approvers::Named(resolved.approvers.clone())
        },
    })
}

/// The `[roots.<name>]` table `table`: the trusted root's file its key
/// `trusted_root` names by its path in the repository, as `blob` answers
/// it in the tree read, `holder` as an answer names it, which parses as Sigstore's trusted root
/// naming a certificate authority and a log (143,
/// another-systems-root-counts-only-where-the-policy-names-it), or the
/// trust domain its key `domain` pins by its digest
/// (a-policy-pins-its-trust-domain-by-its-first-entry), one of the two;
/// git's answer where it cannot read the tree, and the words why the
/// table cannot be read otherwise. Beside a trusted root, the path its
/// file is read at.
fn root(
    name: &str,
    table: &toml::Table,
    holder: &str,
    blob: Blob,
) -> SeamResult<Result<RootTable, String>> {
    let header = format!("[roots.{name}]");
    match (table.get(TRUSTED_ROOT), table.get(DOMAIN)) {
        (Some(_), Some(_)) => Ok(Err(format!(
            "{header} names both {TRUSTED_ROOT} and {DOMAIN}, and a root names one of the two: a trusted root's file or the trust domain it pins"
        ))),
        (None, None) => Ok(Err(format!(
            "{header} names neither {TRUSTED_ROOT} nor {DOMAIN}, and a root names one of the two: {TRUSTED_ROOT}, the path in the repository of the trusted root it names, or {DOMAIN}, the digest of the trust domain it pins"
        ))),
        (None, Some(value)) => Ok(domain(&header, value).map(RootTable::Domain)),
        (Some(value), None) => {
            Ok(trusted_root(name, &header, value, holder, blob)?
                .map(RootTable::Trusted))
        }
    }
}

/// The trust domain `value`, a root's `domain`, pins: `sha256:` and 64
/// lowercase hexadecimal digits, or the words why `header` cannot be
/// read (a-policy-pins-its-trust-domain-by-its-first-entry).
fn domain(header: &str, value: &toml::Value) -> Result<Digest, String> {
    let form =
        "a domain is `sha256:` and 64 lowercase hexadecimal digits, the leaf of its first entry";
    let Some(written) = value.as_str() else {
        return Err(format!("{header} {DOMAIN} is not a string; {form}"));
    };
    Digest::parse(written)
        .map_err(|bad| format!("{header} names {DOMAIN} = {written:?}: {bad}; {form}"))
}

/// The trusted root `value`, a root's `trusted_root`, names by its path
/// in the repository, read through `blob` from what `holder` names; git's answer where it cannot
/// read the tree, and the words why `header` cannot be read otherwise.
fn trusted_root(
    name: &str,
    header: &str,
    value: &toml::Value,
    holder: &str,
    blob: Blob,
) -> SeamResult<Result<RootFile, String>> {
    let Some(written) = value.as_str() else {
        return Ok(Err(format!(
            "{header} {TRUSTED_ROOT} is not a path, the path in the repository of the trusted root it names"
        )));
    };
    let Some(path) = inside(written) else {
        return Ok(Err(format!(
            "{header} names {TRUSTED_ROOT} = {written:?}, a path that leaves the repository; name the path from the repository's top"
        )));
    };
    let Some(bytes) = blob(&path)? else {
        return Ok(Err(format!(
            "{header} names {TRUSTED_ROOT} = {written:?}, and {holder} holds no file {path}"
        )));
    };
    Ok(trusted(&bytes)
        .map(|_| RootFile {
            name: name.to_string(),
            path: path.clone(),
            digest: Digest::of(&bytes),
        })
        .map_err(|said| format!("{header} names {path}, which is no trusted root: {said}")))
}

/// Each trusted root the policy file `text` names, by its name, with the
/// path of its file as [`root`] reads it, and no root that pins a trust
/// domain, which names no file; none where the file or a root's table
/// breaks its form, which [`Parsed::new`] answers in its own words.
pub(crate) fn roots_named(text: &[u8]) -> Option<BTreeMap<String, String>> {
    let file: toml::Table = toml::from_str(std::str::from_utf8(text).ok()?).ok()?;
    let Some(roots) = file.get("roots") else {
        return Some(BTreeMap::new());
    };
    roots
        .as_table()?
        .iter()
        .filter(|(_, table)| table.get(DOMAIN).is_none())
        .map(|(name, table)| {
            let path = inside(table.get(TRUSTED_ROOT)?.as_str()?)?;
            Some((name.clone(), path))
        })
        .collect()
}

/// `[signers.<name>]`, `table`, read as the signer of every machine
/// principal of the trust domain that the root its `machines`, `value`,
/// names pins: its table's name, the root's name as what verifies it, the
/// kinds its table names, and the root and the domain's digest, as the
/// revision read pins it
/// (a-policy-signer-names-every-machine-of-its-domain-for-reports).
/// Its `installations` narrow its reports as any signer's do
/// (a-report-signer-that-names-installations-counts-only-for-them).
/// Why it cannot be read otherwise: another key beside `machines`, `kinds`
/// and `installations`; a root that `roots` does not hold, or one of a trusted root's
/// file, which pins no trust domain;
/// `checks`, or a kind but `report`, since a machine's key signs only for
/// its machine (only-an-owner-adds-or-revokes-a-machines-key).
fn every_machine(
    name: &str,
    table: &toml::Table,
    value: &toml::Value,
    roots: &Roots,
) -> Result<NamedSigner, String> {
    let header = format!("[signers.{name}]");
    let mut others: Vec<&str> = table
        .keys()
        .map(String::as_str)
        .filter(|key| !matches!(*key, MACHINES | "kinds" | "checks" | "installations"))
        .collect();
    if !others.is_empty() {
        others.insert(0, MACHINES);
        others.sort_unstable();
        return Err(format!(
            "{header} names {} besides kinds, checks and installations, and a signer is verified by one key",
            others.join(", ")
        ));
    }
    let root = value
        .as_str()
        .ok_or_else(|| format!("{header} {MACHINES} is not a string"))?;
    let Some(domain) = roots.get(root).and_then(Option::as_ref) else {
        let why = if roots.contains_key(root) {
            format!("[roots.{root}] names a trusted root's file and pins no trust domain")
        } else {
            "no [roots] table holds it".to_string()
        };
        return Err(format!(
            "{header} names every machine of the root {root}, and {why}: a signer of every machine is named under a root that pins a trust domain, [roots.{root}] {DOMAIN}"
        ));
    };
    if table.contains_key("checks") {
        return Err(format!(
            "{header} names checks, and a signer of every machine claims a report alone, which names no check"
        ));
    }
    let kinds: Vec<ClaimKind> = match table.get("kinds") {
        Some(kinds) => kinds
            .clone()
            .try_into()
            .map_err(|e: toml::de::Error| format!("{header} kinds: {e}"))?,
        None => Vec::new(),
    };
    let installations = match table.get("installations") {
        Some(named) => Some(
            named
                .clone()
                .try_into()
                .map_err(|e: toml::de::Error| format!("{header} installations: {e}"))?,
        ),
        None => None,
    };
    if let Some(other) = kinds.iter().find(|kind| **kind != ClaimKind::Report) {
        return Err(format!(
            "{header} names {} among its kinds, and a signer of every machine claims a report alone: a machine's key signs only for its machine",
            other.name()
        ));
    }
    Ok(NamedSigner {
        id: SignerId::new(name),
        verified_by: root.to_string(),
        kinds,
        checks: Vec::new(),
        root: None,
        installations,
        machines: Some(Machines {
            root: root.to_string(),
            domain: domain.clone(),
            machine: None,
        }),
    })
}

/// `written`, a path in the repository from its top, as git names it,
/// `None` where it is empty, absolute or leaves the repository.
fn inside(written: &str) -> Option<String> {
    let mut parts = Vec::new();
    for part in Path::new(written).components() {
        match part {
            Component::Normal(part) => parts.push(part.to_str()?),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// `bytes` parse as Sigstore's trusted root naming at least one
/// certificate authority and one log, the root, or the words why not, the parser's
/// where it could not parse them.
pub(crate) fn trusted(bytes: &[u8]) -> Result<TrustedRoot, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let root = TrustedRoot::from_json(text).map_err(|e| e.to_string())?;
    if root.certificate_authorities.is_empty() {
        return Err("it names no certificate authority".into());
    }
    if root.tlogs.is_empty() {
        return Err("it names no transparency log".into());
    }
    Ok(root)
}

/// The given policy for a layout, standing in for a `[layout]` the file
/// does not write: a promotion by every signer of `signers`, in the
/// file's order, that may claim one, so a version a counted move reached
/// is admitted; no signer where none may, a claim the file names no
/// signer for being read through the reading host's trusted signers
/// (the-host-binds-its-seams-in-one-file).
fn given_layout(signers: &[NamedSigner]) -> Vec<RequiredClaim> {
    vec![RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: signers
            .iter()
            .filter(|s| s.kinds.contains(&ClaimKind::Promotion))
            .cloned()
            .collect(),
        asked_of: AskedOf::Every,
    }]
}

impl Parsed {
    /// The claims `audience` requires in the policy file at `revision`,
    /// each signer with its verifier and its reach; for a channel, the
    /// channel it is bound to and the signers whose promotion of it counts
    /// (offering-is-never-trusting); for a layout, the signers as the file
    /// writes them, in its order, and with no `[layout]` the given, marked
    /// so. A channel that no table names and a pattern makes asks no claim of
    /// its own (each-bolt-moves-an-alpha-channel-of-its-own). Absent naming the
    /// audience where the file, or the table of
    /// acceptance or a channel, is missing and the channel is neither on
    /// in the table in force nor made, and unreadable naming the file and
    /// the revision, with git's or the parser's words, where it cannot be
    /// read.
    pub fn policy_for(&self, audience: &Audience) -> SeamResult<Required> {
        let absent = || {
            SeamError::absent(
                &self.source,
                format!("policy for {} in {POLICY_FILE}", audience_name(audience)),
            )
        };
        let unreadable = |said: String| self.unreadable(said);
        if let Audience::Channel(channel) = audience {
            let (file, signers) = match &self.read {
                Some(Read { file, signers, .. }) => (file, signers),
                None => (&File::none(), &BTreeMap::new()),
            };
            let resolved = resolve(&in_force(file, &self.givens)).map_err(unreadable)?;
            let component = channel.component_name();
            if let Some(entry) = resolved.channels.get(channel) {
                return channel_policy(&component, entry, signers).map_err(unreadable);
            }
            let made = resolved.made_by_a_pattern(channel).map_err(unreadable)?;
            let entry = made.ok_or_else(absent)?;
            return channel_policy(&component, &entry, signers).map_err(unreadable);
        }
        let Some(Read {
            file,
            signers,
            written,
            ..
        }) = &self.read
        else {
            return Err(absent());
        };
        if *audience == Audience::Upstream {
            return upstream_policy(file, written).map_err(unreadable);
        }
        let (table, name) = match audience {
            Audience::Acceptance => (file.acceptance.as_ref(), "[acceptance]"),
            Audience::Layout => (file.layout.as_ref(), "[layout]"),
            Audience::Channel(_) | Audience::Upstream => {
                unreachable!("a channel and upstream packages are answered above")
            }
        };
        let table: Option<AudienceTable> = table
            .map(|table| {
                toml::Value::Table(table.clone())
                    .try_into()
                    .map_err(|e: toml::de::Error| unreadable(format!("{name}: {}", e.message())))
            })
            .transpose()?;
        let claims = match table {
            Some(table) if table.promotes_from.is_some() => {
                return Err(unreadable(format!(
                    "{name} names promotes_from, and only a channel is bound to another"
                )))
            }
            // A layout's claims name its signers as written.
            Some(table) if *audience == Audience::Layout => Some(
                claims_of(
                    name,
                    Within::Audience,
                    &table.require,
                    &by_name(written),
                    of_every,
                )
                .map_err(unreadable)?,
            ),
            Some(table) => Some(
                claims_of(name, Within::Audience, &table.require, signers, asked_of)
                    .map_err(unreadable)?,
            ),
            None => None,
        };
        Ok(match (audience, claims) {
            (Audience::Layout, Some(claims)) => Required::Layout {
                claims,
                given: false,
                signers: written.clone(),
            },
            (Audience::Layout, None) => Required::Layout {
                claims: given_layout(written),
                given: true,
                signers: written.clone(),
            },
            (_, claims) => Required::Acceptance {
                claims: claims.ok_or_else(absent)?,
            },
        })
    }

    /// Every channel the table in force at `revision` has on, given, made
    /// or declared, once each by name and then component, each with its
    /// component and how it moves; the givens that are on, of the one
    /// component, where the revision holds no file; and apart from them,
    /// from the same table in force, every channel the fragment marks
    /// held whose table the file does not write, of every component, by
    /// name and then component, moving as the fragment's table says, with
    /// that table's header as the line that switches it on
    /// (a-channel-is-its-component-and-its-name). Unreadable naming the
    /// file and the revision, with the words of the first table that
    /// breaks a channel's component, its binding or the file's form,
    /// where one does.
    pub fn channels(&self) -> SeamResult<PolicyChannels> {
        let file = match &self.read {
            Some(Read { file, .. }) => file,
            None => &File::none(),
        };
        let unreadable = |said: String| self.unreadable(said);
        let table = in_force(file, &self.givens);
        let resolved = resolve(&table).map_err(unreadable)?;
        let mut held = Vec::new();
        for (channel, switch, given) in table.off {
            let keys: ChannelTable = toml::Value::Table(given)
                .try_into()
                .map_err(|e: toml::de::Error| unreadable(format!("{switch}: {}", e.message())))?;
            let moves = gate_of(&switch, &keys).map_err(unreadable)?;
            held.push(HeldChannel {
                channel: moves.of(channel),
                switch,
            });
        }
        held.sort_by(|a, b| a.channel.channel.cmp(&b.channel.channel));
        Ok(PolicyChannels {
            in_force: resolved
                .channels
                .into_iter()
                .map(|(channel, entry)| entry.declared(channel))
                .collect(),
            held,
            patterns: resolved.patterns,
        })
    }

    /// Every installation the file at `revision` declares, from the table
    /// in force the channels are resolved from, so the two never disagree,
    /// by component and then name: the channel it follows, the one made
    /// for it where it is manual or names `after`, whether it waits, its
    /// approvers where it is manual, and its target's profile and
    /// settings, or none. An empty list where the revision holds no file
    /// or the file declares no installation; unreadable naming the file and
    /// the revision, with the words the channels are unreadable with,
    /// where they are.
    pub fn installations(&self) -> SeamResult<Vec<DeclaredInstallation>> {
        let file = match &self.read {
            Some(Read { file, .. }) => file,
            None => &File::none(),
        };
        let resolved =
            resolve(&in_force(file, &self.givens)).map_err(|said| self.unreadable(said))?;
        Ok(resolved.installations)
    }

    /// `[cache]`'s `expire_after` at `revision`, written; the fragment's,
    /// given, where the file writes none or the revision holds no file
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    /// Unreadable naming the key and the file where `[cache]` breaks
    /// its form, and naming the fragment where neither gives a time.
    pub fn cache_kept(&self) -> SeamResult<Keeping> {
        let given = self.givens.expire_after;
        let written = match self.read.as_ref().and_then(|r| r.file.cache.as_ref()) {
            Some(cache) => expire_after(cache).map_err(|said| self.unreadable(said))?,
            None => None,
        };
        match (written, given) {
            (Some(seconds), _) => Ok(Keeping {
                seconds,
                given: false,
            }),
            (None, Some(seconds)) => Ok(Keeping {
                seconds,
                given: true,
            }),
            (None, None) => Err(SeamError::unreadable(
                &self.source,
                GIVENS_NAME,
                Some("the givens give no [cache] expire_after".into()),
            )),
        }
    }
}

/// The policy at this one revision and no other: another revision's is
/// absent, and so is the first policy of its line, since the file at one
/// revision says nothing of the line that git holds. The workflow's policy
/// is absent from a file read anywhere but in the checkout
/// (the-policy-is-read-from-a-landed-revision).
impl Policy for Parsed {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        self.held(revision)?.policy_for(audience)
    }

    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels> {
        self.held(revision)?.channels()
    }

    fn installations(&self, revision: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        self.held(revision)?.installations()
    }

    fn cache_kept(&self, revision: &Revision) -> SeamResult<Keeping> {
        self.held(revision)?.cache_kept()
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<Declarations> {
        self.held(revision)?.declarations()
    }

    fn signers(&self, revision: &Revision) -> SeamResult<Vec<NamedSigner>> {
        Ok(self.held(revision)?.signers())
    }

    fn domains(&self, revision: &Revision) -> SeamResult<Vec<PinnedDomain>> {
        Ok(self.held(revision)?.domains())
    }

    fn signed_over(&self, revision: &Revision) -> SeamResult<SignedOver> {
        Ok(self.held(revision)?.signed_over())
    }

    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        Err(SeamError::absent(
            &self.source,
            format!("line of the revisions before {revision}"),
        ))
    }

    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>> {
        self.held(revision)?.workflow_action()
    }

    fn secrets(&self, revision: &Revision) -> SeamResult<Option<Secrets>> {
        self.held(revision)?.secrets()
    }

    fn release(&self, revision: &Revision) -> SeamResult<ReleaseBinding> {
        Ok(self.held(revision)?.release())
    }

    fn tools_told(&self, revision: &Revision) -> SeamResult<Vec<ToolTold>> {
        self.held(revision)?.tools_told()
    }

    fn written(&self, revision: &Revision) -> SeamResult<Option<String>> {
        Ok(self.held(revision)?.written().map(str::to_string))
    }

    fn written_for(
        &self,
        revision: &Revision,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String> {
        self.held(revision)?.written_for(channel, installation)
    }

    /// This policy, which leaves its unknown keys out already where it was
    /// read as an older revision's ([`Parsed::older`]) and holds none
    /// where it was read as the one in force.
    fn older(&self) -> Box<dyn Policy + '_> {
        Box::new(self)
    }

    fn unknown_keys(&self, revision: &Revision) -> SeamResult<Vec<UnknownKey>> {
        Ok(self.held(revision)?.unknown_at(revision))
    }

    fn workflow(&self) -> SeamResult<WorkflowPolicy> {
        match self.from {
            ReadFrom::Checkout => Parsed::workflow(self),
            ReadFrom::Revision(_) | ReadFrom::Checked | ReadFrom::Reader(_) => Err(
                SeamError::absent(&self.source, in_the_checkout(POLICY_FILE)),
            ),
        }
    }
}

impl Parsed {
    /// This policy where `revision` is its own, a reader's file being asked by
    /// its name, and absent naming the revision otherwise.
    fn held(&self, revision: &Revision) -> SeamResult<&Parsed> {
        let own = match &self.from {
            ReadFrom::Revision(own) => own == revision,
            ReadFrom::Reader(file) => file == revision.as_str(),
            ReadFrom::Checkout | ReadFrom::Checked => false,
        };
        if own {
            return Ok(self);
        }
        Err(SeamError::absent(
            &self.source,
            format!("revision {revision}"),
        ))
    }
}

impl File {
    /// The tables that this file holds as written, taken from `top`, the
    /// same file walked, so none holds a key that timber does not know.
    fn walked(&mut self, mut top: toml::Table) {
        self.adapters = top.remove("adapters");
        self.integrations = top.remove("integrations");
        self.workflow = top.remove("workflow");
        self.secrets = top.remove("secrets");
        self.publish = top.remove("publish");
        self.ci = top.remove("ci");
        let mut table = |key: &str| match top.remove(key) {
            Some(toml::Value::Table(table)) => Some(table),
            _ => None,
        };
        self.acceptance = table("acceptance");
        self.layout = table("layout");
        self.upstream = table("upstream");
        self.cache = table("cache");
        self.channels = table("channels").unwrap_or_default();
        self.installations = table("installations").unwrap_or_default();
        let mut each = |key: &str| {
            table(key)
                .into_iter()
                .flatten()
                .filter_map(|(name, value)| match value {
                    toml::Value::Table(table) => Some((name, table)),
                    _ => None,
                })
                .collect::<BTreeMap<String, toml::Table>>()
        };
        self.roots = each("roots");
        let mut signers = each("signers");
        for (name, table) in &mut self.signers {
            if let Some(walked) = signers.remove(name.as_ref()) {
                *table = walked;
            }
        }
    }

    /// What a revision with no policy file declares: nothing.
    fn none() -> File {
        File {
            signers: BTreeMap::new(),
            roots: BTreeMap::new(),
            acceptance: None,
            layout: None,
            upstream: None,
            cache: None,
            channels: toml::Table::new(),
            installations: toml::Table::new(),
            integrations: None,
            component: Vec::new(),
            outputs: Vec::new(),
            version: RawRule::default(),
            projections: BTreeMap::new(),
            build: BuildTable::default(),
            adapters: None,
            workflow: None,
            secrets: None,
            publish: None,
            ci: None,
        }
    }
}
