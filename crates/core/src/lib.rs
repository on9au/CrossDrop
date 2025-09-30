//! CrossDrop core library.

pub mod identity;

use quinn::Endpoint;

pub struct Core {
    endpoint: Endpoint,
    port: u16,
}

impl Core {
    pub async fn new() -> anyhow::Result<Self> {
        todo!()
    }
}
