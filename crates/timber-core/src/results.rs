//! The signed results that a landing commit names, each read from the store
//! by its hash. The
//! landing commit says that a result counts, so no revision is compared with
//! what it ran on. One function holds a result to its line ([`said`]): its
//! bytes give the hash, and they say that the named check passed on the named
//! system and made a file. A publish and a sync take one only where a signer
//! that the policy names for the check made it
//! (a-claim-counts-only-through-a-signer-the-policy-names), and it is then a
//! verdict as any other. A prune and a push of a landed revision ask whose it
//! is of no one, as they ask of no verdict. A prune asks nothing of the line
//! but the hash: each build and file of every check of the result is one that
//! the landing names ([`gives`]).

use std::collections::{BTreeMap, BTreeSet};

use timber_seams::{
    cache_name, cache_name_at, printable, result_name, Branch, BuildId, Check, Digest, Envelope,
    Held, LandedResult, Landing, Name, Outcome, Refusal, RepositoryName, Revision, RootLeft, Seam,
    SeamError, SeamResult, Seams, SignedResult, SignerId, Source, Store, Verdict, Why,
};

use crate::cache::Listed;
use crate::names::Repository;
use crate::{Landed, Recorded, BOUND};

/// What a result says of the check that its line names: the check's build
/// identity, the digest of each file that it made, and the result's envelope
/// whole. What it says of any other check is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Said {
    pub build: BuildId,
    pub files: Vec<Digest>,
    pub envelope: Envelope,
}

/// What `bytes`, read by the landing as `read`, say of the check that `named`
/// names; refused naming the check and the hash, with why, where they are
/// other bytes, or say another system, no result of the check, a fail of it
/// or a pass of it with no file; and unreadable naming both where the landing
/// cannot read them.
pub(crate) fn said(
    named: &LandedResult,
    bytes: &[u8],
    read: SeamResult<SignedResult>,
) -> SeamResult<Said> {
    let result = result_of(named, bytes, read)?;
    if result.system != named.system {
        return Err(not_taken(
            named,
            format!(
                "it ran on {}, and the landing names {}",
                result.system, named.system
            ),
        ));
    }
    let Some(ran) = result.checks.into_iter().find(|c| c.check == named.check) else {
        return Err(not_taken(
            named,
            "it holds no result of that check".to_string(),
        ));
    };
    if ran.outcome != Outcome::Pass {
        return Err(not_taken(named, "that check failed in it".to_string()));
    }
    if ran.files.is_empty() {
        return Err(not_taken(
            named,
            "that check made no file in it".to_string(),
        ));
    }
    Ok(Said {
        build: ran.build,
        files: ran.files,
        envelope: result.envelope,
    })
}

/// The result that `bytes` hold, which the landing read as `read`; refused
/// naming both hashes where they are other bytes than `named` names, and
/// unreadable naming the check and the hash where the landing cannot read
/// them.
fn result_of(
    named: &LandedResult,
    bytes: &[u8],
    read: SeamResult<SignedResult>,
) -> SeamResult<SignedResult> {
    let gives = Digest::of(bytes);
    if gives != named.digest {
        return Err(not_taken(named, format!("its bytes give {gives}")));
    }
    read.map_err(|not| {
        SeamError::unreadable(
            &Source::new(Seam::Landing, BOUND),
            format!("{}'s signed result {}", named.check, named.digest),
            Some(not.to_string()),
        )
    })
}

/// Build identities, each with the digest of each file named for it.
pub(crate) type Builds = BTreeMap<BuildId, BTreeSet<Digest>>;

/// Each build that `bytes`, read by the landing as `read`, give for any check,
/// passed or not, with the files that it made. Of what the line of `named`
/// says, the hash alone is held against them; refused and unreadable as
/// [`result_of`] is.
pub(crate) fn gives(
    named: &LandedResult,
    bytes: &[u8],
    read: SeamResult<SignedResult>,
) -> SeamResult<Builds> {
    let mut builds = Builds::new();
    for ran in result_of(named, bytes, read)?.checks {
        builds.entry(ran.build).or_default().extend(ran.files);
    }
    Ok(builds)
}

/// The results that a prune's landings name, each read once by its hash,
/// however many landings name it, whoever signed it.
pub(crate) struct Given<'a> {
    landing: &'a dyn Landing,
    store: &'a dyn Store,
    read: BTreeMap<Digest, Option<Builds>>,
}

impl<'a> Given<'a> {
    pub fn new(landing: &'a dyn Landing, store: &'a dyn Store) -> Given<'a> {
        Given {
            landing,
            store,
            read: BTreeMap::new(),
        }
    }

    /// What the result of `named` gives, none where the store lacks it.
    pub fn of(&mut self, named: &LandedResult) -> SeamResult<Option<&Builds>> {
        if !self.read.contains_key(&named.digest) {
            let given = match held(self.store, named)? {
                Some(bytes) => Some(gives(named, &bytes, self.landing.read_result(&bytes))?),
                None => None,
            };
            self.read.insert(named.digest.clone(), given);
        }
        Ok(self.read[&named.digest].as_ref())
    }
}

/// The refusal of a result that is not taken, with `why`.
fn not_taken(named: &LandedResult, why: String) -> SeamError {
    SeamError::refused(
        &Source::new(Seam::Landing, BOUND),
        Why::Said,
        Some(format!(
            "{}'s signed result {}, which the landing names, is not taken: {why}",
            named.check, named.digest
        )),
    )
}

/// The refusal of `named`, which the store lacks, or whose `file` it lacks,
/// with the landing's command that makes both again.
pub(crate) fn lost(
    landing: &dyn Landing,
    (branch, revision): (&Branch, &Revision),
    named: &LandedResult,
    file: Option<Digest>,
) -> SeamError {
    match landing.again(branch, revision, &named.check) {
        Ok(again) => SeamError::refused(
            &Source::new(Seam::Store, BOUND),
            Why::ResultNotStored {
                check: named.check.clone(),
                result: named.digest.clone(),
                file,
                again,
            },
            None,
        ),
        Err(not) => not,
    }
}

/// The bytes that `store` holds under the name of `named`, none where it
/// holds no such name or no such bytes.
pub(crate) fn held(store: &dyn Store, named: &LandedResult) -> SeamResult<Option<Vec<u8>>> {
    let digest = match store.resolve(&result_name(&named.digest)) {
        Ok(digest) => digest,
        Err(SeamError::Absent(_)) => return Ok(None),
        Err(not) => return Err(not),
    };
    match store.read(&digest) {
        Ok(Held::Bytes(bytes)) => Ok(Some(bytes)),
        Ok(Held::Manifest(_)) => Err(not_taken(
            named,
            format!("the store holds a manifest, {digest}, under its name"),
        )),
        Err(SeamError::Absent(_)) => Ok(None),
        Err(not) => Err(not),
    }
}

/// The refusal of the landing of `landing`, which says nothing of signed
/// results where the earlier landing `earlier` does.
pub(crate) fn silent(landing: &Revision, earlier: Revision) -> SeamError {
    SeamError::refused(
        &Source::new(Seam::Landing, BOUND),
        Why::NoResults {
            landing: landing.clone(),
            earlier,
        },
        None,
    )
}

/// The refusal of the landing of `landing`, an entry before the last of its
/// push, which `later` is where the repository holds it: the last holds the
/// work of the whole push.
pub(crate) fn before_the_last(landing: &Revision, later: Option<Revision>) -> SeamError {
    SeamError::refused(
        &Source::new(Seam::Landing, BOUND),
        Why::LaterEntry {
            landing: landing.clone(),
            later,
        },
        None,
    )
}

/// What the result of `named` says, whoever signed it, from the bytes that a
/// store holds.
pub(crate) fn read(landing: &dyn Landing, named: &LandedResult, bytes: &[u8]) -> SeamResult<Said> {
    said(named, bytes, landing.read_result(bytes))
}

/// The verdict of the check that `named` names, from its `bytes`: a pass of
/// its build with the files that it made, by the signer that the policy names
/// for what verifies it, its envelope as it was written; found by the store
/// name it was read by. Refused naming the check and the hash where no signer
/// that the policy names for the check made it, and where one of its
/// signatures names another than the one that did
/// (a-claim-counts-only-through-a-signer-the-policy-names).
fn verdict(
    seams: &Seams,
    listed: &Listed<'_>,
    named: &LandedResult,
    bytes: &[u8],
) -> SeamResult<Verdict> {
    let said = read(seams.landing.as_ref(), named, bytes)?;
    let signatures = &said.envelope.signatures;
    let by = signatures.first().map(|signature| signature.signer.clone());
    let by = by.unwrap_or_else(|| SignerId::new(""));
    let result = Recorded {
        signer: &by,
        check: &named.check,
        build: &said.build,
        outcome: Outcome::Pass,
        envelope: &said.envelope,
        replays: &[],
    };
    let told = listed.told(seams, result)?;
    let signer = match told.made_by {
        Some(signer) if told.counts => signer,
        maker => {
            let why = uncounted_words(seams, listed, result, maker.as_ref());
            return Err(not_taken(named, why));
        }
    };
    if let Some(other) = signatures.iter().find(|one| one.signer != signer) {
        let other = printable(other.signer.as_str());
        let why = format!("its signature names the signer {other}, and {signer} made it");
        return Err(not_taken(named, why));
    }
    Ok(Verdict {
        check: named.check.clone(),
        build: said.build,
        outcome: Outcome::Pass,
        signer,
        envelope: said.envelope,
        found: result_name(&named.digest).to_string(),
        files: said.files,
        replays: Vec::new(),
    })
}

/// Why `result` does not count, for its refusal: what the policy lacks for
/// `maker`, the signer that it names for what made it; or that it names none,
/// with what made it where a signer profile tells that.
fn uncounted_words(
    seams: &Seams,
    listed: &Listed<'_>,
    result: Recorded<'_>,
    maker: Option<&SignerId>,
) -> String {
    let signer = maker.unwrap_or(result.signer);
    let why = listed.why(seams, Recorded { signer, ..result }, None);
    match (maker, why) {
        (Some(_), Some(why)) => why.to_string(),
        (Some(signer), None) => format!("it does not count by the policy's entry of {signer}"),
        (None, why) => {
            let made = why.and_then(|why| why.made_with);
            let made = made.map(|by| format!(", and {} made it", printable(&by)));
            format!(
                "no signer that the policy names signed it{}",
                made.unwrap_or_default()
            )
        }
    }
}

/// A result's bytes once found, and the root left that held them, none for
/// the bound one.
struct Found {
    digest: Digest,
    bytes: Vec<u8>,
    left: Option<usize>,
}

/// The verdict of each result of `named`, in the landing's order, each read
/// once from the bound store, or else from the roots that the repository
/// left, which `roots` gives oldest first and is asked only where the bound
/// store lacks one, the newest first. Once every one is taken, each file that
/// a result of a root left gives for any of its checks, named here or not, and
/// which that root holds, and then the result, are put into the bound store;
/// the root left is only read. So a later landing that names the result for
/// another check finds that check's file too. The first result that no root
/// holds, or that is not taken, is the whole answer, and nothing is copied.
pub(crate) fn verdicts(
    seams: &Seams,
    listed: &Listed<'_>,
    landed: &Landed,
    named: &[LandedResult],
    roots: impl FnOnce() -> SeamResult<Vec<RepositoryName>>,
) -> SeamResult<Vec<Verdict>> {
    let at = (landed.branch(), landed.revision());
    let mut left = Left::Unasked(Some(roots));
    let mut found: Vec<Found> = Vec::new();
    let mut verdicts = Vec::new();
    for one in named {
        let at = match found.iter().position(|f| f.digest == one.digest) {
            Some(at) => at,
            None => {
                let (bytes, root) = match held(seams.store.as_ref(), one)? {
                    Some(bytes) => (bytes, None),
                    None => match left.holding(seams, one)? {
                        Some((root, bytes)) => (bytes, Some(root)),
                        None => return Err(lost(seams.landing.as_ref(), at, one, None)),
                    },
                };
                found.push(Found {
                    digest: one.digest.clone(),
                    bytes,
                    left: root,
                });
                found.len() - 1
            }
        };
        verdicts.push(verdict(seams, listed, one, &found[at].bytes)?);
    }
    for result in &found {
        let Some(root) = result.left else { continue };
        let from = left.at(root);
        for ran in seams.landing.read_result(&result.bytes)?.checks {
            for file in &ran.files {
                copy_file(from, seams, &ran.build, file)?;
            }
        }
        made(
            seams,
            &result_name(&result.digest),
            &result.digest,
            &result.bytes,
        )?;
    }
    Ok(verdicts)
}

/// The answer for each result of `named`, by its check, each on its own: its
/// verdict as [`verdicts`] takes it from the bound store, or why it is not
/// taken. No root left is read and nothing is written.
pub(crate) fn each(
    seams: &Seams,
    listed: &Listed<'_>,
    landed: &Landed,
    named: &[LandedResult],
) -> Vec<(Check, SeamResult<Verdict>)> {
    let at = (landed.branch(), landed.revision());
    let mut held = Once::new(seams.store.as_ref());
    named
        .iter()
        .map(|one| {
            let answer = held.bytes(one).and_then(|bytes| match bytes {
                Some(bytes) => verdict(seams, listed, one, &bytes),
                None => Err(lost(seams.landing.as_ref(), at, one, None)),
            });
            (one.check.clone(), answer)
        })
        .collect()
}

/// What each result of `named` says, whoever signed it, in the landing's
/// order, each read from `store`; the first that `store` lacks, that does
/// not say what its line does, or that is not of `repository`, is the whole
/// answer. `at` is the branch and the revision of the landing that names them.
pub(crate) fn all(
    landing: &dyn Landing,
    store: &dyn Store,
    repository: &dyn Repository,
    at: (&Branch, &Revision),
    named: &[LandedResult],
) -> SeamResult<Vec<Said>> {
    let mut held = Once::new(store);
    named
        .iter()
        .map(|one| {
            let Some(bytes) = held.bytes(one)? else {
                return Err(lost(landing, at, one, None));
            };
            let said = read(landing, one, &bytes)?;
            let result = Recorded {
                signer: &SignerId::new(""),
                check: &one.check,
                build: &said.build,
                outcome: Outcome::Pass,
                envelope: &said.envelope,
                replays: &[],
            };
            match result.misnamed(repository)? {
                None => Ok(said),
                Some(why) => Err(not_taken(one, why.to_string())),
            }
        })
        .collect()
}

/// A store that is asked once for each result, however many lines name it.
struct Once<'a> {
    store: &'a dyn Store,
    held: BTreeMap<Digest, SeamResult<Option<Vec<u8>>>>,
}

impl<'a> Once<'a> {
    fn new(store: &'a dyn Store) -> Once<'a> {
        Once {
            store,
            held: BTreeMap::new(),
        }
    }

    fn bytes(&mut self, named: &LandedResult) -> SeamResult<Option<Vec<u8>>> {
        self.held
            .entry(named.digest.clone())
            .or_insert_with(|| held(self.store, named))
            .clone()
    }
}

/// The roots that the repository left, each opened the first time that a
/// result is looked for in it.
enum Left<F> {
    Unasked(Option<F>),
    /// Newest first: each root, the one that the repository left it for, and
    /// its store once it is opened.
    Roots(Vec<(RepositoryName, RepositoryName, Option<RootLeft>)>),
}

impl<F: FnOnce() -> SeamResult<Vec<RepositoryName>>> Left<F> {
    /// The newest root left that holds `named`, with the bytes.
    fn holding(
        &mut self,
        seams: &Seams,
        named: &LandedResult,
    ) -> SeamResult<Option<(usize, Vec<u8>)>> {
        if let Left::Unasked(roots) = self {
            let roots = roots.take().map(|roots| of(seams, roots)).transpose()?;
            *self = Left::Roots(roots.unwrap_or_default());
        }
        let Left::Roots(roots) = self else {
            return Ok(None);
        };
        for (at, (from, to, open)) in roots.iter_mut().enumerate() {
            let root = match open {
                Some(root) => root,
                None => open.insert(seams.roots.left(from, to)?),
            };
            if let Some(bytes) = held(root.store.as_ref(), named)? {
                return Ok(Some((at, bytes)));
            }
        }
        Ok(None)
    }

    /// The store of the root at `at`, which [`Left::holding`] answered.
    fn at(&self, at: usize) -> &dyn Store {
        match self {
            Left::Roots(roots) => roots[at].2.as_ref().map(|root| root.store.as_ref()),
            Left::Unasked(_) => None,
        }
        .expect("a root that held a result was opened")
    }
}

/// Each root of the record that `roots` gives but the bound one, the newest
/// first, with the one after it in the record, where its mark says that it
/// moved; none where the store places no name by repository.
fn of(
    seams: &Seams,
    roots: impl FnOnce() -> SeamResult<Vec<RepositoryName>>,
) -> SeamResult<Vec<(RepositoryName, RepositoryName, Option<RootLeft>)>> {
    let Some(bound) = seams.roots.bound()? else {
        return Ok(Vec::new());
    };
    let bound = bound.lowercased();
    let roots = roots()?;
    let after = roots.iter().skip(1).cloned().chain([bound.clone()]);
    let mut left: Vec<_> = roots
        .iter()
        .cloned()
        .zip(after)
        .filter(|(root, _)| root.lowercased() != bound)
        .map(|(root, to)| (root, to, None))
        .collect();
    left.reverse();
    Ok(left)
}

/// `bytes`, which have `digest`, put into the bound store and then `name`
/// made at them from nothing; a name that is there already is left where it
/// is (a-name-moves-only-from-the-digest-it-is-expected-at).
fn made(seams: &Seams, name: &Name, digest: &Digest, bytes: &[u8]) -> SeamResult<()> {
    let put = seams.store.put_bytes(bytes)?;
    if put.digest != *digest {
        return Err(SeamError::refused(
            &Source::new(Seam::Store, BOUND),
            Why::OtherBytes {
                expected: digest.clone(),
                answered: put.digest,
            },
            None,
        ));
    }
    match seams.store.name(name, digest, None) {
        Err(SeamError::Refused(Refusal {
            why: Why::NameAt { at: Some(_) },
            ..
        })) => Ok(()),
        answer => answer,
    }
}

/// The file at `digest` that `build` made put into the bound store under its
/// own name there, from `left`, which holds it under that name or under the
/// build's own; nothing where `left` holds it under neither.
fn copy_file(left: &dyn Store, seams: &Seams, build: &BuildId, digest: &Digest) -> SeamResult<()> {
    let name = cache_name_at(build, digest);
    for at in [&name, &cache_name(build)] {
        match left.resolve(at) {
            Ok(there) if there == *digest => {}
            Ok(_) | Err(SeamError::Absent(_)) => continue,
            Err(not) => return Err(not),
        }
        match left.read(digest) {
            Ok(Held::Bytes(bytes)) => {
                made(seams, &name, digest, &bytes)?;
                return Ok(());
            }
            Ok(Held::Manifest(_)) | Err(SeamError::Absent(_)) => {}
            Err(not) => return Err(not),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use timber_seams::{RanCheck, Signature};

    use super::*;

    const BYTES: &[u8] = b"the result's bytes";

    fn line() -> LandedResult {
        LandedResult {
            check: Check::new("web:dist"),
            system: "x86_64-linux".into(),
            digest: Digest::of(BYTES),
        }
    }

    fn ran(check: &str, outcome: Outcome, files: &[&str]) -> RanCheck {
        RanCheck {
            check: Check::new(check),
            build: BuildId::new(format!("{check}'s build")),
            outcome,
            files: files.iter().map(|f| Digest::of(f.as_bytes())).collect(),
        }
    }

    /// A run on `system` of a check that no line names, which made a file,
    /// and then of `checks`.
    fn result(system: &str, checks: Vec<RanCheck>) -> SignedResult {
        let mut all = vec![ran("web:docs", Outcome::Pass, &["docs.tar"])];
        all.extend(checks);
        SignedResult {
            envelope: Envelope::signed(
                "application/vnd.in-toto+json",
                b"a statement".to_vec(),
                Signature {
                    signer: SignerId::new(""),
                    keyid: String::new(),
                    sig: vec![1],
                    material: None,
                },
            ),
            system: system.into(),
            checks: all,
        }
    }

    /// The words that `answer` is refused with, which name the check and the
    /// hash of [`line`].
    fn refused(answer: SeamResult<Said>) -> String {
        let said = match answer {
            Err(not @ SeamError::Refused(_)) => not.to_string(),
            other => panic!("not refused: {other:?}"),
        };
        assert!(said.contains("web:dist"), "{said}");
        assert!(said.contains(line().digest.as_str()), "{said}");
        said
    }

    fn of_line(result: SignedResult) -> SeamResult<Said> {
        said(&line(), BYTES, Ok(result))
    }

    #[test]
    fn a_result_is_taken_with_the_named_checks_files_alone() {
        let dist = ran("web:dist", Outcome::Pass, &["dist.tar", "dist.sig"]);
        let result = result("x86_64-linux", vec![dist.clone()]);
        assert_eq!(
            of_line(result.clone()),
            Ok(Said {
                build: dist.build,
                files: dist.files,
                envelope: result.envelope,
            })
        );
    }

    #[test]
    fn a_result_gives_a_prune_the_files_of_every_check_whatever_its_line_says() {
        let result = result(
            "another-system",
            vec![
                ran("web:lint", Outcome::Fail, &[]),
                ran("web:sign", Outcome::Pass, &["one.sig", "two.sig"]),
            ],
        );
        let files = |names: &[&str]| -> BTreeSet<Digest> {
            names.iter().map(|n| Digest::of(n.as_bytes())).collect()
        };
        assert_eq!(
            gives(&line(), BYTES, Ok(result)),
            Ok(Builds::from([
                (BuildId::new("web:docs's build"), files(&["docs.tar"])),
                (BuildId::new("web:lint's build"), files(&[])),
                (
                    BuildId::new("web:sign's build"),
                    files(&["one.sig", "two.sig"])
                ),
            ]))
        );
    }

    #[test]
    fn other_bytes_under_a_named_hash_refuse_a_prune_naming_both() {
        let answer = gives(&line(), b"other bytes", Ok(result("x86_64-linux", vec![])));
        let Err(not @ SeamError::Refused(_)) = answer else {
            panic!("other bytes were read")
        };
        let said = not.to_string();
        for digest in [line().digest, Digest::of(b"other bytes")] {
            assert!(said.contains(digest.as_str()), "{said}");
        }
    }

    #[test]
    fn other_bytes_than_the_hash_are_refused_naming_what_they_give() {
        let passed = result(
            "x86_64-linux",
            vec![ran("web:dist", Outcome::Pass, &["dist.tar"])],
        );
        let said = refused(said(&line(), b"other bytes", Ok(passed)));
        assert!(said.contains(Digest::of(b"other bytes").as_str()), "{said}");
    }

    #[test]
    fn a_result_of_another_system_is_refused_naming_both() {
        let said = refused(of_line(result(
            "aarch64-linux",
            vec![ran("web:dist", Outcome::Pass, &["dist.tar"])],
        )));
        assert!(
            said.contains("it ran on aarch64-linux, and the landing names x86_64-linux"),
            "{said}"
        );
    }

    #[test]
    fn a_result_with_no_result_of_the_check_is_refused() {
        let said = refused(of_line(result("x86_64-linux", vec![])));
        assert!(said.contains("holds no result of that check"), "{said}");
    }

    #[test]
    fn a_fail_of_the_check_is_refused() {
        let said = refused(of_line(result(
            "x86_64-linux",
            vec![ran("web:dist", Outcome::Fail, &["dist.tar"])],
        )));
        assert!(said.contains("that check failed in it"), "{said}");
    }

    #[test]
    fn a_pass_with_no_file_is_refused() {
        let said = refused(of_line(result(
            "x86_64-linux",
            vec![ran("web:dist", Outcome::Pass, &[])],
        )));
        assert!(said.contains("made no file"), "{said}");
    }

    #[test]
    fn a_result_that_the_landing_cannot_read_is_unreadable_naming_the_check_and_the_hash() {
        let why = SeamError::unreadable(
            &Source::new(Seam::Landing, "test"),
            "a signed result",
            Some("no envelope".into()),
        );
        let Err(SeamError::Unreadable(unread)) = said(&line(), BYTES, Err(why)) else {
            panic!("read")
        };
        assert!(unread.what.contains("web:dist"), "{unread:?}");
        assert!(unread.what.contains(line().digest.as_str()), "{unread:?}");
        assert!(unread.said.unwrap().contains("no envelope"));
    }
}
