//! Which revision's entry of a signer counts a claim: the policy at the
//! landed head's, or, for a claim that a move counted already, the policy's
//! at the revision that move names
//! (each-check-of-a-move-works-out-the-acceptance,
//! a-claim-counts-only-through-a-signer-the-policy-names). A signer that
//! the head no longer lists, or lists under another key, counts for no new
//! move, and a move that stands keeps the claims it counted, so a policy
//! that lands later stops no apply of it.

use timber_seams::{
    Digest, Envelope, NamedSigner, Policy, Revision, SeamError, SeamResult, SignerId, UnknownKey,
};

use crate::landed::{also, Landed};
use crate::told::publishers;

/// The signers a requirement names, each with its entry as the policy at
/// `read_at` gives it, which every requirement read there carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Names<'a> {
    pub signers: &'a [NamedSigner],
    pub read_at: &'a Revision,
}

/// Who may vouch for the results that a provenance carries
/// ([`SignerEntries::vouchers`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vouchers {
    named: Vec<NamedSigner>,
    read_at: Revision,
    at_head: Vec<NamedSigner>,
}

impl Vouchers {
    /// Each signer asked, and the revision at which `[acceptance]` names
    /// them, none where it requires no provenance.
    pub fn asked(&self) -> (Vec<SignerId>, Option<Revision>) {
        let ids = |of: &[NamedSigner]| of.iter().map(|entry| entry.id.clone()).collect();
        if self.named.is_empty() {
            (ids(&publishers(&self.at_head)), None)
        } else {
            (ids(&self.named), Some(self.read_at.clone()))
        }
    }
}

/// A move that counted claims already: their envelopes' digests, and the
/// entries of the policy at the revision it names.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CountedBy {
    claims: Vec<Digest>,
    revision: Revision,
    signers: Vec<NamedSigner>,
}

/// The signers' entries that one check, or one verify, counts claims
/// through: those at the landed head, and those of each move that counted
/// claims of the version already. An entry is asked of the policy only at a
/// revision that no requirement was read at, since a requirement carries
/// its signers' entries as its own revision gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignerEntries {
    head: Revision,
    /// The head's signers, none where every requirement was read there.
    at_head: Vec<NamedSigner>,
    moves: Vec<CountedBy>,
    /// Each key that timber does not know and that the policy at a move's
    /// revision was read without
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    unknown_keys: Vec<UnknownKey>,
}

impl SignerEntries {
    /// The entries at `head`, the landed head, for requirements read there
    /// and at `read_at`: the policy is asked the head's signers only where
    /// the two differ.
    pub fn at_head(
        policy: &dyn Policy,
        head: &Revision,
        read_at: &Revision,
    ) -> SeamResult<SignerEntries> {
        let at_head = if read_at == head {
            Vec::new()
        } else {
            policy.signers(head)?
        };
        Ok(SignerEntries {
            head: head.clone(),
            at_head,
            moves: Vec::new(),
            unknown_keys: Vec::new(),
        })
    }

    /// A move that counted `claims` under the policy at `landed`, each to be
    /// told from here on by its signer's entry there. Moves are given oldest
    /// first, and the last given that counted a claim says its entry. One
    /// made under the head's policy adds nothing, the head's entries being
    /// its own; any other's is read as an older revision's, its unknown keys
    /// kept ([`SignerEntries::unknown_keys`]).
    pub fn counted_by(
        &mut self,
        policy: &dyn Policy,
        landed: &Landed,
        claims: &[Digest],
    ) -> SeamResult<()> {
        let revision = landed.revision();
        let signers = if *revision == self.head {
            Vec::new()
        } else {
            let older = policy.older();
            let signers = older.signers(revision)?;
            also(&mut self.unknown_keys, older.unknown_keys(revision)?);
            signers
        };
        self.moves.push(CountedBy {
            claims: claims.to_vec(),
            revision: revision.clone(),
            signers,
        });
        Ok(())
    }

    /// Each key that the policy at a move's revision was read without.
    pub fn unknown_keys(&self) -> &[UnknownKey] {
        &self.unknown_keys
    }

    /// The entries of `names` that count `envelope`: those at the revision
    /// of the newest move that counted it, else those at the head, passing
    /// over a name with no entry there.
    pub fn of(&self, names: Names<'_>, envelope: &Envelope) -> Vec<NamedSigner> {
        let digest = envelope.digest();
        match self.counted(|by| by.claims.contains(&digest)) {
            Some(by) => entries(names, &by.revision, &by.signers),
            None => self.listed(names),
        }
    }

    /// The entries that `names` carries, by which a result must count too:
    /// those of the revision they were read at, where the head is another
    /// revision; none otherwise, the entries that [`SignerEntries::of`] gives
    /// being all that is asked. So a change that gives a listed signer a new
    /// key has none of its own results counted by it, in a new move or in one
    /// made already: a move says which claims it counted, and that is its own
    /// word (the-policy-is-read-from-a-landed-revision). The revision that the
    /// requirement was read at never changes, so a result that rightly counted
    /// at its move counts at each later apply.
    pub fn judging<'a>(&self, names: Names<'a>) -> Option<&'a [NamedSigner]> {
        (*names.read_at != self.head).then_some(names.signers)
    }

    /// Who may vouch for a result that a provenance carries: `named`, the
    /// signers that `[acceptance]` names for a provenance of its own, read at
    /// the revision whose policy judged the landing, so a landing adds nobody
    /// (the-policy-is-read-from-a-landed-revision); or, where it requires no
    /// provenance, every signer that the policy lists for one.
    pub fn vouchers(&self, policy: &dyn Policy, named: Names<'_>) -> SeamResult<Vouchers> {
        Ok(Vouchers {
            named: named.signers.to_vec(),
            read_at: named.read_at.clone(),
            at_head: self.signers_at_head(policy)?,
        })
    }

    /// The entries by which the provenance `carrier`, which carries `result`,
    /// is told: those of `vouchers` at the head, or, where a move counted
    /// either of the two, at the revision that the newest such move names, so
    /// a landing that renames its publisher has a version that counts, and a
    /// publisher that a later policy drops stops no apply of a move that
    /// stands. A named signer with no entry there vouches for nothing. None
    /// where nobody is named and nobody listed, and who made it is not asked.
    pub fn vouching(
        &self,
        vouchers: &Vouchers,
        carrier: &Digest,
        result: &Digest,
    ) -> Option<Vec<NamedSigner>> {
        let counts = |by: &CountedBy| by.claims.contains(carrier) || by.claims.contains(result);
        let (revision, listed) = match self.counted(counts) {
            Some(by) => (&by.revision, &by.signers),
            None => (&self.head, &vouchers.at_head),
        };
        if vouchers.named.is_empty() {
            return Some(publishers(listed)).filter(|listed| !listed.is_empty());
        }
        let names = Names {
            signers: &vouchers.named,
            read_at: &vouchers.read_at,
        };
        Some(entries(names, revision, listed))
    }

    /// Every signer that may have made a replay which answers with
    /// `envelope`, whomever a requirement names: those of the policy at the
    /// revision of the newest move that counted it, else those at the head,
    /// none where `policy` is absent there.
    pub fn all(&self, policy: &dyn Policy, envelope: &Envelope) -> SeamResult<Vec<NamedSigner>> {
        if let Some(by) = self.counted(|by| by.claims.contains(&envelope.digest())) {
            return Ok(by.signers.clone());
        }
        self.signers_at_head(policy)
    }

    /// Every signer that `policy` lists at the head; none where it is absent
    /// there.
    fn signers_at_head(&self, policy: &dyn Policy) -> SeamResult<Vec<NamedSigner>> {
        if !self.at_head.is_empty() {
            return Ok(self.at_head.clone());
        }
        match policy.signers(&self.head) {
            Err(SeamError::Absent(_)) => Ok(Vec::new()),
            answer => answer,
        }
    }

    /// The newest move that `counts` holds of, where it was made under
    /// another policy than the head's.
    fn counted(&self, counts: impl Fn(&CountedBy) -> bool) -> Option<&CountedBy> {
        let newest = self.moves.iter().rev().find(|by| counts(by));
        newest.filter(|by| by.revision != self.head)
    }

    /// The entries of `names` at the head, by which a new move counts each
    /// claim, passing over a name the head lists no entry for.
    pub fn listed(&self, names: Names<'_>) -> Vec<NamedSigner> {
        entries(names, &self.head, &self.at_head)
    }

    /// The first of `names` that the head lists no entry for, with the
    /// head's revision; none where it lists each.
    pub fn unlisted(&self, names: Names<'_>) -> Option<(SignerId, Revision)> {
        let listed = self.listed(names);
        names
            .signers
            .iter()
            .find(|named| !listed.iter().any(|entry| entry.id == named.id))
            .map(|named| (named.id.clone(), self.head.clone()))
    }
}

/// The entries of `names` at `revision`, whose policy lists `signers`:
/// those `names` carries where it was read there.
fn entries(names: Names<'_>, revision: &Revision, signers: &[NamedSigner]) -> Vec<NamedSigner> {
    if names.read_at == revision {
        return names.signers.to_vec();
    }
    names
        .signers
        .iter()
        .filter_map(|named| signers.iter().find(|entry| entry.id == named.id))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use timber_fakes::{FakeLanding, FakePolicy, PolicyOp};
    use timber_seams::{Branch, ClaimKind, Signature, IN_TOTO};

    use super::*;

    const HEAD: &str = "7b0e3d9";
    const JUDGING: &str = "4f2a9c1";

    fn at(revision: &str) -> Revision {
        Revision::new(revision)
    }

    /// `id`, listed under `key` for a provenance.
    fn listed(id: &str, key: &str) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: key.into(),
            kinds: vec![ClaimKind::Provenance],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }
    }

    fn envelope(payload: &str) -> Envelope {
        Envelope::signed(
            IN_TOTO,
            payload.as_bytes().to_vec(),
            Signature {
                signer: SignerId::new("laptop"),
                keyid: String::new(),
                sig: vec![],
                material: None,
            },
        )
    }

    fn landed(revision: &str) -> Landed {
        let (landing, main) = (FakeLanding::new(), Branch::new("main"));
        landing.land(&main, &at(revision));
        Landed::check(&landing, &main, &at(revision)).unwrap()
    }

    /// The policy that lists `laptop` and `host` at the judging revision,
    /// and at the head `host` alone, under a new key.
    fn policy() -> FakePolicy {
        let policy = FakePolicy::new();
        policy.signers_at(&at(JUDGING), &named());
        policy.signers_at(&at(HEAD), &[listed("host", "new")]);
        policy
    }

    /// What a requirement read at the judging revision names.
    fn named() -> [NamedSigner; 2] {
        [listed("laptop", "old"), listed("host", "old")]
    }

    fn signers_asked(policy: &FakePolicy) -> usize {
        let calls = policy.calls();
        calls.iter().filter(|c| c.op == PolicyOp::Signers).count()
    }

    #[test]
    fn an_envelope_no_move_counted_is_told_by_the_heads_entries() {
        let (policy, named, judging) = (policy(), named(), at(JUDGING));
        let names = Names {
            signers: &named,
            read_at: &judging,
        };
        let mut entries = SignerEntries::at_head(&policy, &at(HEAD), &judging).unwrap();
        assert_eq!(
            entries.of(names, &envelope("a")),
            [listed("host", "new")],
            "laptop, which the head does not list, is passed over"
        );
        entries
            .counted_by(&policy, &landed(JUDGING), &[envelope("b").digest()])
            .unwrap();
        assert_eq!(entries.of(names, &envelope("a")), [listed("host", "new")]);
    }

    #[test]
    fn a_counted_envelope_is_told_by_the_entries_at_its_moves_revision() {
        let policy = policy();
        let head = at(HEAD);
        // A requirement read at the head, which carries the head's entry.
        let named = [listed("host", "new")];
        let names = Names {
            signers: &named,
            read_at: &head,
        };
        let mut entries = SignerEntries::at_head(&policy, &head, &head).unwrap();
        entries
            .counted_by(&policy, &landed(JUDGING), &[envelope("a").digest()])
            .unwrap();
        assert_eq!(entries.of(names, &envelope("a")), [listed("host", "old")]);
        assert_eq!(entries.of(names, &envelope("b")), named);
    }

    #[test]
    fn the_newest_of_two_moves_that_counted_an_envelope_says_its_entry() {
        let policy = policy();
        policy.signers_at(&at("c3"), &[listed("laptop", "newer")]);
        let (named, judging) = (named(), at(JUDGING));
        let names = Names {
            signers: &named,
            read_at: &judging,
        };
        let mut entries = SignerEntries::at_head(&policy, &at(HEAD), &judging).unwrap();
        for revision in [JUDGING, "c3"] {
            entries
                .counted_by(&policy, &landed(revision), &[envelope("a").digest()])
                .unwrap();
        }
        assert_eq!(
            entries.of(names, &envelope("a")),
            [listed("laptop", "newer")]
        );
    }

    #[test]
    fn a_move_made_under_the_heads_policy_is_told_by_the_heads_entries() {
        let (policy, named, judging) = (policy(), named(), at(JUDGING));
        let names = Names {
            signers: &named,
            read_at: &judging,
        };
        let mut entries = SignerEntries::at_head(&policy, &at(HEAD), &judging).unwrap();
        entries
            .counted_by(&policy, &landed(HEAD), &[envelope("a").digest()])
            .unwrap();
        assert_eq!(entries.of(names, &envelope("a")), [listed("host", "new")]);
        assert_eq!(signers_asked(&policy), 1, "the head was asked twice");
    }

    #[test]
    fn a_requirement_read_at_the_revision_wanted_asks_the_policy_nothing() {
        let (policy, named, head) = (policy(), named(), at(HEAD));
        let names = Names {
            signers: &named,
            read_at: &head,
        };
        let entries = SignerEntries::at_head(&policy, &head, &head).unwrap();
        assert_eq!(entries.of(names, &envelope("a")), named);
        assert_eq!(entries.unlisted(names), None);
        assert_eq!(signers_asked(&policy), 0);
    }

    #[test]
    fn judging_gives_the_requirements_own_entries_below_the_head() {
        let (policy, named, judging) = (policy(), named(), at(JUDGING));
        let names = Names {
            signers: &named,
            read_at: &judging,
        };
        let entries = SignerEntries::at_head(&policy, &at(HEAD), &judging).unwrap();
        assert_eq!(entries.judging(names), Some(&named[..]));
    }

    #[test]
    fn judging_gives_none_of_a_requirement_read_at_the_head() {
        let (policy, named, head) = (policy(), named(), at(HEAD));
        let names = Names {
            signers: &named,
            read_at: &head,
        };
        let entries = SignerEntries::at_head(&policy, &head, &head).unwrap();
        assert_eq!(entries.judging(names), None);
    }

    #[test]
    fn judging_is_the_same_whatever_a_move_counted() {
        let (policy, named, judging) = (policy(), named(), at(JUDGING));
        let names = Names {
            signers: &named,
            read_at: &judging,
        };
        for revision in [JUDGING, HEAD] {
            let mut entries = SignerEntries::at_head(&policy, &at(HEAD), &judging).unwrap();
            entries
                .counted_by(&policy, &landed(revision), &[envelope("a").digest()])
                .unwrap();
            assert_eq!(entries.judging(names), Some(&named[..]));
        }
    }

    /// The provenance that carries a result is told by the head's publishers,
    /// or by those of the revision that a move which counted either names.
    #[test]
    fn vouchers_are_told_by_the_head_or_by_the_move_that_counted_either() {
        let (policy, all, judging) = (policy(), named(), at(JUDGING));
        let digest = |of: &str| envelope(of).digest();
        let mut entries = SignerEntries::at_head(&policy, &at(HEAD), &judging).unwrap();
        entries
            .counted_by(&policy, &landed(JUDGING), &[digest("a")])
            .unwrap();
        let of = |named: &[NamedSigner], carrier: &str, result: &str| {
            let names = Names {
                signers: named,
                read_at: &judging,
            };
            let vouchers = entries.vouchers(&policy, names).unwrap();
            entries.vouching(&vouchers, &digest(carrier), &digest(result))
        };
        // Nobody is named: each that the policy lists.
        assert_eq!(of(&[], "a", "b"), Some(all.to_vec()));
        assert_eq!(of(&[], "b", "a"), Some(all.to_vec()));
        assert_eq!(of(&[], "b", "c"), Some(vec![listed("host", "new")]));
        // Those named alone, `laptop` having no entry at the head.
        let [laptop, host] = &all;
        let only = std::slice::from_ref;
        assert_eq!(of(only(laptop), "a", "b"), Some(vec![laptop.clone()]));
        assert_eq!(of(only(laptop), "b", "c"), Some(vec![]));
        assert_eq!(of(only(host), "b", "c"), Some(vec![listed("host", "new")]));
    }

    /// Every signer of the head's policy, whomever a requirement names, or
    /// of the policy that the move which counted the envelope names.
    #[test]
    fn all_are_the_heads_signers_or_those_of_the_move_that_counted_it() {
        let policy = policy();
        for read_at in [HEAD, JUDGING] {
            let mut entries = SignerEntries::at_head(&policy, &at(HEAD), &at(read_at)).unwrap();
            entries
                .counted_by(&policy, &landed(JUDGING), &[envelope("a").digest()])
                .unwrap();
            let of = |payload: &str| entries.all(&policy, &envelope(payload)).unwrap();
            assert_eq!(of("a"), named());
            assert_eq!(of("b"), [listed("host", "new")]);
        }
    }

    #[test]
    fn a_name_the_head_lists_no_entry_for_is_unlisted_there() {
        let (policy, named, judging) = (policy(), named(), at(JUDGING));
        let entries = SignerEntries::at_head(&policy, &at(HEAD), &judging).unwrap();
        let unlisted = |signers| {
            entries.unlisted(Names {
                signers,
                read_at: &judging,
            })
        };
        assert_eq!(unlisted(&named), Some((SignerId::new("laptop"), at(HEAD))));
        assert_eq!(unlisted(&named[1..]), None);
    }
}
