//! A moved repository's history carried from the root it left to the root
//! its store is bound for
//! (each-repository-keeps-its-own-root-in-the-store): the root left marked
//! with where it went before anything else, each version the record claims
//! copied with every claim on its digests, and each channel's name made at
//! its chain's head so the chain goes on from it
//! (a-promotion-is-appended-only-after-its-predecessor-is-the-head). Each
//! step writes only what the bound root lacks, so a carry again writes
//! nothing, and a carry that stopped partway is carried again by the next
//! (a-name-moves-only-from-the-digest-it-is-expected-at). No cache entry is
//! carried, and the store and the drive store are reached through their seams
//! alone (the-core-names-no-outside-system,
//! each-seam-is-reached-through-one-interface).

use serde::Serialize;
use timber_seams::{
    channel_name, moved_name, version_name, ChannelId, Declarations, Digest, DriveStore, Envelope,
    Held, MovedTo, Name, Policy, Read, RepositoryName, Seam, SeamError, SeamResult, Seams, Source,
    Store, Why,
};

use crate::repair::{from_source, head_of};
use crate::{
    channels_at, copy, declared_judged, End, History, JudgedDeclarations, Judging, Landed, BOUND,
};

/// What a publish answers of its root: the root the record named first,
/// or the history carried to the root bound.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "rooted", rename_all = "snake_case")]
pub enum Rooted {
    /// The record named no root, and now names `root`.
    Recorded { root: RepositoryName },
    /// The record's last root was another, whose history was carried.
    Carried(Carried),
}

/// What a read of a publish's root answers: what it recorded or carried of
/// the root, none where it wrote nothing; and the declarations a carry
/// read, which the publish goes on with and asks no second time, none
/// where no carry ran.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootRead {
    pub rooted: Option<Rooted>,
    pub declared: Option<JudgedDeclarations>,
}

/// A move read, once per publish, after the landing check and before the
/// landing's policy is recorded or any component is derived. The root
/// the store is bound for first, none ending it with nothing read or
/// written; then the bound root's mark, a mark there refusing the publish
/// naming where that root went; then the record of claimed versions:
/// empty, the bound root recorded; its last root the bound one, compared
/// lowercased, nothing; another, the history carried from that root. Only
/// a carry reads the declarations, at `judging`, `landed`'s judging
/// revision, and before anything else of the policy: every version each
/// component they declare has a tag of that the landed revision reaches,
/// none where they declare no component, and every channel in force or followed by an installation,
/// the drive store handed the record's roots and the bound one before the
/// carry reads a chain, and the bound root recorded only after the carry
/// answers. The channels and installations are `policy`'s, at `landed`, and
/// the declarations `judged`'s, at `judging`, each the policy in force or an
/// older revision's as the publish reads it
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
pub fn root(
    seams: &Seams,
    history: &History,
    policy: &dyn Policy,
    judged: &dyn Policy,
    landed: &Landed,
    judging: &Judging,
) -> SeamResult<RootRead> {
    let uncarried = |rooted| RootRead {
        rooted,
        declared: None,
    };
    let Some(bound) = seams.roots.bound()? else {
        return Ok(uncarried(None));
    };
    let bound = bound.lowercased();
    let source = Source::new(Seam::Store, BOUND);
    match seams.store.resolve(&moved_name()) {
        Ok(at) => return Err(moved_away(seams.store.as_ref(), &source, &bound, &at)),
        Err(SeamError::Absent(_)) => {}
        Err(not) => return Err(not),
    }

    let recorded = history.roots(landed)?;
    let Some(last) = recorded.last().map(RepositoryName::lowercased) else {
        history.record_root(landed, &bound)?;
        seams.drive_store.across(std::slice::from_ref(&bound));
        return Ok(uncarried(Some(Rooted::Recorded { root: bound })));
    };
    if last == bound {
        seams.drive_store.across(&recorded);
        return Ok(uncarried(None));
    }

    let declared = declared_judged(judged, judging)?;
    let left = seams.roots.left(&last, &bound)?;
    let versions = match &declared.declarations {
        Some(declarations) => versions_of(history, landed, declarations)?,
        None => Vec::new(),
    };
    let channels = channels_of(policy, landed)?;
    let mut roots = recorded;
    roots.push(bound.clone());
    let carried = self::history(
        Root {
            repository: &last,
            store: left.store.as_ref(),
            source: &left.source,
            drive_store: left.drive_store.as_ref(),
        },
        Root {
            repository: &bound,
            store: seams.store.as_ref(),
            source: &source,
            drive_store: seams.drive_store.as_ref(),
        },
        &roots,
        &versions,
        &channels,
    )?;
    history.record_root(landed, &bound)?;
    Ok(RootRead {
        rooted: Some(Rooted::Carried(carried)),
        declared: Some(declared),
    })
}

/// The drive store handed the roots the record of claimed versions names at
/// `landed`, oldest first, so it reads each chain across them and the
/// chain of a moved repository goes on from the head the root left holds
/// (a-root-left-refuses-every-write-of-history). A carry appends nothing
/// to the drive store: the channel's next move names that head as its
/// predecessor.
pub fn hand_roots(seams: &Seams, history: &History, landed: &Landed) -> SeamResult<()> {
    let roots = history.roots(landed)?;
    if !roots.is_empty() {
        seams.drive_store.across(&roots);
    }
    Ok(())
}

/// [`hand_roots`] for an act that goes on where the landing's remote does not
/// answer, as `landed` was then read: the roots are those that this repository
/// last read. The record only grows, and one with no root that the repository
/// went to since leaves the chain that the act reads short, never another's.
pub(crate) fn hand_known_roots(
    seams: &Seams,
    history: &History,
    landed: &Landed,
) -> SeamResult<()> {
    if *landed.read() == Read::Source {
        return hand_roots(seams, history, landed);
    }
    let roots = history.roots_as_last_read()?;
    if !roots.is_empty() {
        seams.drive_store.across(&roots);
    }
    Ok(())
}

/// The store name of every version the record claims, per component of
/// `declared`, each tag carrying its prefix
/// that the landed revision reaches, in version order
/// (the-version-is-derived-and-claimed-before-anything-is-packed).
fn versions_of(
    history: &History,
    landed: &Landed,
    declared: &Declarations,
) -> SeamResult<Vec<Name>> {
    let mut names = Vec::new();
    for component in &declared.components {
        let mut tags = history.tags(landed, &component.prefix)?;
        tags.sort_by(|a, b| a.version.cmp(&b.version));
        names.extend(
            tags.iter()
                .map(|tag| version_name(&component.name, &tag.name)),
        );
    }
    Ok(names)
}

/// Each channel the policy answers in force at the landed revision, then
/// each installation's channel, once each; a policy that declares none,
/// none (a-channel-is-its-component-and-its-name).
fn channels_of(policy: &dyn Policy, landed: &Landed) -> SeamResult<Vec<ChannelId>> {
    let mut channels: Vec<ChannelId> = Vec::new();
    let in_force = match channels_at(policy, landed) {
        Ok(in_force) => in_force,
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    let installations = match policy.installations(landed.revision()) {
        Ok(installations) => installations,
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    for channel in in_force
        .into_iter()
        .map(|c| c.channel)
        .chain(installations.into_iter().map(|e| e.channel))
    {
        if !channels.contains(&channel) {
            channels.push(channel);
        }
    }
    Ok(channels)
}

/// `from`, whose `moved` names `at`, refused naming the root its mark
/// names; unreadable naming the mark where its bytes are no mark.
fn moved_away(store: &dyn Store, source: &Source, from: &RepositoryName, at: &Digest) -> SeamError {
    let mark = match store.read(at) {
        Ok(Held::Bytes(bytes)) => MovedTo::of_bytes(&bytes),
        Ok(Held::Manifest(_)) => None,
        Err(not) => return not,
    };
    match mark {
        Some(mark) => SeamError::refused(
            source,
            Why::RootMoved {
                from: from.lowercased(),
                to: mark.to,
            },
            None,
        ),
        None => SeamError::unreadable(
            source,
            format!("the mark {} at {at}", moved_name()),
            Some(format!("{at} holds no mark naming a root")),
        ),
    }
}

/// One root of a carry: the repository whose root it is, its store with
/// the source a copy's answers name it by, and the drive store over it.
#[derive(Clone, Copy)]
pub struct Root<'a> {
    pub repository: &'a RepositoryName,
    pub store: &'a dyn Store,
    pub source: &'a Source,
    pub drive_store: &'a dyn DriveStore,
}

impl<'a> Root<'a> {
    fn end(&self) -> End<'a> {
        End {
            store: self.store,
            source: self.source,
        }
    }
}

/// What a carry answers: the root left and the root carried to, the
/// mark, each version by its name and each channel with its head.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Carried {
    pub from: RepositoryName,
    pub to: RepositoryName,
    pub mark: Marked,
    pub versions: Vec<CarriedVersion>,
    pub channels: Vec<CarriedChannel>,
}

/// Whether the carry wrote the root left's mark or found it there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Marked {
    Made,
    HeldAlready,
}

/// A version's name and what the carry found of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CarriedVersion {
    pub name: Name,
    pub carried: VersionCarried,
}

/// A version copied into the bound root, held there already whole, or
/// not held at the root left and passed over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionCarried {
    Copied,
    HeldAlready,
    NotHeld,
}

/// A channel the carry found a chain of: the claim at its head at the
/// root left, the index that claim is about, and what became of its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CarriedChannel {
    pub channel: ChannelId,
    pub head: Digest,
    pub index: Digest,
    pub name: ChannelCarried,
}

/// The channel's name made at its head's index in the bound root, there
/// already, or moved on past the head left by a promotion after an
/// earlier carry and left where it is
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelCarried {
    Made,
    HeldAlready,
    MovedOn,
}

/// The history at `from`, the root left, carried to `to`, the root bound:
/// `versions`, the names the record claims, and `channels`, each the
/// policy answers, in order
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head). The
/// bound drive store is handed `roots` first, oldest first, the record's and
/// the bound one last, so it reads each chain across them as the drive store
/// of a moved repository does before any chain is read; a drive store bound
/// with no roots, as the host's bindings bind it, reads the head left
/// then (a-root-left-refuses-every-write-of-history). The
/// mark is written into the root left next, `moved` from nothing at bytes
/// naming `to`; one naming another root refuses the carry naming it. Each
/// version is then copied, one the root left does not hold passed over;
/// and each channel's chain read from the root left's drive store, as its
/// source holds it, its name made in the bound store at its head's index,
/// and the bound drive store's chain checked to hold that head. It reads no git
/// and no policy, and nothing of the cache.
pub fn history(
    from: Root,
    to: Root,
    roots: &[RepositoryName],
    versions: &[Name],
    channels: &[ChannelId],
) -> SeamResult<Carried> {
    to.drive_store.across(roots);
    let mark = mark(from, to)?;

    let mut carried_versions = Vec::new();
    for name in versions {
        let carried = match from.store.resolve(name) {
            Err(SeamError::Absent(_)) => VersionCarried::NotHeld,
            Err(not) => return Err(not),
            Ok(_) => {
                let copied = copy(from.end(), to.end(), name)?;
                if copied.name_held_already && copied.written.iter().all(|w| w.held_already) {
                    VersionCarried::HeldAlready
                } else {
                    VersionCarried::Copied
                }
            }
        };
        carried_versions.push(CarriedVersion {
            name: name.clone(),
            carried,
        });
    }

    let mut carried_channels = Vec::new();
    for channel in channels {
        if let Some(carried) = carry_channel(from, to, channel)? {
            carried_channels.push(carried);
        }
    }

    Ok(Carried {
        from: from.repository.lowercased(),
        to: to.repository.lowercased(),
        mark,
        versions: carried_versions,
        channels: carried_channels,
    })
}

/// The carry's first step: the mark naming `to` put into the root left as
/// bytes and `moved` named at them from nothing; a mark at the same bytes
/// is a carry again, and one at other bytes refused naming the root it
/// names, or unreadable naming it where its bytes are no mark.
fn mark(from: Root, to: Root) -> SeamResult<Marked> {
    let bytes = MovedTo {
        to: to.repository.lowercased(),
    }
    .to_bytes();
    let put = from.store.put_bytes(&bytes)?;
    let at = match from.store.name(&moved_name(), &put.digest, None) {
        Ok(()) => return Ok(Marked::Made),
        Err(SeamError::Refused(r)) => match &r.why {
            Why::NameAt { at: Some(at) } if *at == put.digest => return Ok(Marked::HeldAlready),
            Why::NameAt { at: Some(at) } => at.clone(),
            _ => return Err(SeamError::Refused(r)),
        },
        Err(not) => return Err(not),
    };
    Err(moved_away(from.store, from.source, from.repository, &at))
}

/// The carry's last step: `channel` carried: its chain read from the root
/// left's drive store, `None` where it holds none; its name made at the head's
/// index in the bound store from nothing; a name elsewhere left where it
/// is where the bound drive store's chain holds the head left; the bound
/// drive store's chain then read, which must hold the head left, or the carry
/// is refused as a fork naming both heads, whether the name was made now,
/// held already or found elsewhere
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn carry_channel(from: Root, to: Root, channel: &ChannelId) -> SeamResult<Option<CarriedChannel>> {
    let left = match from_source(from.drive_store, channel) {
        Ok(claims) => claims,
        Err(SeamError::Absent(_)) => return Ok(None),
        Err(not) => return Err(not),
    };
    let (head, index) = match head_of(channel, &left) {
        Ok(head) => head,
        Err(SeamError::Absent(_)) => return Ok(None),
        Err(not) => return Err(not),
    };
    let head_digest = head.digest();
    let name = channel_name(channel);
    let made = match to.store.name(&name, &index, None) {
        Ok(()) => ChannelCarried::Made,
        Err(SeamError::Refused(r)) => match &r.why {
            Why::NameAt { at: Some(at) } if *at == index => ChannelCarried::HeldAlready,
            Why::NameAt { at: Some(_) } => ChannelCarried::MovedOn,
            _ => return Err(SeamError::Refused(r)),
        },
        Err(not) => return Err(not),
    };

    let bound = match from_source(to.drive_store, channel) {
        Ok(claims) => claims,
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    if !bound.iter().any(|claim| claim.digest() == head_digest) {
        return Err(fork(to.source, &left, &bound));
    }
    Ok(Some(CarriedChannel {
        channel: channel.clone(),
        head: head_digest,
        index,
        name: made,
    }))
}

/// The chain at the root left and the bound one part: refused as a fork
/// naming both heads, after the last claim they share, none where they
/// share none
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn fork(source: &Source, left: &[Envelope], bound: &[Envelope]) -> SeamError {
    let shared = left
        .iter()
        .zip(bound)
        .take_while(|(a, b)| a.digest() == b.digest())
        .count();
    let claims = left
        .last()
        .into_iter()
        .chain(bound.last())
        .map(Envelope::digest)
        .collect();
    SeamError::refused(
        source,
        Why::Fork {
            predecessor: shared.checked_sub(1).map(|i| left[i].digest()),
            claims,
        },
        None,
    )
}
