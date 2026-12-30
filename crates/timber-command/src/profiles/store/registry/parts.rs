//! How long each part of a file is that a registry takes only in parts, by
//! the registry's own answer to the upload that it opened
//! (timber-sends-a-file-over-64-mib-to-a-registry-in-parts).

use super::client::Answered;

/// The most that timber puts in one part of its own accord, 64 MiB.
const PART: u64 = 64 * 1024 * 1024;

/// The smallest largest part that timber sends a file in, 1 MiB: under it, a
/// file is so many requests that its upload doesn't end in a time that a
/// person waits.
const SMALLEST: u64 = 1024 * 1024;

/// How long each part but the last is of a file of `file` bytes, by what the
/// registry answered as it `opened` the upload; none where the file goes in
/// one request, and the words why it goes in none where [`part`] refuses it.
pub(super) fn length(file: usize, opened: &Answered) -> Result<Option<usize>, String> {
    let (largest, least) = (opened.largest_part(), opened.least_part());
    let Ok(file) = u64::try_from(file) else {
        return Ok(None);
    };
    Ok(part(file, largest, least)?.and_then(|part| usize::try_from(part).ok()))
}

/// How long each part but the last is of a file of `file` bytes, where the
/// registry names the `largest` part that it takes and the `least`; none
/// where it names no largest part, or one that holds the file. A registry
/// whose least part is over [`PART`] is sent parts of that length, since it
/// takes none shorter, and none is ever over the largest. A largest part under
/// [`SMALLEST`] that the file exceeds is refused, in the words given.
fn part(file: u64, largest: Option<u64>, least: Option<u64>) -> Result<Option<u64>, String> {
    let Some(largest) = largest.filter(|largest| file > *largest) else {
        return Ok(None);
    };
    if largest < SMALLEST {
        return Err(format!(
            "the registry takes no more than {largest} bytes of a file in one request, the file holds {file}, and timber sends no file in parts of less than {SMALLEST} bytes"
        ));
    }
    Ok(Some(PART.max(least.unwrap_or(0)).min(largest)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1024 * 1024;

    #[test]
    fn a_file_goes_in_parts_only_where_the_registry_names_a_part_that_it_exceeds() {
        for (file, largest, least, each) in [
            // No bound named: one request, whatever the size.
            (0, None, None, None),
            (PART + 1, None, None, None),
            (u64::MAX, None, Some(5 * MIB), None),
            // A bound that holds the file.
            (0, Some(MIB), None, None),
            (MIB, Some(MIB), None, None),
            (PART + 1, Some(PART + 1), Some(5 * MIB), None),
            // A bound below the file's size.
            (MIB + 1, Some(MIB), None, Some(MIB)),
            (PART + 1, Some(PART), None, Some(PART)),
            // A bound over timber's own part.
            (600 * MIB, Some(500 * MIB), None, Some(PART)),
            (600 * MIB, Some(500 * MIB), Some(5 * MIB), Some(PART)),
            // A least part over timber's own, and one over the largest.
            (600 * MIB, Some(500 * MIB), Some(100 * MIB), Some(100 * MIB)),
            (6 * MIB, Some(4 * MIB), Some(5 * MIB), Some(4 * MIB)),
        ] {
            let of = format!("{file}, {largest:?}, {least:?}");
            assert_eq!(part(file, largest, least), Ok(each), "{of}");
        }
    }

    #[test]
    fn a_largest_part_under_1_mib_is_refused_for_a_file_that_exceeds_it_alone() {
        for largest in [1, 4096, MIB - 1] {
            for least in [None, Some(5 * MIB)] {
                assert_eq!(part(largest, Some(largest), least), Ok(None), "{largest}");
                let said = part(largest + 1, Some(largest), least).unwrap_err();
                assert!(said.contains(&format!("than {largest} bytes")), "{said}");
                assert!(said.contains(&format!("holds {}", largest + 1)), "{said}");
            }
        }
    }
}
