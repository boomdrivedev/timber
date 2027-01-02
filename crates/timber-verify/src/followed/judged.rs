//! Each move judged by the one check of a move, over the records given in
//! place of the drive store and a version's store
//! (a-follower-counts-a-followed-move-only-where-the-publishers-check-would).

use std::cell::RefCell;
use std::collections::BTreeMap;

use timber_seams::{
    ActRefused, Asker, Audience, Chain, ChannelId, Check, Claim, ComponentName, DeclaredChannel,
    Digest, Envelope, HeldReports, IndexMeta, InstallationName, Read, Revision, Seam, SeamError,
    SeamResult, Signer, Source, Verdicts, Version, Why, BOUND,
};

use super::order::{Given, Link};
use super::policy::Newest;
use super::reader::Reader;
use super::{bytes_of, Records};
use crate::check::{self, Found, Head};
use crate::checking::{Bound, Chains, Checking, HeldBefore, Versions, Withdrawal};
use crate::index;
use crate::landed::policy_at;
use crate::names::{self, ReadFor};

/// What every move is judged by, and each move's answer once it is judged.
pub(super) struct Judge<'a> {
    records: &'a Records,
    /// The claims given, by the digest that each one's own signed payload
    /// names as its subject, in the order of their digests, so the order
    /// given decides nothing.
    claims: BTreeMap<Digest, Vec<&'a Envelope>>,
    policy: &'a Newest,
    channels: &'a [DeclaredChannel],
    given: &'a Given<'a>,
    /// The repository that each claim given is read for.
    reader: Reader,
    signers: &'a [Box<dyn Signer>],
    judged: RefCell<BTreeMap<Digest, SeamResult<Vec<Digest>>>>,
}

fn drive_store() -> Source {
    Source::new(Seam::DriveStore, BOUND)
}

/// The refusal of what counts only under a signed head of the publisher's
/// store and ledger.
fn no_signed_head(what: String) -> SeamError {
    SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::NoSignedHead { what },
        None,
    )
}

impl<'a> Judge<'a> {
    pub fn of(
        records: &'a Records,
        policy: &'a Newest,
        channels: &'a [DeclaredChannel],
        given: &'a Given<'a>,
        signers: &'a [Box<dyn Signer>],
    ) -> SeamResult<Judge<'a>> {
        let by_digest: BTreeMap<Digest, &Envelope> =
            records.claims.iter().map(|e| (e.digest(), e)).collect();
        let mut claims: BTreeMap<Digest, Vec<&Envelope>> = BTreeMap::new();
        for envelope in by_digest.into_values() {
            for subject in Claim::subjects(envelope) {
                claims.entry(subject).or_default().push(envelope);
            }
        }
        Ok(Judge {
            records,
            claims,
            policy,
            channels,
            given,
            reader: Reader::of_moves(&records.repository, &drive_store(), channels, given)?,
            signers,
            judged: RefCell::default(),
        })
    }

    /// The claims that met the policy for `link`, a move of `listed`, or
    /// why it does not count, judged once.
    pub fn counted(&self, listed: &DeclaredChannel, link: &Link<'_>) -> SeamResult<Vec<Digest>> {
        if let Some(answer) = self.judged.borrow().get(&link.digest) {
            return answer.clone();
        }
        let answer = self
            .judge(listed, link)
            .map_err(|not| self.reader.for_want_of_a_head(not));
        self.judged
            .borrow_mut()
            .insert(link.digest.clone(), answer.clone());
        answer
    }

    /// `link`, a move of `listed`, judged in this order: the kind it names,
    /// a person's refused [`Why::NoSignedHead`], since whose approval
    /// counts rests on every signed policy that the publisher holds; the
    /// move before it given, refused [`Why::NoPredecessor`] otherwise; its
    /// signer one that the channel's policy names; the repository and the
    /// component that it names the reader's own ([`Reader`]); and then the
    /// check of a
    /// chain's head that an apply asks ([`check::head`]), its version's
    /// revision the one that its index names, or that the claim names for
    /// an index that names none.
    fn judge(&self, listed: &DeclaredChannel, link: &Link<'_>) -> SeamResult<Vec<Digest>> {
        let Link {
            digest,
            envelope,
            promotion,
            revision,
            before,
        } = link;
        if promotion.asker == Asker::Person {
            return Err(no_signed_head(format!("the person's move {digest}")));
        }
        let before = before.as_ref().map_err(|missing| {
            SeamError::refused(
                &drive_store(),
                Why::NoPredecessor {
                    of: digest.clone(),
                    missing: missing.clone(),
                },
                None,
            )
        })?;
        let landed = &self.policy.landed;
        let audience = Audience::Channel(listed.channel.clone());
        let required = policy_at(&self.policy.policy, landed, &audience)?;
        let (asker, made) =
            check::signed(self.signers, listed, &required, envelope, promotion, None)?;
        let index = &promotion.to.index;
        let read_for = ReadFor {
            repository: &self.reader,
            component: Some(&listed.channel.component_name()),
        };
        names::held(envelope, &read_for)?;
        let of = Of { judge: self, index };
        check::head(
            &Checking {
                versions: &of,
                chains: &of,
                repository: &self.reader,
                bound: &of,
                policy: &self.policy.policy,
                signers: self.signers,
            },
            &Head {
                at_head: landed,
                listed,
                required: &required,
                asker,
                envelope,
                made: &made,
                promotion,
                revision,
                before: before.as_ref(),
                found: &|| {
                    Ok(Found {
                        revision: match of.index(index)?.revision() {
                            Some(named) => named.clone(),
                            None => revision.clone(),
                        },
                        results: None,
                        store: Source::new(Seam::Store, BOUND),
                    })
                },
            },
        )
        .map(|counted| counted.claims)
        .map_err(|not| self.never_held(not, index))
    }

    /// `not`, with, where it refuses a bound channel's move whose version
    /// its bound channel never held, what was given of that channel for
    /// `index`: each move to it and why it does not count, or none.
    fn never_held(&self, not: SeamError, index: &Digest) -> SeamError {
        let SeamError::Refused(mut refused) = not else {
            return not;
        };
        if let Why::NeverHeld { promotes_from, .. } = &refused.why {
            let why: Vec<String> = self
                .moves_to(promotes_from, index)
                .filter_map(|(listed, link)| {
                    let not = self.counted(listed, link).err()?;
                    Some(format!("its move {} does not count: {not}", link.digest))
                })
                .collect();
            refused.said = Some(if why.is_empty() {
                format!("no move of {promotes_from} to {index} is given")
            } else {
                why.join("; ")
            });
        }
        SeamError::Refused(refused)
    }

    /// The moves given of `channel` to `index`, with the channel as the
    /// policy lists it.
    fn moves_to<'s>(
        &'s self,
        channel: &ChannelId,
        index: &'s Digest,
    ) -> impl Iterator<Item = (&'s DeclaredChannel, &'s Link<'a>)> {
        self.channels
            .iter()
            .filter(|c| c.channel == *channel)
            .flat_map(|c| self.given.of(&c.channel).iter().map(move |link| (c, link)))
            .filter(move |(_, link)| link.promotion.to.index == *index)
            .collect::<Vec<_>>()
            .into_iter()
    }
}

/// The records as the judgment of a move to `index` reads them.
struct Of<'j, 'a> {
    judge: &'j Judge<'a>,
    index: &'j Digest,
}

impl Versions for Of<'_, '_> {
    /// The index given for `digest`, held to it.
    fn index(&self, digest: &Digest) -> SeamResult<IndexMeta> {
        let source = Source::new(Seam::Store, BOUND);
        let bytes = bytes_of(&self.judge.records.indexes, digest, &source, || {
            format!("the index {digest}")
        })?;
        index::read(bytes).map_err(|said| {
            SeamError::unreadable(&source, format!("{digest} as an index"), Some(said))
        })
    }

    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        let claims = self.judge.claims.get(digest);
        Ok(claims.into_iter().flatten().map(|e| (*e).clone()).collect())
    }

    /// By the newest policy record, the one that is given. Of a move that
    /// names an older policy than one that withdraws its version, nothing
    /// given shows whether it was made before the withdrawal, so it is
    /// refused [`Why::NoSignedHead`]
    /// (a-follower-counts-only-what-a-signature-or-an-anchored-head-proves).
    fn withdrawn(
        &self,
        component: &ComponentName,
        version: &Version,
        named: Option<&Revision>,
    ) -> SeamResult<Option<Withdrawal>> {
        let newest = self.judge.policy;
        let read_at = newest.landed.revision();
        let listed = Withdrawal::at(&newest.policy, read_at, (component, version))?;
        match (&listed, named) {
            (Some(Withdrawal { revision, reason }), Some(named)) if named != revision => {
                Err(no_signed_head(format!(
                    "a move by the policy at {named} to {version}, which the policy at \
                     {revision} withdraws ({reason}),"
                )))
            }
            _ => Ok(listed),
        }
    }

    /// Refused [`Why::NoSignedHead`] naming the checks: a failure beside a
    /// pass leaves a check failed, and the publisher's heads cover no
    /// check's results, so the records given cannot show that no failure
    /// was left out.
    fn checks_at(&self, revision: &Revision, checks: &[Check]) -> SeamResult<Verdicts> {
        let named: Vec<&str> = checks.iter().map(Check::as_str).collect();
        let checks = if named.len() == 1 { "check" } else { "checks" };
        Err(no_signed_head(format!(
            "the required {checks} {} at {revision}, whose results the publisher's heads do not cover,",
            named.join(", ")
        )))
    }
}

impl Bound for Of<'_, '_> {
    fn held(&self, bound: &ChannelId, index: &Digest) -> SeamResult<bool> {
        let mut moves = self.judge.moves_to(bound, index);
        Ok(moves.any(|(listed, link)| self.judge.counted(listed, link).is_ok()))
    }

    /// Read from the moves given that follow one another up to `last`. What is
    /// given before a gap is not known to be older.
    fn held_before(
        &self,
        channel: &ChannelId,
        index: &Digest,
        last: &Digest,
    ) -> SeamResult<Option<HeldBefore>> {
        let links = self.judge.given.of(channel);
        let listed = self.judge.channels.iter().find(|c| c.channel == *channel);
        let at = links.iter().position(|link| link.digest == *last);
        let (Some(listed), Some(at)) = (listed, at) else {
            let what = format!("the move {last} of {channel}");
            return Err(SeamError::absent(&drive_store(), what));
        };
        let links = &links[..=at];
        let begins = links.iter().rposition(|link| link.before.is_err());
        let mut not_counted = None;
        for link in &links[begins.unwrap_or(0)..] {
            if link.promotion.to.index != *index {
                continue;
            }
            match self.judge.counted(listed, link) {
                Ok(_) => {
                    return Ok(Some(HeldBefore {
                        claim: link.digest.clone(),
                        at: link.promotion.at,
                    }))
                }
                Err(not) => {
                    not_counted.get_or_insert(not);
                }
            }
        }
        not_counted.map_or(Ok(None), Err)
    }
}

impl Chains for Of<'_, '_> {
    /// The moves of `channel`, one that the move judged is bound to, to
    /// the version judged, that count under this same check: a move that
    /// does not count held nothing.
    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        Ok(Chain {
            claims: self
                .judge
                .moves_to(channel, self.index)
                .filter(|(listed, link)| self.judge.counted(listed, link).is_ok())
                .map(|(_, link)| link.envelope.clone())
                .collect(),
            read: Read::Source,
        })
    }

    /// Refused [`Why::NoSignedHead`] naming the installation: a soak asks
    /// its reports first, and a failed apply ends a soak in a record that
    /// no signature covers, so the records given cannot show that none was
    /// left out.
    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        Err(no_signed_head(format!(
            "the soak of installation {installation} of {component}"
        )))
    }

    /// Refused as the reports are, naming the installations' refusals.
    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        Err(no_signed_head("a soak, which a failed apply ends,".into()))
    }

    fn read(&self) -> SeamResult<Read> {
        Ok(Read::Source)
    }
}

#[cfg(test)]
mod tests;
