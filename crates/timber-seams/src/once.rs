//! JSON in which each object gives each of its members once. Readers do not
//! agree on which of two such members holds, so what one of them checks another
//! would read otherwise: a text that gives one twice is refused by its name.

use std::fmt;

use serde::de::{Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Number, Value};

/// The member by which serde_json hands a number over as an object of one
/// member, its text, where the build has its feature `arbitrary_precision`,
/// which any crate of the build can turn on: a number with a point or an
/// exponent, and a whole one that 64 bits do not hold.
const NUMBER: &str = "$serde_json::private::Number";

/// The name of a member as it is read. A file's own is read through a newtype,
/// which serde_json never does with [`NUMBER`] where it is a number's, so a
/// file that has a member of that name gives an object as any other.
enum Name {
    OfAFile(String),
    OfANumber,
}

impl<'de> Deserialize<'de> for Name {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Name, D::Error> {
        struct Told;

        impl<'de> Visitor<'de> for Told {
            type Value = Name;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a member's name")
            }

            fn visit_newtype_struct<D: Deserializer<'de>>(self, of: D) -> Result<Name, D::Error> {
                String::deserialize(of).map(Name::OfAFile)
            }

            fn visit_str<E>(self, held: &str) -> Result<Name, E> {
                Ok(match held {
                    NUMBER => Name::OfANumber,
                    held => Name::OfAFile(held.into()),
                })
            }
        }

        from.deserialize_newtype_struct("Name", Told)
    }
}

/// The number that `text` is, refused where no 64-bit float holds it, as
/// serde_json refuses it without that feature, so each build reads one alike.
fn of_text<E: Error>(text: &str) -> Result<Once, E> {
    let held = text.parse::<f64>().is_ok_and(f64::is_finite);
    let read = held.then(|| text.parse::<Number>().ok()).flatten();
    read.map(|read| Once(read.into()))
        .ok_or_else(|| E::custom("number out of range"))
}

/// Any JSON, read whole; an error that names the member where one object
/// gives one twice, at any depth.
#[derive(Clone, Debug, PartialEq)]
pub struct Once(pub Value);

impl<'de> Deserialize<'de> for Once {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Once, D::Error> {
        struct Each;

        impl<'de> Visitor<'de> for Each {
            type Value = Once;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("JSON")
            }

            fn visit_bool<E>(self, held: bool) -> Result<Once, E> {
                Ok(Once(held.into()))
            }

            fn visit_i64<E>(self, held: i64) -> Result<Once, E> {
                Ok(Once(held.into()))
            }

            fn visit_u64<E>(self, held: u64) -> Result<Once, E> {
                Ok(Once(held.into()))
            }

            // A whole number that 64 bits do not hold, out of a `Value`.
            fn visit_i128<E: Error>(self, held: i128) -> Result<Once, E> {
                of_text(&held.to_string())
            }

            fn visit_u128<E: Error>(self, held: u128) -> Result<Once, E> {
                of_text(&held.to_string())
            }

            fn visit_f64<E>(self, held: f64) -> Result<Once, E> {
                Ok(Once(held.into()))
            }

            fn visit_str<E>(self, held: &str) -> Result<Once, E> {
                Ok(Once(held.into()))
            }

            fn visit_string<E>(self, held: String) -> Result<Once, E> {
                Ok(Once(held.into()))
            }

            fn visit_unit<E>(self) -> Result<Once, E> {
                Ok(Once(Value::Null))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut all: A) -> Result<Once, A::Error> {
                let mut held = Vec::new();
                while let Some(Once(one)) = all.next_element()? {
                    held.push(one);
                }
                Ok(Once(held.into()))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut all: A) -> Result<Once, A::Error> {
                let mut held = Map::new();
                while let Some(name) = all.next_key::<Name>()? {
                    let name = match name {
                        Name::OfAFile(name) => name,
                        Name::OfANumber => {
                            return of_text(&all.next_value::<String>()?);
                        }
                    };
                    if held.contains_key(&name) {
                        return Err(A::Error::custom(format!("it gives `{name}` twice")));
                    }
                    let Once(one) = all.next_value()?;
                    held.insert(name, one);
                }
                Ok(Once(held.into()))
            }
        }

        from.deserialize_any(Each)
    }
}

/// Why two readers may read `bytes` in two ways: the member that an object of
/// them gives twice, or what else keeps them from being read whole, such as a
/// number that is too large, since a reader that passes over the member with it
/// goes on to the others. None where each object gives each member once.
pub fn two_ways(bytes: &[u8]) -> Option<String> {
    let read = serde_json::from_slice::<Once>(bytes);
    read.err().map(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;

    #[test]
    fn a_text_reads_as_any_reader_reads_it_where_each_member_stands_once() {
        let text = r#"{"a":[1,-2,1.5,true,null,"x"],"b":{"a":{}}}"#;
        let Once(read) = serde_json::from_str(text).unwrap();
        let plain = json!({ "a": [1, -2, 1.5, true, null, "x"], "b": { "a": {} } });
        assert_eq!(read, plain);
        assert_eq!(two_ways(text.as_bytes()), None);
    }

    /// As serde_json's own reader reads it in the same build, whether or not
    /// the build has its feature `arbitrary_precision`.
    #[test]
    fn a_number_reads_as_serde_json_reads_it() {
        for text in [
            "1.5",
            "-0.0",
            "1e3",
            "1E-3",
            "0.1000",
            "1e-999",
            "18446744073709551615",
            "18446744073709551616",
            "-9223372036854775809",
            "1.7976931348623157e308",
        ] {
            let text = format!(r#"{{"a":[{text}],"b":{text}}}"#);
            let Once(read) = serde_json::from_str(&text).unwrap();
            let plain: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(read, plain, "{text}");
            assert_eq!(serde_json::from_value::<Once>(plain).unwrap().0, read);
        }
        for text in ["1e999", "-1e999", r#"{"a":[1,{"b":1e999}]}"#] {
            let said = two_ways(text.as_bytes()).unwrap();
            assert!(said.contains("number out of range"), "{said}");
        }
    }

    /// The member by which serde_json hands itself a number is a member like
    /// any other in a file from outside.
    #[test]
    fn a_member_with_the_name_of_a_number_is_a_member() {
        for held in ["\"1.5\"", "\"no number\"", "1.5", "{}"] {
            let text = format!(r#"{{"a":{{"{NUMBER}":{held}}}}}"#);
            let Once(read) = serde_json::from_str(&text).unwrap();
            let within = read["a"].as_object().unwrap();
            assert!(within.contains_key(NUMBER), "{text}");
            let twice = format!(r#"{{"{NUMBER}":{held},"{NUMBER}":{held}}}"#);
            assert!(two_ways(twice.as_bytes()).unwrap().contains("twice"));
        }
    }

    /// Any JSON that has no object with a member twice.
    fn any_json() -> impl Strategy<Value = Value> {
        let leaf = prop_oneof![
            Just(Value::Null),
            any::<bool>().prop_map(Value::from),
            any::<i64>().prop_map(Value::from),
            any::<u64>().prop_map(Value::from),
            any::<f64>().prop_map(Value::from),
            ".{0,6}".prop_map(Value::from),
        ];
        leaf.prop_recursive(3, 24, 4, |held| {
            prop_oneof![
                prop::collection::vec(held.clone(), 0..4).prop_map(Value::from),
                prop::collection::btree_map(".{0,3}", held, 0..4)
                    .prop_map(|held| Value::Object(held.into_iter().collect())),
            ]
        })
    }

    proptest! {
        #[test]
        fn a_text_of_any_json_reads_as_serde_json_reads_it(value in any_json()) {
            let text = value.to_string();
            let plain: Value = serde_json::from_str(&text).unwrap();
            let Once(read) = serde_json::from_str(&text).unwrap();
            prop_assert_eq!(read, plain);
        }
    }

    /// At any depth, and where the two are written in two ways.
    #[test]
    fn a_member_that_stands_twice_is_refused_by_its_name() {
        for text in [
            r#"{"to":1,"to":1}"#,
            r#"[{"a":{"to":1,"b":2,"to":3}}]"#,
            r#"{"to":1,"\u0074o":2}"#,
        ] {
            let said = two_ways(text.as_bytes()).unwrap();
            assert!(said.contains("it gives `to` twice"), "{said}");
        }
    }

    /// A reader of one member alone passes over a number that no other reads,
    /// and what is given twice after it.
    #[test]
    fn a_text_that_is_not_read_whole_is_refused_whatever_keeps_it() {
        let text = br#"{"later":1e999,"to":1,"to":2}"#;
        let said = two_ways(text).unwrap();
        assert!(said.contains("out of range"), "{said}");
        assert!(two_ways(b"no JSON").is_some());
    }
}
