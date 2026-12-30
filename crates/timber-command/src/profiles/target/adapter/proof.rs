//! A version's proof as a program reads it: one JSON file in a folder of its
//! own, apart from the version's files, that [`PROOF`] names. It holds what
//! was signed for the version and never whom to trust, so nothing here
//! judges it (an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version).

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use timber_seams::{canonical, Proof, SeamError, SeamResult, Source, Verified};

/// The variable that names the file.
pub(crate) const PROOF: &str = "TIMBER_PROOF";

/// A proof written, its folder removed when it is dropped.
pub(crate) struct Written {
    _folder: TempDir,
    file: PathBuf,
}

impl Written {
    /// `proof`, `version`'s, in `proof.json` of a folder of its own;
    /// unreadable naming the proof, as `source`, where the host cannot
    /// write it.
    pub fn of(proof: &Proof, version: &Verified, source: &Source) -> SeamResult<Written> {
        let unwritten = |e: std::io::Error| unread(version, source, e.to_string());
        let folder = tempfile::Builder::new()
            .prefix("timber-proof-")
            .tempdir()
            .map_err(unwritten)?;
        let file = folder.path().join("proof.json");
        fs::write(&file, canonical(proof)).map_err(unwritten)?;
        Ok(Written {
            _folder: folder,
            file,
        })
    }

    /// The proof that `version` carries, written; unreadable naming it, with
    /// the words of the answer in its place, where it was not read, and
    /// where the version carries none.
    pub fn carried(version: &Verified, source: &Source) -> SeamResult<Written> {
        match version.proof() {
            Some(Ok(proof)) => Written::of(proof, version, source),
            Some(Err(not)) => Err(unread(version, source, not.to_string())),
            None => Err(unread(version, source, NONE.into())),
        }
    }

    /// The file, by its absolute path.
    pub fn file(&self) -> &Path {
        &self.file
    }
}

/// The proof that `version` carries with every move of its channel in place
/// of its own, for a reader who may have taken any earlier version; unreadable
/// naming it where it was not read, and where the version carries no move.
pub(crate) fn with_every_move(version: &Verified, source: &Source) -> SeamResult<Proof> {
    let proof = match version.proof() {
        Some(Ok(proof)) => proof.clone(),
        Some(Err(not)) => return Err(unread(version, source, not.to_string())),
        None => return Err(unread(version, source, NONE.into())),
    };
    if version.moves().is_empty() {
        let said = "the version was handed over with no move of its channel";
        return Err(unread(version, source, said.into()));
    }
    let moves = version.moves().to_vec();
    Ok(Proof::new(
        proof.indexes,
        proof.manifests,
        proof.claims,
        moves,
    ))
}

/// Why a version that carries no proof has none to write.
const NONE: &str = "the version was handed over with none";

fn unread(version: &Verified, source: &Source, said: String) -> SeamError {
    let what = format!("the proof of version {}", version.version());
    SeamError::unreadable(source, what, Some(said))
}

/// `version` with a proof of no record, as a stand-in for the one that the
/// core gathers.
#[cfg(test)]
pub(crate) fn proven(version: Verified) -> Verified {
    let proof = Proof::new(Default::default(), Default::default(), vec![], vec![]);
    version.with_proof(Ok(proof))
}
