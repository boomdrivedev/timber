// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.ApplyFinished",
    "v1.ApplyJobStarted",
    "v1.ApplyRetryRequested",
    "v1.ApplyStarted",
    "v1.ApplyTimedOut",
    "v1.ChannelClosed",
    "v1.Declared",
    "v1.PolicyLanded",
    "v1.PolicySigned",
    "v1.Promoted",
    "v1.Published",
    "v1.Refused",
    "v1.Reported",
    "v1.RunCarried",
    "v1.SignedPolicyOffered",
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
/// Builds the checker of `name`, `v<N>.<Name>`, as weir's one check
/// builds it: it holds any number of values to the file and builds
/// nothing more. The caller keeps it. A name of no event is refused.
pub fn checker(
    name: &str,
) -> ::std::result::Result<::weir_instance::Checker, ::weir_instance::Refused> {
    ::weir_instance::checker(SCHEMA, name)
}
/// The name `v<N>.<Name>` of each event marked skippable, by
/// version and then by name: a reader that does not know one of
/// these events may pass over it. Every other event is critical,
/// and a reader that does not know it stops at it.
pub const SKIPPABLE: &[&str] = &[];
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    ApplyFinished(v1::ApplyFinished),
    ApplyJobStarted(v1::ApplyJobStarted),
    ApplyRetryRequested(v1::ApplyRetryRequested),
    ApplyStarted(v1::ApplyStarted),
    ApplyTimedOut(v1::ApplyTimedOut),
    ChannelClosed(v1::ChannelClosed),
    Declared(v1::Declared),
    PolicyLanded(v1::PolicyLanded),
    PolicySigned(v1::PolicySigned),
    Promoted(v1::Promoted),
    Published(v1::Published),
    Refused(v1::Refused),
    Reported(v1::Reported),
    RunCarried(v1::RunCarried),
    SignedPolicyOffered(v1::SignedPolicyOffered),
}
impl ::std::convert::From<v1::ApplyFinished> for Event {
    fn from(event: v1::ApplyFinished) -> Self {
        Event::ApplyFinished(event)
    }
}
impl ::std::convert::From<v1::ApplyJobStarted> for Event {
    fn from(event: v1::ApplyJobStarted) -> Self {
        Event::ApplyJobStarted(event)
    }
}
impl ::std::convert::From<v1::ApplyRetryRequested> for Event {
    fn from(event: v1::ApplyRetryRequested) -> Self {
        Event::ApplyRetryRequested(event)
    }
}
impl ::std::convert::From<v1::ApplyStarted> for Event {
    fn from(event: v1::ApplyStarted) -> Self {
        Event::ApplyStarted(event)
    }
}
impl ::std::convert::From<v1::ApplyTimedOut> for Event {
    fn from(event: v1::ApplyTimedOut) -> Self {
        Event::ApplyTimedOut(event)
    }
}
impl ::std::convert::From<v1::ChannelClosed> for Event {
    fn from(event: v1::ChannelClosed) -> Self {
        Event::ChannelClosed(event)
    }
}
impl ::std::convert::From<v1::Declared> for Event {
    fn from(event: v1::Declared) -> Self {
        Event::Declared(event)
    }
}
impl ::std::convert::From<v1::PolicyLanded> for Event {
    fn from(event: v1::PolicyLanded) -> Self {
        Event::PolicyLanded(event)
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
impl ::std::convert::From<v1::RunCarried> for Event {
    fn from(event: v1::RunCarried) -> Self {
        Event::RunCarried(event)
    }
}
impl ::std::convert::From<v1::SignedPolicyOffered> for Event {
    fn from(event: v1::SignedPolicyOffered) -> Self {
        Event::SignedPolicyOffered(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::ApplyFinished(_) => "v1.ApplyFinished",
            Event::ApplyJobStarted(_) => "v1.ApplyJobStarted",
            Event::ApplyRetryRequested(_) => "v1.ApplyRetryRequested",
            Event::ApplyStarted(_) => "v1.ApplyStarted",
            Event::ApplyTimedOut(_) => "v1.ApplyTimedOut",
            Event::ChannelClosed(_) => "v1.ChannelClosed",
            Event::Declared(_) => "v1.Declared",
            Event::PolicyLanded(_) => "v1.PolicyLanded",
            Event::PolicySigned(_) => "v1.PolicySigned",
            Event::Promoted(_) => "v1.Promoted",
            Event::Published(_) => "v1.Published",
            Event::Refused(_) => "v1.Refused",
            Event::Reported(_) => "v1.Reported",
            Event::RunCarried(_) => "v1.RunCarried",
            Event::SignedPolicyOffered(_) => "v1.SignedPolicyOffered",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::ApplyFinished(_) => 1,
            Event::ApplyJobStarted(_) => 1,
            Event::ApplyRetryRequested(_) => 1,
            Event::ApplyStarted(_) => 1,
            Event::ApplyTimedOut(_) => 1,
            Event::ChannelClosed(_) => 1,
            Event::Declared(_) => 1,
            Event::PolicyLanded(_) => 1,
            Event::PolicySigned(_) => 1,
            Event::Promoted(_) => 1,
            Event::Published(_) => 1,
            Event::Refused(_) => 1,
            Event::Reported(_) => 1,
            Event::RunCarried(_) => 1,
            Event::SignedPolicyOffered(_) => 1,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::ApplyFinished(event) => ::serde_json::to_value(event),
            Event::ApplyJobStarted(event) => ::serde_json::to_value(event),
            Event::ApplyRetryRequested(event) => ::serde_json::to_value(event),
            Event::ApplyStarted(event) => ::serde_json::to_value(event),
            Event::ApplyTimedOut(event) => ::serde_json::to_value(event),
            Event::ChannelClosed(event) => ::serde_json::to_value(event),
            Event::Declared(event) => ::serde_json::to_value(event),
            Event::PolicyLanded(event) => ::serde_json::to_value(event),
            Event::PolicySigned(event) => ::serde_json::to_value(event),
            Event::Promoted(event) => ::serde_json::to_value(event),
            Event::Published(event) => ::serde_json::to_value(event),
            Event::Refused(event) => ::serde_json::to_value(event),
            Event::Reported(event) => ::serde_json::to_value(event),
            Event::RunCarried(event) => ::serde_json::to_value(event),
            Event::SignedPolicyOffered(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version. A writer makes its
    /// event from JSON with `write`, which refuses a property that the
    /// version lacks and names its place. It builds a checker for
    /// this one event: for many events, call `check_by`.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// `check`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn check_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<(), ::weir_instance::Refused> {
        checkers.checker(self.name())?.check(&self.args())
    }
    /// Reads the event of `name`, which a store gave, from its
    /// arguments: leaves out each property that the event's version
    /// lacks, at any depth, and holds the rest to the version. A
    /// name of no event is refused, and so are arguments whose rest
    /// the check refuses, as it refuses it. A writer makes its event
    /// with `write`, which refuses a property that this read would
    /// leave out. It builds a checker for this one event: for many
    /// events, call `read_by`.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = ::weir_instance::read(SCHEMA, name, args)?;
        Event::typed(name, args)
    }
    /// `read`, by the checker of `name` that `checkers` hold.
    pub fn read_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = checkers.checker(name)?.read(args)?;
        Event::typed(name, args)
    }
    /// Makes the event of `name`, which a tool means to write, from
    /// its arguments. It refuses a property that the event's version
    /// lacks, at any depth, naming the place of each, and then what
    /// the check refuses. It writes nothing. It builds a checker for
    /// this one event: for many events, call `write_by`.
    pub fn write(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        ::weir_instance::write(SCHEMA, name, &args)?;
        Event::typed(name, args)
    }
    /// `write`, by the checker of `name` that `checkers` hold.
    pub fn write_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        checkers.checker(name)?.write(&args)?;
        Event::typed(name, args)
    }
    /// The event of `name` from arguments that its version takes.
    fn typed(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.ApplyFinished" => {
                ::serde_json::from_value(args)
                    .map(Event::ApplyFinished)
                    .map_err(|_| unread())
            }
            "v1.ApplyJobStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::ApplyJobStarted)
                    .map_err(|_| unread())
            }
            "v1.ApplyRetryRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::ApplyRetryRequested)
                    .map_err(|_| unread())
            }
            "v1.ApplyStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::ApplyStarted)
                    .map_err(|_| unread())
            }
            "v1.ApplyTimedOut" => {
                ::serde_json::from_value(args)
                    .map(Event::ApplyTimedOut)
                    .map_err(|_| unread())
            }
            "v1.ChannelClosed" => {
                ::serde_json::from_value(args)
                    .map(Event::ChannelClosed)
                    .map_err(|_| unread())
            }
            "v1.Declared" => {
                ::serde_json::from_value(args).map(Event::Declared).map_err(|_| unread())
            }
            "v1.PolicyLanded" => {
                ::serde_json::from_value(args)
                    .map(Event::PolicyLanded)
                    .map_err(|_| unread())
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
            "v1.RunCarried" => {
                ::serde_json::from_value(args)
                    .map(Event::RunCarried)
                    .map_err(|_| unread())
            }
            "v1.SignedPolicyOffered" => {
                ::serde_json::from_value(args)
                    .map(Event::SignedPolicyOffered)
                    .map_err(|_| unread())
            }
            _ => {
                Err(::weir_instance::Refused::Unknown {
                    name: name.to_string(),
                })
            }
        }
    }
    /// LiveStore's input of the event, only once it passes its check.
    /// It builds a checker for this one event: for many events, call
    /// `input_by`.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(self.unchecked())
    }
    /// `input`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn input_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check_by(checkers)?;
        Ok(self.unchecked())
    }
    /// LiveStore's input of the event, which passed its check.
    fn unchecked(&self) -> ::livestore_schema::EventInput {
        match self {
            Event::ApplyFinished(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ApplyJobStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ApplyRetryRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ApplyStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ApplyTimedOut(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ChannelClosed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::Declared(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::PolicyLanded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PolicySigned(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::Promoted(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Published(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::Refused(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Reported(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::RunCarried(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SignedPolicyOffered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
        }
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
