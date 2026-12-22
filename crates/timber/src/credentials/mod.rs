//! How an apply gets each credential that an installation's target names:
//! through SecretSpec, from the installation's own store, for the one run
//! (timber-gets-each-credential-through-secretspec).
//!
//! [`store`] finds the store and the token that opens it: a host's from
//! SecretSpec's own file and weir's store, a CI job's from its variables.
//! [`secretspec`] is the binding's reader, which runs timber's own binary
//! again as [`reader`], the one process in which SecretSpec reads and the
//! one that is given the store's token, since SecretSpec takes that token
//! from its process's variables. [`job`] takes a job's token out of
//! timber's own variables before any program runs, and [`host`] names a
//! host's token in weir's store. [`file`] holds a credential in a file in
//! memory, for a target whose tool takes it by a path. No credential is
//! written to a disk (timber-keeps-no-credential).

pub mod file;
pub mod host;
pub mod job;
pub mod reader;
pub mod secretspec;
pub mod store;

/// The variable a CI job names its installation's store in.
pub const SECRETSPEC_PROVIDER: &str = "SECRETSPEC_PROVIDER";

/// The scheme of SecretSpec's store of the process's own variables.
pub(crate) const ENV: &str = "env";

/// Each scheme of a store that a token opens, with the variable SecretSpec
/// or the store's own tool reads that token in. A store of another scheme
/// signs in as the machine does, takes more than one value to sign in, or
/// takes no token.
const TOKENS: &[(&str, &str)] = &[
    ("onepassword", "OP_SERVICE_ACCOUNT_TOKEN"),
    ("onepassword+token", "OP_SERVICE_ACCOUNT_TOKEN"),
    ("op", "OP_SERVICE_ACCOUNT_TOKEN"),
    ("bws", "BWS_ACCESS_TOKEN"),
    ("bw", "BW_SESSION"),
    ("doppler", "DOPPLER_TOKEN"),
    ("infisical", "INFISICAL_TOKEN"),
    ("vault", "VAULT_TOKEN"),
    ("openbao", "BAO_TOKEN"),
    ("cloudflare", "CLOUDFLARE_API_TOKEN"),
    ("scaleway", "SCW_SECRET_KEY"),
    ("kdbx", "SECRETSPEC_KDBX_PASSWORD"),
    ("age", "AGE_IDENTITY"),
    ("fly", "FLY_ACCESS_TOKEN"),
    ("dashlane", "DASHLANE_SERVICE_DEVICE_KEYS"),
    ("keeper", "KSM_CONFIG"), // boom: allow keeper
];

/// The scheme of the store at `address`: `onepassword+token` of
/// `onepassword+token://boomdrive-site-live`, and `env` of `env`.
pub(crate) fn scheme(address: &str) -> String {
    address
        .split(':')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

/// The variable of the token that opens the store at `address`, where a
/// token opens it.
pub fn token_variable(address: &str) -> Option<&'static str> {
    let scheme = scheme(address);
    TOKENS
        .iter()
        .find(|(of, _)| *of == scheme)
        .map(|(_, variable)| *variable)
}

/// The variable of every store's token, each once.
pub(crate) fn token_variables() -> std::collections::BTreeSet<&'static str> {
    TOKENS.iter().map(|(_, variable)| *variable).collect()
}
