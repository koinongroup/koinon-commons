use ankurah::Component;
use serde::{Deserialize, Serialize};

/// What a file is, as one word in snake case, such as `toggl_detailed_csv` or
/// `quickbooks_online_invoices_csv`.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "file_format.evpack")]
#[component(no_ffi)]
pub struct FileFormat {
    #[active_type(LWW)]
    pub file_format: String,
}
