//! The repository that a follower's reader follows, as the claims given are
//! held to it: its address at the forge whose workflow signs them
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).
//!
//! It is stricter than the publisher's own check and never looser: an
//! earlier address counts only under a signed head that no reader is given yet
//! (a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record).

use timber_seams::{
    Address, Claim, DeclaredChannel, Envelope, Misnamed, MisnamedClaim, NamedRepository, SeamError,
    SeamResult, SignedAs, Source, Unbuilt, Why,
};

use super::order::Given;
use crate::names::Repository;

/// The repository followed, over one or more chains of its claims.
pub(super) struct Reader {
    address: Address,
    /// Each other address that a claim of a chain names, where a later claim
    /// of that chain names the present one.
    earlier: Vec<Address>,
}

impl Reader {
    /// `repository`, `<owner>/<repo>`, at the forge whose workflows sign its
    /// claims; unreadable from `source` where the two make no address.
    pub fn of(repository: &str, source: &Source) -> SeamResult<Reader> {
        let address = format!("https://github.com/{repository}");
        let address = Address::parse(&address).ok_or_else(|| {
            let said = format!("{address} is no address of a repository");
            SeamError::unreadable(source, format!("the repository {repository:?}"), Some(said))
        })?;
        Ok(Reader {
            address,
            earlier: Vec::new(),
        })
    }

    /// The reader of the moves `given` of `channels`.
    pub fn of_moves(
        repository: &str,
        source: &Source,
        channels: &[DeclaredChannel],
        given: &Given<'_>,
    ) -> SeamResult<Reader> {
        let mut reader = Reader::of(repository, source)?;
        for channel in channels {
            // The moves of a channel are in segments, each after the first
            // following the one before it: an address is shown to be an
            // earlier one within a segment alone.
            let links = given.of(&channel.channel);
            let begins = |at: usize| links[at].promotion.predecessor.as_ref();
            let mut start = 0;
            for end in 1..=links.len() {
                if end < links.len() && begins(end) == Some(&links[end - 1].digest) {
                    continue;
                }
                reader.chain(links[start..end].iter().map(|link| link.envelope));
                start = end;
            }
        }
        Ok(reader)
    }

    /// `chain`, oldest first, taken: each address that it names before the
    /// present one.
    pub fn chain<'c>(&mut self, chain: impl IntoIterator<Item = &'c Envelope>) {
        let mut others: Vec<Address> = Vec::new();
        for envelope in chain {
            let claim = Claim::from_envelope(envelope);
            match claim.map(|claim| claim.names()) {
                Some(NamedRepository::At(named)) if named == self.address => {
                    self.earlier.append(&mut others);
                }
                Some(NamedRepository::At(named)) => others.push(named),
                _ => {}
            }
        }
    }

    /// `not`, where it refuses a claim that names an earlier address, which
    /// the publisher's own check could count by what its store holds, refused
    /// for want of a signed head. Every other answer is as it was.
    pub fn for_want_of_a_head(&self, not: SeamError) -> SeamError {
        let SeamError::Refused(refused) = &not else {
            return not;
        };
        let (Why::Misnamed(misnamed)
        | Why::BuildRecord {
            why: Unbuilt::Misnamed(misnamed),
            ..
        }) = &refused.why
        else {
            return not;
        };
        let MisnamedClaim { claim, kind, why } = misnamed;
        let Misnamed::Repository { named, .. } = why else {
            return not;
        };
        if !self.earlier.contains(named) {
            return not;
        }
        let what = format!(
            "the {} {claim}, which names {named}, an earlier address of {},",
            kind.name(),
            self.address
        );
        SeamError::refused(&refused.source, Why::NoSignedHead { what }, None)
    }
}

impl Repository for Reader {
    fn called(&self) -> SeamResult<String> {
        Ok(self.address.to_string())
    }

    fn has(&self, named: &Address) -> SeamResult<bool> {
        Ok(*named == self.address)
    }

    fn has_result(&self, named: &Address) -> SeamResult<bool> {
        self.has(named)
    }

    fn has_none(&self) -> SeamResult<bool> {
        Ok(false)
    }

    /// A reader of files is on no computer that signs results.
    fn signed_here(&self, _: &Envelope, _: SignedAs) -> SeamResult<bool> {
        Ok(false)
    }
}
