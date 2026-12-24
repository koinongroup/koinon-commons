use ankurah::Component;
use ankurah_commons::property::ContentRef;

/// The file that this record is of, or that the run on this entity read or wrote. It is named
/// by its content, as the SHA-256 and the length of its bytes, and not by a path.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "file.evpack")]
#[component(no_ffi)]
pub struct File {
    #[active_type(LWW)]
    pub file: ContentRef,
}
