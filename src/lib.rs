//! Shared device, job and registration components for programs that use Pylon.
//!
//! A station is a device host. Its entity also carries the Ankurah Commons' application
//! `Principal` and `KeyOwnership`; authority is expressed by the Commons' `Grant` records.
//! Scopes and scope membership likewise use the Commons' components.
//!
//! Each component names its checked-in `.evpack` definitions. Ankurah installs them on first
//! use, so applications need no model list or seeding step. The Commons' envelope carries
//! component and property entity IDs without assigning permanent numeric property keys.

pub mod authority;
pub mod catalog;
pub mod devices;
pub mod jobs;
pub mod mime_type;
pub mod name;
pub mod nodes;
pub mod public_key;
pub mod registry;
pub mod replies;
pub mod requests;
mod stored_forms;
