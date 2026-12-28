//! What the projections that fetch share: one `GET` of an upstream's
//! address, its status and its body read whole, over `ureq`, as the
//! registry profile reaches a registry
//! (timber-reads-public-packages-through-a-pull-through-cache). Each
//! ecosystem's protocol stays in its projection; this reads bytes alone.

use std::time::Duration;

use timber_seams::{SeamError, SeamResult, Source};

/// How long one read of an upstream may take, a large package's bytes
/// among them.
const WITHIN: Duration = Duration::from_secs(600);

/// An upstream's answer to one `GET`: its status and its body.
pub(super) struct Got {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Got {
    /// The body's words as the upstream wrote them, for an answer that
    /// carries them.
    pub fn words(&self) -> String {
        String::from_utf8_lossy(&self.body).trim().to_string()
    }

    /// Unreadable naming `url`, carrying the status and the body's words
    /// verbatim.
    pub fn unreadable(&self, source: &Source, url: &str) -> SeamError {
        SeamError::unreadable(
            source,
            url,
            Some(format!("it answered {}: {}", self.status, self.words())),
        )
    }
}

/// `url` read with `accept`, its answer whatever its status; unreadable
/// naming `url` in the client's words where no connection is made or the
/// answer cannot be read.
pub(super) fn get(source: &Source, url: &str, accept: &str) -> SeamResult<Got> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(WITHIN))
        .http_status_as_error(false)
        .build()
        .into();
    let cannot = |words: String| SeamError::unreadable(source, url, Some(words));
    let mut response = agent
        .get(url)
        .header("accept", accept)
        .call()
        .map_err(|e| cannot(e.to_string()))?;
    let status = response.status().as_u16();
    let body = response
        .body_mut()
        .with_config()
        .limit(u64::MAX)
        .read_to_vec()
        .map_err(|e| cannot(e.to_string()))?;
    Ok(Got { status, body })
}
