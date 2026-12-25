//! Shared device, job and registration components for programs that use Pylon.
//!
//! A station is a device host. Its entity also carries the Ankurah Commons' application
//! `Principal` and `KeyOwnership`; authority is expressed by the Commons' `Grant` records.
//! Scopes and scope membership likewise use the Commons' components.
//!
//! For a tool that records time, [`work`] holds worked time and the project it belongs to,
//! [`billing`] what it is billed at and to whom, [`identity`] where a principal or another party
//! receives email, and [`records`] what a record of any kind can say about itself, such as when it
//! was and which file it came from or went to. In these, a space is a scope that carries
//! [`scopes::Space`], and a project is a scope within it. A space names its owner in the Ankurah
//! Commons' `Ownership`, and so does each project and each record in it.
//!
//! Each component names its checked-in `.evpack` definitions. Ankurah installs them on first
//! use, so applications need no model list or seeding step. Ankurah Stream carries
//! component and property entity IDs without assigning permanent numeric property keys.

pub mod authority;
pub mod billing;
pub mod catalog;
pub mod devices;
pub mod identity;
pub mod jobs;
pub mod mime_type;
pub mod name;
pub mod nodes;
pub mod public_key;
pub mod records;
pub mod registry;
pub mod replies;
pub mod requests;
pub mod scopes;
mod stored_forms;
pub mod work;
