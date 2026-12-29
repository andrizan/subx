//! The one place HTTP clients come from.

use reqwest::ClientBuilder;

/// A client builder with TLS ready. Servers are checked against the certificates
/// the operating system trusts.
///
/// reqwest is built without a crypto provider (see Cargo.toml) and panics on
/// `Client::new()` when none is installed, so clippy.toml forbids going around this.
///
/// rustls marks ring deprecated only for its lack of post-quantum algorithms.
#[allow(clippy::disallowed_methods, deprecated)]
pub fn client() -> ClientBuilder {
    // An error only says that a provider is already installed.
    let _ = rustls::crypto::ring::default_provider().install_default();
    ClientBuilder::new()
}

#[cfg(test)]
mod tests {
    #[test]
    fn clients_build_more_than_once() {
        for _ in 0..2 {
            super::client().build().unwrap();
        }
    }
}
