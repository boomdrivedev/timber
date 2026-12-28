//! A channel's recorded moves counted at every gate by one check, over the
//! fakes, by its signature and the run it was made in, whatever its body
//! says of itself; and a channel that another is bound to held what its
//! counted moves took it to alone.

use timber_core::moves::Counting;
use timber_core::promotion::{mirror, Mirrored};
use timber_core::{follow_publish, After, FollowPublish, Followed, Landed, Promoted};
use timber_fakes::{Fault, SignerOp, Times};
use timber_seams::{
    channel_name, Approvers, Asker, Audience, Cause, ChannelId, ChannelName, ComponentName, Digest,
    DriveStore, Envelope, Moved, NamedSigner, Promotion, PromotionPolicy, Refusal, Required,
    Satisfied, SeamError, SeamResult, Seams, Signer, SignerId, Store, Version, Why,
};
use timber_verify::checking::Bound;

use crate::promotion::{stable, two, Two};
use crate::world::{self, World};

/// The computer whose key the policy lists for a promotion.
pub(crate) const STUDIO: &str = "studio";

const AT: u64 = 1_767_225_600;

pub(crate) fn promoter(id: &str) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: vec![timber_seams::ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
    }
}

/// Main's CI job, which built each version in a run on `main`.
fn host() -> NamedSigner {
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
            bound_to: None,
            promoted_by: vec![promoter(STUDIO), host()],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    world.fakes.policy.auto(channel, false);
}

/// Two versions of `lib` published, `stable` and `beta` following each
/// publish, and `studio` listed by its key.
fn keyed() -> Two {
    let two = two();
    let (world, studio) = (&two.world, SignerId::new(STUDIO));
    for channel in [stable(), beta()] {
        follows_publishes(world, &channel);
    }
    world.fakes.signer.hold(&studio);
    world.fakes.signer.by_key(&studio);
    two
}

/// `stable`'s answer to the policy's move on the publish of `version`, which
/// `signer` makes.
fn follow(seams: &Seams, world: &World, signer: &str, version: &str) -> SeamResult<Promoted> {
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
        asked_by: Some(signer.clone()),
        asker: Some(Asker::Ci),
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
fn mirrored(world: &World) -> SeamResult<Mirrored> {
    let seams = &world.fakes.seams();
    let of = Audience::Channel(stable());
    let required = timber_seams::Policy::policy_for(&world.fakes.policy, &world.head, &of).unwrap();
    let listed = crate::check::declared("stable", PromotionPolicy::Auto, None);
    let at_head = at_head(world, seams);
    mirror(seams, &world.history(), &at_head, &listed, &required)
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

fn refusal(answer: Result<impl std::fmt::Debug, SeamError>) -> Refusal {
    match answer {
        Err(SeamError::Refused(refused)) => refused,
        other => panic!("answered {other:?}, not a refusal"),
    }
}

// Requirement: A channel's name moves only on a head that counts

/// A head whose signer the policy names for no move of `stable`, though its
/// body says `ci`: no name moves on it, and the channel isn't there already,
/// so a promoter moves it anew to the same version.
#[test]
fn a_head_that_no_promoter_signed_moves_no_name_and_is_moved_anew() {
    let Two { world, second, .. } = keyed();
    appended(&world, &stable(), "stranger", ("0.2.0", &second));
    let why = refusal(mirrored(&world)).why;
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
    appended(&world, &stable(), world::HOST, ("0.2.0", &second));
    let why = refusal(mirrored(&world)).why;
    assert!(matches!(why, Why::MoveRun { .. }), "{why:?}");
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));
}

/// A head whose signature cannot be read: the store's name stays where it
/// is, and a move asked over the head signs nothing.
#[test]
fn a_head_that_cannot_be_read_moves_no_name_and_no_move_is_made_over_it() {
    let Two { world, second, .. } = keyed();
    appended(&world, &stable(), STUDIO, ("0.2.0", &second));
    let unread = || {
        let fault = Fault::Unreadable("the key service was refused".into());
        let signer = &world.fakes.signer;
        signer.fault(SignerOp::Verify, fault, Times::UntilHealed);
    };
    unread();
    let answer = mirrored(&world);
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
    let store = mirrored(&world).unwrap();
    assert_eq!(store.name, Followed::Moved { to: second.clone() });
    assert_eq!(named(&world), Ok(second));
    let answer = follow(&world.fakes.seams(), &world, STUDIO, "0.2.0");
    assert!(matches!(answer, Ok(Promoted::There { .. })), "{answer:?}");
    assert_eq!(chain(&world).len(), 1);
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
    assert!(store.is_ok(), "{store:?}");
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
        bound_to: Some(ChannelName::new("beta")),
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
        bound_to: Some(ChannelName::new("beta")),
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
        bound_to: Some(ChannelName::new("beta")),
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
        bound_to: Some(ChannelName::new("beta")),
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
    (channel, bound_to): (&ChannelId, Option<&str>),
    promoters: Vec<NamedSigner>,
) {
    let required = Required::Channel {
        claims: vec![],
        bound_to: bound_to.map(ChannelName::new),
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
