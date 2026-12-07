//! timber's store for each drive: the events of its schema, `schema/` of
//! the repository, as weir's generator writes them in Rust
//! (timbers-records-are-events-of-its-store-for-each-drive,
//! each-stores-events-have-one-schema-and-one-generator).

// The Rust that `weir schema gen schema --rust
// crates/timber/src/profiles/ledger/drive/events` writes. cli:schema-generated
// checks it byte for byte, so neither rustfmt nor a person edits it.
#[rustfmt::skip]
pub mod events;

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
