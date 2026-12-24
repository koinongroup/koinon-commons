//! What a record of any kind can say about itself, beside the Ankurah Commons' `records`: when it
//! was, what it points at, the file it came from or went to, and how a person marked it.
//!
//! The modules group the components by what they say. A caller names each component from
//! `records` itself, as `records::Span`.

mod files;
mod marks;
mod references;
mod times;

pub use files::*;
pub use marks::*;
pub use references::*;
pub use times::*;
