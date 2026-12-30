//! JSON in which each object gives each of its members once. Readers do not
//! agree on which of two such members holds, so what one of them checks another
//! would read otherwise: a text that gives one twice is refused by its name.

use std::fmt;

use serde::de::{Error as _, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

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
                while let Some(name) = all.next_key::<String>()? {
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
        assert!(two_ways(text).unwrap().contains("out of range"));
        assert!(two_ways(b"no JSON").is_some());
    }
}
