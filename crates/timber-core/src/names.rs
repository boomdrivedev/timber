//! The repository of the checkout that an act runs in, as every check here
//! reads claims for it: its address, which the binding answers, and the
//! addresses that the drive's store holds of it
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).
//! The rule itself is timber-verify's ([`timber_verify::names`]).

use timber_seams::{
    Address, Branch, Claim, ComponentName, Envelope, Misnamed, Origin, RepositoryName, Seam,
    SeamError, SeamResult, Seams, SignedAs, SignerId, Source, Taken, Why, BOUND,
};

pub use timber_verify::names::*;

/// The repository that `seams` are bound for, neither its address nor what
/// the store holds asked until a claim needs it.
pub fn own(seams: &Seams) -> Own<'_> {
    timber_verify::names::Own::of(Bound(seams))
}

/// The repository that a command's seams are bound for.
pub type Own<'a> = timber_verify::names::Own<Bound<'a>>;

/// The seams bound, as they are asked for their repository.
pub struct Bound<'a>(&'a Seams);

impl Asked for Bound<'_> {
    fn address(&self) -> SeamResult<Option<Address>> {
        self.0.roots.address()
    }

    /// The addresses that the drive's store holds of it, none where it has no address,
    /// since the store holds each record under its repository's name.
    fn taken(&self) -> SeamResult<Taken> {
        let address = self.0.roots.address()?;
        let named = address.and_then(|at| RepositoryName::from_remote(at.as_str()));
        match named {
            Some(repository) => self.0.drive_store.taken(&repository),
            None => Ok(Taken::default()),
        }
    }

    fn signed_here(&self, result: &Envelope, signed_as: SignedAs) -> SeamResult<bool> {
        signed_here(self.0, result, signed_as)
    }
}

/// Whether the key by which this computer's own merge queue signs made
/// `result`; by none where it signs by none ([`timber_seams::Roots::results_key`]).
pub(crate) fn signed_here(
    seams: &Seams,
    result: &Envelope,
    signed_as: SignedAs,
) -> SeamResult<bool> {
    let Some(own) = seams.roots.results_key()? else {
        return Ok(false);
    };
    let mut bound = seams.signers.iter();
    let made = bound.find_map(|signer| signer.listing_of(result, signed_as));
    Ok(made.is_some_and(|made| made == own.as_str()))
}

/// What a claim that the host signs on `branch` names of its repository: the
/// address of the checkout, or that it has none.
pub(crate) fn origin(seams: &Seams, branch: &Branch) -> SeamResult<Origin> {
    Ok(Origin {
        address: seams.roots.address()?,
        branch: Some(branch.clone()),
    })
}

/// `claim` signed by the host as `identity`, the one way that the core signs
/// a claim: it names `origin` first, and `component` where its kind is about
/// one, so none goes out without the names
/// (each-claim-that-timber-signs-names-its-repository-and-its-component).
pub(crate) fn sign(
    seams: &Seams,
    claim: Claim,
    origin: &Origin,
    component: Option<&ComponentName>,
    identity: &SignerId,
) -> SeamResult<Envelope> {
    let signer = seams
        .signers
        .first()
        .ok_or_else(|| SeamError::absent(&Source::new(Seam::Signer, BOUND), "signer bound"))?;
    signer.sign(&claim.naming(origin, component), identity)
}

/// Whether `envelope`, a claim already made, is for what `read_for` says, so
/// that it is not made again.
pub(crate) fn is_for(envelope: &Envelope, read_for: &ReadFor<'_>) -> SeamResult<bool> {
    match held(envelope, read_for) {
        Ok(()) => Ok(true),
        Err(SeamError::Refused(_)) => Ok(false),
        Err(not) => Err(not),
    }
}

/// The refusal of a statement that a person signed for another repository or
/// component, with what they do then; any other answer as it is.
pub(crate) fn asked_again(not: SeamError) -> SeamError {
    let of_another = matches!(
        &not,
        SeamError::Refused(refused) if matches!(
            &refused.why,
            Why::Misnamed(claim)
                if matches!(claim.why, Misnamed::Repository { .. } | Misnamed::Component { .. })
        )
    );
    let what = "ask for the statement again and sign that one".to_string();
    beside(not, of_another.then_some(what))
}

/// `not`, with `said` beside it where it is a refusal and `said` is given.
pub(crate) fn beside(not: SeamError, said: Option<String>) -> SeamError {
    match (not, said) {
        (SeamError::Refused(mut refused), Some(said)) => {
            refused.said = Some(said);
            SeamError::Refused(refused)
        }
        (not, _) => not,
    }
}
