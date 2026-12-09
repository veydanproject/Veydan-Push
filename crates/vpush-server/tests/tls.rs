//! The TLS the server opens to the relays of the project offers the hybrid
//! post-quantum key exchange first, an X25519 share beside it. A process of
//! its own: it installs the default provider of the process, as `serve`
//! does at its start.

use rustls::crypto::CryptoProvider;
use rustls::NamedGroup;

#[test]
fn the_connections_to_the_relays_offer_the_hybrid_first() {
    vpush_server::serve::install_tls();
    let default = CryptoProvider::get_default().expect("installed");
    let groups: Vec<NamedGroup> = default.kx_groups.iter().map(|g| g.name()).collect();
    assert_eq!(groups.first(), Some(&NamedGroup::X25519MLKEM768), "{groups:?}");
    assert_eq!(groups.get(1), Some(&NamedGroup::X25519), "a server without ML-KEM answers in the same round trip");
}
