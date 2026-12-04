use crate::Error;
use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io;
use tokio::net::TcpStream;
use tokio_rustls::rustls::{self, ClientConfig};
use tokio_rustls::rustls::crypto::{aws_lc_rs::{self, kx_group}, CryptoProvider};
use tokio_rustls::TlsConnector;
use util::HostName;

pub use tokio_rustls::client::TlsStream as Stream;

/// A TLS client.
#[derive(Clone)]
pub struct Client {
    config: Arc<ClientConfig>
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("tls client config")
    }
}

impl Client {
    /// Create a new TLS client.
    pub fn new(config: &crate::Config) -> Result<Self, Error> {
        let mut root_store = rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS
                .iter()
                .map(|ta| {
                    rustls::pki_types::TrustAnchor {
                        subject: ta.subject.clone(),
                        subject_public_key_info: ta.subject_public_key_info.clone(),
                        name_constraints: ta.name_constraints.clone(),
                    }
                })
                .collect()
        };

        if let Some(certs) = &config.server.trust {
            for c in certs.iter() {
                root_store.add(c.clone())?
            }
        }

        // Key exchange groups in order of preference.
        let provider = CryptoProvider {
            kx_groups: vec![
                kx_group::X25519MLKEM768,
                kx_group::X25519,
                kx_group::SECP256R1,
                kx_group::SECP384R1
            ],
            ..aws_lc_rs::default_provider()
        };

        let cfg = ClientConfig::builder_with_provider(Arc::new(provider))
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .with_root_certificates(root_store)
            .with_no_client_auth();

        Ok(Client { config: Arc::new(cfg) })
    }

    /// Connect with this client to the given address.
    ///
    /// Server name is checked against the given hostname.
    pub async fn connect(&self, addr: SocketAddr, hostname: &HostName) -> io::Result<Stream<TcpStream>> {
        let conn = TlsConnector::from(self.config.clone());
        let sock = TcpStream::connect(&addr).await?;
        conn.connect(hostname.as_server_name().clone(), sock).await
    }

    /// Connect to any of the given addresses.
    ///
    /// Server name is checked against the given hostname.
    pub async fn connect_any<I>(&self, iter: I, hostname: &HostName) -> io::Result<Stream<TcpStream>>
    where
        I: Iterator<Item = SocketAddr>
    {
        let host: &str = hostname.as_str();

        for addr in iter {
            match self.connect(addr, hostname).await {
                Ok(s)  => return Ok(s),
                Err(e) => log::debug!("failed to connect to {} ({}): {}", addr, host, e)
            }
        }

        let msg = format!("could not connect to any address of {}", host);
        Err(io::Error::new(io::ErrorKind::AddrNotAvailable, msg))
    }
}

#[cfg(test)]
mod tests {
    use super::Client;
    use crate::Config;
    use tokio_rustls::rustls::NamedGroup;
    use util::HostName;

    #[test]
    fn post_quantum_key_exchange_is_offered_first() {
        let host   = HostName::try_from("gateway.example.com").unwrap();
        let config = Config::new(sealed_boxes::gen_secret_key(), host, 443);
        let client = Client::new(&config).unwrap();
        let groups = &client.config.crypto_provider().kx_groups;
        assert_eq!(groups[0].name(), NamedGroup::X25519MLKEM768);
    }
}
