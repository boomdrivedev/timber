//! sigstore-rust's cryptography for the WebAssembly module, of RustCrypto's
//! crates, which build for `wasm32-unknown-unknown` with no C compiler:
//! SHA-256, SHA-384 and SHA-512 by `sha2`; ECDSA P-256 by `p256` and P-384
//! by `p384`, over a message or over its digest where sigstore-crypto asks
//! for one; and Ed25519 by `ed25519-dalek`. These are the schemes of
//! Sigstore's public-good instance and of timber's signers. Every other
//! scheme is unsupported, and each failure is the `sigstore_crypto::Error`
//! that aws-lc's provider answers for it, so a refusal reads alike in both
//! builds. The binary keeps aws-lc's provider, which also signs, and this
//! one verifies alone (a-bundle-is-verified-under-a-given-root-with-no-service).

use ed25519_dalek::Verifier as _;
use p256::ecdsa::signature::hazmat::PrehashVerifier;
use sha2::{Digest as _, Sha256, Sha384, Sha512};
use sigstore_crypto::{CryptoProvider, Error, HashContext, Result, SigningScheme};
use sigstore_types::HashAlgorithm;

/// The provider of RustCrypto's crates, which the module installs before
/// its first check.
#[derive(Debug)]
pub struct RustCrypto;

/// The one provider the module installs.
pub static RUST_CRYPTO: RustCrypto = RustCrypto;

/// A hash under way, of one of the three SHA-2 lengths.
enum Hashing {
    Sha256(Sha256),
    Sha384(Sha384),
    Sha512(Sha512),
}

impl HashContext for Hashing {
    fn update(&mut self, data: &[u8]) {
        match self {
            Hashing::Sha256(h) => h.update(data),
            Hashing::Sha384(h) => h.update(data),
            Hashing::Sha512(h) => h.update(data),
        }
    }

    fn finalize(self: Box<Self>) -> Vec<u8> {
        match *self {
            Hashing::Sha256(h) => h.finalize().to_vec(),
            Hashing::Sha384(h) => h.finalize().to_vec(),
            Hashing::Sha512(h) => h.finalize().to_vec(),
        }
    }
}

/// The length of the digest that `scheme` is checked over, as aws-lc's
/// provider reads it; none for a scheme that is checked over its message.
fn digest_length(scheme: SigningScheme) -> Option<usize> {
    match scheme.hash_algorithm()? {
        HashAlgorithm::Sha2256 => Some(32),
        HashAlgorithm::Sha2384 => Some(48),
        HashAlgorithm::Sha2512 => Some(64),
        #[allow(unreachable_patterns)]
        _ => None,
    }
}

/// `scheme` unsupported, in aws-lc's provider's words for a scheme it does
/// not check.
fn unsupported(scheme: SigningScheme) -> Error {
    Error::UnsupportedAlgorithm(format!("Scheme {scheme:?} is not supported"))
}

/// An ECDSA signature over `digest`, DER-encoded, by the key whose SEC1
/// point is `key`, on the curve of `scheme`.
fn ecdsa_prehashed(
    scheme: SigningScheme,
    key: &[u8],
    digest: &[u8],
    signature: &[u8],
) -> Result<()> {
    let invalid = || Error::SignatureInvalid { scheme };
    match scheme {
        SigningScheme::EcdsaP256Sha256 | SigningScheme::EcdsaP256Sha384 => {
            let key = p256::ecdsa::VerifyingKey::from_sec1_bytes(key).map_err(|_| invalid())?;
            let signature = p256::ecdsa::Signature::from_der(signature).map_err(|_| invalid())?;
            key.verify_prehash(digest, &signature)
                .map_err(|_| invalid())
        }
        SigningScheme::EcdsaP384Sha256 | SigningScheme::EcdsaP384Sha384 => {
            let key = p384::ecdsa::VerifyingKey::from_sec1_bytes(key).map_err(|_| invalid())?;
            let signature = p384::ecdsa::Signature::from_der(signature).map_err(|_| invalid())?;
            key.verify_prehash(digest, &signature)
                .map_err(|_| invalid())
        }
        other => Err(unsupported(other)),
    }
}

impl CryptoProvider for RustCrypto {
    fn hash(&self, algorithm: HashAlgorithm) -> Result<Box<dyn HashContext>> {
        Ok(Box::new(match algorithm {
            HashAlgorithm::Sha2256 => Hashing::Sha256(Sha256::new()),
            HashAlgorithm::Sha2384 => Hashing::Sha384(Sha384::new()),
            HashAlgorithm::Sha2512 => Hashing::Sha512(Sha512::new()),
            #[allow(unreachable_patterns)]
            _ => {
                return Err(Error::UnsupportedAlgorithm(format!(
                    "cannot compute {algorithm} digests"
                )))
            }
        }))
    }

    fn sha256(&self, data: &[u8]) -> [u8; 32] {
        Sha256::digest(data).into()
    }

    fn sha384(&self, data: &[u8]) -> [u8; 48] {
        Sha384::digest(data).into()
    }

    fn sha512(&self, data: &[u8]) -> [u8; 64] {
        Sha512::digest(data).into()
    }

    fn verify_raw(
        &self,
        scheme: SigningScheme,
        spki_pubkey_bytes: &[u8],
        data: &[u8],
        signature: &[u8],
    ) -> Result<()> {
        match scheme {
            SigningScheme::EcdsaP256Sha256 | SigningScheme::EcdsaP384Sha256 => {
                ecdsa_prehashed(scheme, spki_pubkey_bytes, &self.sha256(data), signature)
            }
            SigningScheme::EcdsaP256Sha384 | SigningScheme::EcdsaP384Sha384 => {
                ecdsa_prehashed(scheme, spki_pubkey_bytes, &self.sha384(data), signature)
            }
            SigningScheme::Ed25519 => {
                let invalid = || Error::SignatureInvalid { scheme };
                let key: [u8; 32] = spki_pubkey_bytes.try_into().map_err(|_| invalid())?;
                let key = ed25519_dalek::VerifyingKey::from_bytes(&key).map_err(|_| invalid())?;
                let signature =
                    ed25519_dalek::Signature::from_slice(signature).map_err(|_| invalid())?;
                key.verify(data, &signature).map_err(|_| invalid())
            }
            other => Err(unsupported(other)),
        }
    }

    fn verify_prehashed(
        &self,
        scheme: SigningScheme,
        spki_pubkey_bytes: &[u8],
        digest: &[u8],
        signature: &[u8],
    ) -> Result<()> {
        let Some(expected) = digest_length(scheme) else {
            return Err(Error::UnsupportedAlgorithm(format!(
                "Scheme {scheme:?} does not support prehashed mode"
            )));
        };
        match scheme {
            SigningScheme::EcdsaP256Sha256
            | SigningScheme::EcdsaP256Sha384
            | SigningScheme::EcdsaP384Sha256
            | SigningScheme::EcdsaP384Sha384 => {
                if digest.len() != expected {
                    return Err(Error::DigestLength {
                        scheme,
                        expected,
                        actual: digest.len(),
                    });
                }
                ecdsa_prehashed(scheme, spki_pubkey_bytes, digest, signature)
            }
            other => Err(unsupported(other)),
        }
    }
}

#[cfg(test)]
mod tests {
    use ed25519_dalek::Signer as _;
    use p256::ecdsa::signature::hazmat::PrehashSigner;
    use sigstore_crypto::aws_lc_provider;

    use super::*;

    const MESSAGE: &[u8] = b"the envelope's pre-authentication encoding";

    /// A provider's answer, as words that tell its variant and its fields.
    fn told(answer: Result<()>) -> String {
        format!("{answer:?}")
    }

    #[test]
    fn each_hash_is_aws_lcs() {
        let aws = aws_lc_provider();
        for algorithm in [
            HashAlgorithm::Sha2256,
            HashAlgorithm::Sha2384,
            HashAlgorithm::Sha2512,
        ] {
            let ours = {
                let mut hash = RUST_CRYPTO.hash(algorithm).unwrap();
                hash.update(&MESSAGE[..7]);
                hash.update(&MESSAGE[7..]);
                hash.finalize()
            };
            let theirs = {
                let mut hash = aws.hash(algorithm).unwrap();
                hash.update(MESSAGE);
                hash.finalize()
            };
            assert_eq!(ours, theirs, "{algorithm}");
        }
        assert_eq!(RUST_CRYPTO.sha256(MESSAGE), aws.sha256(MESSAGE));
        assert_eq!(RUST_CRYPTO.sha384(MESSAGE), aws.sha384(MESSAGE));
        assert_eq!(RUST_CRYPTO.sha512(MESSAGE), aws.sha512(MESSAGE));
    }

    /// A key's public half as sigstore-crypto gives it, and a signature
    /// over [`MESSAGE`] under `scheme`.
    fn signed(scheme: SigningScheme) -> (Vec<u8>, Vec<u8>) {
        match scheme {
            SigningScheme::EcdsaP256Sha256 | SigningScheme::EcdsaP256Sha384 => {
                let key = p256::ecdsa::SigningKey::from_slice(&[7; 32]).unwrap();
                let digest = match scheme {
                    SigningScheme::EcdsaP256Sha256 => RUST_CRYPTO.sha256(MESSAGE).to_vec(),
                    _ => RUST_CRYPTO.sha384(MESSAGE).to_vec(),
                };
                let signature: p256::ecdsa::Signature = key.sign_prehash(&digest).unwrap();
                (
                    key.verifying_key()
                        .to_encoded_point(false)
                        .as_bytes()
                        .to_vec(),
                    signature.to_der().as_bytes().to_vec(),
                )
            }
            SigningScheme::EcdsaP384Sha256 | SigningScheme::EcdsaP384Sha384 => {
                let key = p384::ecdsa::SigningKey::from_slice(&[7; 48]).unwrap();
                let digest = match scheme {
                    SigningScheme::EcdsaP384Sha256 => RUST_CRYPTO.sha256(MESSAGE).to_vec(),
                    _ => RUST_CRYPTO.sha384(MESSAGE).to_vec(),
                };
                let signature: p384::ecdsa::Signature = key.sign_prehash(&digest).unwrap();
                (
                    key.verifying_key()
                        .to_encoded_point(false)
                        .as_bytes()
                        .to_vec(),
                    signature.to_der().as_bytes().to_vec(),
                )
            }
            SigningScheme::Ed25519 => {
                let key = ed25519_dalek::SigningKey::from_bytes(&[9; 32]);
                (
                    key.verifying_key().as_bytes().to_vec(),
                    key.sign(MESSAGE).to_bytes().to_vec(),
                )
            }
            other => panic!("no signature here under {other:?}"),
        }
    }

    #[test]
    fn each_scheme_verifies_as_aws_lc_does() {
        let aws = aws_lc_provider();
        for scheme in [
            SigningScheme::EcdsaP256Sha256,
            SigningScheme::EcdsaP256Sha384,
            SigningScheme::EcdsaP384Sha256,
            SigningScheme::EcdsaP384Sha384,
            SigningScheme::Ed25519,
        ] {
            let (key, good) = signed(scheme);
            let mut changed = good.clone();
            let last = changed.len() - 1;
            changed[last] ^= 1;
            let mut other_key = key.clone();
            other_key[last.min(key.len() - 1)] ^= 1;
            let digest = match scheme.hash_algorithm() {
                Some(HashAlgorithm::Sha2384) => RUST_CRYPTO.sha384(MESSAGE).to_vec(),
                Some(_) => RUST_CRYPTO.sha256(MESSAGE).to_vec(),
                None => RUST_CRYPTO.sha512(MESSAGE).to_vec(),
            };
            for (key, signature) in [(&key, &good), (&key, &changed), (&other_key, &good)] {
                let ours = told(RUST_CRYPTO.verify_raw(scheme, key, MESSAGE, signature));
                let theirs = told(aws.verify_raw(scheme, key, MESSAGE, signature));
                assert_eq!(ours, theirs, "{scheme:?} raw");
                let ours = told(RUST_CRYPTO.verify_prehashed(scheme, key, &digest, signature));
                let theirs = told(aws.verify_prehashed(scheme, key, &digest, signature));
                assert_eq!(ours, theirs, "{scheme:?} prehashed");
            }
            assert_eq!(
                told(RUST_CRYPTO.verify_raw(scheme, &key, MESSAGE, &good)),
                "Ok(())",
                "{scheme:?}"
            );
            if scheme != SigningScheme::Ed25519 {
                let short = &digest[1..];
                let ours = told(RUST_CRYPTO.verify_prehashed(scheme, &key, short, &good));
                let theirs = told(aws.verify_prehashed(scheme, &key, short, &good));
                assert_eq!(ours, theirs, "{scheme:?} a short digest");
            }
        }
    }

    #[test]
    fn another_scheme_is_unsupported() {
        for scheme in [
            SigningScheme::EcdsaP521Sha512,
            SigningScheme::Ed25519Ph,
            SigningScheme::RsaPssSha256,
            SigningScheme::RsaPkcs1Sha512,
            SigningScheme::MlDsa65,
        ] {
            for answer in [
                RUST_CRYPTO.verify_raw(scheme, &[4; 65], MESSAGE, &[0; 64]),
                RUST_CRYPTO.verify_prehashed(scheme, &[4; 65], &[0; 64], &[0; 64]),
            ] {
                assert!(
                    matches!(answer, Err(Error::UnsupportedAlgorithm(_))),
                    "{scheme:?}: {answer:?}"
                );
            }
        }
    }
}
