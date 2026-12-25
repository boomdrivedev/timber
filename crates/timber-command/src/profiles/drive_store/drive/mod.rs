//! timber's store for each drive: the events of its schema, `stores/timber`
//! of the published schema set the shell pins, as weir's generator writes
//! them in Rust (timbers-records-are-events-of-its-store-for-each-drive,
//! each-stores-events-have-one-schema-and-one-generator,
//! each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).

// The Rust that `weir schema gen "$TIMBER_PUBLISHED_SCHEMAS/stores/timber"
// --rust crates/timber-verify/src/events` writes, which the check of a
// drive's export holds so that it reads each event by the definition the
// store writes it with. command:schema-generated checks it byte for byte.
pub use timber_verify::events;
pub mod alone;
pub mod client;
#[cfg(test)]
mod cloud;
#[cfg(test)]
pub(crate) mod conformance;
pub mod job;
pub mod live;
pub mod open;
pub mod protocol;
pub mod reach;
#[cfg(test)]
pub(crate) mod stand_in;

/// The versions of timber's store that timber writes and the cloud speaks:
/// each version of the published schema set the shell pins, a set the
/// cloud publishes only once production runs it, so timber keeps no list
/// of its own and commits no event the cloud would refuse
/// (each-tool-offers-only-schema-versions-the-cloud-speaks,
/// flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds).
pub const SPOKEN: &[u32] = events::VERSIONS;

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it: none, since a host makes every event of timber's and no event
/// names a member (an-event-that-names-its-maker-is-pushed-by-its-maker).
pub const MAKERS: &[(&str, &str)] = &[];

/// The spoken versions are the generated ones, beside the events.
#[cfg(test)]
mod events_spoken {
    use super::*;

    #[test]
    fn each_version_the_pinned_set_holds_is_spoken_and_no_event_names_its_maker() {
        assert_eq!(SPOKEN, events::VERSIONS);
        assert!(MAKERS.is_empty());
    }
}

/// The check of `command:schema-generated`, the example's own file.
#[cfg(test)]
#[path = "../../../../examples/schema-generated/check.rs"]
mod check;

/// The generated events are what weir's generator writes from the schema,
/// decided by the one check `command:schema-generated` runs in the gate, which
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
        for file in std::fs::read_dir(&generated).unwrap() {
            let file = file.unwrap();
            std::fs::copy(file.path(), copy.path().join(file.file_name())).unwrap();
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
