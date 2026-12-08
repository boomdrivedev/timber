//! The signer seam over a member's passkey (143): a person's move signed
//! with a short-lived key on the member's own device, whose certificate
//! the account's certificate authority issued on the passkey's assertion
//! over that key, logged in the account's log, and told apart offline
//! under the trusted root the policy names for the member, by the member
//! its certificate names (a-yes-that-moves-a-channel-is-the-members-signed-ask,
//! a-member-signs-with-a-short-lived-key-on-their-device,
//! a-bundle-is-verified-under-a-given-root-with-no-service).

/// The OID of timber's passkey extension, the one extension of timber's
/// a member's certificate carries: its value an OCTET STRING holding UTF-8
/// JSON that names the member, the relying party, the credential and the
/// assertion over the certificate's key. It is in the `2.25` arc (X.667),
/// minted once from the random UUID 2f898a1c-58e1-4845-bc90-a82480812f5b
/// as an integer, and never changes.
pub const EXTENSION: &str = "2.25.63187861689931202211998877433196523355";
