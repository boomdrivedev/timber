//! timber's store for each drive: the events of its schema, `schema/` of
//! the repository, as weir's generator writes them in Rust
//! (timbers-records-are-events-of-its-store-for-each-drive,
//! each-stores-events-have-one-schema-and-one-generator).

// The Rust that `weir schema gen schema --rust
// crates/timber/src/profiles/drive_store/drive/events` writes. cli:schema-generated
// checks it byte for byte, so neither rustfmt nor a person edits it.
#[rustfmt::skip]
pub mod events;
pub mod alone;
pub mod client;
#[cfg(test)]
mod conformance;
pub mod job;
pub mod live;
pub mod open;
pub mod protocol;

/// The versions of timber's store that the cloud speaks, each one of
/// [`events::VERSIONS`], listed apart from the versions the schema holds:
/// a version the tree holds is listed here only once the cloud's pin of the
/// store marks it, so timber commits no event the cloud would refuse
/// (a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it,
/// flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds).
pub const SPOKEN: &[u32] = &[1];

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it: none, since a host makes every event of timber's and no event
/// names a member (an-event-that-names-its-maker-is-pushed-by-its-maker).
pub const MAKERS: &[(&str, &str)] = &[];

/// The spoken versions held to the generated ones, beside the events.
#[cfg(test)]
mod events_spoken {
    use super::*;

    #[test]
    fn each_spoken_version_is_one_the_schema_holds() {
        assert_eq!(SPOKEN, [1]);
        for spoken in SPOKEN {
            assert!(
                events::VERSIONS.contains(spoken),
                "version {spoken} is spoken but the schema holds {:?}",
                events::VERSIONS
            );
        }
        assert!(MAKERS.is_empty());
    }
}

/// The check of `cli:schema-generated`, the example's own file.
#[cfg(test)]
#[path = "../../../../examples/schema-generated/check.rs"]
mod check;

/// The generated events are what weir's generator writes from the schema,
/// decided by the one check `cli:schema-generated` runs in the gate, which
/// this test takes from the example's own file
/// (each-stores-events-have-one-schema-and-one-generator).
#[cfg(test)]
mod events_generated {
    use std::path::Path;

    use super::check;

    fn differences(rust: &Path) -> Vec<String> {
        check::differences(&check::schema(), rust).unwrap_or_else(|why| panic!("{why}"))
    }

    #[test]
    fn the_generated_events_are_what_weir_writes() {
        let generated = check::generated();
        assert_eq!(differences(&generated), Vec::<String>::new());

        // A copy with one byte of the version's file changed is named, by
        // that file alone.
        let copy = tempfile::TempDir::new().unwrap();
        for name in ["mod.rs", "v1.rs"] {
            std::fs::copy(generated.join(name), copy.path().join(name)).unwrap();
        }
        let mut bytes = std::fs::read(copy.path().join("v1.rs")).unwrap();
        let last = bytes.len() - 1;
        bytes[last] = if bytes[last] == b'\n' { b' ' } else { b'\n' };
        std::fs::write(copy.path().join("v1.rs"), bytes).unwrap();
        let named = differences(copy.path());
        assert_eq!(named.len(), 1, "{named:?}");
        assert!(
            named[0].contains("v1.rs") && named[0].contains("differs"),
            "{named:?}"
        );
    }
}
