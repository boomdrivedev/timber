//! One group per part of the core, each named for the core module the
//! plan has build it, over the one
//! [`FakeWorld`](crate::world::FakeWorld); the surfaces' group over a
//! surface. The core's `promotion` module's group is promotion, and the
//! drive store's group is `drive_store`.

pub mod after;
pub mod apply;
pub mod cache;
pub mod check;
pub mod copy;
pub mod follow;
pub mod layouts;
pub mod naming;
pub mod promotion;
pub mod publish;
pub mod record;
pub mod status;
pub mod surfaces;
pub mod verify;
pub mod version;
pub mod version_stores;
