//! The statement's clauses on what must hold of timber and on the
//! contracts across its seams, by section, in the order the statement
//! gives them. This list changes only in the commit that adopts a change
//! of the statement.

/// The statement's revision the clauses were read at.
pub const READ_AT: &str = "boomdrivedev/blueprints fecf4d9";

/// Each of those sections, and its clauses.
pub const PARTS: &[(&str, &[u16])] = &[
    ("A.1 Artifacts and digests", &[1, 2, 3, 4, 138, 5, 6]),
    (
        "A.2 Claims and attestations",
        &[7, 8, 9, 116, 10, 11, 12, 13, 141, 142, 143],
    ),
    (
        "A.3 Publishing a landing",
        &[14, 15, 16, 111, 17, 18, 19, 20, 144],
    ),
    ("A.4 Versions", &[21, 22, 23, 24, 110, 123, 124, 134]),
    (
        "A.5 Acceptance",
        &[25, 94, 117, 95, 26, 27, 96, 108, 28, 29, 107, 30, 112],
    ),
    (
        "A.6 Channels and promotion",
        &[
            31, 125, 32, 33, 34, 35, 105, 109, 36, 37, 127, 128, 38, 39, 101, 106, 102, 103, 104,
        ],
    ),
    ("A.7 Environments", &[40, 41, 97, 42, 43, 119, 98, 44, 45]), // The statement's own heading. boom: allow environment
    (
        "A.8 Consumers",
        &[46, 47, 113, 99, 48, 49, 114, 50, 115, 51],
    ),
    ("A.9 The cache", &[52, 100, 53, 54, 145, 55, 135, 133]),
    ("A.10 Askers and surfaces", &[56, 57, 58, 59, 60, 132, 129]),
    ("A.11 What timber keeps", &[61, 62, 63, 64, 65]),
    ("B.1 The store", &[66, 67, 68, 69, 70, 71, 72, 73]),
    ("B.2 The build", &[74, 75, 76, 139]),
    ("B.3 The landing", &[77, 78]),
    ("B.4 The signer", &[79, 80, 81]),
    ("B.5 The policy", &[82, 83, 131, 136]),
    ("B.6 A projection", &[84, 85, 86, 87, 137, 140]),
    ("B.7 A target", &[88, 89, 90, 91, 126]),
    ("B.8 The ledger", &[120, 121, 122]),
    ("B.9 Binding the contracts", &[92, 118, 130, 93]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_hold_every_clause_from_1_to_145_once_in_20_sections() {
        assert_eq!(PARTS.len(), 20);
        let mut clauses: Vec<u16> = PARTS.iter().flat_map(|(_, c)| c.iter().copied()).collect();
        assert_eq!(clauses.len(), 145);
        clauses.sort_unstable();
        assert_eq!(clauses, (1..=145).collect::<Vec<u16>>());
        assert_eq!(READ_AT, "boomdrivedev/blueprints fecf4d9");
        let sections: Vec<&str> = PARTS
            .iter()
            .map(|(s, _)| s.split(' ').next().unwrap())
            .collect();
        let named: Vec<String> = (1..=11)
            .map(|n| format!("A.{n}"))
            .chain((1..=9).map(|n| format!("B.{n}")))
            .collect();
        assert_eq!(sections, named);
        assert!(READ_AT.starts_with("boomdrivedev/blueprints "));
    }

    fn section(of: u16) -> &'static str {
        PARTS
            .iter()
            .find(|(_, c)| c.contains(&of))
            .map(|(s, _)| s.split(' ').next().unwrap())
            .unwrap()
    }

    #[test]
    fn the_clauses_past_132_sit_where_the_statement_places_them() {
        for (clause, at) in [
            (133, "A.9"),
            (134, "A.4"),
            (135, "A.9"),
            (136, "B.5"),
            (137, "B.6"),
            (138, "A.1"),
            (139, "B.2"),
            (140, "B.6"),
            (141, "A.2"),
            (142, "A.2"),
            (143, "A.2"),
            (144, "A.3"),
            (145, "A.9"),
        ] {
            assert_eq!(section(clause), at, "clause {clause}");
        }
    }

    #[test]
    fn the_clauses_past_140_follow_13_in_a_2() {
        let (_, claims) = PARTS
            .iter()
            .find(|(s, _)| s.starts_with("A.2 "))
            .expect("A.2");
        assert!(
            claims.ends_with(&[13, 141, 142, 143]),
            "A.2 holds {claims:?}"
        );
    }

    #[test]
    fn the_clause_past_143_follows_20_in_a_3() {
        let (_, publishing) = PARTS
            .iter()
            .find(|(s, _)| s.starts_with("A.3 "))
            .expect("A.3");
        assert!(publishing.ends_with(&[20, 144]), "A.3 holds {publishing:?}");
    }

    #[test]
    fn the_clause_past_144_follows_54_in_a_9() {
        let (_, cache) = PARTS
            .iter()
            .find(|(s, _)| s.starts_with("A.9 "))
            .expect("A.9");
        let at = cache.iter().position(|c| *c == 54).expect("54 in A.9");
        assert_eq!(cache.get(at + 1), Some(&145), "A.9 holds {cache:?}");
    }
}
