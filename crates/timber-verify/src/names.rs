//! What a claim is read for: the repository, the component and the version
//! whose reader asks it, and the one rule that a claim for something else
//! counts for nothing, whoever signed it
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).
//!
//! A claim names its repository's address, or says that it has none, or, one
//! made before the names, neither. One that names the address read for asks
//! nothing more. One that names another address, or none, asks what timber's
//! store took: an address counts where a claim that the store holds shows
//! that the repository had it, and a claim without the names where the store
//! took it before the first that has them. A store that can't be read then
//! makes the check unreadable, and refuses nothing
//! (absent-refused-and-unreadable-are-three-answers).

use std::cell::OnceCell;

use timber_seams::catalogue::{NOTES_BUILD, OUTPUT_BUILD};
use timber_seams::{
    Address, Claim, ClaimKind, ComponentName, Digest, Envelope, Made, Misnamed, MisnamedClaim,
    NamedRepository, NamedSigner, Seam, SeamError, SeamResult, Signer, Source, Taken, Why, BOUND,
};

use crate::told::{tell_run, Told};

/// The repository that a reader reads claims for, each question asked late.
pub trait Repository {
    /// What it is called where a claim is refused: its address, or its owner
    /// and name where the reader knows no host.
    fn called(&self) -> SeamResult<String>;
    /// Whether it has `named`, an address that a claim names: its present
    /// one, or an earlier one that is shown to be its own.
    fn has(&self, named: &Address) -> SeamResult<bool>;
    /// Whether it has no address at all.
    fn has_none(&self) -> SeamResult<bool>;
    /// Whether `unnamed`, a claim that names no repository, was taken before
    /// the first that names one.
    fn took(&self, unnamed: &Unnamed<'_>) -> SeamResult<bool>;
}

/// A claim that names no repository: its kind, its envelope's digest, and
/// the index of the version that it is read for, where it is one's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unnamed<'a> {
    pub kind: ClaimKind,
    pub claim: &'a Digest,
    pub version: Option<&'a Digest>,
}

impl Unnamed<'_> {
    /// Whether `taken`, what the drive's store took before the names, holds
    /// it: itself, for a kind that the store holds, and by its version's
    /// publish or move, for one that is held in the registry alone.
    pub fn is_in(&self, taken: &Taken) -> bool {
        match self.kind {
            ClaimKind::Promotion
            | ClaimKind::Link
            | ClaimKind::Report
            | ClaimKind::PolicyChange => taken.claim(self.kind, self.claim),
            _ => self.version.is_some_and(|index| taken.version(index)),
        }
    }
}

/// What a claim is read for: the repository; the component, none where the
/// reader asks none; and the index of the version, for a claim of one.
#[derive(Clone, Copy)]
pub struct ReadFor<'a> {
    pub repository: &'a dyn Repository,
    pub component: Option<&'a ComponentName>,
    pub version: Option<&'a Digest>,
}

/// What a refusal calls a repository that has no address.
const NO_ADDRESS: &str = "a repository that has none";

/// Where the repository of a checkout is asked: its present address, none
/// where it has none, and what the drive's store took of it.
pub trait Asked {
    fn address(&self) -> SeamResult<Option<Address>>;
    fn taken(&self) -> SeamResult<Taken>;
    /// Whether the host names its repository in each claim that it signs. A
    /// claim without the names counts as before where it does not yet.
    fn names_claims(&self) -> bool {
        true
    }
}

/// The two, each as its own function answers it.
impl<A, T> Asked for (A, T)
where
    A: Fn() -> SeamResult<Option<Address>>,
    T: Fn() -> SeamResult<Taken>,
{
    fn address(&self) -> SeamResult<Option<Address>> {
        self.0()
    }

    fn taken(&self) -> SeamResult<Taken> {
        self.1()
    }
}

/// The repository of the checkout that a check runs in: its present address,
/// and what the drive's store took of it, each asked the first time that a
/// claim needs it, and once.
pub struct Own<A> {
    asked: A,
    present: OnceCell<Option<Address>>,
    before: OnceCell<Taken>,
}

impl<A: Asked> Own<A> {
    pub fn of(asked: A) -> Own<A> {
        Own {
            asked,
            present: OnceCell::new(),
            before: OnceCell::new(),
        }
    }

    /// Its present address, none where it has none.
    pub fn present(&self) -> SeamResult<Option<&Address>> {
        once(&self.present, || self.asked.address()).map(Option::as_ref)
    }

    /// What the drive's store took of it before the names.
    pub fn taken(&self) -> SeamResult<&Taken> {
        once(&self.before, || self.asked.taken())
    }
}

fn once<T>(held: &OnceCell<T>, ask: impl FnOnce() -> SeamResult<T>) -> SeamResult<&T> {
    if let Some(held) = held.get() {
        return Ok(held);
    }
    let answer = ask()?;
    Ok(held.get_or_init(|| answer))
}

impl<A: Asked> Repository for Own<A> {
    fn called(&self) -> SeamResult<String> {
        Ok(self
            .present()?
            .map_or_else(|| NO_ADDRESS.to_string(), Address::to_string))
    }

    fn has(&self, named: &Address) -> SeamResult<bool> {
        Ok(self.present()? == Some(named) || self.taken()?.earlier(named))
    }

    fn has_none(&self) -> SeamResult<bool> {
        Ok(self.present()?.is_none())
    }

    fn took(&self, unnamed: &Unnamed<'_>) -> SeamResult<bool> {
        Ok(!self.asked.names_claims() || unnamed.is_in(self.taken()?))
    }
}

/// What [`tell_run`] tells of `envelope`, held to `read_for`: a claim that a
/// listed signer made for something else is told as made by it, and counts
/// for nothing, with why ([`hold`]).
pub fn tell_for(
    bound: &[Box<dyn Signer>],
    signers: &[NamedSigner],
    on: &Digest,
    envelope: &Envelope,
    kind: Option<ClaimKind>,
    read_for: &ReadFor<'_>,
) -> SeamResult<(Told, Option<Made>)> {
    let (told, made) = tell_run(bound, signers, on, envelope, kind)?;
    Ok((hold(told, envelope, read_for)?, made))
}

/// `told`, what the signer seam tells of `envelope`, held to `read_for`: one
/// that counts by its signer and is for something else counts for nothing,
/// and says why. One that counts for nothing already is asked no name.
pub fn hold(mut told: Told, envelope: &Envelope, read_for: &ReadFor<'_>) -> SeamResult<Told> {
    if !told.counts {
        return Ok(told);
    }
    if let Some(claim) = Claim::from_envelope(envelope) {
        told.misnamed = misnamed(&claim, &told.envelope, read_for)?;
        told.counts = told.misnamed.is_none();
    }
    Ok(told)
}

/// `envelope`, a claim that a caller counts by its signer, is for what
/// `read_for` says; refused [`Why::Misnamed`] naming the claim, what it names
/// and what it was read for otherwise.
pub fn held(envelope: &Envelope, read_for: &ReadFor<'_>) -> SeamResult<()> {
    let Some(claim) = Claim::from_envelope(envelope) else {
        return Ok(());
    };
    let digest = envelope.digest();
    match misnamed(&claim, &digest, read_for)? {
        None => Ok(()),
        Some(why) => Err(refused(MisnamedClaim {
            claim: digest,
            kind: claim.kind,
            why,
        })),
    }
}

/// The refusal over the names of one claim.
pub fn refused(claim: MisnamedClaim) -> SeamError {
    SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::Misnamed(claim),
        None,
    )
}

/// How far a claim is held to its names.
enum Asks {
    /// To both, and one that names no repository only from before the names.
    Both,
    /// To name no other repository, since the kind has no place for the
    /// names, or timber signs none of it.
    NoOther,
    /// To nothing: another builder's build record, a merge queue's result,
    /// and a fetch, which belongs to no repository.
    Nothing,
}

fn asks(claim: &Claim) -> Asks {
    match claim.kind {
        ClaimKind::Provenance if !is_timbers(claim) => Asks::Nothing,
        ClaimKind::Fetch | ClaimKind::Verdict => Asks::Nothing,
        ClaimKind::Provenance
        | ClaimKind::Link
        | ClaimKind::LayoutPolicy
        | ClaimKind::Promotion
        | ClaimKind::Report
        | ClaimKind::PolicyChange
        | ClaimKind::PolicyLanding => Asks::Both,
        _ => Asks::NoOther,
    }
}

/// Whether `claim`, a build record, is of timber's own: of one of its build
/// types, or in the form of before, which names none.
pub(crate) fn is_timbers(claim: &Claim) -> bool {
    match claim.body.pointer("/buildDefinition/buildType") {
        None => true,
        Some(built) => built == OUTPUT_BUILD || built == NOTES_BUILD,
    }
}

/// Why `claim`, whose envelope's digest is `digest`, is not for what
/// `read_for` says; none where it is. Its repository is asked first, and then
/// its component: one that names none names no other.
fn misnamed(
    claim: &Claim,
    digest: &Digest,
    read_for: &ReadFor<'_>,
) -> SeamResult<Option<Misnamed>> {
    let asks = asks(claim);
    if matches!(asks, Asks::Nothing) {
        return Ok(None);
    }
    let repository = read_for.repository;
    let names = claim.names();
    match &names {
        NamedRepository::At(named) => {
            if !repository.has(named)? {
                return Ok(Some(Misnamed::Repository {
                    named: named.clone(),
                    read_for: repository.called()?,
                }));
            }
        }
        _ if matches!(asks, Asks::NoOther) => return Ok(None),
        NamedRepository::NoAddress => {
            if !repository.has_none()? {
                return Ok(Some(Misnamed::NoAddress {
                    read_for: repository.called()?,
                }));
            }
        }
        NamedRepository::NotSaid => {
            let unnamed = Unnamed {
                kind: claim.kind,
                claim: digest,
                version: read_for.version,
            };
            if !repository.took(&unnamed)? {
                return Ok(Some(Misnamed::NotNamed {
                    read_for: repository.called()?,
                }));
            }
        }
    }
    let (Some(component), true) = (read_for.component, has_a_component(claim.kind)) else {
        return Ok(None);
    };
    let another = claim.names_component().filter(|named| named != component);
    Ok(another.map(|named| Misnamed::Component {
        named,
        read_for: component.clone(),
    }))
}

/// Whether a claim of `kind` has its place for a component.
fn has_a_component(kind: ClaimKind) -> bool {
    matches!(
        kind,
        ClaimKind::Provenance
            | ClaimKind::Link
            | ClaimKind::LayoutPolicy
            | ClaimKind::Promotion
            | ClaimKind::Report
    )
}

#[cfg(test)]
mod tests;
