//! satisfying
//! (the-core-closes-a-layout-through-the-projection-and-the-store):
//! which versions satisfy a range, and which of them is newest, by
//! Cargo's own rules: the range read by the `semver` crate's
//! `VersionReq`, which Cargo parses requirements with, so a bare `1`
//! reads as `^1` and a prerelease is left out unless a comparator names
//! one of the same version, and versions ordered by `semver`'s order,
//! Cargo's own.

use timber_seams::{Range, SeamError, SeamResult, Version, Why};

use super::CargoProjection;

/// Those of `versions` that satisfy `range`, newest first; a version
/// that is no version Cargo reads satisfying none. Refused naming the
/// range with the parser's words where Cargo reads no requirement in it.
pub(super) fn satisfying(range: &Range, versions: &[Version]) -> SeamResult<Vec<Version>> {
    let req = semver::VersionReq::parse(range.as_str()).map_err(|e| {
        SeamError::refused(
            &CargoProjection::source(),
            Why::Said,
            Some(format!(
                "the range {range} is no requirement Cargo reads: {e}"
            )),
        )
    })?;
    let mut kept: Vec<(semver::Version, &Version)> = versions
        .iter()
        .filter_map(|v| semver::Version::parse(v.as_str()).ok().map(|p| (p, v)))
        .filter(|(parsed, _)| req.matches(parsed))
        .collect();
    kept.sort_by(|(a, _), (b, _)| b.cmp(a));
    Ok(kept.into_iter().map(|(_, v)| v.clone()).collect())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn versions(texts: &[&str]) -> Vec<Version> {
        texts.iter().map(|v| Version::new(*v)).collect()
    }

    // Requirement: Whether a version satisfies a range, by Cargo's rules

    #[test]
    fn the_versions_a_range_admits_are_cargos_newest_first() {
        assert_eq!(
            satisfying(
                &Range::new("1"),
                &versions(&["1.2.0", "2.0.0", "1.5.0-rc.1", "1.4.0", "latest"])
            ),
            Ok(versions(&["1.4.0", "1.2.0"]))
        );
    }

    proptest! {
        /// A caret range, or a bare version Cargo reads as one, admits
        /// exactly the versions at or above it of its major, of its minor
        /// too under 1, and itself alone under 0.1, and no prerelease,
        /// newest first by their numbers,
        /// never by their spelling, and nothing that is no version
        /// (the-core-closes-a-layout-through-the-projection-and-the-store).
        #[test]
        fn a_caret_range_admits_exactly_its_versions_newest_first(
            at in (0u64..3, 0u64..12, 0u64..12),
            caret in any::<bool>(),
            listed in prop::collection::btree_set(
                ((0u64..3, 0u64..12, 0u64..12), prop::option::of("rc\\.[0-9]")),
                0..12,
            )
            .prop_map(Vec::from_iter)
            .prop_shuffle(),
        ) {
            let (major, minor, patch) = at;
            let range = Range::new(format!(
                "{}{major}.{minor}.{patch}",
                if caret { "^" } else { "" }
            ));
            let spelled = |(major, minor, patch): (u64, u64, u64), pre: &Option<String>| {
                let mut text = format!("{major}.{minor}.{patch}");
                if let Some(pre) = pre {
                    text.push('-');
                    text.push_str(pre);
                }
                Version::new(text)
            };
            let mut given: Vec<Version> = listed.iter().map(|(v, pre)| spelled(*v, pre)).collect();
            given.push(Version::new("latest"));
            let mut admitted: Vec<(u64, u64, u64)> = listed
                .iter()
                .filter(|(_, pre)| pre.is_none())
                .map(|(v, _)| *v)
                .filter(|v| {
                    let compatible = match (major, minor) {
                        (0, 0) => *v == at,
                        (0, _) => v.0 == 0 && v.1 == minor,
                        _ => v.0 == major,
                    };
                    compatible && *v >= at
                })
                .collect();
            admitted.sort_by(|a, b| b.cmp(a));
            let admitted: Vec<Version> = admitted.into_iter().map(|v| spelled(v, &None)).collect();
            prop_assert_eq!(satisfying(&range, &given), Ok(admitted));
        }
    }

    #[test]
    fn a_range_cargo_cannot_read_is_refused_naming_it_with_the_parsers_words() {
        let words = semver::VersionReq::parse("not-a-range")
            .unwrap_err()
            .to_string();
        match satisfying(&Range::new("not-a-range"), &versions(&["1.0.0"])) {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.source, CargoProjection::source());
                assert_eq!(
                    r.said,
                    Some(format!(
                        "the range not-a-range is no requirement Cargo reads: {words}"
                    ))
                );
            }
            other => panic!("answered {other:?}"),
        }
    }
}
