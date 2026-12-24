//! The WebAssembly module's exports, for a JavaScript host through
//! wasm-bindgen: `moves` of a followed channel's anchors and records, a
//! Sigstore trusted root and the moment of the check, and `verify` of an export's documents, its trusted root and
//! the moment of the check, each as text, which answers the JSON text that
//! `timber verify --export --json` prints for the same three
//! (booms-webassembly-judge-speaks-json-text-to-a-javascript-host,
//! the-page-checks-each-link-of-a-history-as-it-opens). It installs
//! RustCrypto's provider for sigstore-rust once, before its first check,
//! since aws-lc's builds for no WebAssembly target.

use std::sync::Once;

use wasm_bindgen::prelude::*;

use crate::crypto::RUST_CRYPTO;

/// Whether the provider is installed.
static INSTALLED: Once = Once::new();

/// RustCrypto's provider installed, once.
fn installed() {
    INSTALLED.call_once(|| {
        // Nothing else in the module installs a provider, so the first
        // call finds none.
        let _ = sigstore_crypto::install_default_provider(&RUST_CRYPTO);
    });
}

/// The answer of the check of `export`, the JSON text of an object that
/// maps each document's file name to its text, under the trusted root
/// whose text is `trust`, at the moment `at` in RFC 3339, as JSON text.
/// It throws no error: an input of no form is an answer.
#[wasm_bindgen]
pub fn verify(export: &str, trust: &str, at: &str) -> String {
    installed();
    crate::module::verify(export, trust, at)
}

/// The answer of the check of one channel's moves from `records`, the JSON
/// text of its anchors and its signed records, under `sigstore`, the text
/// of Sigstore's trusted root, empty for the public-good instance, at the
/// moment `at` in RFC 3339, as JSON text. The anchors are the caller's
/// own, and never those of whoever gave it the records. It throws no
/// error: an input of no form is an answer.
#[wasm_bindgen]
pub fn moves(records: &str, sigstore: &str, at: &str) -> String {
    installed();
    crate::module::moves(records, sigstore, at)
}
