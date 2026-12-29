//! The repository of the checkout that an act runs in, as every check here
//! reads claims for it: its address, which the binding answers, and what the
//! drive's store took of it before its claims had the names
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).
//! The rule itself is timber-verify's ([`timber_verify::names`]).

use std::cell::Cell;

use timber_seams::{
    Address, Branch, Claim, ClaimKind, ComponentName, Envelope, Origin, RepositoryName, Seam,
    SeamError, SeamResult, Seams, SignerId, Source, Taken, BOUND,
};

pub use timber_verify::names::*;

/// The repository that `seams` are bound for, neither its address nor what
/// the store took asked until a claim needs it.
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

    /// What the drive's store took of it, nothing where it has no address,
    /// since the store holds each record under its repository's name.
    fn taken(&self) -> SeamResult<Taken> {
        let address = self.0.roots.address()?;
        let named = address.and_then(|at| RepositoryName::from_remote(at.as_str()));
        match named {
            Some(repository) => self.0.drive_store.taken(&repository),
            None => Ok(Taken::default()),
        }
    }

    fn names_claims(&self) -> bool {
        self.0.roots.names_claims()
    }
}

/// What a claim that the host signs on `branch` names of its repository: the
/// address of the checkout, or that it has none; asked nothing of a host
/// that names none yet.
pub(crate) fn origin(seams: &Seams, branch: &Branch) -> SeamResult<Origin> {
    if !seams.roots.names_claims() {
        return Ok(Origin::NONE);
    }
    Ok(Origin {
        address: seams.roots.address()?,
        branch: Some(branch.clone()),
    })
}

/// `claim` as it is signed: naming `origin`, and `component` where its kind is
/// about one, by a host that names its claims, and else as it is.
pub(crate) fn named(
    seams: &Seams,
    claim: Claim,
    origin: &Origin,
    component: Option<&ComponentName>,
) -> Claim {
    match seams.roots.names_claims() {
        true => claim.naming(origin, component),
        false => claim,
    }
}

/// `claim` signed by the host as `identity`, the one way that the core signs
/// a claim: it is [`named`] first, so none goes out without the names of a
/// host that names its claims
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
    signer.sign(&named(seams, claim, origin, component), identity)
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

/// The repository of a channel's chain that is attached in the version's
/// store and not yet held by the drive's: a move of it that names no
/// repository is one of before while the drive's store holds no move that has
/// the names and none came before it in the chain, since it is brought before
/// the first that has them
/// (timbers-gate-brings-a-channels-attached-chain-before-its-first-append).
pub(crate) struct Attached<'o, 'a> {
    own: &'o Own<'a>,
    /// Whether a move of the chain that has the names was passed.
    named: &'o Cell<bool>,
}

impl<'o, 'a> Attached<'o, 'a> {
    /// The repository `own` as `envelope`, the chain's next move, is read for
    /// it, `named` kept from one move to the next.
    pub(crate) fn at(own: &'o Own<'a>, named: &'o Cell<bool>, envelope: &Envelope) -> Self {
        if Claim::from_envelope(envelope).is_some_and(|claim| claim.names().said()) {
            named.set(true);
        }
        Attached { own, named }
    }
}

impl Repository for Attached<'_, '_> {
    fn called(&self) -> SeamResult<String> {
        self.own.called()
    }

    fn has(&self, named: &Address) -> SeamResult<bool> {
        self.own.has(named)
    }

    fn has_none(&self) -> SeamResult<bool> {
        self.own.has_none()
    }

    fn took(&self, unnamed: &Unnamed<'_>) -> SeamResult<bool> {
        if self.own.took(unnamed)? {
            return Ok(true);
        }
        Ok(unnamed.kind == ClaimKind::Promotion
            && !self.named.get()
            && !self.own.taken()?.named.contains(&ClaimKind::Promotion))
    }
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
