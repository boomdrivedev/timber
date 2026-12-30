//! timber's rule of when, held to one table of cases (`cases.rs`). Each case
//! is one test, named by what holds.

mod cases;
// timber's store's events, as weir's generator writes them from version 1 of
// the store's schema, so neither rustfmt nor a person edits them. They stand
// here only until the repository's pin of the schema set holds the events of
// an apply's run; from then on timber-verify's are the ones to read.
#[rustfmt::skip]
mod events;
mod given;
