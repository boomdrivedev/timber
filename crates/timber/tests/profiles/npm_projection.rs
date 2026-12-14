//! The npm projection's contract: the conformance suite's projection
//! group over the npm projection, every scenario but the pack ones, with
//! no npm on the projection's `PATH`; the pack ones are the binary tier's
//! (`tests/end_to_end/npm_projection.rs`). The group renders at a place
//! relative to the working directory, so the test runs from a directory
//! of its own, and no other test of this program reads a relative path.

use tempfile::TempDir;
use timber::profiles::projection::npm::ECOSYSTEM;
use timber_conformance::seams::projection::{self, ProjectionRig};
use timber_conformance::{run, Scenario};

use crate::npm::{left, NpmRig, PACK};

#[test]
fn the_projection_group_over_npm_but_its_pack() {
    let place = TempDir::new().unwrap();
    std::env::set_current_dir(place.path()).unwrap();
    let marks = TempDir::new().unwrap();
    let scenarios: Vec<Scenario<dyn ProjectionRig>> = projection::scenarios()
        .into_iter()
        .filter(|s| !PACK.contains(&s.name))
        .collect();
    let ran = scenarios.len();
    let report = run(projection::GROUP, &scenarios, &|| {
        Box::new(NpmRig::new(marks.path(), false))
    });
    assert_eq!((report.profile.as_str(), report.ran), (ECOSYSTEM, ran));
    report.assert();
    let inapplicable: Vec<(&str, &str)> = report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.why.as_str()))
        .collect();
    assert_eq!(
        inapplicable,
        [
            (
                "a cache entry packed with no version",
                "the projection packs no cache entries"
            ),
            (
                "a layout of the build identities given",
                "the projection packs no cache entries"
            ),
            ("no manifest, none", "the ecosystem has a manifest"),
            (
                "a version the upstream holds, fetched",
                "the projection fetches from no upstream",
            ),
            (
                "a version the upstream lacks, absent",
                "the projection fetches from no upstream",
            ),
            (
                "an upstream that answers an error, unreadable",
                "the projection fetches from no upstream",
            ),
        ],
        "{report}"
    );
    assert_eq!(left(marks.path()), Vec::<String>::new());
}
