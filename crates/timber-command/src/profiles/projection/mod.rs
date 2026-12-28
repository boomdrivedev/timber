//! The projection seam's profiles, each by the ecosystem it packs in,
//! the binding of every one built, and what they share: an output's one
//! file, read with the operating system's words. The policy file's
//! `[projections]` picks among them for an output; the moon cache packs
//! no artifact, so a publish naming it for one is answered absent
//! (only-a-publish-makes-an-artifact-of-a-cache-entry).

pub mod cargo;
pub mod file;
pub mod image;
pub mod moon_cache;
pub mod npm;
mod upstream;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use timber_core::origin;
use timber_seams::{
    ArtifactMeta, Ecosystem, EcosystemName, Output, Projection, SeamError, SeamResult, Source,
    Store, Version, Why,
};

use cargo::CargoProjection;
use file::FileProjection;
use image::ImageProjection;
use moon_cache::MoonCache;
use npm::NpmProjection;

/// Every projection built, by the ecosystem it packs in
/// (the-host-binds-its-seams-in-one-file): the moon cache of the checkout
/// at `checkout`, reading cache entries through `store`; Cargo's, reading
/// crates through `crates`, and npm's, reading tarballs through
/// `packages`, each a store of its own, since a store is not shared,
/// npm's family the scopes the checkout sends to the host's serving
/// process.
pub fn bound(
    store: Box<dyn Store>,
    crates: Box<dyn Store>,
    packages: Box<dyn Store>,
    checkout: &Path,
) -> BTreeMap<Ecosystem, Box<dyn Projection>> {
    BTreeMap::from([
        (
            Ecosystem::new(cargo::ECOSYSTEM),
            Box::new(CargoProjection::new(checkout, crates)) as Box<dyn Projection>,
        ),
        (Ecosystem::new(file::ECOSYSTEM), Box::new(FileProjection)),
        (Ecosystem::new(image::ECOSYSTEM), Box::new(ImageProjection)),
        (
            Ecosystem::new(moon_cache::ECOSYSTEM),
            Box::new(MoonCache::new(checkout, store)),
        ),
        (
            Ecosystem::new(npm::ECOSYSTEM),
            Box::new(NpmProjection::new(checkout, packages, origin())),
        ),
    ])
}

/// The one file `output` left; refused naming the output and every file
/// it left where it left none or several, since `projection` packs one.
fn one_file<'a>(output: &'a Output, source: &Source, projection: &str) -> SeamResult<&'a str> {
    match output.files.as_slice() {
        [one] => Ok(one),
        files => {
            let left = match files {
                [] => "no file".to_string(),
                several => format!("{} files, {}", several.len(), several.join(", ")),
            };
            Err(SeamError::refused(
                source,
                Why::Said,
                Some(format!(
                    "the output {} left {left}, and the {projection} projection packs one",
                    output.name
                )),
            ))
        }
    }
}

/// The bytes at `path`, or unreadable naming it with the operating
/// system's words (absent-refused-and-unreadable-are-three-answers).
fn read(path: &str, source: &Source) -> SeamResult<Vec<u8>> {
    fs::read(path).map_err(|e| SeamError::unreadable(source, path, Some(e.to_string())))
}

/// The metadata of `output` packed in `ecosystem` at `version`: the
/// output's name, which the authors declare, and not its file's, which
/// the build chose.
fn meta(
    ecosystem: &str,
    output: &Output,
    version: &Version,
    source: &Source,
) -> SeamResult<ArtifactMeta> {
    ArtifactMeta::new(
        Ecosystem::new(ecosystem),
        EcosystemName::new(output.name.as_str()),
        version.clone(),
    )
    .map_err(|bad| SeamError::refused(source, Why::Said, Some(bad.to_string())))
}

/// What a projection that renders nothing yet answers for `operation`.
fn not_built(operation: &str, projection: &str, source: &Source) -> SeamError {
    SeamError::absent(
        source,
        format!("{operation} of the {projection} projection"),
    )
}
