//! Peer identity module

use rustls::Certificate as RustlsCert;

pub struct Identity {
    pub cert: RustlsCert,
}
