//! Spec npm-projection, the projection's contract: the conformance
//! suite's projection group's pack scenarios over the npm projection,
//! with the npm the tree pins, under the scratch home, over a package
//! whose `prepack` and `prepare` scripts would each leave a mark; the
//! group's other scenarios are the seam program's
//! (`tests/profiles/npm_projection.rs`).

use std::fs;

use tempfile::TempDir;
use timber::profiles::projection::npm::ECOSYSTEM;
use timber_conformance::seams::projection::{self, ProjectionRig};
use timber_conformance::{run, Scenario};

use crate::npm::{left, unpacked, NpmRig, PACK};
use crate::scratch;

#[test]
fn the_projection_groups_pack_over_npm() {
    scratch::home();
    let marks = TempDir::new().unwrap();
    let scenarios: Vec<Scenario<dyn ProjectionRig>> = projection::scenarios()
        .into_iter()
        .filter(|s| PACK.contains(&s.name))
        .collect();
    let report = run(projection::GROUP, &scenarios, &|| {
        Box::new(NpmRig::new(marks.path(), true))
    });
    assert_eq!(
        (report.profile.as_str(), report.ran),
        (ECOSYSTEM, PACK.len())
    );
    report.assert();
    assert!(report.not_applicable.is_empty(), "{report}");
    assert_eq!(
        left(marks.path()),
        Vec::<String>::new(),
        "a script of the package ran"
    );
}

#[test]
fn a_package_is_packed_at_its_version_by_npm_running_no_script_and_editing_nothing() {
    use timber_fakes::Alone;
    use timber_seams::BuildId;
    scratch::home();
    let marks = TempDir::new().unwrap();
    let rig = NpmRig::new(marks.path(), true);
    let output = rig.output();
    let before = fs::read(&output.files[0]).unwrap();
    let packed = rig
        .projection()
        .pack(
            &output,
            &BuildId::new("b7e1"),
            Some(&Alone::new(&output, "1.4.0").at()),
        )
        .unwrap();
    let meta = packed.meta.expect("a pack at a version names its metadata");
    assert_eq!(
        (
            meta.ecosystem().as_str(),
            meta.name().as_str(),
            meta.version().as_str()
        ),
        ("npm", "@family/widget", "1.4.0")
    );
    assert!(!packed.same_again, "npm promises no same bytes");
    let (paths, manifest) = unpacked(&packed.bytes);
    assert_eq!(paths, ["package/index.js", "package/package.json"]);
    assert_eq!(manifest["name"], "@family/widget");
    assert_eq!(manifest["version"], "1.4.0");
    assert_eq!(
        fs::read(&output.files[0]).unwrap(),
        before,
        "the build's package.json was edited"
    );
    assert_eq!(
        left(marks.path()),
        Vec::<String>::new(),
        "a script of the package ran"
    );
}
