//! The objects of a run's statement, read as objects and as nothing else, and
//! the entries of its `configuration`, of which timber reads two and passes
//! over every other in any shape.
//!
//! An entry's name can stand after the members that it says how to read, so
//! the statement is read once for each entry's name and again for each of the
//! two entries. No entry is held as a JSON value between the two, since a
//! value keeps the last of two members in silence.

use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{DeserializeSeed, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// A JSON object read as a `T`. A derived reader takes a list too, its items
/// for the members in their order, so each object of a run is read through
/// this.
#[derive(Default)]
pub(super) struct Object<T>(pub(super) T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Object<T>, D::Error> {
        struct Members<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for Members<T> {
            type Value = Object<T>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object")
            }

            fn visit_map<A: MapAccess<'de>>(self, members: A) -> Result<Object<T>, A::Error> {
                T::deserialize(MapAccessDeserializer::new(members)).map(Object)
            }
        }

        from.deserialize_map(Members(PhantomData))
    }
}

/// An entry of a run's configuration, of any shape: the text that it is,
/// where it is one, and each text that it gives as its name.
#[derive(Default)]
pub(super) struct Entry {
    text: Option<String>,
    names: Vec<String>,
}

impl<'de> Deserialize<'de> for Entry {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Entry, D::Error> {
        struct Any;

        impl<'de> Visitor<'de> for Any {
            type Value = Entry;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("JSON")
            }

            fn visit_bool<E>(self, _: bool) -> Result<Entry, E> {
                Ok(Entry::default())
            }

            fn visit_i64<E>(self, _: i64) -> Result<Entry, E> {
                Ok(Entry::default())
            }

            fn visit_u64<E>(self, _: u64) -> Result<Entry, E> {
                Ok(Entry::default())
            }

            fn visit_f64<E>(self, _: f64) -> Result<Entry, E> {
                Ok(Entry::default())
            }

            fn visit_unit<E>(self) -> Result<Entry, E> {
                Ok(Entry::default())
            }

            fn visit_str<E>(self, text: &str) -> Result<Entry, E> {
                Ok(Entry {
                    text: Some(text.into()),
                    names: Vec::new(),
                })
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut all: A) -> Result<Entry, A::Error> {
                while all.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Entry::default())
            }

            fn visit_map<A: MapAccess<'de>>(self, mut all: A) -> Result<Entry, A::Error> {
                let mut entry = Entry::default();
                while let Some(member) = all.next_key::<String>()? {
                    if member == "name" {
                        entry.names.extend(all.next_value::<Entry>()?.text);
                    } else {
                        all.next_value::<IgnoredAny>()?;
                    }
                }
                Ok(entry)
            }
        }

        from.deserialize_any(Any)
    }
}

/// The one entry named `name` of `configuration`, a run's as `payload` holds
/// it, read as a `T`; or why there is none.
pub(super) fn entry_of<T: for<'de> Deserialize<'de>>(
    payload: &[u8],
    configuration: &[Entry],
    name: &str,
) -> Result<T, String> {
    let named: Vec<usize> = (0..configuration.len())
        .filter(|at| configuration[*at].names.iter().any(|held| held == name))
        .collect();
    let [at] = named.as_slice() else {
        return Err(format!(
            "configuration holds {} entries named {name}, and must hold one",
            named.len()
        ));
    };
    if configuration[*at].names.len() > 1 {
        return Err(format!("the entry {name} gives its name twice"));
    }
    let entry = Within {
        path: &["predicate", "configuration"],
        at: *at,
        read: PhantomData,
    };
    entry
        .deserialize(&mut serde_json::Deserializer::from_slice(payload))
        .map(|Object(entry)| entry)
        .map_err(|e| format!("the entry {name} does not read: {e}"))
}

/// The item `at` of the list that the names of `path` lead to, read as a `T`
/// and everything beside it passed over.
struct Within<'p, T> {
    path: &'p [&'p str],
    at: usize,
    read: PhantomData<T>,
}

impl<'de, T: Deserialize<'de>> DeserializeSeed<'de> for Within<'_, T> {
    type Value = T;

    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<T, D::Error> {
        from.deserialize_any(self)
    }
}

impl<'de, T: Deserialize<'de>> Visitor<'de> for Within<'_, T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a run's configuration")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut all: A) -> Result<T, A::Error> {
        let lost = || A::Error::custom("no configuration");
        let (name, path) = self.path.split_first().ok_or_else(lost)?;
        let mut found = None;
        while let Some(member) = all.next_key::<String>()? {
            if member == *name {
                found = Some(all.next_value_seed(Within {
                    path,
                    at: self.at,
                    read: PhantomData,
                })?);
            } else {
                all.next_value::<IgnoredAny>()?;
            }
        }
        found.ok_or_else(lost)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut all: A) -> Result<T, A::Error> {
        for _ in 0..self.at {
            all.next_element::<IgnoredAny>()?;
        }
        let found = all.next_element()?;
        while all.next_element::<IgnoredAny>()?.is_some() {}
        found.ok_or_else(|| A::Error::custom("no such entry"))
    }
}
