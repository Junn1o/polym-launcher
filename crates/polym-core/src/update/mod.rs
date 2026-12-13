pub mod manifest;
pub mod verify;

pub use manifest::{Available, Decision, Manifest, ManifestError, Offer, Package, Target, build, decide, parse};
pub use verify::{SignatureError, UPDATE_PUBKEY, verify};
