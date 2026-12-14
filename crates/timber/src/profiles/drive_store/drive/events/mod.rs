// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.Declared",
    "v1.PolicySigned",
    "v1.Promoted",
    "v1.Published",
    "v1.Refused",
    "v1.Reported",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[v1::SCHEMA];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    Declared(v1::Declared),
    PolicySigned(v1::PolicySigned),
    Promoted(v1::Promoted),
    Published(v1::Published),
    Refused(v1::Refused),
    Reported(v1::Reported),
}
impl ::std::convert::From<v1::Declared> for Event {
    fn from(event: v1::Declared) -> Self {
        Event::Declared(event)
    }
}
impl ::std::convert::From<v1::PolicySigned> for Event {
    fn from(event: v1::PolicySigned) -> Self {
        Event::PolicySigned(event)
    }
}
impl ::std::convert::From<v1::Promoted> for Event {
    fn from(event: v1::Promoted) -> Self {
        Event::Promoted(event)
    }
}
impl ::std::convert::From<v1::Published> for Event {
    fn from(event: v1::Published) -> Self {
        Event::Published(event)
    }
}
impl ::std::convert::From<v1::Refused> for Event {
    fn from(event: v1::Refused) -> Self {
        Event::Refused(event)
    }
}
impl ::std::convert::From<v1::Reported> for Event {
    fn from(event: v1::Reported) -> Self {
        Event::Reported(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::Declared(_) => "v1.Declared",
            Event::PolicySigned(_) => "v1.PolicySigned",
            Event::Promoted(_) => "v1.Promoted",
            Event::Published(_) => "v1.Published",
            Event::Refused(_) => "v1.Refused",
            Event::Reported(_) => "v1.Reported",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::Declared(_) => 1,
            Event::PolicySigned(_) => 1,
            Event::Promoted(_) => 1,
            Event::Published(_) => 1,
            Event::Refused(_) => 1,
            Event::Reported(_) => 1,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::Declared(event) => ::serde_json::to_value(event),
            Event::PolicySigned(event) => ::serde_json::to_value(event),
            Event::Promoted(event) => ::serde_json::to_value(event),
            Event::Published(event) => ::serde_json::to_value(event),
            Event::Refused(event) => ::serde_json::to_value(event),
            Event::Reported(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// Reads the event of `name` from its arguments, only once they
    /// pass its check: a name of no event is refused, and so are
    /// arguments the check refuses, as it refuses them.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        self::check(name, &args)?;
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.Declared" => {
                ::serde_json::from_value(args).map(Event::Declared).map_err(|_| unread())
            }
            "v1.PolicySigned" => {
                ::serde_json::from_value(args)
                    .map(Event::PolicySigned)
                    .map_err(|_| unread())
            }
            "v1.Promoted" => {
                ::serde_json::from_value(args).map(Event::Promoted).map_err(|_| unread())
            }
            "v1.Published" => {
                ::serde_json::from_value(args)
                    .map(Event::Published)
                    .map_err(|_| unread())
            }
            "v1.Refused" => {
                ::serde_json::from_value(args).map(Event::Refused).map_err(|_| unread())
            }
            "v1.Reported" => {
                ::serde_json::from_value(args).map(Event::Reported).map_err(|_| unread())
            }
            _ => {
                Err(::weir_instance::Refused::Unknown {
                    name: name.to_string(),
                })
            }
        }
    }
    /// LiveStore's input of the event, only once it passes its check.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(
            match self {
                Event::Declared(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::PolicySigned(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::Promoted(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::Published(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::Refused(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::Reported(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
            },
        )
    }
}
impl ::std::cmp::PartialEq for Event {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name() && self.args() == other.args()
    }
}
impl ::std::cmp::Eq for Event {}
impl ::serde::Serialize for Event {
    fn serialize<S: ::serde::Serializer>(
        &self,
        serializer: S,
    ) -> ::std::result::Result<S::Ok, S::Error> {
        use ::serde::ser::SerializeStruct;
        let mut form = serializer.serialize_struct("Event", 2)?;
        form.serialize_field("name", self.name())?;
        form.serialize_field("args", &self.args())?;
        form.end()
    }
}
impl<'de> ::serde::Deserialize<'de> for Event {
    fn deserialize<D: ::serde::Deserializer<'de>>(
        deserializer: D,
    ) -> ::std::result::Result<Self, D::Error> {
        #[derive(::serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Form {
            name: ::std::string::String,
            args: ::serde_json::Value,
        }
        let form = Form::deserialize(deserializer)?;
        Event::read(&form.name, form.args).map_err(::serde::de::Error::custom)
    }
}
