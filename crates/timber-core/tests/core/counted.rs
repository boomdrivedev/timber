//! The counted policy of a channel, worked out over the fakes and a real
//! git history: the repository's first policy, a later policy counted as
//! it lands where its approvers are the counted ones, a change of them
//! counted once a counted approver signs it, a channel a policy does not
//! declare, the order signed policies count in, and the change that waits
//! with its statement
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).

use crate::world::{self, World, CASEY, MEMBER};
use timber_core::counted::{self, Counted, PolicyHeld, SignedPolicyAsk};
use timber_core::{promote, Asked, Landed, PromoteAsk, Promoted, Promotion, To};
use timber_fakes::FakeSigner;
use timber_seams::keys::Standing;
use timber_seams::{
    Act, AgentRules, Approvers, AskedOf, Asker, Audience, Branch, ChannelId, ChannelName,
    ClaimKind, ComponentName, DeclaredChannel, DeclaredInstallation, Digest, Envelope,
    InstallationId, InstallationName, Moved, NamedSigner, PolicyChange, PromotionPolicy, Record,
    Required, RequiredClaim, Revision, Root, RootFile, Satisfied, SeamError, SeamResult, Seams,
    SignedOver, SignedPolicy, Signer, SignerId, Team, Version, Waiting, Why,
};

const ALICE: &str = "alice";
const DANA: &str = "dana";

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new("stable"))
}

fn edge() -> ChannelId {
    ChannelId::new(None, ChannelName::new("edge"))
}

/// `id`, a member under `root`, who may claim a promotion.
fn under(id: &str, root: Root) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{}@{}", Digest::of(id.as_bytes()), root.name),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(root),
        installations: None,
        machines: None,
    }
}

fn casey() -> NamedSigner {
    world::casey()
}

fn alice() -> NamedSigner {
    under(ALICE, world::acme())
}

fn dana() -> NamedSigner {
    under(DANA, world::acme())
}

/// `acme` pinning another domain.
fn replaced() -> Root {
    Root {
        name: "acme".into(),
        domain: Digest::of(b"another domain's first entry"),
    }
}

/// A channel's policy naming no approvers and letting `members` alone
/// sign a person's move, requiring `claims`.
fn naming(members: &[NamedSigner], claims: Vec<RequiredClaim>) -> Required {
    Required::Channel {
        claims,
        promotes_from: None,
        promoted_by: vec![],
        approvers: Approvers::NoneNamed(members.to_vec()),
    }
}

/// A line of landed revisions over the world's fakes, each policy set as
/// the fake policy answers it, and the members as the fake signer tells
/// them.
struct Line {
    world: World,
    seams: Seams,
}

impl Line {
    fn new() -> Line {
        let world = World::new();
        for (id, member) in [
            (
                ALICE,
                "sha256:a11c06c97f0e00af1a1fc3328fa763a9269723c8db8fac4f93af71db186d6e90",
            ),
            (
                DANA,
                "sha256:da7a86a62052f0a1669f96ca826fe2886245693551b1d7a0fa03095304266447",
            ),
        ] {
            world.fakes.member(
                &SignerId::new(id),
                &timber_fakes::person(member),
                &world::acme(),
            );
        }
        let seams = world.fakes.seams();
        Line { world, seams }
    }

    /// A revision landed whose policy names `approvers` of `stable`,
    /// requiring `claims`, and lets `members` claim a promotion; a
    /// signature over it is about its own digest and `authority`'s file.
    fn landing(&self, channels: &[(ChannelId, Required)], members: &[NamedSigner]) -> Revision {
        let at = self.world.next("chore: the policy");
        self.says(&at, channels, members);
        at
    }

    /// The policy at `at`, as [`Line::landing`] has it.
    fn says(&self, at: &Revision, channels: &[(ChannelId, Required)], members: &[NamedSigner]) {
        for (channel, required) in channels {
            self.world.fakes.policy.require_at(
                at,
                Audience::Channel(channel.clone()),
                required.clone(),
            );
        }
        self.world.fakes.policy.signs_over(
            at,
            SignedOver {
                policy: Digest::of(format!("the policy at {at}").as_bytes()),
                roots: vec![RootFile {
                    name: "authority".into(),
                    path: ".config/timber/roots/authority.json".into(),
                    digest: Digest::of(b"a trusted root"),
                }],
                members: members.to_vec(),
            },
        );
    }

    /// A revision landed naming `approvers` of `stable`, each a member.
    fn at(&self, approvers: &[NamedSigner]) -> Revision {
        self.landing(&[(stable(), naming(approvers, vec![]))], approvers)
    }

    /// A revision landed whose policy for `stable` names `teams` as its
    /// approvers, letting `members` claim a promotion.
    fn naming_teams(&self, teams: &[&str], members: &[NamedSigner]) -> Revision {
        let required = Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::Named(teams.iter().map(|t| Team::new(*t)).collect()),
        };
        self.landing(&[(stable(), required)], members)
    }

    /// The first policy: a revision naming `approvers` of `stable`, set as
    /// the first policy reached from every revision.
    fn first(&self, approvers: &[NamedSigner]) -> Revision {
        let at = self.at(approvers);
        self.world.fakes.policy.first_policy(&at);
        at
    }

    fn head(&self, revision: &Revision) -> Landed {
        Landed::check(self.seams.landing.as_ref(), &self.world.main, revision).unwrap()
    }

    fn required(&self, head: &Revision, channel: &ChannelId) -> Required {
        self.seams
            .policy
            .policy_for(head, &Audience::Channel(channel.clone()))
            .unwrap()
    }

    /// `channel`'s counted policy at `head`.
    fn counted_of(&self, head: &Revision, channel: &ChannelId) -> SeamResult<Counted> {
        counted::counted(
            &self.seams,
            &self.world.history(),
            &self.head(head),
            channel,
            &self.required(head, channel),
        )
    }

    fn counted(&self, head: &Revision) -> Counted {
        self.counted_of(head, &stable()).unwrap()
    }

    /// The statement of the policy at `at`, signed by `signer` on a device
    /// of its own.
    fn signed(&self, at: &Revision, signer: &str) -> Envelope {
        self.signed_on(&FakeSigner::new(), at, signer)
    }

    /// [`Line::signed`] on `device`.
    fn signed_on(&self, device: &FakeSigner, at: &Revision, signer: &str) -> Envelope {
        let over = self.seams.policy.signed_over(at).unwrap();
        let claim = PolicyChange { roots: over.roots }.claim(over.policy, at.clone());
        device.hold(&SignerId::new(signer));
        device.sign(&claim, &SignerId::new(signer)).unwrap()
    }

    /// `signer`'s signed policy over `at`, held by the drive store.
    fn holds(&self, at: &Revision, signer: &str) {
        self.holds_as(at, self.signed(at, signer));
    }

    /// `envelope`, a signed policy over `at`, held by the drive store.
    fn holds_as(&self, at: &Revision, envelope: Envelope) {
        let over = self.seams.policy.signed_over(at).unwrap();
        self.seams
            .drive_store
            .record(&Record::SignedPolicy(SignedPolicy {
                branch: self.world.main.clone(),
                revision: at.clone(),
                policy: over.policy,
                envelope,
                channels: vec![],
                installations: vec![],
            }))
            .unwrap();
    }

    /// A person's move of `channel` to `0.2.0`, signed by `signer`, told
    /// through the counted approvers of `counted`.
    fn moves(
        &self,
        channel: &ChannelId,
        counted: &Counted,
        head: &Revision,
        signer: &str,
    ) -> SeamResult<()> {
        let promotion = Promotion {
            channel: channel.name.clone(),
            component: ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
            to: Moved {
                version: Version::new("0.2.0"),
                index: Digest::of(b"0.2.0's index"),
            },
            from: None,
            predecessor: None,
            asker: Asker::Person,
            cause: None,
            executor: None,
            policy: Satisfied {
                revision: head.clone(),
                claims: vec![],
            },
            at: 1_793_000_000,
        };
        let device = FakeSigner::new();
        device.hold(&SignerId::new(signer));
        let envelope = device
            .sign(&promotion.claim(head.clone()), &SignerId::new(signer))
            .unwrap();
        let listed = DeclaredChannel {
            channel: channel.clone(),
            policy: PromotionPolicy::Manual,
            promotes_from: None,
            after: vec![],
            soak_time: None,
            prereleases: false,
            followers_see: vec![],
        };
        counted::signed(
            &self.seams,
            counted,
            &listed,
            &self.required(head, channel),
            &envelope,
            &promotion,
            None,
        )
        .map(drop)
    }
}

fn ids(signers: &[NamedSigner]) -> Vec<&str> {
    let mut ids: Vec<&str> = signers.iter().map(|s| s.id.as_str()).collect();
    ids.sort_unstable();
    ids
}

fn names<T: ToString>(names: &[T]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

/// That `answer` refused a person's move naming `signer` and `approvers`.
fn not_approver(answer: SeamResult<()>, signer: &str, approvers: &[&str]) {
    match answer {
        Err(SeamError::Refused(r)) => match r.why {
            Why::NotApprover {
                asker,
                approvers: named,
                ..
            } => {
                assert_eq!(asker.as_str(), signer);
                assert_eq!(names(&named), approvers);
            }
            other => panic!("refused for {other:?}"),
        },
        other => panic!("{signer}'s move answered {other:?}"),
    }
}

// Requirement: The counted policy starts at the repository's first policy

/// The branch's first policy lists `main`, a workflow, alone; a later
/// revision lists `casey` as a member and as `stable`'s approver. The later
/// revision is the first policy, and `casey`'s move counts with nothing
/// waiting.
#[test]
fn the_first_policy_is_the_first_that_lists_a_member() {
    let line = Line::new();
    let main = NamedSigner {
        id: SignerId::new("main"),
        verified_by: "main's workflow".into(),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    line.landing(
        &[(
            stable(),
            Required::Channel {
                claims: vec![],
                promotes_from: None,
                promoted_by: vec![main],
                approvers: Approvers::NoneNamed(vec![]),
            },
        )],
        &[],
    );
    let first = line.first(&[casey()]);
    let counted = line.counted(&first);
    assert_eq!(counted.revision, first);
    assert_eq!(ids(counted.approvers.signers()), [CASEY]);
    assert_eq!(counted.waits, None);
    line.moves(&stable(), &counted, &first, CASEY).unwrap();
}

/// No revision on the line lets a member claim a promotion: the head's
/// policy counts, and no member may sign a person's move of `stable`.
#[test]
fn a_line_where_no_policy_lists_a_member_counts_the_head() {
    let line = Line::new();
    let head = line.landing(
        &[(
            stable(),
            Required::Channel {
                claims: vec![],
                promotes_from: None,
                promoted_by: vec![],
                approvers: Approvers::NoneNamed(vec![]),
            },
        )],
        &[],
    );
    let counted = line.counted(&head);
    assert_eq!(counted.revision, head);
    assert_eq!(counted.waits, None);
    let listed = DeclaredChannel {
        channel: stable(),
        policy: PromotionPolicy::Manual,
        promotes_from: None,
        after: vec![],
        soak_time: None,
        prereleases: false,
        followers_see: vec![],
    };
    let required = counted.required(&line.required(&head, &stable()));
    match timber_core::check::members_for(&listed, &required) {
        Err(SeamError::Refused(r)) => assert!(matches!(r.why, Why::NoMember { .. }), "{r:?}"),
        other => panic!("a person's move of stable was asked: {other:?}"),
    }
}

// Requirement: A later policy counts as it lands where its approvers are the counted ones

/// A revision that adds a review to `stable`'s claims and leaves its
/// approvers as they were counts as it lands: the review is required at
/// once, and nothing waits.
#[test]
fn a_claim_required_counts_as_it_lands() {
    let line = Line::new();
    line.first(&[casey()]);
    let review = RequiredClaim {
        kind: ClaimKind::Review,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![],
        asked_of: AskedOf::Every,
    };
    let head = line.landing(
        &[(stable(), naming(&[casey()], vec![review.clone()]))],
        &[casey()],
    );
    let counted = line.counted(&head);
    assert_eq!(counted.revision, head);
    assert_eq!(counted.waits, None);
    let required = counted.required(&line.required(&head, &stable()));
    assert_eq!(required.claims(), [review]);
}

/// The teams a channel names as its approvers, written in another order,
/// count as they land.
#[test]
fn the_approvers_written_in_another_order_count_as_they_land() {
    let line = Line::new();
    let first = line.naming_teams(&["@release", "@ops"], &[casey()]);
    line.world.fakes.policy.first_policy(&first);
    let head = line.naming_teams(&["@ops", "@release"], &[casey()]);
    let counted = line.counted(&head);
    assert_eq!(counted.revision, head);
    assert_eq!(counted.waits, None);
}

/// The members of a channel that names no approvers, listed in another
/// order, each listing and root as before, count as they land.
#[test]
fn the_members_listed_in_another_order_count_as_they_land() {
    let line = Line::new();
    line.first(&[casey(), dana()]);
    let head = line.at(&[dana(), casey()]);
    let counted = line.counted(&head);
    assert_eq!(counted.revision, head);
    assert_eq!(counted.waits, None);
}

// Requirement: A change of a channel's approvers counts once a counted approver signs it

/// `alice` added and no signed policy held: `alice`'s move is refused
/// naming `casey` as who may sign, and the change waits at the head for
/// `casey`, naming `alice` added.
#[test]
fn an_approver_added_unsigned_waits() {
    let line = Line::new();
    let first = line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    let counted = line.counted(&head);
    assert_eq!(counted.revision, first);
    assert_eq!(ids(counted.approvers.signers()), [CASEY]);
    let waits = counted.waits.clone().expect("the change waits");
    assert_eq!(waits.revision, head);
    assert_eq!(names(&waits.adds), [ALICE]);
    assert!(waits.removes.is_empty() && waits.changes.is_empty());
    assert_eq!(names(&waits.may_sign), [CASEY]);
    assert_eq!(
        waits.over,
        line.seams.policy.signed_over(&head).unwrap(),
        "the change names another policy's digests"
    );
    match line.moves(&stable(), &counted, &head, ALICE) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NotApprover {
                channel: stable(),
                asker: SignerId::new(ALICE),
                approvers: vec![SignerId::new(CASEY)],
                waits: Some(head.clone()),
            }
        ),
        other => panic!("alice's move answered {other:?}"),
    }
    line.moves(&stable(), &counted, &head, CASEY).unwrap();
}

/// `stable`'s counted approvers the team `@release`, a revision naming
/// `@ops` in its place, and `casey`'s signed policy over it held: no
/// member of a team counts, since timber reads no team's members, so the
/// signed policy counts for nothing, the change waits with no member who
/// may sign it, and `casey`'s move is refused naming the counted team
/// (a-gate-counts-an-approval-only-from-its-teams).
#[test]
fn a_change_of_a_channel_that_names_a_team_counts_no_members_signed_policy() {
    let line = Line::new();
    let first = line.naming_teams(&["@release"], &[casey()]);
    line.world.fakes.policy.first_policy(&first);
    let head = line.naming_teams(&["@ops"], &[casey()]);
    line.holds(&head, CASEY);
    let counted = line.counted(&head);
    assert_eq!(counted.revision, first);
    assert_eq!(
        counted.approvers.named(),
        Some(&[Team::new("@release")][..])
    );
    let waits = counted.waits.clone().expect("the change waits");
    assert_eq!(names(&waits.adds), ["@ops"]);
    assert_eq!(names(&waits.removes), ["@release"]);
    assert!(waits.changes.is_empty() && waits.may_sign.is_empty());
    match line.moves(&stable(), &counted, &head, CASEY) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NoTeamMember {
                channel: stable(),
                teams: vec![Team::new("@release")],
            }
        ),
        other => panic!("casey's move answered {other:?}"),
    }
}

/// `alice` added, and the drive store holds `casey`'s signed policy over it:
/// `alice`'s move counts, and nothing waits.
#[test]
fn an_approver_added_signed_by_a_counted_approver_counts() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    line.holds(&head, CASEY);
    let counted = line.counted(&head);
    assert_eq!(counted.revision, head);
    assert_eq!(ids(counted.approvers.signers()), [ALICE, CASEY]);
    assert_eq!(counted.waits, None);
    line.moves(&stable(), &counted, &head, ALICE).unwrap();
}

/// `dana` removed with no signed policy over it: `dana`'s move counts, and
/// the change waits naming `dana` removed.
#[test]
fn an_approver_removed_unsigned_still_counts_and_the_change_waits() {
    let line = Line::new();
    line.first(&[casey(), dana()]);
    let head = line.at(&[casey()]);
    let counted = line.counted(&head);
    line.moves(&stable(), &counted, &head, DANA).unwrap();
    let waits = counted.waits.expect("the change waits");
    assert_eq!(names(&waits.removes), [DANA]);
    assert!(waits.adds.is_empty());
}

/// The file of `acme` replaced by one naming another authority: a move
/// signed under that authority is refused under the counted root, and the
/// change names `casey` changed.
#[test]
fn a_root_file_replaced_unsigned_is_refused_under_the_counted_root() {
    let line = Line::new();
    line.first(&[casey()]);
    let moved = under(CASEY, replaced());
    let head = line.at(&[NamedSigner {
        verified_by: casey().verified_by,
        ..moved
    }]);
    let counted = line.counted(&head);
    let waits = counted.waits.clone().expect("the change waits");
    assert_eq!(names(&waits.changes), [CASEY]);
    line.world.fakes.member(
        &SignerId::new(CASEY),
        &timber_fakes::person(MEMBER),
        &replaced(),
    );
    not_approver(
        line.moves(&stable(), &counted, &head, CASEY),
        CASEY,
        &[CASEY],
    );
}

/// A signed policy that `alice`, no counted approver, signed counts for
/// nothing: `casey` alone may sign.
#[test]
fn a_signed_policy_by_a_signer_who_is_no_counted_approver_counts_for_nothing() {
    let line = Line::new();
    let first = line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    line.holds(&head, ALICE);
    let counted = line.counted(&head);
    assert_eq!(counted.revision, first);
    assert_eq!(ids(counted.approvers.signers()), [CASEY]);
    assert!(counted.waits.is_some());
}

/// `alice` listed by another principal's id, and `alice` listed under a root
/// of another name that pins the same domain: neither is the approver
/// counted, so each change waits naming her changed.
#[test]
fn an_approver_listed_by_another_principal_or_under_another_root_waits() {
    let line = Line::new();
    line.first(&[casey(), alice()]);
    let mut principal = alice();
    principal.verified_by = format!("{}@acme", Digest::of(b"another alice"));
    let named = under(
        ALICE,
        Root {
            name: "acme-too".into(),
            ..world::acme()
        },
    );
    for changed in [principal, named] {
        let head = line.at(&[casey(), changed]);
        let waits = line.counted(&head).waits.expect("the change waits");
        assert_eq!(waits.changes, [ALICE]);
        assert_eq!(names(&waits.may_sign), [CASEY, ALICE]);
    }
}

// Requirement: A signed policy whose key was revoked first counts for nothing

impl Line {
    /// The act of `casey`'s signed policy over `at` stands as `standing`.
    fn stands(&self, at: &Revision, standing: Standing) {
        let act = self.signed(at, CASEY).digest();
        self.world.fakes.keys.stands(&act, standing);
    }

    /// `casey` counted, a revision adding `alice`, and their signed policy
    /// over it held.
    fn alice_added() -> (Line, Revision) {
        let line = Line::new();
        line.first(&[casey()]);
        let head = line.at(&[casey(), alice()]);
        line.holds(&head, CASEY);
        (line, head)
    }
}

/// `casey`'s key revoked before a head that holds their signed policy, and a
/// key the ledger never held: `alice` is no counted approver, her move is
/// refused naming the change that waits, and the change waits again.
#[test]
fn a_signed_policy_whose_key_was_revoked_before_its_head_is_passed_over() {
    let (line, head) = Line::alice_added();
    for standing in [Standing::Revoked { entry: 28 }, Standing::NeverHeld] {
        line.stands(&head, standing);
        let counted = line.counted(&head);
        assert_eq!(ids(counted.approvers.signers()), [CASEY]);
        assert_eq!(counted.rests_on, []);
        let waits = counted.waits.clone().expect("the change waits again");
        assert_eq!(waits.revision, head);
        match line.moves(&stable(), &counted, &head, ALICE) {
            Err(SeamError::Refused(r)) => match r.why {
                Why::NotApprover { asker, waits, .. } => {
                    assert_eq!((asker.as_str(), waits), (ALICE, Some(head.clone())));
                }
                other => panic!("refused for {other:?}"),
            },
            other => panic!("alice's move answered {other:?}"),
        }
    }
}

/// A head that holds the signed policy, and then the key's revocation:
/// `alice` stays a counted approver, and her standing is settled.
#[test]
fn a_signed_policy_whose_key_was_revoked_after_its_head_still_counts() {
    let (line, head) = Line::alice_added();
    line.world
        .fakes
        .keys
        .revokes(&world::acme().domain, &timber_fakes::person(MEMBER).key, 35);
    line.stands(&head, Standing::ForGood { entry: 30 });
    let counted = line.counted(&head);
    assert_eq!(ids(counted.approvers.signers()), [ALICE, CASEY]);
    assert_eq!(counted.waits, None);
    counted.settled(&SignerId::new(ALICE)).unwrap();
}

/// A ledger that cannot be read leaves the counted policy unreadable, and
/// never the approvers as if the policy counted for nothing.
#[test]
fn a_ledger_that_cannot_be_read_leaves_the_counted_policy_unreadable() {
    let (line, head) = Line::alice_added();
    line.world.fakes.keys.fault(
        timber_fakes::KeysOp::Standing,
        timber_fakes::Fault::Unreadable("the head was refused".into()),
        timber_fakes::Times::Once,
    );
    match line.counted_of(&head, &stable()) {
        Err(SeamError::Unreadable(u)) => assert!(u.what.contains(CASEY), "{}", u.what),
        other => panic!("answered {other:?}"),
    }
}

// Requirement: A move settles the signed policies it rests on

/// `casey`'s signed policy adding `alice` waits: `alice` counts as an
/// approver, and at a gate her standing is refused naming the policy and
/// the store's head it waits for, while `casey`'s, which rests on the first
/// policy, is settled; once one head holds both, hers is settled too.
#[test]
fn an_approver_is_settled_once_the_policy_that_brought_them_counts_for_good() {
    let (line, head) = Line::alice_added();
    line.stands(&head, Standing::Waits);
    let counted = line.counted(&head);
    assert_eq!(ids(counted.approvers.signers()), [ALICE, CASEY]);
    counted.settled(&SignerId::new(CASEY)).unwrap();
    match counted.settled(&SignerId::new(ALICE)) {
        Err(SeamError::Refused(r)) => match r.why {
            Why::ActWaits { signer, act, .. } => {
                assert_eq!(signer.as_str(), CASEY);
                assert_eq!(act, line.signed(&head, CASEY).digest());
            }
            other => panic!("refused for {other:?}"),
        },
        other => panic!("answered {other:?}"),
    }
    line.stands(&head, Standing::ForGood { entry: 30 });
    line.counted(&head).settled(&SignerId::new(ALICE)).unwrap();
}

// Requirement: A signed policy by a revoked key is not recorded

/// `casey`'s key revoked at entry 35, and a policy signed with it given to
/// be recorded: refused naming `casey`, the fingerprint and the entry;
/// nothing held.
#[test]
fn a_signed_policy_by_a_revoked_key_is_refused_and_nothing_is_held() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    let key = timber_fakes::person(MEMBER).key;
    line.world
        .fakes
        .keys
        .revokes(&world::acme().domain, &key, 35);
    match line.record(line.signed(&head, CASEY)) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::KeyRevoked {
                signer: SignerId::new(CASEY),
                key: timber_core::domain::fingerprint(&key),
                entry: 35,
            }
        ),
        other => panic!("answered {other:?}"),
    }
    assert!(line.held().is_empty());
}

// Requirement: A channel that a policy does not declare has its members as approvers

/// The counted policy declares no `edge` and lets `casey` alone claim a
/// promotion; the head declares `edge` with `approvers = ["alice"]`:
/// `edge`'s counted approver is `casey`, its change waits for them, and
/// `alice`'s move of it is refused.
#[test]
fn a_channel_declared_later_with_approvers_waits() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.landing(
        &[
            (stable(), naming(&[casey()], vec![])),
            (edge(), naming(&[alice()], vec![])),
        ],
        &[casey(), alice()],
    );
    let counted = line.counted_of(&head, &edge()).unwrap();
    assert_eq!(ids(counted.approvers.signers()), [CASEY]);
    assert_eq!(counted.approvers.named(), None);
    let waits = counted.waits.clone().expect("edge's change waits");
    assert_eq!(names(&waits.may_sign), [CASEY]);
    not_approver(line.moves(&edge(), &counted, &head, ALICE), ALICE, &[CASEY]);
}

/// The head declares `edge` with no approvers and the members as before:
/// its approvers are the counted ones, and its policy counts as it lands.
#[test]
fn a_channel_declared_later_with_no_approvers_counts_as_it_lands() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.landing(
        &[
            (stable(), naming(&[casey()], vec![])),
            (
                edge(),
                Required::Channel {
                    claims: vec![],
                    promotes_from: None,
                    promoted_by: vec![],
                    approvers: Approvers::NoneNamed(vec![casey()]),
                },
            ),
        ],
        &[casey()],
    );
    let counted = line.counted_of(&head, &edge()).unwrap();
    assert_eq!(counted.revision, head);
    assert_eq!(counted.waits, None);
}

// Requirement: Signed policies count in the order the drive store holds them

/// Revision A adds `alice` and `casey` signs it; revision B removes
/// `casey` and `alice` signs it, recorded in that order: `alice` alone is
/// counted, and `casey`'s move is refused.
#[test]
fn two_changes_each_signed_in_turn_count_in_order() {
    let line = Line::new();
    line.first(&[casey()]);
    let a = line.at(&[casey(), alice()]);
    let b = line.at(&[alice()]);
    line.holds(&a, CASEY);
    line.holds(&b, ALICE);
    let counted = line.counted(&b);
    assert_eq!(counted.revision, b);
    assert_eq!(ids(counted.approvers.signers()), [ALICE]);
    assert_eq!(counted.waits, None);
    not_approver(line.moves(&stable(), &counted, &b, CASEY), CASEY, &[ALICE]);
}

/// `stable`'s counted policy is at B when the drive store then holds a signed
/// policy over A, which B reaches: the one over A is passed over.
#[test]
fn a_signed_policy_over_a_revision_before_the_counted_one_is_passed_over() {
    let line = Line::new();
    line.first(&[casey()]);
    let a = line.at(&[casey(), alice()]);
    let b = line.at(&[casey(), alice(), dana()]);
    line.holds(&b, CASEY);
    line.holds(&a, CASEY);
    let head = line.at(&[casey(), alice(), dana()]);
    let counted = line.counted(&head);
    assert_eq!(ids(counted.approvers.signers()), [ALICE, CASEY, DANA]);
    assert_eq!(counted.waits, None);
    let at_b = line.counted(&b);
    assert_eq!(at_b.revision, b, "the counted policy moved off B");
}

// Requirement: Each check names the change that waits

/// The head adds `alice` with no signed policy over it: the change names
/// the head, the policy's digest, `alice` added and `casey` as who may sign
/// it; and where the head's approvers are the counted ones, none waits.
#[test]
fn each_check_names_the_change_that_waits_and_none_where_none_does() {
    let line = Line::new();
    let first = line.first(&[casey()]);
    assert_eq!(line.counted(&first).waits, None);
    let head = line.at(&[casey(), alice()]);
    let waits = line.counted(&head).waits.expect("the change waits");
    assert_eq!(waits.revision, head);
    assert_eq!(
        waits.over.policy,
        Digest::of(format!("the policy at {head}").as_bytes())
    );
    assert_eq!(names(&waits.adds), [ALICE]);
    assert_eq!(names(&waits.may_sign), [CASEY]);
}

// Requirement: A change that waits is answered with the statement to sign

/// The statement is the in-toto statement of a `policy_change` about the
/// head's policy file, naming the head and `authority`'s file; asked twice at
/// one head, it is the same byte for byte.
#[test]
fn a_change_that_waits_is_answered_with_one_statement_to_sign() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    let once = line
        .counted(&head)
        .waits
        .expect("the change waits")
        .statement;
    let twice = line
        .counted(&head)
        .waits
        .expect("the change waits")
        .statement;
    assert_eq!(once, twice);
    let statement: serde_json::Value = serde_json::from_str(&once.payload).unwrap();
    assert_eq!(
        statement["predicateType"],
        "https://timber.dev/claim/policy_change/v1"
    );
    assert_eq!(statement["predicate"]["revision"], head.as_str());
    assert_eq!(
        statement["subject"][0]["digest"]["sha256"],
        Digest::of(format!("the policy at {head}").as_bytes()).hex()
    );
    assert_eq!(statement["predicate"]["roots"][0]["name"], "authority");
    assert_eq!(once.payload.as_bytes(), line.signed(&head, CASEY).payload);
}

// Requirement: A signed policy is recorded only where it would count

impl Line {
    /// `envelope` given to be recorded as a signed policy on `main`.
    fn record(&self, envelope: Envelope) -> SeamResult<PolicyHeld> {
        counted::record(
            &self.seams,
            &self.world.history(),
            &SignedPolicyAsk {
                branch: self.world.main.clone(),
                envelope,
                at: 1_793_000_000,
            },
        )
    }

    /// The signed policies the drive store holds.
    fn held(&self) -> Vec<SignedPolicy> {
        self.world.fakes.drive_store.signed_recorded()
    }
}

/// `stable`'s change adding `alice` waits, and `casey`, its counted
/// approver, signs the statement: the drive store holds it as made, and the
/// answer names `stable`.
#[test]
fn a_counted_approvers_signed_policy_is_recorded_naming_the_channels_it_counts_for() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    let envelope = line.signed(&head, CASEY);
    let held = line.record(envelope.clone()).unwrap();
    assert_eq!(held.revision, head);
    assert_eq!(held.signer, SignerId::new(CASEY));
    assert_eq!(held.channels, [stable()]);
    let kept = line.held();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0].envelope, envelope);
    assert_eq!(kept[0].revision, head);
    assert_eq!(line.counted(&head).waits, None);
}

/// `alice` signs the statement of her own addition: refused naming her
/// and, for `stable`, `casey` as who may sign; nothing held, and a refusal
/// of the act `policy` recorded naming the branch and the revision.
#[test]
fn a_signed_policy_by_a_signer_who_is_no_counted_approver_is_refused_and_recorded() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    match line.record(line.signed(&head, ALICE)) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::CountsForNoChannel {
                signer: SignerId::new(ALICE),
                waiting: vec![Waiting {
                    channel: stable(),
                    installation: None,
                    may_sign: vec![SignerId::new(CASEY)],
                }],
            }
        ),
        other => panic!("alice's signed policy answered {other:?}"),
    }
    assert_eq!(line.held(), vec![]);
    let refusals = line.world.fakes.drive_store.refusals_recorded();
    let [refusal] = refusals.as_slice() else {
        panic!("{refusals:?}")
    };
    assert_eq!(refusal.act, Act::Policy);
    assert_eq!(refusal.branch, Some(line.world.main.clone()));
    assert_eq!(refusal.revision, Some(head));
    assert!(refusal.words.contains(ALICE), "{}", refusal.words);
}

/// A bolt's policy names `alice` alone as `stable`'s approver, and `alice`, and
/// then `casey`, `main`'s own approver, signs it for the bolt: it counts for no
/// channel, nothing is held, and `main`'s approver stays `casey`
/// (the-policy-is-read-from-a-landed-revision).
#[test]
fn a_bolts_signed_policy_changes_no_approver_of_mains_channel() {
    let line = Line::new();
    let mains = line.first(&[casey()]);
    let (world, bolt) = (&line.world, Branch::new("bolt/x"));
    world.repo.branch(bolt.as_str(), None);
    let on_the_bolt = world
        .repo
        .touch("chore: the bolt's policy", &["crates/lib"]);
    for landed in [&mains, &on_the_bolt] {
        world.fakes.landing.land(&bolt, landed);
    }
    let named = [(stable(), naming(&[alice()], vec![]))];
    line.says(&on_the_bolt, &named, &[alice()]);

    for signer in [ALICE, CASEY] {
        let ask = SignedPolicyAsk {
            branch: bolt.clone(),
            envelope: line.signed(&on_the_bolt, signer),
            at: 1_793_000_000,
        };
        match counted::record(&line.seams, &world.history(), &ask) {
            Err(SeamError::Refused(r)) => {
                assert!(matches!(r.why, Why::CountsForNoChannel { .. }), "{r:?}");
            }
            other => panic!("{signer}'s signed policy answered {other:?}"),
        }
    }
    assert_eq!(line.held(), vec![]);
    let counted = line.counted(&mains);
    assert_eq!(ids(counted.approvers.signers()), [CASEY]);
    assert_eq!(counted.waits, None);
}

/// A signed policy naming the head and a digest that is not its policy
/// file's: refused naming the revision, the digest it names and the
/// file's; nothing held.
#[test]
fn a_signed_policy_over_other_bytes_is_refused_naming_each_digest() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    let over = line.seams.policy.signed_over(&head).unwrap();
    let other = Digest::of(b"another policy file");
    let claim = PolicyChange {
        roots: over.roots.clone(),
    }
    .claim(other.clone(), head.clone());
    let device = FakeSigner::new();
    device.hold(&SignerId::new(CASEY));
    let envelope = device.sign(&claim, &SignerId::new(CASEY)).unwrap();
    match line.record(envelope) {
        Err(SeamError::Refused(r)) => match r.why {
            Why::SignedOther {
                revision,
                names,
                is,
            } => {
                assert_eq!(revision, head);
                assert_eq!(names.policy, other);
                assert_eq!(is.policy, over.policy);
            }
            why => panic!("refused for {why:?}"),
        },
        other => panic!("a signed policy over other bytes answered {other:?}"),
    }
    assert_eq!(line.held(), vec![]);
}

/// No channel's change waits at the head, and `casey` signs a statement
/// over it: refused, saying no change waits; nothing held.
#[test]
fn a_signed_policy_where_nothing_waits_is_refused() {
    let line = Line::new();
    let first = line.first(&[casey()]);
    let words = match line.record(line.signed(&first, CASEY)) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(
                r.why,
                Why::CountsForNoChannel {
                    signer: SignerId::new(CASEY),
                    waiting: vec![],
                }
            );
            r.why.to_string()
        }
        other => panic!("a signed policy with nothing waiting answered {other:?}"),
    };
    assert!(words.contains("no change waits"), "{words}");
    assert_eq!(line.held(), vec![]);
}

/// Revision A adds `alice` and `casey` signs it, and B then lands removing
/// `alice`, so B counts as it lands; `casey`'s signed policy over A,
/// recorded after B, would bring `alice` back: refused, saying no change
/// waits; nothing held, the counted policy stays at B, and `alice`'s move
/// is refused.
#[test]
fn a_signed_policy_over_a_revision_before_one_that_counted_as_it_landed_is_refused() {
    let line = Line::new();
    line.first(&[casey()]);
    let a = line.at(&[casey(), alice()]);
    let signed_at_a = line.signed(&a, CASEY);
    let b = line.at(&[casey()]);
    let before = line.counted(&b);
    assert_eq!((before.revision, before.waits), (b.clone(), None));
    match line.record(signed_at_a) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::CountsForNoChannel {
                signer: SignerId::new(CASEY),
                waiting: vec![],
            }
        ),
        other => panic!("a signed policy over a revision before B answered {other:?}"),
    }
    assert_eq!(line.held(), vec![]);
    let after = line.counted(&b);
    assert_eq!(after.revision, b, "the counted policy moved off B");
    assert_eq!(ids(after.approvers.signers()), [CASEY]);
    assert_eq!(after.waits, None);
    not_approver(line.moves(&stable(), &after, &b, ALICE), ALICE, &[CASEY]);
}

/// As above, with C after B adding `dana`, so a change waits at the head:
/// the signed policy over A is refused, naming `stable` with `casey` as
/// who may sign, and the counted approver stays `casey`.
#[test]
fn a_signed_policy_over_a_revision_before_one_that_counted_as_it_landed_is_refused_while_a_later_change_waits(
) {
    let line = Line::new();
    line.first(&[casey()]);
    let a = line.at(&[casey(), alice()]);
    line.at(&[casey()]);
    let c = line.at(&[casey(), dana()]);
    match line.record(line.signed(&a, CASEY)) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::CountsForNoChannel {
                signer: SignerId::new(CASEY),
                waiting: vec![Waiting {
                    channel: stable(),
                    installation: None,
                    may_sign: vec![SignerId::new(CASEY)],
                }],
            }
        ),
        other => panic!("a signed policy over a revision before B answered {other:?}"),
    }
    assert_eq!(line.held(), vec![]);
    let counted = line.counted(&c);
    assert_eq!(ids(counted.approvers.signers()), [CASEY]);
    let waits = counted.waits.clone().expect("C's change waits");
    assert_eq!(names(&waits.adds), [DANA]);
    not_approver(line.moves(&stable(), &counted, &c, ALICE), ALICE, &[CASEY]);
}

/// `stable` and `edge` each start at `casey`; A adds `alice` to `stable`
/// and `dana` to `edge`, and `casey` signs it; B then removes `alice` from
/// `stable`, so B counts for `stable` as it lands, and keeps `dana` on
/// `edge`. `casey`'s signed policy over A, recorded after B, would move
/// `edge` but would bring `alice` back on `stable`: refused whole, naming
/// `edge` with `casey` as who may sign; nothing held, `stable` stays at B
/// and `alice`'s move of it is refused. `casey`'s signed policy over B is
/// then held naming `edge` alone, and `stable` still stays at B.
#[test]
fn a_signed_policy_over_a_revision_before_one_that_counted_as_it_landed_for_one_channel_of_two_is_refused(
) {
    let both = |s: &[NamedSigner], e: &[NamedSigner]| {
        vec![(stable(), naming(s, vec![])), (edge(), naming(e, vec![]))]
    };
    let line = Line::new();
    let first = line.landing(&both(&[casey()], &[casey()]), &[casey()]);
    line.world.fakes.policy.first_policy(&first);
    let a = line.landing(
        &both(&[casey(), alice()], &[casey(), dana()]),
        &[casey(), alice(), dana()],
    );
    let signed_at_a = line.signed(&a, CASEY);
    let b = line.landing(&both(&[casey()], &[casey(), dana()]), &[casey(), dana()]);
    let before = line.counted_of(&b, &stable()).unwrap();
    assert_eq!((before.revision, before.waits), (b.clone(), None));

    match line.record(signed_at_a) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::CountsForNoChannel {
                signer: SignerId::new(CASEY),
                waiting: vec![Waiting {
                    channel: edge(),
                    installation: None,
                    may_sign: vec![SignerId::new(CASEY)],
                }],
            }
        ),
        other => panic!("a signed policy over a revision before B answered {other:?}"),
    }
    assert_eq!(line.held(), vec![]);
    let stable_after = line.counted_of(&b, &stable()).unwrap();
    assert_eq!(
        stable_after.revision, b,
        "stable's counted policy moved off B"
    );
    assert_eq!(ids(stable_after.approvers.signers()), [CASEY]);
    assert_eq!(stable_after.waits, None);
    not_approver(
        line.moves(&stable(), &stable_after, &b, ALICE),
        ALICE,
        &[CASEY],
    );
    let edge_after = line.counted_of(&b, &edge()).unwrap();
    assert_eq!(ids(edge_after.approvers.signers()), [CASEY]);
    assert_eq!(
        names(&edge_after.waits.expect("edge's change waits").adds),
        [DANA]
    );

    let held = line.record(line.signed(&b, CASEY)).unwrap();
    assert_eq!((held.revision, held.channels), (b.clone(), vec![edge()]));
    let stable_held = line.counted_of(&b, &stable()).unwrap();
    assert_eq!(stable_held.revision, b);
    assert_eq!(ids(stable_held.approvers.signers()), [CASEY]);
    assert_eq!(stable_held.waits, None);
    let edge_held = line.counted_of(&b, &edge()).unwrap();
    assert_eq!(ids(edge_held.approvers.signers()), [CASEY, DANA]);
    assert_eq!(edge_held.waits, None);
}

/// Revision A adds `alice` and B adds `dana` after it, and `casey` signs A
/// once B is the head: no revision after A names `casey` alone again, so
/// the signed policy over A is held, and B's change waits for `alice` or
/// `casey`.
#[test]
fn a_signed_policy_over_a_revision_before_another_change_is_held() {
    let line = Line::new();
    line.first(&[casey()]);
    let a = line.at(&[casey(), alice()]);
    let b = line.at(&[casey(), alice(), dana()]);
    let held = line.record(line.signed(&a, CASEY)).unwrap();
    assert_eq!((held.revision, held.channels), (a.clone(), vec![stable()]));
    let counted = line.counted(&b);
    assert_eq!(counted.revision, a);
    assert_eq!(ids(counted.approvers.signers()), [ALICE, CASEY]);
    let waits = counted.waits.expect("B's change waits");
    assert_eq!(names(&waits.adds), [DANA]);
}

/// `casey`'s signed policy over A is held while A is the head, and B then
/// lands naming `casey` alone again: A still counts, since its signed
/// policy was held before B landed, and B's removal of `alice` waits.
#[test]
fn a_signed_policy_held_before_a_later_revision_names_the_first_approvers_again_still_counts() {
    let line = Line::new();
    line.first(&[casey()]);
    let a = line.at(&[casey(), alice()]);
    line.record(line.signed(&a, CASEY)).unwrap();
    let b = line.at(&[casey()]);
    let counted = line.counted(&b);
    assert_eq!(counted.revision, a);
    assert_eq!(ids(counted.approvers.signers()), [ALICE, CASEY]);
    let waits = counted.waits.expect("B's change waits");
    assert_eq!(names(&waits.removes), [ALICE]);
}

/// A signed move of `stable` given as a signed policy: refused naming the
/// kind `promotion`; nothing held.
#[test]
fn a_signed_move_given_as_a_signed_policy_is_refused_naming_its_kind() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    let promotion = Promotion {
        channel: stable().name,
        component: ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
        to: Moved {
            version: Version::new("0.2.0"),
            index: Digest::of(b"0.2.0's index"),
        },
        from: None,
        predecessor: None,
        asker: Asker::Person,
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: head.clone(),
            claims: vec![],
        },
        at: 1_793_000_000,
    };
    let device = FakeSigner::new();
    device.hold(&SignerId::new(CASEY));
    let envelope = device
        .sign(&promotion.claim(head.clone()), &SignerId::new(CASEY))
        .unwrap();
    match line.record(envelope) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(
                r.why,
                Why::NotAPolicyChange {
                    kind: ClaimKind::Promotion
                }
            );
            let words = r.why.to_string();
            assert!(words.contains("of the kind policy_change"), "{words}");
        }
        other => panic!("a signed move answered {other:?}"),
    }
    assert_eq!(line.held(), vec![]);
}

// Requirement: An older policy is read without the keys that timber does
// not know

/// The first policy holds a key that timber does not know, and the head
/// mends it and adds `alice` with no signed policy: the counted approvers
/// stay the first policy's, and the answer names the key.
#[test]
fn unknown_key_in_an_earlier_policy_leaves_its_approvers_counted() {
    let line = Line::new();
    let first = line.first(&[casey()]);
    let keys = world::misspelled(&line.world.fakes.policy, &first);
    let head = line.at(&[casey(), alice()]);
    let counted = line.counted(&head);
    assert_eq!(counted.revision, first);
    assert_eq!(ids(counted.approvers.signers()), [CASEY]);
    assert!(counted.waits.is_some());
    assert_eq!(counted.unknown_keys, keys);
    let json = serde_json::to_value(&counted).unwrap();
    assert_eq!(json["unknown_keys"][0]["key"], "aprovers", "{json}");
}

/// A later policy with such a key between the first and the head counts as
/// it lands where its approvers are the counted ones, and changes none.
#[test]
fn unknown_key_in_a_policy_between_changes_no_counted_approver() {
    let line = Line::new();
    line.first(&[casey()]);
    let between = line.at(&[casey()]);
    world::misspelled(&line.world.fakes.policy, &between);
    let head = line.at(&[casey()]);
    let counted = line.counted(&head);
    assert_eq!(counted.revision, head);
    assert_eq!(ids(counted.approvers.signers()), [CASEY]);
    assert_eq!(counted.unknown_keys, []);
}

/// `casey` signs an older policy that holds such a key, a listing counted
/// from a first policy that holds one too: it is held, and the answer names
/// each of the two keys once.
#[test]
fn unknown_key_in_a_signed_older_policy_is_named_where_it_is_held() {
    let line = Line::new();
    let first = line.first(&[casey()]);
    let older = line.at(&[casey(), alice()]);
    let signed = line.signed(&older, CASEY);
    let mut keys = world::misspelled(&line.world.fakes.policy, &older);
    keys.extend(world::misspelled(&line.world.fakes.policy, &first));
    line.at(&[casey(), alice(), dana()]);
    let held = line.record(signed).unwrap();
    assert_eq!((held.revision, held.channels), (older, vec![stable()]));
    assert_eq!(held.unknown_keys, keys);
}

/// `lib` published at the head and `stable` of `lib` declared, its
/// counted approver `casey` at a first policy, and `alice` added at the
/// head with no signed policy over it.
fn moving() -> (World, ChannelId) {
    let world = World::new();
    let stable = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("stable"));
    let builder = NamedSigner {
        id: SignerId::new(world::HOST),
        verified_by: format!("{}'s key", world::HOST),
        kinds: vec![ClaimKind::Provenance],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    let required = Required::Channel {
        claims: vec![],
        promotes_from: None,
        promoted_by: vec![builder],
        approvers: Approvers::NoneNamed(vec![casey()]),
    };
    world
        .fakes
        .policy
        .require(Audience::Channel(stable.clone()), required.clone());
    world.approvers_change(&stable, &required);
    world.publish_one(&world.ask_for("lib")).unwrap();
    (world, stable)
}

fn to_the_version() -> PromoteAsk {
    PromoteAsk {
        branch: timber_seams::Branch::new("main"),
        component: Some(ComponentName::new("lib")),
        channel: ChannelName::new("stable"),
        to: To::Version(Version::new("0.2.0")),
        from: None,
        at: 1_793_000_000,
    }
}

/// A move whose counted policy holds such a key is asked and recorded, and
/// each of its two answers names the key.
#[test]
fn unknown_key_in_the_counted_policy_is_named_by_a_move() {
    let (world, _) = moving();
    let keys = world::misspelled(&world.fakes.policy, &world.start);
    let asked = promote(&world.fakes.seams(), &world.history(), &to_the_version()).unwrap();
    match &asked {
        Asked::Move { unknown_keys, .. } => assert_eq!(*unknown_keys, keys),
        other => panic!("the ask answered {other:?}"),
    }
    match world.casey_moves(&to_the_version()) {
        Ok(Promoted::Moved { unknown_keys, .. }) => assert_eq!(unknown_keys, keys),
        other => panic!("the move answered {other:?}"),
    }
}

/// A head whose policy holds such a key: a move signed before it is
/// refused at its record, none is asked, and the channel stays where it
/// was.
#[test]
fn unknown_key_at_the_head_moves_nothing() {
    let (world, stable) = moving();
    let asked = promote(&world.fakes.seams(), &world.history(), &to_the_version()).unwrap();
    let signed = world::signed_move(&asked, CASEY);
    world::misspelled(&world.fakes.policy, &world.head);
    let again = promote(&world.fakes.seams(), &world.history(), &to_the_version());
    assert!(matches!(again, Err(SeamError::Unreadable(_))), "{again:?}");
    let recorded = timber_core::record_signed(
        &world.fakes.seams(),
        &world.history(),
        &timber_core::RecordAsk {
            branch: world.main.clone(),
            envelope: signed,
            at: 1_793_000_000,
        },
    );
    assert!(
        matches!(recorded, Err(SeamError::Unreadable(_))),
        "{recorded:?}"
    );
    let chain = timber_seams::DriveStore::chain(&world.fakes.drive_store, &stable);
    assert!(chain.map_or(true, |c| c.claims.is_empty()));
}

/// `casey`, the counted approver, signs the policy that adds `alice`: the
/// signature is over that policy, is held, and `alice`'s move counts.
#[test]
fn claim_form_counts_a_signed_policy() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    assert!(line.counted(&head).waits.is_some());
    let envelope = line.signed(&head, CASEY);
    let over = line.seams.policy.signed_over(&head).unwrap();
    let own = timber_core::names::own(&line.seams);
    assert_eq!(counted::is_over(&own, &envelope, &head, &over), Ok(true));

    let answer = line.record(envelope);
    assert!(answer.is_ok(), "{answer:?}");
    let counted = line.counted(&head);
    assert_eq!(counted.waits, None);
    assert_eq!(counted.revision, head);
    line.moves(&stable(), &counted, &head, ALICE).unwrap();
}

// Requirement: A claim for another repository counts for nothing

/// A device that signs for the repository at `address`.
fn device_at(address: &str) -> FakeSigner {
    let device = FakeSigner::new();
    device.at(timber_seams::Address::parse(address));
    device
}

/// `casey`'s signed policy that adds `alice`, made for another repository
/// whose policy file has the same bytes and held by the drive's store: the
/// change waits, and `alice` is no approver.
#[test]
fn names_of_another_repositorys_signed_policy_count_for_no_approver() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    let other = line.signed_on(&device_at(world::SITE), &head, CASEY);
    line.holds_as(&head, other.clone());
    let counted = line.counted(&head);
    assert_eq!(ids(counted.approvers.signers()), [CASEY]);
    assert_eq!(counted.waits.map(|w| w.revision), Some(head.clone()));

    let refused = world::misnamed(line.record(other));
    assert_eq!(refused.kind, ClaimKind::PolicyChange);
    assert_eq!(refused.why, world::of_site());

    line.holds(&head, CASEY);
    assert_eq!(ids(line.counted(&head).approvers.signers()), [ALICE, CASEY]);
}

// Requirement: A person's statement names the repository

/// The statement of a change that waits holds the repository's address, and
/// what is signed with no address is refused at its record, which says to ask
/// for the statement again.
#[test]
fn names_statement_of_a_policys_change_holds_the_address_and_its_record_asks_it() {
    let line = Line::new();
    line.first(&[casey()]);
    let head = line.at(&[casey(), alice()]);
    let waits = line.counted(&head).waits.unwrap();
    let statement: serde_json::Value = serde_json::from_str(&waits.statement.payload).unwrap();
    assert_eq!(statement["predicate"]["repository"], world::APP);

    let nowhere = FakeSigner::new();
    nowhere.at(None);
    let refused = world::misnamed(line.record(line.signed_on(&nowhere, &head, CASEY)));
    let why = timber_seams::Misnamed::NoAddress {
        read_for: world::APP.into(),
    };
    assert_eq!(refused.why, why);
    let words = refused.to_string();
    assert!(words.contains("ask for the statement again"), "{words}");
    assert_eq!(line.held(), vec![]);

    line.record(line.signed(&head, CASEY)).unwrap();
}

// Requirement: A signed policy names each installation it moves

fn alpha() -> ChannelId {
    ChannelId::new(None, ChannelName::new("alpha"))
}

/// The installation `name`, following `channel`.
fn follows(name: &str, channel: ChannelId) -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new(name),
        channel,
        waits: false,
        approvers: vec![],
        target: None,
        applied_by: None,
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

fn installation(name: &str) -> InstallationId {
    InstallationId {
        component: None,
        name: InstallationName::new(name),
    }
}

impl Line {
    /// A revision landed whose `stable` is approved by `stables` and whose
    /// `alpha` by `alphas`, declaring `installations`.
    fn deploys(
        &self,
        stables: &[NamedSigner],
        alphas: &[NamedSigner],
        installations: &[DeclaredInstallation],
    ) -> Revision {
        let at = self.landing(
            &[
                (stable(), naming(stables, vec![])),
                (alpha(), naming(alphas, vec![])),
            ],
            &[casey(), alice(), dana()],
        );
        for declared in installations {
            self.world.fakes.policy.declares_at(&at, declared.clone());
        }
        at
    }

    /// `production` follows `stable`, which `casey` approves, and `alice`
    /// approves `alpha`; `casey` signed the policy, which let `dana` approve
    /// `stable` too.
    fn production_on_stable(&self) -> Revision {
        let production = [follows("production", stable())];
        let first = self.deploys(&[casey()], &[alice()], &production);
        self.world.fakes.policy.first_policy(&first);
        let signed = self.deploys(&[casey(), dana()], &[alice()], &production);
        let held = self.record(self.signed(&signed, CASEY)).unwrap();
        assert_eq!(held.channels, [stable()]);
        assert_eq!(held.installations, [installation("production")]);
        signed
    }
}

/// A merge points `production` from `stable` at `alpha`. `alice`, who
/// approves `alpha`, signs it: her signature moves `alpha`, whose approvers
/// the merge changes too, and never `production`, which waits for `casey` or
/// `dana`, who approve the channel that it follows in the signed policy.
/// `casey`'s signature of the same policy then moves `production`.
#[test]
fn an_installation_that_stands_moves_by_the_approvers_of_the_channel_it_leaves() {
    let line = Line::new();
    let counted = line.production_on_stable();
    let head = line.deploys(
        &[casey()],
        &[alice(), dana()],
        &[follows("production", alpha())],
    );

    let by_alice = line.record(line.signed(&head, ALICE)).unwrap();
    assert_eq!(by_alice.channels, [alpha()]);
    assert_eq!(by_alice.installations, []);
    let waits = counted::installations_waiting(
        &line.seams,
        &line.world.history(),
        &line.head(&head),
        &line.held(),
    )
    .unwrap();
    let [production] = waits.as_slice() else {
        panic!("{waits:?}")
    };
    assert_eq!(production.installation, installation("production"));
    assert_eq!(production.counted, counted);
    assert_eq!(production.channel, stable());
    assert_eq!(ids(production.approvers.signers()), [CASEY, DANA]);

    let by_casey = line.record(line.signed(&head, CASEY)).unwrap();
    assert_eq!(by_casey.channels, [stable()]);
    assert_eq!(by_casey.installations, [installation("production")]);
    assert_eq!(
        line.held().last().unwrap().installations,
        [installation("production")]
    );
}

/// Where the merge changes nothing but where `production` points, `alice`'s
/// signature is refused, naming `production` and who may sign it, and
/// `dana`'s is held, moving `production` and no channel.
#[test]
fn a_signature_that_moves_an_installation_alone_is_held() {
    let line = Line::new();
    line.production_on_stable();
    let head = line.deploys(
        &[casey(), dana()],
        &[alice()],
        &[follows("production", alpha())],
    );
    match line.record(line.signed(&head, ALICE)) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::CountsForNoChannel {
                signer: SignerId::new(ALICE),
                waiting: vec![Waiting {
                    channel: stable(),
                    installation: Some(InstallationName::new("production")),
                    may_sign: vec![SignerId::new(CASEY), SignerId::new(DANA)],
                }],
            }
        ),
        other => panic!("alice's signed policy answered {other:?}"),
    }
    let held = line.record(line.signed(&head, DANA)).unwrap();
    assert_eq!(held.channels, []);
    assert_eq!(held.installations, [installation("production")]);
}

/// A new installation moves by the approvers of the channel that it follows
/// in the landed policy, and one that the merge removes by those of the
/// channel that it followed.
#[test]
fn a_new_installation_and_a_removed_one_each_move_by_their_own_channels_approvers() {
    let line = Line::new();
    line.production_on_stable();
    let head = line.deploys(
        &[casey(), dana()],
        &[alice()],
        &[follows("preview", alpha())],
    );
    let by_alice = line.record(line.signed(&head, ALICE)).unwrap();
    assert_eq!(by_alice.installations, [installation("preview")]);
    let by_casey = line.record(line.signed(&head, CASEY)).unwrap();
    assert_eq!(by_casey.installations, [installation("production")]);
}

/// A merge points `production` at `alpha` and a later one points it back.
/// The later one left nothing waiting, so a signature over the first is
/// refused.
#[test]
fn a_signature_over_a_change_of_an_installation_that_was_taken_back_is_refused() {
    let line = Line::new();
    line.production_on_stable();
    let approvers = [casey(), dana()];
    let away = line.deploys(&approvers, &[alice()], &[follows("production", alpha())]);
    let signed = line.signed(&away, CASEY);
    line.deploys(&approvers, &[alice()], &[follows("production", stable())]);
    match line.record(signed) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::CountsForNoChannel {
                signer: SignerId::new(CASEY),
                waiting: vec![],
            }
        ),
        other => panic!("casey's signed policy answered {other:?}"),
    }
}
