//! The repository that a follower's reader follows, as the claims given are
//! held to it: its address at the forge whose workflow signs them, and what
//! the publisher signed before the names, by the order that the chains' own
//! signed predecessors give, since a follower has no store of the publisher's
//! to ask
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).
//!
//! It is stricter than the publisher's own check and never looser: an
//! earlier address, and a version's claim without the names that no old move
//! reached, count only under a signed head that no reader is given yet
//! (a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record).

use std::collections::BTreeSet;

use timber_seams::{
    Address, Claim, ClaimKind, DeclaredChannel, Digest, Envelope, Misnamed, MisnamedClaim,
    NamedRepository, SeamError, SeamResult, Source, Unbuilt, Why,
};

use super::order::Given;
use crate::names::{Repository, Unnamed};

/// The repository followed, over one or more chains of its claims.
pub(super) struct Reader {
    address: Address,
    /// Each claim of the chains that names no repository and comes before
    /// the first of its chain that names one or says none.
    unnamed: BTreeSet<Digest>,
    /// The index of each version that such a move moved to.
    versions: BTreeSet<Digest>,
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
            unnamed: BTreeSet::new(),
            versions: BTreeSet::new(),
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
            // following the one before it: what came before a segment whose
            // first names a move that is not given is not known.
            let links = given.of(&channel.channel);
            let begins = |at: usize| links[at].promotion.predecessor.as_ref();
            let mut start = 0;
            for end in 1..=links.len() {
                if end < links.len() && begins(end) == Some(&links[end - 1].digest) {
                    continue;
                }
                let segment = links[start..end]
                    .iter()
                    .map(|link| (link.envelope, Some(&link.promotion.to.index)));
                reader.chain(begins(start).is_none(), segment);
                start = end;
            }
        }
        Ok(reader)
    }

    /// `chain`, oldest first, each claim with the index that it moves to,
    /// taken: `whole` where nothing came before its first.
    pub fn chain<'c>(
        &mut self,
        whole: bool,
        chain: impl IntoIterator<Item = (&'c Envelope, Option<&'c Digest>)>,
    ) {
        let mut before_the_names = whole;
        let mut others: Vec<Address> = Vec::new();
        for (envelope, to) in chain {
            let names = Claim::from_envelope(envelope)
                .map_or(NamedRepository::NotSaid, |claim| claim.names());
            before_the_names &= !names.said();
            match names {
                NamedRepository::NotSaid if before_the_names => {
                    self.unnamed.insert(envelope.digest());
                    self.versions.extend(to.cloned());
                }
                NamedRepository::At(named) if named == self.address => {
                    self.earlier.append(&mut others);
                }
                NamedRepository::At(named) => others.push(named),
                _ => {}
            }
        }
    }

    /// `not`, where it refuses a claim that the publisher's own check could
    /// count by what its store took, refused for want of a signed head: one
    /// that names an earlier address, and a version's claim without the names.
    /// Every other answer is as it was.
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
        let what = match why {
            Misnamed::Repository { named, .. } if self.earlier.contains(named) => format!(
                "the {} {claim}, which names {named}, an earlier address of {},",
                kind.name(),
                self.address
            ),
            Misnamed::NotNamed { .. }
                if !matches!(kind, ClaimKind::Promotion | ClaimKind::PolicyLanding) =>
            {
                format!(
                    "the {} {claim}, which names no repository, of a version that no move from \
                     before the names moved to,",
                    kind.name()
                )
            }
            _ => return not,
        };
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

    fn has_none(&self) -> SeamResult<bool> {
        Ok(false)
    }

    fn took(&self, unnamed: &Unnamed<'_>) -> SeamResult<bool> {
        Ok(match unnamed.kind {
            ClaimKind::Promotion | ClaimKind::PolicyLanding => self.unnamed.contains(unnamed.claim),
            _ => unnamed
                .version
                .is_some_and(|index| self.versions.contains(index)),
        })
    }
}
