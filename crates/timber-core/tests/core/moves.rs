//! A channel's recorded moves counted at every gate by one check, over the
//! fakes: whatever a move's body says of itself, its signature, the run it
//! was made in, and its key. The key is judged by the ledger of each trust
//! domain that the policy pins.

use timber_core::promotion::{mirror, Mirrored};
use timber_core::{follow_publish, After, FollowPublish, Followed, Landed, Promoted};
use timber_fakes::{Fault, KeysOp, SoftKey, SoftType, Times};
use timber_seams::domain::KeyLine;
use timber_seams::keys::{PrincipalKind, Standing};
use timber_seams::{
    channel_name, Approvers, Asker, Audience, Cause, ChannelId, ComponentName, Digest, DriveStore,
    Envelope, Member, Moved, NamedSigner, Promotion, PromotionPolicy, Refusal, Required, Satisfied,
    SeamError, SeamResult, Seams, Signer, SignerId, Store, Version, Why,
};

use crate::promotion::{stable, two, Two};
use crate::world::{self, World};

/// The computer whose key the policy lists for a promotion.
const STUDIO: &str = "studio";

const AT: u64 = 1_767_225_600;

/// `studio`'s key, a plain one made in software.
fn key() -> KeyLine {
    SoftKey::new(SoftType::Plain, 7).line()
}

fn promoter(id: &str) -> NamedSigner {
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
fn host() -> NamedSigner {
    let mut host = promoter(world::HOST);
    host.kinds.push(timber_seams::ClaimKind::Provenance);
    host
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

/// Two versions of `lib` published, `stable` following each publish, and `studio` listed by its key.
fn keyed() -> Two {
    let two = two();
    let (world, studio) = (&two.world, SignerId::new(STUDIO));
    follows_publishes(world, &stable());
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
fn follow(seams: &Seams, world: &World, signer: &str, version: &str) -> SeamResult<Promoted> {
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
fn appended(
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
fn mirrored(seams: &Seams, world: &World) -> Mirrored {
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

fn refusal(answer: Result<impl std::fmt::Debug, SeamError>) -> Refusal {
    match answer {
        Err(SeamError::Refused(refused)) => refused,
        other => panic!("answered {other:?}, not a refusal"),
    }
}

/// The one move that `mirrored` followed not, the head's.
fn held_back(mirrored: Mirrored, head: &Envelope) -> SeamError {
    assert_eq!(mirrored.name, None, "the name moved");
    let [held] = <[_; 1]>::try_from(mirrored.held_back).unwrap();
    assert_eq!(held.claim, head.digest());
    held.why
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
    let seams = world.fakes.seams();
    let why = refusal(Err::<(), _>(held_back(mirrored(&seams, &world), &head))).why;
    assert!(matches!(why, Why::NotPromoter { .. }), "{why:?}");
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));

    let answer = follow(&seams, &world, STUDIO, "0.2.0");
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
    let seams = world.fakes.seams();
    let why = refusal(Err::<(), _>(held_back(mirrored(&seams, &world), &head))).why;
    assert!(matches!(why, Why::MoveRun { .. }), "{why:?}");
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));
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
    let seams = world.fakes.seams();
    let refused = refusal(Err::<(), _>(held_back(mirrored(&seams, &world), &head)));
    assert_eq!(refused.why, revoked(40));
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));

    let held = Standing::ForGood { entry: 30 };
    world.fakes.keys.stands(&head.digest(), held);
    let store = mirrored(&seams, &world);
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
    says_unread(Err::<(), _>(held_back(mirrored(&seams, &world), &head)));
    assert!(matches!(named(&world), Err(SeamError::Absent(_))));
    says_unread(follow(&seams, &world, world::HOST, "0.2.0"));
    assert_eq!(chain(&world).len(), 1);
}

// Requirement: The policy's move is signed by a key that still stands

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
    let store = mirrored(&world.fakes.seams(), &world);
    assert_eq!(store.held_back, []);
    assert_eq!(named(&world), Ok(second));
}

// Requirement: A renamed repository keeps its history

/// `stable` moved to 0.1.0 in a repository that has since been renamed, each
/// version published under the old name, and the checkout now at the new one:
/// the drive's store holds the old name's records under its own root.
fn renamed() -> Two {
    let two = keyed();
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
