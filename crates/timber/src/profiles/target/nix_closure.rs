//! A Nix closure's form, read here for every Nix target profile. A
//! machine's build task leaves one file naming its closure's roots, one
//! absolute store path per line, `<store dir>/<32 characters of Nix's
//! base32>-<name>`, as `nix build --print-out-paths` prints them; the
//! component declares it as an output, and the file projection packs it
//! as the output's one file. The store holds that artifact and no store
//! path of the closure: the paths are the Nix binary cache's.
//!
//! A profile reads the verified version's index with [`index`], finds the
//! artifact of an output in it with [`artifact_of`] or [`file_of`], reads
//! its bytes with [`bytes`], each through the profile's own store binding
//! by digest (a-reconciler-verifies-before-every-apply,
//! every-act-resolves-a-name-to-a-digest-first), and reads them into the
//! closure's roots with [`roots`]; each answers what it found wanting, in
//! the asking profile's name. The first three are the target family's
//! [`file_artifact`], called with a closure file's words; the closure's
//! form is this module's. The profiles share this module so that none
//! calls another (each-seam-is-reached-through-one-interface). It is the
//! profile's own code and links no crate of Nix's.

use std::collections::HashMap;
use std::fmt;

use timber_seams::{
    Artifact, IndexMeta, OutputName, SeamError, SeamResult, Source, Store, Verified, Why,
};

#[cfg(test)]
use super::file_artifact::FILE;
use super::file_artifact::{self, Words};

/// Where a Nix store holds its paths unless `NIX_STORE_DIR` names
/// another directory.
pub const STORE_DIR: &str = "/nix/store";

/// The variable naming another store directory than [`STORE_DIR`], as
/// Nix itself reads it.
const STORE_DIR_ENV: &str = "NIX_STORE_DIR";

/// The 32 characters of Nix's base32: the digits and the lowercase
/// letters but `e`, `o`, `u` and `t`.
const BASE32: &str = "0123456789abcdfghijklmnpqrsvwxyz";

/// How many characters of Nix's base32 a store path's hash is.
const HASH_LEN: usize = 32;

/// The most characters a store path's name may hold, as Nix bounds it.
const NAME_MAX: usize = 211;

/// A closure file, as the family module names one in an answer.
const WORDS: Words = Words {
    file: "closure file",
    carries: "closure",
};

/// One root of a closure: an absolute store path, read checked.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StorePath(String);

impl StorePath {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `path` as a store path, unchecked, for a test.
    #[cfg(test)]
    pub(crate) fn unchecked(path: &str) -> StorePath {
        StorePath(path.to_string())
    }
}

impl fmt::Display for StorePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The directory this host's Nix store holds its paths in:
/// `NIX_STORE_DIR` where it names one, else [`STORE_DIR`].
pub fn store_dir() -> String {
    store_dir_of(std::env::var(STORE_DIR_ENV).ok())
}

/// The store directory `given` names, its trailing `/` dropped, or
/// [`STORE_DIR`] where it names none.
fn store_dir_of(given: Option<String>) -> String {
    match given.as_deref().map(|dir| dir.trim_end_matches('/')) {
        Some(dir) if !dir.is_empty() => dir.to_string(),
        _ => STORE_DIR.to_string(),
    }
}

/// The index `version` names, read through `store` by its digest, as
/// the family module reads it
/// (a-reconciler-verifies-before-every-apply,
/// every-act-resolves-a-name-to-a-digest-first).
pub fn index(store: &dyn Store, version: &Verified, source: &Source) -> SeamResult<IndexMeta> {
    file_artifact::index(store, version, source)
}

/// The file projection's artifact of `output` among those `index`
/// names, where it names one.
pub fn file_of<'a>(index: &'a IndexMeta, output: &OutputName) -> Option<&'a Artifact> {
    file_artifact::file_of(index, output)
}

/// The file projection's artifact of `output` among those `index`
/// names, refused naming the output and the version where it names none,
/// so it carries no closure of it.
pub fn artifact_of<'a>(
    index: &'a IndexMeta,
    output: &OutputName,
    source: &Source,
) -> SeamResult<&'a Artifact> {
    file_artifact::artifact_of(index, output, WORDS, source)
}

/// The bytes of the closure file `artifact`, read through `store` by the
/// one layer its manifest names and checked against that layer's digest,
/// as the family module reads a file's
/// (a-reconciler-verifies-before-every-apply,
/// bytes-are-written-only-under-their-own-digest).
pub fn bytes(store: &dyn Store, artifact: &Artifact, source: &Source) -> SeamResult<Vec<u8>> {
    file_artifact::bytes(store, artifact, WORDS, source)
}

/// The roots `bytes`, the bytes of `artifact`, name, in the order its
/// lines give them, each a store path under `store_dir`. The last line
/// may end with a newline. Refused naming the artifact where it holds no
/// line, and naming the artifact and the line where a line is empty,
/// repeats one before it, or is no store path.
pub fn roots(
    artifact: &Artifact,
    bytes: &[u8],
    store_dir: &str,
    source: &Source,
) -> SeamResult<Vec<StorePath>> {
    let file = ClosureFile(artifact);
    let text = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    if bytes.is_empty() {
        return Err(refused(source, format!("{file} holds no line")));
    }
    let mut seen: HashMap<&[u8], usize> = HashMap::new();
    let mut roots = Vec::new();
    for (number, line) in (1..).zip(text.split(|&b| b == b'\n')) {
        let at = |problem: String| {
            refused(
                source,
                format!(
                    "line {number} of {file}, `{}`, {problem}",
                    String::from_utf8_lossy(line)
                ),
            )
        };
        if line.is_empty() {
            return Err(refused(source, format!("line {number} of {file} is empty")));
        }
        if let Some(first) = seen.insert(line, number) {
            return Err(at(format!("repeats line {first}")));
        }
        let path = std::str::from_utf8(line)
            .map_err(|_| at("is no store path: it is not text".into()))
            .and_then(|path| {
                store_path(path, store_dir).map_err(|problem| {
                    at(format!(
                        "is no store path {store_dir}/<hash>-<name>: {problem}"
                    ))
                })
            })?;
        roots.push(path);
    }
    Ok(roots)
}

/// `text` read as a store path under `store_dir`, or what keeps it from
/// being one.
fn store_path(text: &str, store_dir: &str) -> Result<StorePath, String> {
    let base = text
        .strip_prefix(store_dir)
        .and_then(|rest| rest.strip_prefix('/'))
        .ok_or_else(|| format!("it is not in the store directory {store_dir}"))?;
    let (hash, name) = base
        .split_once('-')
        .ok_or_else(|| "no `-` follows its hash".to_string())?;
    let length = hash.chars().count();
    if length != HASH_LEN {
        return Err(format!("its hash is {length} characters, not {HASH_LEN}"));
    }
    if let Some(c) = hash.chars().find(|&c| !BASE32.contains(c)) {
        return Err(format!("its hash holds `{c}`, outside Nix's base32"));
    }
    name_problem(name).map_or_else(|| Ok(StorePath(text.to_string())), Err)
}

/// What keeps `name` from being a store path's name, as Nix reads one:
/// none, more than [`NAME_MAX`] characters, a character but a letter, a
/// digit or one of `+-._?=`, or `.` or `..` alone or before a `-`.
fn name_problem(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some("it names nothing after its hash".into());
    }
    let length = name.chars().count();
    if length > NAME_MAX {
        return Some(format!(
            "its name is {length} characters, more than {NAME_MAX}"
        ));
    }
    if let Some(c) = name
        .chars()
        .find(|&c| !(c.is_ascii_alphanumeric() || "+-._?=".contains(c)))
    {
        return Some(format!("its name holds `{c}`"));
    }
    let dots = name.split('-').next().unwrap_or(name);
    if dots == "." || dots == ".." {
        return Some(format!("its name begins `{dots}`"));
    }
    None
}

/// A closure file's artifact, as a refusal names it.
pub struct ClosureFile<'a>(pub &'a Artifact);

impl fmt::Display for ClosureFile<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        file_artifact::Named(self.0, WORDS).fmt(f)
    }
}

fn refused(source: &Source, said: String) -> SeamError {
    SeamError::refused(source, Why::Said, Some(said))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use proptest::sample::Index;
    use timber_seams::{ArtifactMeta, Digest, Ecosystem, EcosystemName, Seam, Version};

    use super::*;

    const ROOT: &str = "/nix/store/0c7yzjm6jy3dxfyb8zd6x0fv1r6l1sbm-nixos-system-srv-25.05";
    const LEAF: &str = "/nix/store/9kn2wd8q1ycx0l6hzm4fjrb3gv5sap7i-hello-2.12.1";

    /// A hash of Nix's base32, for a line whose hash is not what is wrong.
    const HASH: &str = "0c7yzjm6jy3dxfyb8zd6x0fv1r6l1sbm";

    fn source() -> Source {
        Source::new(Seam::Target, "nix_cache")
    }

    /// The roots `bytes` name, read as the closure file of
    /// `swancloud-srv` at 0.4.0 under `store_dir`.
    fn read(bytes: &[u8], store_dir: &str) -> SeamResult<Vec<StorePath>> {
        let artifact = Artifact {
            digest: Digest::of(bytes),
            meta: ArtifactMeta::new(
                Ecosystem::new(FILE),
                EcosystemName::new("swancloud-srv"),
                Version::new("0.4.0"),
            )
            .unwrap(),
        };
        roots(&artifact, bytes, store_dir, &source())
    }

    /// The words `bytes` are refused in, once they name the closure file.
    fn refused_with(bytes: &[u8], store_dir: &str) -> String {
        match read(bytes, store_dir) {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.source, source());
                assert_eq!(r.why, Why::Said);
                let said = r.said.unwrap();
                let named = format!(
                    "the closure file swancloud-srv@0.4.0 ({})",
                    Digest::of(bytes)
                );
                assert!(said.contains(&named), "{said} names not {named}");
                said
            }
            other => panic!("{:?} answered {other:?}", String::from_utf8_lossy(bytes)),
        }
    }

    fn paths(roots: &[StorePath]) -> Vec<&str> {
        roots.iter().map(StorePath::as_str).collect()
    }

    #[test]
    fn two_lines_are_two_roots_in_their_order() {
        let roots = read(format!("{LEAF}\n{ROOT}\n").as_bytes(), STORE_DIR).unwrap();
        assert_eq!(paths(&roots), [LEAF, ROOT]);
    }

    #[test]
    fn an_empty_file_is_refused_as_holding_no_line() {
        let said = refused_with(b"", STORE_DIR);
        assert!(said.ends_with("holds no line"), "{said}");
    }

    #[test]
    fn the_store_directory_is_nix_store_unless_nix_store_dir_names_another() {
        assert_eq!(store_dir_of(None), STORE_DIR);
        assert_eq!(store_dir_of(Some(String::new())), STORE_DIR);
        assert_eq!(
            store_dir_of(Some("/srv/nix/store/".into())),
            "/srv/nix/store"
        );
    }

    /// A store directory: Nix's own, or another of one to three parts.
    fn store_dir() -> impl Strategy<Value = String> {
        prop_oneof![Just(STORE_DIR.to_string()), "(/[a-z]{1,6}){1,3}"]
    }

    /// A store directory, and store paths under it, each once, in an
    /// order of their own: each 32 characters of Nix's base32, `-`, and
    /// a name Nix takes.
    fn store_paths() -> impl Strategy<Value = (String, Vec<String>)> {
        let base = (
            "[0-9abcdfghijklmnpqrsvwxyz]{32}",
            "[A-Za-z0-9+_?=][A-Za-z0-9+._?=-]{0,40}",
        )
            .prop_map(|(hash, name)| format!("{hash}-{name}"));
        store_dir().prop_flat_map(move |dir| {
            let under = dir.clone();
            let paths = prop::collection::btree_set(base.clone(), 1..5)
                .prop_map(move |bases| {
                    bases
                        .into_iter()
                        .map(|base| format!("{under}/{base}"))
                        .collect::<Vec<_>>()
                })
                .prop_shuffle();
            (Just(dir), paths)
        })
    }

    /// One way a line of a closure file names no root.
    #[derive(Clone, Debug)]
    enum Wrong {
        /// A path under another directory than the store's.
        Outside(String),
        /// A hash of other than 32 characters.
        HashOf(usize),
        /// A hash holding, at a place, a character outside Nix's base32.
        HashHolding(usize, char),
        /// The hash and no `-` after it.
        NoDash,
        /// The hash, its `-`, and no name.
        NoName,
        /// A name holding, at a place, a character Nix refuses.
        NameHolding(usize, char),
        /// A name of more characters than Nix takes.
        LongName(usize),
        /// A name of `.` or `..`, alone or before a `-`.
        Dots(&'static str),
        /// A line that is not text.
        NotText,
        /// An empty line.
        Empty,
        /// A line repeating one before it.
        Repeat(Index),
    }

    fn wrong() -> impl Strategy<Value = Wrong> {
        prop_oneof![
            "(/[a-z]{1,6}){1,3}".prop_map(Wrong::Outside),
            prop_oneof![0usize..32, 33usize..40].prop_map(Wrong::HashOf),
            (
                0usize..32,
                prop::sample::select(vec!['e', 'o', 'u', 't', 'A', '_', '.'])
            )
                .prop_map(|(at, c)| Wrong::HashHolding(at, c)),
            Just(Wrong::NoDash),
            Just(Wrong::NoName),
            (
                0usize..=5,
                prop::sample::select(vec!['/', ' ', '@', '#', '%', '~', ','])
            )
                .prop_map(|(at, c)| Wrong::NameHolding(at, c)),
            (212usize..240).prop_map(Wrong::LongName),
            prop::sample::select(vec![".", "..", ".-x", "..-x"]).prop_map(Wrong::Dots),
            Just(Wrong::NotText),
            Just(Wrong::Empty),
            any::<Index>().prop_map(Wrong::Repeat),
        ]
    }

    /// The line `wrong` makes under `dir` among `lines`, the place it
    /// goes at `place`, and, where it repeats one, that one's place, each
    /// counted from 0.
    fn placed(
        wrong: &Wrong,
        dir: &str,
        lines: &[String],
        place: Index,
    ) -> (Vec<u8>, usize, Option<usize>) {
        let path = |hash: &str, name: &str| format!("{dir}/{hash}-{name}").into_bytes();
        let mut repeats = None;
        let line = match wrong {
            Wrong::Outside(other) if other == dir => format!("{other}x/{HASH}-hello").into_bytes(),
            Wrong::Outside(other) => format!("{other}/{HASH}-hello").into_bytes(),
            Wrong::HashOf(length) => path(&"0".repeat(*length), "hello"),
            Wrong::HashHolding(at, c) => {
                let mut hash: Vec<char> = HASH.chars().collect();
                hash[*at] = *c;
                path(&hash.into_iter().collect::<String>(), "hello")
            }
            Wrong::NoDash => format!("{dir}/{HASH}").into_bytes(),
            Wrong::NoName => path(HASH, ""),
            Wrong::NameHolding(at, c) => {
                let mut name = "hello".to_string();
                name.insert(*at, *c);
                path(HASH, &name)
            }
            Wrong::LongName(length) => path(HASH, &"a".repeat(*length)),
            Wrong::Dots(dots) => path(HASH, dots),
            Wrong::NotText => {
                let mut line = format!("{dir}/").into_bytes();
                line.extend([0xff, b'-', b'x']);
                line
            }
            Wrong::Empty => Vec::new(),
            Wrong::Repeat(which) => {
                let at = which.index(lines.len());
                repeats = Some(at);
                lines[at].clone().into_bytes()
            }
        };
        let after = repeats.map_or(0, |at| at + 1);
        (line, after + place.index(lines.len() + 1 - after), repeats)
    }

    proptest! {
        /// A closure file of store paths, one a line, the last line ending
        /// with a newline or not, reads as its roots in the order its lines
        /// give them, each as written
        /// (a-nix-closure-is-one-artifact-naming-its-roots).
        #[test]
        fn a_file_of_store_paths_reads_as_its_roots_in_their_order(
            (dir, lines) in store_paths(),
            newline in any::<bool>(),
        ) {
            let mut text = lines.join("\n");
            if newline {
                text.push('\n');
            }
            let roots = read(text.as_bytes(), &dir).unwrap();
            prop_assert_eq!(paths(&roots), lines.iter().map(String::as_str).collect::<Vec<_>>());
        }

        /// A line that names no root, among store paths, refuses the
        /// file naming the closure file, the line's place and its text, so
        /// no push runs what the closure does not name
        /// (a-nix-closure-is-one-artifact-naming-its-roots).
        #[test]
        fn a_line_that_names_no_root_is_refused_naming_its_place_and_its_text(
            (dir, lines) in store_paths(),
            wrong in wrong(),
            place in any::<Index>(),
        ) {
            let (line, at, repeats) = placed(&wrong, &dir, &lines, place);
            let mut all: Vec<Vec<u8>> = lines.iter().map(|l| l.clone().into_bytes()).collect();
            all.insert(at, line.clone());
            let mut bytes = all.join(&b'\n');
            bytes.push(b'\n');
            let said = refused_with(&bytes, &dir);
            prop_assert!(
                said.starts_with(&format!("line {} of the closure file", at + 1)),
                "{}", said
            );
            if !line.is_empty() {
                let text = format!("`{}`", String::from_utf8_lossy(&line));
                prop_assert!(said.contains(&text), "{} names not {}", said, text);
            }
            if let Some(first) = repeats {
                prop_assert!(said.ends_with(&format!("repeats line {}", first + 1)), "{}", said);
            }
        }
    }
}
