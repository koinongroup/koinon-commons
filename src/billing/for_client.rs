use ankurah::{property::Ref, Component};
use serde::{Deserialize, Serialize};

use super::Client;

/// The client that a project, or a rate, is for. None once it is for no client.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "for_client.evpack")]
#[component(no_ffi)]
pub struct ForClient {
    #[active_type(LWW)]
    pub client: Option<Ref<Client>>,
}
