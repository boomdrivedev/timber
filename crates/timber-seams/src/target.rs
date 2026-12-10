//! A target: where an installation runs, converged by its own reconciler
//! on the version its channel names.

use serde::{Deserialize, Serialize};

use crate::{ChannelId, Digest, SeamResult, TargetProfile, Version};

text! {
    /// An installation, by name.
    InstallationName
}

/// One target, the channel it follows with its component
/// (a-channel-is-its-component-and-its-name), whether it waits for an
/// approver rather than moving on its own
/// (a-channel-moves-only-from-the-version-it-is-at,
/// an-environment-that-waits-converges-only-by-a-promotion), and the
/// target's own settings as the policy answered them, its `target`
/// table's one key's table as written (timber-keeps-no-credential).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Installation {
    pub name: InstallationName,
    pub channel: ChannelId,
    pub waits: bool,
    pub settings: serde_json::Value,
}

/// The head of an installation's channel as the core read it from the
/// chain: the digest of the index its head promotion moved to, or
/// absent naming the channel where the chain holds none
/// (a-channels-head-is-read-from-its-chain). A target that is pushed to
/// answers it; one that pulls answers what its own reading of the
/// channel gives.
pub type Head<'a> = &'a dyn Fn() -> SeamResult<Digest>;

/// An index, its version, and the version's tag, which the core made
/// once it verified the claims it was told to require
/// (a-reconciler-verifies-before-every-apply); a profile is handed one
/// and never makes one. The tag is the version's name in the shared
/// history, the component's prefix followed by the version, as its
/// publish claimed it
/// (the-version-is-derived-and-claimed-before-anything-is-packed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verified {
    index: Digest,
    version: Version,
    tag: String,
}

impl Verified {
    /// Made by the core alone, after its verify
    /// (a-reconciler-verifies-before-every-apply).
    pub fn new(index: Digest, version: Version, tag: impl Into<String>) -> Self {
        Verified {
            index,
            version,
            tag: tag.into(),
        }
    }

    pub fn index(&self) -> &Digest {
        &self.index
    }

    pub fn version(&self) -> &Version {
        &self.version
    }

    /// The version's name in the shared history, the tag its publish
    /// claimed
    /// (the-version-is-derived-and-claimed-before-anything-is-packed).
    pub fn tag(&self) -> &str {
        &self.tag
    }
}

/// What an installation runs, by digest, and when it last converged, as
/// an RFC 3339 time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Running {
    pub digest: Digest,
    pub converged_at: String,
}

/// A target reads no setting but its own: a key of the installation's
/// settings it does not read answers unreadable naming it, so no
/// credential sits where the policy is written
/// (timber-keeps-no-credential). A target that can hold no marker of the
/// digest it applied answers current and report unreadable with the
/// reason, never a digest and never converged.
pub trait Target {
    /// The digest `installation`'s channel names, given `head`, the head
    /// the core read from its chain; absent when the channel is empty.
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest>;

    /// The digest `installation` runs; unreadable with the reason when its
    /// state cannot be read, or where the target holds no marker of what
    /// it applied, never a guess.
    fn current(&self, installation: &Installation) -> SeamResult<Digest>;

    /// `installation` converged on `version`, which the reconciler has
    /// verified (a-reconciler-verifies-before-every-apply), or what
    /// stopped it.
    fn apply(&self, installation: &Installation, version: &Verified) -> SeamResult<()>;

    /// What `installation` runs and when it last converged, recorded
    /// where every asker reads it; unreadable with the reason where the
    /// target holds no marker of what it applied.
    fn report(&self, installation: &Installation) -> SeamResult<Running>;
}

/// The binding's one maker of targets from the repository's definitions
/// (timber-meets-each-system-through-an-adapter).
pub trait Adapters {
    /// A target that applies through `definition`, the repository's
    /// definition of the adapter `name` as written, or unreadable naming
    /// the definition's table and what it cannot read; asked before any
    /// target is.
    fn defined(
        &self,
        name: &TargetProfile,
        definition: &serde_json::Value,
    ) -> SeamResult<Box<dyn Target>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{round_trip, ChannelName, ComponentName};
    use serde_json::json;

    #[test]
    fn every_type_round_trips_through_json() {
        round_trip(InstallationName::new("production"));
        round_trip(Installation {
            name: InstallationName::new("production"),
            channel: ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("stable")),
            waits: true,
            settings: json!({ "at": "a place of its own", "outputs": ["site"] }),
        });
        let verified = Verified::new(Digest::of(b"index"), Version::new("1.0.0"), "v1.0.0");
        assert_eq!(verified.index(), &Digest::of(b"index"));
        assert_eq!(verified.version(), &Version::new("1.0.0"));
        assert_eq!(verified.tag(), "v1.0.0");
        round_trip(verified);
        round_trip(Running {
            digest: Digest::of(b"index"),
            converged_at: "2026-10-23T09:00:00Z".into(),
        });
    }
}
