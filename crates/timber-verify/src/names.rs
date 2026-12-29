//! What a claim is read for: the repository and the component whose reader
//! asks it, and the one rule that a claim for something else
//! counts for nothing, whoever signed it
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).
//!
//! A claim names its repository's address, or says that it has none. One that
//! names the address read for asks nothing more. One that names another
//! address asks what timber's store holds: an address counts where a claim
//! that the store holds shows that the repository had it. A store that can't
//! be read then makes the check unreadable, and refuses nothing
//! (absent-refused-and-unreadable-are-three-answers).

use std::cell::OnceCell;

use timber_seams::catalogue::{NOTES_BUILD, OUTPUT_BUILD};
use timber_seams::{
    Address, Claim, ClaimKind, ComponentName, Digest, Envelope, Made, Misnamed, MisnamedClaim,
    NamedRepository, NamedSigner, Seam, SeamError, SeamResult, SignedAs, Signer, Source, Taken,
    Why, BOUND,
};

use crate::run::Run;
use crate::told::{tell_run, Told};

/// The repository that a reader reads claims for, each question asked late.
pub trait Repository {
    /// What it is called where a claim is refused: its address, or its owner
    /// and name where the reader knows no host.
    fn called(&self) -> SeamResult<String>;
    /// Whether it has `named`, an address that a claim names: its present
    /// one, or an earlier one that is shown to be its own.
    fn has(&self, named: &Address) -> SeamResult<bool>;
    /// Whether a test result that names `named` is read for it. A test result
    /// counts only for a move that names the same address, so an earlier
    /// address, which a build record or a move may name, is none of a
    /// result's: the check runs once more.
    fn has_result(&self, named: &Address) -> SeamResult<bool>;
    /// The address that a test result is read for, as a refusal of one says
    /// it.
    fn results_called(&self) -> SeamResult<String> {
        self.called()
    }
    /// Whether it has no address at all.
    fn has_none(&self) -> SeamResult<bool>;
    /// Whether the key by which this computer's own merge queue signs made
    /// `result`, a signed result that says its repository has no address. Two
    /// repositories with no address have no name that tells them apart, so
    /// only what this computer signed is known to be of one that it holds.
    /// `signed_as` says which of the two forms of a result it is, the merge
    /// queue's or timber's own record of a test.
    fn signed_here(&self, result: &Envelope, signed_as: SignedAs) -> SeamResult<bool>;
}

/// `repository`, as the test results beside one claim of it are read for it: a
/// result counts only where it names the same address as that claim, `named`.
/// The claim is a move that is made already, or a build record that carries
/// its results, and may name an earlier address of the repository.
pub struct Beside<'a> {
    repository: &'a dyn Repository,
    named: NamedRepository,
}

impl<'a> Beside<'a> {
    /// Beside a claim that names `named`.
    pub fn of(repository: &'a dyn Repository, named: NamedRepository) -> Beside<'a> {
        Beside { repository, named }
    }

    /// Beside the claim that `envelope` holds.
    pub fn claim(repository: &'a dyn Repository, envelope: &Envelope) -> Beside<'a> {
        let claim = Claim::from_envelope(envelope);
        let named = claim.map_or(NamedRepository::NotSaid, |claim| claim.names());
        Beside::of(repository, named)
    }
}

impl Repository for Beside<'_> {
    fn called(&self) -> SeamResult<String> {
        self.repository.called()
    }

    fn has(&self, named: &Address) -> SeamResult<bool> {
        self.repository.has(named)
    }

    fn has_result(&self, named: &Address) -> SeamResult<bool> {
        match &self.named {
            NamedRepository::At(at) => Ok(at == named && self.repository.has(named)?),
            _ => self.repository.has_result(named),
        }
    }

    fn results_called(&self) -> SeamResult<String> {
        match &self.named {
            NamedRepository::At(at) => Ok(at.to_string()),
            _ => self.repository.results_called(),
        }
    }

    fn has_none(&self) -> SeamResult<bool> {
        self.repository.has_none()
    }

    fn signed_here(&self, result: &Envelope, signed_as: SignedAs) -> SeamResult<bool> {
        self.repository.signed_here(result, signed_as)
    }
}

/// What a claim is read for: the repository; and the component, none where
/// the reader asks none.
#[derive(Clone, Copy)]
pub struct ReadFor<'a> {
    pub repository: &'a dyn Repository,
    pub component: Option<&'a ComponentName>,
}

/// What a refusal calls a repository that has no address.
const NO_ADDRESS: &str = "a repository that has none";

/// Where the repository of a checkout is asked: its present address, none
/// where it has none, the addresses that the drive's store holds of it, and
/// whether a result is by the computer's own key.
pub trait Asked {
    fn address(&self) -> SeamResult<Option<Address>>;
    fn taken(&self) -> SeamResult<Taken>;
    /// Whether the key by which this computer's own merge queue signs made
    /// `result` ([`Repository::signed_here`]); by none where it isn't taught
    /// one.
    fn signed_here(&self, _result: &Envelope, _signed_as: SignedAs) -> SeamResult<bool> {
        Ok(false)
    }
}

/// The first two, each as its own function answers it, on a computer whose
/// merge queue signs by no key.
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
/// and the addresses that the drive's store holds of it, each asked the first time that a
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

    /// The addresses that the drive's store holds of it.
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

    /// Its present address alone.
    fn has_result(&self, named: &Address) -> SeamResult<bool> {
        Ok(self.present()? == Some(named))
    }

    fn has_none(&self) -> SeamResult<bool> {
        Ok(self.present()?.is_none())
    }

    fn signed_here(&self, result: &Envelope, signed_as: SignedAs) -> SeamResult<bool> {
        self.asked.signed_here(result, signed_as)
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
        told.misnamed = misnamed(&claim, envelope, read_for)?;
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
    match misnamed(&claim, envelope, read_for)? {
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

/// Why the merge queue's signed result that `envelope` holds, whose statement
/// is `run`, counts for nothing by its names; none where it is for
/// `repository`. It names its repository, or says that it has none, as each
/// claim of timber's own does, and no earlier address of it
/// ([`Repository::has_result`]). One that says there is none counts in a
/// repository with none by this computer's own key alone
/// ([`Repository::signed_here`]). A run is of a whole repository, so it is
/// asked no component.
pub fn of_result(
    envelope: &Envelope,
    run: &Run,
    repository: &dyn Repository,
) -> SeamResult<Option<MisnamedClaim>> {
    let mut why = of_another(&run.repository, repository, Says::Result)?;
    if why.is_none()
        && run.repository == NamedRepository::NoAddress
        && !repository.signed_here(envelope, SignedAs::Result)?
    {
        why = Some(Misnamed::NotSignedHere);
    }
    Ok(why.map(|why| MisnamedClaim {
        claim: envelope.digest(),
        kind: ClaimKind::Verdict,
        why,
    }))
}

/// What names a repository: a test result, the merge queue's or timber's own,
/// or any other claim.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Says {
    Result,
    Claim,
}

/// Why `names`, what `says` says of its repository, is not `repository`; none
/// where it is.
fn of_another(
    names: &NamedRepository,
    repository: &dyn Repository,
    says: Says,
) -> SeamResult<Option<Misnamed>> {
    let is_its = match names {
        NamedRepository::At(named) if says == Says::Result => repository.has_result(named)?,
        NamedRepository::At(named) => repository.has(named)?,
        NamedRepository::NoAddress => repository.has_none()?,
        NamedRepository::NotSaid => false,
    };
    if is_its {
        return Ok(None);
    }
    let read_for = match says {
        Says::Result => repository.results_called()?,
        Says::Claim => repository.called()?,
    };
    Ok(Some(match names {
        NamedRepository::At(named) => Misnamed::Repository {
            named: named.clone(),
            read_for,
        },
        NamedRepository::NoAddress => Misnamed::NoAddress { read_for },
        NamedRepository::NotSaid => Misnamed::NotNamed { read_for },
    }))
}

/// How far a claim is held to its names.
enum Asks {
    /// To both, and to name its repository or to say that it has none.
    Both,
    /// To name no other repository, since another party may sign it.
    NoOther,
    /// To nothing: another builder's build record, and a fetch, which belongs
    /// to no repository.
    Nothing,
}

fn asks(claim: &Claim) -> Asks {
    match claim.kind {
        ClaimKind::Provenance if !is_timbers(claim) => Asks::Nothing,
        ClaimKind::Fetch => Asks::Nothing,
        ClaimKind::Provenance
        | ClaimKind::Rebuild
        | ClaimKind::Test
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
/// types.
pub(crate) fn is_timbers(claim: &Claim) -> bool {
    let built = &claim.body["buildDefinition"]["buildType"];
    built == OUTPUT_BUILD || built == NOTES_BUILD
}

/// Why `claim` is not for what `read_for` says; none where it is. Its repository is asked first, and then
/// its component: one that names none names no other.
/// A test that says there is no repository's address counts by this computer's
/// own key alone, as the merge queue's result does ([`of_result`]).
fn misnamed(
    claim: &Claim,
    envelope: &Envelope,
    read_for: &ReadFor<'_>,
) -> SeamResult<Option<Misnamed>> {
    let asks = asks(claim);
    if matches!(asks, Asks::Nothing) {
        return Ok(None);
    }
    let names = claim.names();
    if matches!(asks, Asks::NoOther) && !matches!(names, NamedRepository::At(_)) {
        return Ok(None);
    }
    let says = match claim.kind {
        ClaimKind::Test => Says::Result,
        _ => Says::Claim,
    };
    if let Some(why) = of_another(&names, read_for.repository, says)? {
        return Ok(Some(why));
    }
    if says == Says::Result
        && names == NamedRepository::NoAddress
        && !read_for.repository.signed_here(envelope, SignedAs::Claim)?
    {
        return Ok(Some(Misnamed::NotSignedHere));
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
            | ClaimKind::Rebuild
            | ClaimKind::Test
            | ClaimKind::Link
            | ClaimKind::LayoutPolicy
            | ClaimKind::Promotion
            | ClaimKind::Report
    )
}

#[cfg(test)]
mod tests;
