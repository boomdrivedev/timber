//! How long each part of a file is that a registry takes only in parts, by
//! the registry's own answer to the upload that it opened
//! (timber-sends-a-file-over-64-mib-to-a-registry-in-parts).

use timber_seams::Digest;

use super::client::Answered;

/// The most that timber puts in one part of its own accord, 64 MiB.
const PART: u64 = 64 * 1024 * 1024;

/// The least that a registry's largest part may be for timber to send a file
/// in parts, 1 MiB, so that no registry makes it send one file in thousands
/// of requests.
const LEAST_LARGEST: u64 = 1024 * 1024;

/// How a file goes to a registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Length {
    /// Whole, in one request.
    Whole,
    /// In parts, each but the last of this many bytes.
    Parts(usize),
    /// Not at all: the file exceeds the largest part that the registry
    /// names, this many bytes, which is under [`LEAST_LARGEST`].
    TooSmall(u64),
}

/// How a file of `file` bytes goes, by what the registry answered as it
/// `opened` the upload.
pub(super) fn length(file: usize, opened: &Answered) -> Length {
    let file = u64::try_from(file).unwrap_or(u64::MAX);
    by(file, opened.largest_part(), opened.least_part())
}

/// How a file of `file` bytes goes, where the registry names the `largest`
/// part that it takes and the `least`: whole where it names no largest part,
/// or one that holds the file. A registry whose least part is over [`PART`]
/// is sent parts of that length, since it takes none shorter, and none is
/// ever over the largest.
fn by(file: u64, largest: Option<u64>, least: Option<u64>) -> Length {
    match largest.filter(|largest| file > *largest) {
        None => Length::Whole,
        Some(largest) if largest < LEAST_LARGEST => Length::TooSmall(largest),
        Some(largest) => {
            let part = PART.max(least.unwrap_or(0)).min(largest);
            // A part is shorter than its file, whose length was a `usize`.
            Length::Parts(usize::try_from(part).unwrap_or(usize::MAX))
        }
    }
}

/// The words that refuse the file `digest` of `file` bytes, which exceeds the
/// `largest` part that the registry names, one under [`LEAST_LARGEST`].
pub(super) fn refusal(largest: u64, digest: &Digest, file: usize) -> String {
    format!(
        "the registry takes no more than {largest} bytes of a file in one request, the file \
         {digest} holds {file} bytes, and timber sends no file in parts of less than \
         {LEAST_LARGEST} bytes"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1024 * 1024;

    /// Parts of `part` bytes.
    fn parts(part: u64) -> Length {
        Length::Parts(usize::try_from(part).unwrap())
    }

    #[test]
    fn a_file_goes_in_parts_only_where_the_registry_names_a_part_that_it_exceeds() {
        for (file, largest, least, each) in [
            // No bound named: one request, whatever the size.
            (0, None, None, Length::Whole),
            (PART + 1, None, None, Length::Whole),
            (u64::MAX, None, Some(5 * MIB), Length::Whole),
            // A bound that holds the file.
            (0, Some(MIB), None, Length::Whole),
            (MIB, Some(MIB), None, Length::Whole),
            (PART + 1, Some(PART + 1), Some(5 * MIB), Length::Whole),
            // A bound below the file's size.
            (MIB + 1, Some(MIB), None, parts(MIB)),
            (PART + 1, Some(PART), None, parts(PART)),
            // A bound under the least that timber takes, and at it.
            (1, Some(1), None, Length::Whole),
            (2, Some(1), None, Length::TooSmall(1)),
            (MIB - 1, Some(MIB - 1), None, Length::Whole),
            (MIB, Some(MIB - 1), None, Length::TooSmall(MIB - 1)),
            (
                PART + 1,
                Some(MIB - 1),
                Some(MIB),
                Length::TooSmall(MIB - 1),
            ),
            (MIB, Some(MIB), Some(1), Length::Whole),
            (2 * MIB, Some(MIB), Some(1), parts(MIB)),
            // A bound over timber's own part.
            (600 * MIB, Some(500 * MIB), None, parts(PART)),
            (600 * MIB, Some(500 * MIB), Some(5 * MIB), parts(PART)),
            // A least part over timber's own, and one over the largest.
            (
                600 * MIB,
                Some(500 * MIB),
                Some(100 * MIB),
                parts(100 * MIB),
            ),
            (6 * MIB, Some(4 * MIB), Some(5 * MIB), parts(4 * MIB)),
        ] {
            let of = format!("{file}, {largest:?}, {least:?}");
            assert_eq!(by(file, largest, least), each, "{of}");
        }
    }

    #[test]
    fn a_largest_part_under_1_mib_is_refused_for_a_file_that_exceeds_it_alone() {
        for largest in [1, 4096, MIB - 1] {
            for least in [None, Some(5 * MIB)] {
                assert_eq!(
                    by(largest, Some(largest), least),
                    Length::Whole,
                    "{largest}"
                );
                let over = by(largest + 1, Some(largest), least);
                assert_eq!(over, Length::TooSmall(largest), "{largest}");
                let file = usize::try_from(largest + 1).unwrap();
                let said = refusal(largest, &Digest::of(b"a file"), file);
                assert!(said.contains(&format!("than {largest} bytes")), "{said}");
                assert!(said.contains(&format!("holds {}", largest + 1)), "{said}");
            }
        }
    }
}
