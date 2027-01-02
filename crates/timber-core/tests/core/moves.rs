//! A channel's recorded moves counted at every gate by one check, over the
//! fakes, by its signature, the run it was made in and its key, whatever its
//! body says of itself; the key is judged by the ledger of each trust domain
//! that the policy pins; and a channel that another is bound to held what
//! its counted moves took it to alone.

use timber_core::moves::Counting;
use timber_core::promotion::{mirror, Mirrored};
use timber_core::{follow_publish, After, FollowPublish, Followed, Landed, Promoted};
use timber_fakes::{Fault, KeysOp, SignerOp, SoftKey, SoftType, Times};
use timber_seams::domain::KeyLine;
use timber_seams::keys::{PrincipalKind, Standing};
use timber_seams::{
    channel_name, Approvers, Asker, Audience, Cause, ChannelId, ChannelName, ComponentName, Digest,
    DriveStore, Envelope, Member, Moved, NamedSigner, Outcome, Promotion, PromotionPolicy, Refusal,
    Required, Satisfied, SeamError, SeamResult, Seams, Signer, SignerId, Store, Version, Why,
};
use timber_verify::checking::Bound;

use crate::promotion::{stable, two, Two};
use crate::world::{self, World};

/// The computer whose key the policy lists for a promotion.
pub(crate) const STUDIO: &str = "studio";

const AT: u64 = 1_767_225_600;

/// `studio`'s key, a plain one made in software.
fn key() -> KeyLine {
    SoftKey::new(SoftType::Plain, 7).line()
}

pub(crate) fn promoter(id: &str) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: vec![timber_seams::ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// Main's CI job, which built each version in a run on `main`.
pub(crate) fn host() -> NamedSigner {
    let mut host = promoter(world::HOST);
    host.kinds.push(timber_seams::ClaimKind::Provenance);
    host
}

fn beta() -> ChannelId {
    ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta"))
}

/// `channel` following each publish, moved by `studio`'s key and by main's
/// CI job in its run, and by `chuck` as a person.
fn follows_publishes(world: &World, channel: &ChannelId) {
    world.fakes.policy.require(
        Audience::Channel(channel.clone()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![promoter(STUDIO), host()],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    world.fakes.policy.auto(channel, false);
}

/// Two versions of `lib` published, `stable` and `beta` following each
/// publish, and `studio` listed by its key.
pub(crate) fn keyed() -> Two {
    let two = two();
    let (world, studio) = (&two.world, SignerId::new(STUDIO));
    for channel in [stable(), beta()] {
        follows_publishes(world, &channel);
    }
    world.fakes.signer.hold(&studio);
    world.fakes.signer.by_key(&studio);
    world.fakes.signer.lists(&studio, key().as_str());
    two
}

/// The policy pins `acme`'s domain, whose ledger this host holds with
/// `studio`'s key registered for a machine.
fn registered(world: &World) -> Digest {
    let domain = world::acme().domain;
    world.fakes.policy.pins("acme", domain.clone());
    let studio = Member {
        key: key(),
        ..timber_fakes::person(Digest::of(b"studio's first registration").as_str())
    };
    let kind = PrincipalKind::Machine;
    world.fakes.keys.holds_as(&domain, &studio, kind, 12);
    domain
}

/// `stable`'s answer to the policy's move on the publish of `version`, which
/// `signer` makes.
pub(crate) fn follow(
    seams: &Seams,
    world: &World,
    signer: &str,
    version: &str,
) -> SeamResult<Promoted> {
    world.fakes.signer.hold(&SignerId::new(signer));
    let ask = FollowPublish {
        branch: world.main.clone(),
        component: Some(ComponentName::new("lib")),
        version: Version::new(version),
        signer: SignerId::new(signer),
        at: AT,
    };
    let answer = follow_publish(seams, &world.history(), &ask).unwrap();
    let of_stable = answer.channels.into_iter().find(|(c, _)| *c == stable());
    match of_stable.expect("stable follows each publish").1 {
        Ok(After::Promoted(promoted)) => Ok(promoted),
        Ok(other) => panic!("stable answered {other:?}"),
        Err(not) => Err(not),
    }
}

/// `channel` moved to `version` at `index` by `signer` on the publish of it,
/// appended at the head of its chain with no check, as a program that can
/// write the drive store's file appends it; its envelope.
pub(crate) fn appended(
    world: &World,
    channel: &ChannelId,
    signer: &str,
    (version, index): (&str, &Digest),
) -> Envelope {
    let chain = match world.fakes.drive_store.chain(channel) {
        Ok(chain) => chain.claims,
        Err(_) => vec![],
    };
    let before = chain.last().map(|envelope| {
        let claim = timber_seams::Claim::from_envelope(envelope).unwrap();
        Promotion::of(&claim).unwrap().to
    });
    let revision = match version {
        "0.1.0" => &world.start,
        _ => &world.head,
    };
    let signer = SignerId::new(signer);
    let promotion = Promotion {
        channel: channel.name.clone(),
        component: ComponentName::new("lib"),
        to: Moved {
            version: Version::new(version),
            index: index.clone(),
        },
        from: before,
        predecessor: chain.last().map(Envelope::digest),
        asker: Asker::Ci,
        cause: Some(Cause::Publish {
            revision: revision.clone(),
            index: index.clone(),
        }),
        executor: None,
        policy: Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: AT - 100,
    };
    world.fakes.signer.hold(&signer);
    let claim = promotion.claim(revision.clone());
    let envelope = world.fakes.signer.sign(&claim, &signer).unwrap();
    let store = &world.fakes.drive_store;
    store
        .append(channel, &envelope, promotion.predecessor.as_ref())
        .unwrap();
    envelope
}

/// The landed head the world's channels are judged at.
fn at_head(world: &World, seams: &Seams) -> Landed {
    Landed::check(seams.landing.as_ref(), &world.main, &world.head).unwrap()
}

/// The store brought to `stable`'s chain.
fn mirrored(world: &World) -> Mirrored {
    let seams = &world.fakes.seams();
    let of = Audience::Channel(stable());
    let required = timber_seams::Policy::policy_for(&world.fakes.policy, &world.head, &of).unwrap();
    let listed = crate::check::declared("stable", PromotionPolicy::Auto, None);
    let at_head = at_head(world, seams);
    mirror(seams, &world.history(), &at_head, &listed, &required).unwrap()
}

/// Where `stable`'s name is in the store.
fn named(world: &World) -> SeamResult<Digest> {
    world.fakes.store.resolve(&channel_name(&stable()))
}

fn chain(world: &World) -> Vec<Envelope> {
    match world.fakes.drive_store.chain(&stable()) {
        Ok(chain) => chain.claims,
        Err(SeamError::Absent(_)) => vec![],
        Err(not) => panic!("stable's chain answered {not:?}"),
    }
}

pub(crate) fn refusal(answer: Result<impl std::fmt::Debug, SeamError>) -> Refusal {
    match answer {
        Err(SeamError::Refused(refused)) => refused,
        other => panic!("answered {other:?}, not a refusal"),
    }
}

/// Why the store followed not the move in `head`, the one that it held back.
fn held_back(mirrored: Mirrored, head: &Envelope) -> SeamResult<()> {
    assert_eq!(mirrored.name, None, "the name moved");
    let [held] = <[_; 1]>::try_from(mirrored.held_back).unwrap();
    assert_eq!(held.claim, head.digest());
    Err(held.why)
}

fn revoked(entry: u64) -> Why {
    Why::KeyRevoked {
        signer: SignerId::new(STUDIO),
        key: timber_core::domain::fingerprint(&key()),
        entry,
    }
}

// Requirement: A channel's name moves only on a head that counts

/// A head whose signer the policy names for no move of `stable`, though its
/// body says `ci`: no name moves on it, and the channel isn't there already,
/// so a promoter moves it anew to the same version.
#[test]
fn a_head_that_no_promoter_signed_moves_no_name_and_is_moved_anew() {
    let Two { world, second, .. } = keyed();
    let head = appended(&world, &stable(), "stranger", ("0.2.0", &second));
    let why = refusal(held_back(mirrored(&world), &head)).why;
    assert!(matches!(why, Why::NotPromoter { .. }), "{why:?}");
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));
    let attached = world.fakes.store.claims_of(&second).unwrap();
    let promotions = attached
        .iter()
        .filter_map(timber_seams::Claim::from_envelope)
        .filter(|claim| claim.kind == timber_seams::ClaimKind::Promotion);
    assert_eq!(promotions.count(), 0, "the store was written");

    let answer = follow(&world.fakes.seams(), &world, STUDIO, "0.2.0");
    assert!(matches!(answer, Ok(Promoted::Moved { .. })), "{answer:?}");
    assert_eq!(chain(&world).len(), 2);
    assert_eq!(named(&world), Ok(second));
}

/// A head that main's CI job signed in no run on `main`.
#[test]
fn a_head_made_in_no_run_on_the_branch_moves_no_name() {
    let Two { world, second, .. } = keyed();
    let host = SignerId::new(world::HOST);
    world.fakes.signer.in_no_run(&host);
    let head = appended(&world, &stable(), world::HOST, ("0.2.0", &second));
    let why = refusal(held_back(mirrored(&world), &head)).why;
    assert!(matches!(why, Why::MoveRun { .. }), "{why:?}");
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));
}

/// A head whose signature cannot be read: the store's name stays where it
/// is, and a move asked over the head signs nothing.
#[test]
fn a_head_that_cannot_be_read_moves_no_name_and_no_move_is_made_over_it() {
    let Two { world, second, .. } = keyed();
    let head = appended(&world, &stable(), STUDIO, ("0.2.0", &second));
    let unread = || {
        let fault = Fault::Unreadable("the key service was refused".into());
        let signer = &world.fakes.signer;
        signer.fault(SignerOp::Verify, fault, Times::UntilHealed);
    };
    unread();
    let answer = held_back(mirrored(&world), &head);
    assert!(
        matches!(answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));
    let answer = follow(&world.fakes.seams(), &world, STUDIO, "0.2.0");
    assert!(
        matches!(answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    assert_eq!(chain(&world).len(), 1);
}

/// A head that a computer's listed key signed counts by the policy: the name
/// moves on it, and the channel is there already.
#[test]
fn a_head_that_a_listed_key_signed_moves_the_name() {
    let Two { world, second, .. } = keyed();
    appended(&world, &stable(), STUDIO, ("0.2.0", &second));
    let store = mirrored(&world);
    assert_eq!(store.name, Some(Followed::Moved { to: second.clone() }));
    assert_eq!(named(&world), Ok(second));
    let answer = follow(&world.fakes.seams(), &world, STUDIO, "0.2.0");
    assert!(matches!(answer, Ok(Promoted::There { .. })), "{answer:?}");
    assert_eq!(chain(&world).len(), 1);
}

// Requirement: An earlier move of the policy counts by a head before its
// key's revocation

/// `studio`'s move, and then its key's revocation: the name moves on it only
/// where a head of the ledger before the revocation holds it.
#[test]
fn an_earlier_move_of_a_revoked_key_counts_only_where_a_head_held_it_first() {
    let Two { world, second, .. } = keyed();
    let domain = registered(&world);
    let head = appended(&world, &stable(), STUDIO, ("0.2.0", &second));
    world.fakes.keys.revokes(&domain, &key(), 40);
    let refused = refusal(held_back(mirrored(&world), &head));
    assert_eq!(refused.why, revoked(40));
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));

    let held = Standing::ForGood { entry: 30 };
    world.fakes.keys.stands(&head.digest(), held);
    let store = mirrored(&world);
    assert_eq!(store.held_back, []);
    assert_eq!(store.name, Some(Followed::Moved { to: second.clone() }));
    assert_eq!(named(&world), Ok(second));
}

// Requirement: A head that does not count is moved from anew

/// The policy lists another key for `studio` since its move: the move is no
/// promoter's, and `studio` moves the channel anew with the key listed now.
#[test]
fn a_channel_whose_head_the_policy_lists_no_more_is_moved_anew_to_the_same_version() {
    let Two { world, second, .. } = keyed();
    let head = appended(&world, &stable(), STUDIO, ("0.2.0", &second));
    let another = "studio's other key";
    let seams = world::seams_keyed(&world, &[(head.digest(), another)]);
    let answer = follow(&seams, &world, STUDIO, "0.2.0");
    assert!(matches!(answer, Ok(Promoted::Moved { .. })), "{answer:?}");
    assert_eq!(chain(&world).len(), 2);
}

// Requirement: The policy alone says who signs its moves where no ledger holds
// the key

/// The pinned domain's ledger is on this host and can't be read.
fn unreadable(world: &World) {
    registered(world);
    world.fakes.keys.fault(
        KeysOp::Holder,
        Fault::Unreadable("the ledger's head was refused".into()),
        Times::UntilHealed,
    );
}

fn says_unread(answer: Result<impl std::fmt::Debug, SeamError>) {
    match answer {
        Err(SeamError::Unreadable(not)) => {
            assert_eq!(not.said.as_deref(), Some("the ledger's head was refused"))
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// The store's name stays where it is, and a move asked over the head
/// signs nothing.
#[test]
fn a_recorded_head_waits_on_a_ledger_that_cannot_be_read() {
    let Two { world, second, .. } = keyed();
    unreadable(&world);
    let head = appended(&world, &stable(), STUDIO, ("0.2.0", &second));
    let seams = world.fakes.seams();
    says_unread(held_back(mirrored(&world), &head));
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));
    says_unread(follow(&seams, &world, world::HOST, "0.2.0"));
    assert_eq!(chain(&world).len(), 1);
}

// Requirement: A listing that has ended signs no new move

#[test]
fn an_ended_listing_signs_no_new_move_and_its_earlier_move_counts() {
    let Two { world, second, .. } = keyed();
    let studio = SignerId::new(STUDIO);
    world.fakes.signer.expire(&studio);
    let refused = refusal(follow(&world.fakes.seams(), &world, STUDIO, "0.2.0"));
    let said = refused.said.unwrap();
    assert!(said.contains("[signers.studio] has ended"), "{said}");
    assert_eq!(chain(&world), []);

    appended(&world, &stable(), STUDIO, ("0.2.0", &second));
    let store = mirrored(&world);
    assert_eq!(store.held_back, []);
    assert_eq!(named(&world), Ok(second));
}

// Requirement: Only the bound channel's moves that count open a channel

/// Whether `beta` held `index`, as a channel bound to it asks.
fn beta_held(world: &World, index: &Digest) -> SeamResult<bool> {
    let seams = world.fakes.seams();
    let (history, at_head) = (world.history(), at_head(world, &seams));
    let answer = Counting::of(&seams, &history, &at_head).held(&beta(), index);
    answer
}

#[test]
fn a_bound_channel_held_what_its_counted_moves_took_it_to_and_nothing_else() {
    let Two {
        world,
        first,
        second,
    } = keyed();
    assert_eq!(beta_held(&world, &first), Ok(false));
    appended(&world, &beta(), STUDIO, ("0.1.0", &first));
    assert_eq!(beta_held(&world, &first), Ok(true));
    assert_eq!(beta_held(&world, &second), Ok(false));

    let forged = appended(&world, &beta(), "stranger", ("0.2.0", &second));
    let refused = refusal(beta_held(&world, &second));
    let said = refused.said.unwrap();
    for word in [forged.digest().as_str(), "0.2.0", "beta"] {
        assert!(said.contains(word), "{said}");
    }

    // An earlier move that counts serves behind a later one that does not.
    appended(&world, &beta(), "stranger", ("0.1.0", &first));
    assert_eq!(beta_held(&world, &first), Ok(true));
}

/// A person's move of `stable`, bound to `beta`, to a version that only a
/// move of no promoter took `beta` to: refused, and nothing is appended.
#[test]
fn a_move_to_what_only_an_uncounted_move_took_the_bound_channel_to_is_refused() {
    let Two { world, second, .. } = keyed();
    let bound = Required::Channel {
        claims: vec![],
        promotes_from: Some(ChannelName::new("beta")),
        promoted_by: vec![promoter(STUDIO), host()],
        approvers: Approvers::NoneNamed(vec![world::chuck()]),
    };
    let of = Audience::Channel(stable());
    world.fakes.policy.require(of, bound);
    let ask = || timber_core::PromoteAsk {
        branch: world.main.clone(),
        component: Some(ComponentName::new("lib")),
        channel: ChannelName::new("stable"),
        to: timber_core::To::Version(Version::new("0.2.0")),
        from: None,
        at: AT,
    };
    appended(&world, &beta(), "stranger", ("0.2.0", &second));
    refusal(world.chuck_moves(&ask()));
    assert_eq!(chain(&world), []);
    appended(&world, &beta(), STUDIO, ("0.2.0", &second));
    let answer = world.chuck_moves(&ask());
    assert!(matches!(answer, Ok(Promoted::Moved { .. })), "{answer:?}");
}

/// `stable`, auto and bound to `beta`, moved on its requirements: a version
/// that no move of `beta` that counts moved to is passed over for an older
/// one that a counted move did, and is the answer where there is none.
#[test]
fn a_move_on_requirements_passes_over_what_no_counted_move_took_the_bound_channel_to() {
    let Two {
        world,
        first,
        second,
    } = keyed();
    let bound = Required::Channel {
        claims: vec![],
        promotes_from: Some(ChannelName::new("beta")),
        promoted_by: vec![promoter(STUDIO), host()],
        approvers: Approvers::NoneNamed(vec![world::chuck()]),
    };
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), bound);
    let on_requirements = || {
        let ask = timber_core::FollowAsk {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            signer: SignerId::new(STUDIO),
            at: AT,
        };
        let seams = world.fakes.seams();
        let answer = timber_core::after::follow(&seams, &world.history(), &ask).unwrap();
        let of_stable = answer.channels.into_iter().find(|(c, _)| *c == stable());
        of_stable.expect("stable moves on its requirements").1
    };
    appended(&world, &beta(), "stranger", ("0.2.0", &second));
    refusal(on_requirements());
    assert_eq!(chain(&world), []);

    appended(&world, &beta(), STUDIO, ("0.1.0", &first));
    let answer = on_requirements();
    let Ok(After::Promoted(Promoted::Moved { to, .. })) = &answer else {
        panic!("stable answered {answer:?}")
    };
    assert_eq!(to.index, first);
}

/// `stable`'s head to the newest version `beta` held was signed by no
/// promoter: the move on requirements is made anew to that version, once.
#[test]
fn a_move_on_requirements_is_made_anew_over_a_head_that_does_not_count() {
    let Two { world, second, .. } = keyed();
    let bound = Required::Channel {
        claims: vec![],
        promotes_from: Some(ChannelName::new("beta")),
        promoted_by: vec![promoter(STUDIO), host()],
        approvers: Approvers::NoneNamed(vec![world::chuck()]),
    };
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), bound);
    appended(&world, &beta(), STUDIO, ("0.2.0", &second));
    appended(&world, &stable(), "stranger", ("0.2.0", &second));
    world.fakes.signer.hold(&SignerId::new(STUDIO));
    let ask = timber_core::FollowAsk {
        branch: world.main.clone(),
        component: Some(ComponentName::new("lib")),
        signer: SignerId::new(STUDIO),
        at: AT,
    };
    for moves in [2, 2] {
        let seams = world.fakes.seams();
        let answer = timber_core::after::follow(&seams, &world.history(), &ask).unwrap();
        let of_stable = answer.channels.into_iter().find(|(c, _)| *c == stable());
        let answer = of_stable.expect("stable moves on its requirements").1;
        assert!(matches!(answer, Ok(After::Promoted(_))), "{answer:?}");
        assert_eq!(chain(&world).len(), moves);
        assert_eq!(named(&world), Ok(second.clone()));
    }
}

/// `stable` following `beta` on its requirements, moved by `studio` and by
/// main's CI job.
fn stable_behind_beta(world: &World) {
    let bound = Required::Channel {
        claims: vec![],
        promotes_from: Some(ChannelName::new("beta")),
        promoted_by: vec![promoter(STUDIO), host()],
        approvers: Approvers::NoneNamed(vec![world::chuck()]),
    };
    let of = Audience::Channel(stable());
    world.fakes.policy.require(of, bound);
}

// Requirement: A move on requirements is held back by no head that does not
// count

/// `stable`'s head names a version higher than each that `beta` held, and no
/// promoter signed it: `stable` moves to the newest that `beta` held, once.
#[test]
fn a_head_that_does_not_count_at_a_higher_version_holds_back_no_move_on_requirements() {
    let Two {
        world,
        first,
        second,
    } = keyed();
    stable_behind_beta(&world);
    appended(&world, &beta(), STUDIO, ("0.1.0", &first));
    appended(&world, &beta(), STUDIO, ("0.2.0", &second));
    appended(&world, &stable(), "stranger", ("9.9.9", &first));
    world.fakes.signer.hold(&SignerId::new(STUDIO));
    let ask = timber_core::FollowAsk {
        branch: world.main.clone(),
        component: Some(ComponentName::new("lib")),
        signer: SignerId::new(STUDIO),
        at: AT,
    };
    for _ in 0..2 {
        let seams = world.fakes.seams();
        let answer = timber_core::after::follow(&seams, &world.history(), &ask).unwrap();
        let of_stable = answer.channels.into_iter().find(|(c, _)| *c == stable());
        let answer = of_stable.expect("stable moves on its requirements").1;
        assert!(matches!(answer, Ok(After::Promoted(_))), "{answer:?}");
        assert_eq!(chain(&world).len(), 2);
        assert_eq!(named(&world), Ok(second.clone()));
    }
}

// Requirement: A recorded head reads the bound channel's policy at the
// revision it names

/// `channel`'s policy at `revision`, `promoters` its promoters.
fn promoted_at(
    world: &World,
    revision: &timber_seams::Revision,
    (channel, promotes_from): (&ChannelId, Option<&str>),
    promoters: Vec<NamedSigner>,
) {
    let required = Required::Channel {
        claims: vec![],
        promotes_from: promotes_from.map(ChannelName::new),
        promoted_by: promoters,
        approvers: Approvers::NoneNamed(vec![world::chuck()]),
    };
    let of = Audience::Channel(channel.clone());
    world.fakes.policy.require_at(revision, of, required);
}

/// `chuck`'s ask to move `channel` to `version`.
fn to(world: &World, channel: &ChannelId, version: &str) -> timber_core::PromoteAsk {
    timber_core::PromoteAsk {
        branch: world.main.clone(),
        component: Some(ComponentName::new("lib")),
        channel: channel.name.clone(),
        to: timber_core::To::Version(Version::new(version)),
        from: None,
        at: AT,
    }
}

/// `studio` moved `beta` to 0.1.0 and 0.2.0, and the head lists another
/// computer in its place: `stable` goes back to 0.1.0 only once the policy
/// lists `studio` again, as the refusal says.
#[test]
fn a_move_back_to_what_a_dropped_promoter_moved_is_refused_naming_it_and_its_line() {
    let Two {
        world,
        first,
        second,
    } = keyed();
    stable_behind_beta(&world);
    appended(&world, &beta(), STUDIO, ("0.1.0", &first));
    appended(&world, &beta(), STUDIO, ("0.2.0", &second));
    let answer = world.chuck_moves(&to(&world, &stable(), "0.2.0"));
    assert!(matches!(answer, Ok(Promoted::Moved { .. })), "{answer:?}");

    let promoters = |id: &str| vec![promoter(id), host()];
    let next = world.next("chore: another computer");
    promoted_at(&world, &next, (&beta(), None), promoters("studio-2"));
    promoted_at(
        &world,
        &next,
        (&stable(), Some("beta")),
        promoters("studio-2"),
    );
    let refused = refusal(world.chuck_moves(&to(&world, &stable(), "0.1.0")));
    let said = refused.said.unwrap();
    let line = "[signers.studio]: ssh = \"studio's key\", kinds = [\"promotion\"]";
    for word in ["0.1.0", line] {
        assert!(said.contains(word), "{said}");
    }
    assert_eq!(chain(&world).len(), 1);

    let next = world.next("chore: the first computer again");
    promoted_at(&world, &next, (&beta(), None), promoters(STUDIO));
    let answer = world.chuck_moves(&to(&world, &stable(), "0.1.0"));
    assert!(matches!(answer, Ok(Promoted::Moved { .. })), "{answer:?}");
}

/// Main's CI job built 0.1.0, which `beta` held, and the head lists the job
/// for nothing: the refusal of `beta`'s move back names it and its line.
#[test]
fn a_move_back_to_what_a_dropped_promoter_built_is_refused_naming_it_and_its_line() {
    let Two {
        world,
        first,
        second,
    } = keyed();
    appended(&world, &beta(), STUDIO, ("0.1.0", &first));
    appended(&world, &beta(), STUDIO, ("0.2.0", &second));
    let next = world.next("chore: another builder");
    for channel in [beta(), stable()] {
        promoted_at(&world, &next, (&channel, None), vec![promoter(STUDIO)]);
    }
    let refused = refusal(world.chuck_moves(&to(&world, &beta(), "0.1.0")));
    assert!(
        matches!(refused.why, Why::BuildRecord { .. }),
        "{refused:?}"
    );
    let said = refused.said.unwrap();
    assert!(
        said.contains(&format!("[signers.{}]", world::HOST)),
        "{said}"
    );
    let of_beta = world.fakes.drive_store.chain(&beta()).unwrap();
    assert_eq!(of_beta.claims.len(), 2);
}

// Requirement: A person's move opens a bound channel once it counts for good

/// `chuck`'s move of `beta` opens nothing while it waits for a head of the
/// ledger, nor once its key was revoked first, and opens its version once it
/// counts for good.
#[test]
fn a_persons_move_of_the_bound_channel_opens_a_version_only_once_for_good() {
    let Two { world, second, .. } = keyed();
    let answer = world.chuck_moves(&to(&world, &beta(), "0.2.0"));
    let Ok(Promoted::Moved { claim, .. }) = &answer else {
        panic!("{answer:?}")
    };
    for standing in [Standing::Waits, Standing::Revoked { entry: 28 }] {
        world.fakes.keys.stands(claim, standing);
        let said = refusal(beta_held(&world, &second)).said.unwrap();
        assert!(said.contains(claim.as_str()), "{said}");
    }
    let held = Standing::ForGood { entry: 31 };
    world.fakes.keys.stands(claim, held);
    assert_eq!(beta_held(&world, &second), Ok(true));
}

/// `studio`'s key was revoked after it moved `beta`: the move opens its
/// version only where a head of the ledger before the revocation holds it.
#[test]
fn a_bound_channels_move_by_a_revoked_key_opens_only_what_a_head_held_first() {
    let Two { world, second, .. } = keyed();
    let domain = registered(&world);
    let moved = appended(&world, &beta(), STUDIO, ("0.2.0", &second));
    world.fakes.keys.revokes(&domain, &key(), 40);
    refusal(beta_held(&world, &second));
    let held = Standing::ForGood { entry: 30 };
    world.fakes.keys.stands(&moved.digest(), held);
    assert_eq!(beta_held(&world, &second), Ok(true));
}

// Requirement: A renamed repository keeps its history

/// `stable` moved to 0.1.0 in a repository that has since been renamed, each
/// version published under the old name, and the checkout now at the new one:
/// the drive's store holds the old name's records under its own root.
fn renamed() -> Two {
    rename(keyed())
}

fn rename(two: Two) -> Two {
    let Two { world, first, .. } = &two;
    appended(world, &stable(), STUDIO, ("0.1.0", first));
    let roots = ["app", "site"].map(|name| timber_seams::RepositoryName {
        owner: "acme".into(),
        name: name.into(),
    });
    world.fakes.drive_store.across(&roots);
    world.is_at(Some(world::SITE));
    two
}

fn names(envelope: &Envelope) -> timber_seams::NamedRepository {
    timber_seams::Claim::from_envelope(envelope)
        .unwrap()
        .names()
}

fn at(address: &str) -> timber_seams::NamedRepository {
    timber_seams::NamedRepository::At(timber_seams::Address::parse(address).unwrap())
}

/// The channel keeps its version, and its next move names the new address.
#[test]
fn names_renamed_repository_keeps_its_channel_and_moves_on() {
    let Two {
        world,
        first,
        second,
    } = renamed();
    let seams = world.fakes.seams();
    brought(&world).unwrap();
    assert_eq!(named(&world), Ok(first));

    let answer = follow(&seams, &world, STUDIO, "0.2.0");
    assert!(matches!(answer, Ok(Promoted::Moved { .. })), "{answer:?}");
    let chain = chain(&world);
    let named_by: Vec<_> = chain.iter().map(names).collect();
    assert_eq!(named_by, [at(world::APP), at(world::SITE)]);
    assert_eq!(named(&world), Ok(second));
}

/// [`renamed`], `stable` requiring the check `e2e`, which passed at each
/// version's revision under the old address, before `stable` moved.
fn renamed_with_a_check() -> Two {
    let two = keyed();
    let world = &two.world;
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![world::required_check("e2e")],
            promotes_from: None,
            promoted_by: vec![promoter(STUDIO), host()],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    for revision in [&world.start, &world.head] {
        world.checked(revision, "e2e", Outcome::Pass, world::FORGE);
    }
    rename(two)
}

/// A test result counts for a move that names the same address: `stable`,
/// moved before the rename, is applied after it by the result that it was
/// made on.
#[test]
fn names_result_of_the_old_address_counts_for_a_move_made_under_it() {
    let mut world = renamed_with_a_check().world;
    let applied = edge_applied(&mut world);
    assert!(applied.as_ref().is_ok_and(|a| a.applied), "{applied:?}");
}

/// The same old result under a move that is made after the rename is refused,
/// naming both addresses, and the check that ran once more counts.
#[test]
fn names_result_of_the_old_address_counts_for_no_later_move() {
    let world = renamed_with_a_check().world;
    let asked = || {
        let ask = timber_core::PromoteAsk {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            channel: stable().name,
            to: timber_core::To::Version(Version::new("0.2.0")),
            from: None,
            at: AT,
        };
        timber_core::promote(&world.fakes.seams(), &world.history(), &ask)
    };
    let refused = refusal(asked());
    assert!(matches!(refused.why, Why::ChecksWanting { .. }));
    let said = SeamError::Refused(refused).to_string();
    for address in [world::APP, world::SITE] {
        assert!(said.contains(address), "{address} is not in: {said}");
    }

    world.checked(&world.head, "e2e", Outcome::Pass, world::FORGE);
    let answer = asked();
    assert!(
        matches!(answer, Ok(timber_core::Asked::Move { .. })),
        "{answer:?}"
    );
}

/// The store asked to follow `stable`'s chain.
fn brought(world: &World) -> SeamResult<Mirrored> {
    let seams = world.fakes.seams();
    let of = Audience::Channel(stable());
    let required = timber_seams::Policy::policy_for(&world.fakes.policy, &world.head, &of)?;
    let listed = crate::check::declared("stable", PromotionPolicy::Auto, None);
    let landed = at_head(world, &seams);
    mirror(&seams, &world.history(), &landed, &listed, &required)
}

/// What `edge`, which `stable` brings its versions to, answered an apply.
fn edge_applied(world: &mut World) -> SeamResult<timber_core::Applied> {
    let edge = timber_seams::InstallationName::new("edge");
    let profile = timber_seams::TargetProfile::new("fake");
    world.fakes.policy.declares_at(
        &world.head,
        timber_seams::DeclaredInstallation {
            name: edge.clone(),
            channel: stable(),
            waits: false,
            approvers: vec![],
            target: Some(timber_seams::TargetTable {
                profile: profile.clone(),
                settings: serde_json::json!({}),
                definition: None,
            }),
            applied_by: None,
            setup: vec![],
            address: None,
            agents: Default::default(),
        },
    );
    world.fakes.target(&profile).runs_nothing(&edge);
    timber_core::apply(
        &world.fakes.seams(),
        &world.history(),
        &timber_core::ApplyAsk {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            installation: edge,
            signer: SignerId::new(STUDIO),
            at: AT,
        },
    )
}

/// An apply of what the old address's move and build records reached counts.
#[test]
fn names_renamed_repositorys_version_is_applied() {
    let Two {
        mut world, first, ..
    } = renamed();
    let applied = edge_applied(&mut world);
    assert!(applied.as_ref().is_ok_and(|a| a.applied), "{applied:?}");
    let reports = world.fakes.store.claims_of(&first).unwrap();
    let report = reports.iter().rfind(|envelope| {
        timber_seams::Claim::from_envelope(envelope)
            .is_some_and(|c| c.kind == timber_seams::ClaimKind::Report)
    });
    assert_eq!(report.map(names), Some(at(world::SITE)));
}

/// An address that no link and no move in the drive's store names under its
/// own root is another project's.
#[test]
fn names_renamed_repository_never_had_count_for_nothing() {
    let Two {
        mut world, second, ..
    } = renamed();
    let never = "https://github.com/acme/never";
    let signer = &world.fakes.signer;
    signer.at(timber_seams::Address::parse(never));
    let head = appended(&world, &stable(), STUDIO, ("0.2.0", &second));
    signer.at(timber_seams::Address::parse(world::SITE));
    let _ = brought(&world);
    assert_ne!(named(&world), Ok(second));
    let refused = world::misnamed(edge_applied(&mut world));
    assert_eq!(refused.claim, head.digest());
    assert_eq!(
        refused.why,
        timber_seams::Misnamed::Repository {
            named: timber_seams::Address::parse(never).unwrap(),
            read_for: world::SITE.into(),
        }
    );
}
