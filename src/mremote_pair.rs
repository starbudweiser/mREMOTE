//! mREMOTE : chiffrement des connexions directes par adresse IP.
//!
//! RustDesk ne les chiffre pas (la clé de l'hôte lui vient du serveur). Ici :
//! 1. le contrôleur s'engage sur sa clé éphémère (empreinte seulement) ;
//! 2. l'hôte envoie sa clé d'identité, sa clé éphémère et une signature ;
//! 3. le contrôleur dévoile sa clé, l'hôte vérifie l'engagement.
//! Les deux côtés en tirent les clés de session et un code à 6 chiffres. L'engagement empêche un
//! intercepteur de choisir ses clés pour fabriquer le même code des deux côtés : il n'a qu'une
//! chance sur un million par essai.
//! Le contrôleur mémorise la clé d'identité de l'hôte après confirmation du code.

use hbb_common::{
    anyhow::anyhow,
    bail,
    bytes::Bytes,
    config::{Config, LocalConfig},
    sha2::{Digest, Sha256},
    sodiumoxide::{
        crypto::{kx, secretbox, sign},
        randombytes::randombytes,
    },
    tcp, timeout, ResultType, Stream,
};
use std::{collections::HashMap, net::IpAddr, sync::Mutex, time::SystemTime};

const MAGIC: &[u8] = b"mREMOTE-pair-1";
const NONCE: usize = 32;
const TIMEOUT_MS: u64 = 10_000;
/// Un code affiché reste en place au moins ce temps, pour qu'on ne puisse pas le faire défiler.
const CODE_HOLD_SECS: u64 = 30;
pub const OPTION_PAIRING: &str = "mremote-pairing";
const OPTION_TRUSTED: &str = "mremote-trusted-hosts";

lazy_static::lazy_static! {
    static ref LAST_CODE: Mutex<HashMap<String, String>> = Default::default();
}

pub struct Outcome {
    pub key: secretbox::Key,
    pub code: String,
    pub host_identity: Vec<u8>,
    pub client_eph: Vec<u8>,
    pub host_eph: Vec<u8>,
}

fn hash(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for part in parts {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part);
    }
    h.finalize().into()
}

fn split<'a>(data: &'a [u8], sizes: &[usize]) -> ResultType<Vec<&'a [u8]>> {
    if data.len() != MAGIC.len() + sizes.iter().sum::<usize>() || !data.starts_with(MAGIC) {
        bail!("mremote_pair_refused");
    }
    let mut rest = &data[MAGIC.len()..];
    Ok(sizes
        .iter()
        .map(|n| {
            let (head, tail) = rest.split_at(*n);
            rest = tail;
            head
        })
        .collect())
}

fn join(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

fn outcome(
    shared: &[u8],
    commit: &[u8],
    host_identity: &[u8],
    host_eph: &[u8],
    host_nonce: &[u8],
    client_eph: &[u8],
    client_nonce: &[u8],
) -> Outcome {
    let transcript = hash(&[
        commit,
        host_identity,
        host_eph,
        host_nonce,
        client_eph,
        client_nonce,
    ]);
    let code = hash(&[b"code", &transcript]);
    let mut n = [0u8; 8];
    n.copy_from_slice(&code[..8]);
    let n = u64::from_le_bytes(n) % 1_000_000;
    Outcome {
        key: secretbox::Key(hash(&[b"key", shared, &transcript])),
        code: format!("{:03} {:03}", n / 1000, n % 1000),
        host_identity: host_identity.to_vec(),
        client_eph: client_eph.to_vec(),
        host_eph: host_eph.to_vec(),
    }
}

pub struct ClientStart {
    pk: kx::PublicKey,
    sk: kx::SecretKey,
    nonce: Vec<u8>,
    commit: [u8; 32],
}

pub fn client_hello() -> (ClientStart, Vec<u8>) {
    let (pk, sk) = kx::gen_keypair();
    let nonce = randombytes(NONCE);
    let commit = hash(&[b"commit", &pk.0, &nonce]);
    let msg = join(&[&commit]);
    (
        ClientStart {
            pk,
            sk,
            nonce,
            commit,
        },
        msg,
    )
}

pub struct HostStart {
    pk: kx::PublicKey,
    sk: kx::SecretKey,
    nonce: Vec<u8>,
    commit: Vec<u8>,
    identity: Vec<u8>,
}

pub fn host_reply(hello: &[u8], sk: &[u8], pk: &[u8]) -> ResultType<(HostStart, Vec<u8>)> {
    let commit = split(hello, &[32])?[0].to_vec();
    let sign_sk = sign::SecretKey::from_slice(sk).ok_or_else(|| anyhow!("identity key"))?;
    let (eph_pk, eph_sk) = kx::gen_keypair();
    let nonce = randombytes(NONCE);
    let signed = hash(&[b"host", &commit, pk, &eph_pk.0, &nonce]);
    let signature = sign::sign_detached(&signed, &sign_sk);
    let msg = join(&[pk, &eph_pk.0, &nonce, signature.as_ref()]);
    Ok((
        HostStart {
            pk: eph_pk,
            sk: eph_sk,
            nonce,
            commit,
            identity: pk.to_vec(),
        },
        msg,
    ))
}

pub fn client_finish(start: ClientStart, reply: &[u8]) -> ResultType<(Vec<u8>, Outcome)> {
    let parts = split(
        reply,
        &[sign::PUBLICKEYBYTES, kx::PUBLICKEYBYTES, NONCE, 64],
    )?;
    let (identity, host_eph, host_nonce) = (parts[0], parts[1], parts[2]);
    let sign_pk = sign::PublicKey::from_slice(identity).ok_or_else(|| anyhow!("identity key"))?;
    let signature =
        sign::Signature::from_bytes(parts[3]).map_err(|_| anyhow!("mremote_pair_refused"))?;
    let signed = hash(&[b"host", &start.commit, identity, host_eph, host_nonce]);
    if !sign::verify_detached(&signature, &signed, &sign_pk) {
        bail!("mremote_pair_refused");
    }
    let host_eph_pk =
        kx::PublicKey::from_slice(host_eph).ok_or_else(|| anyhow!("mremote_pair_refused"))?;
    let (rx, tx) = kx::client_session_keys(&start.pk, &start.sk, &host_eph_pk)
        .map_err(|_| anyhow!("mremote_pair_refused"))?;
    let shared = hash(&[&tx.0, &rx.0]);
    let result = outcome(
        &shared,
        &start.commit,
        identity,
        host_eph,
        host_nonce,
        &start.pk.0,
        &start.nonce,
    );
    Ok((join(&[&start.pk.0, &start.nonce]), result))
}

pub fn host_finish(start: HostStart, reveal: &[u8]) -> ResultType<Outcome> {
    let parts = split(reveal, &[kx::PUBLICKEYBYTES, NONCE])?;
    let (client_eph, client_nonce) = (parts[0], parts[1]);
    if hash(&[b"commit", client_eph, client_nonce])[..] != start.commit[..] {
        bail!("mremote_pair_refused");
    }
    let client_pk =
        kx::PublicKey::from_slice(client_eph).ok_or_else(|| anyhow!("mremote_pair_refused"))?;
    let (rx, tx) = kx::server_session_keys(&start.pk, &start.sk, &client_pk)
        .map_err(|_| anyhow!("mremote_pair_refused"))?;
    // Même ordre que chez le contrôleur : son sens d'envoi d'abord.
    let shared = hash(&[&rx.0, &tx.0]);
    Ok(outcome(
        &shared,
        &start.commit,
        &start.identity,
        &start.pk.0,
        &start.nonce,
        client_eph,
        client_nonce,
    ))
}

async fn receive(stream: &mut Stream) -> ResultType<Vec<u8>> {
    match stream.next_timeout(TIMEOUT_MS).await {
        Some(Ok(bytes)) => Ok(bytes.to_vec()),
        _ => bail!("mremote_pair_refused"),
    }
}

async fn send(stream: &mut Stream, msg: Vec<u8>) -> ResultType<()> {
    timeout(TIMEOUT_MS, stream.send_bytes(Bytes::from(msg))).await??;
    Ok(())
}

/// Les deux sens ont des clés distinctes (dérivation de RustDesk).
fn secure(stream: &mut Stream, result: &Outcome, is_client: bool) -> ResultType<()> {
    stream.set_negotiated_key(
        result.key.clone(),
        is_client,
        &tcp::KxTranscript {
            initiator_pk: &result.client_eph,
            responder_pk: &result.host_eph,
            advertised: tcp::KX_VERSION_LATEST,
            picked: tcp::KX_VERSION_LATEST,
        },
    )
}

async fn client_exchange(stream: &mut Stream) -> ResultType<Outcome> {
    let (start, hello) = client_hello();
    send(stream, hello).await?;
    let reply = receive(stream).await?;
    let (reveal, result) = client_finish(start, &reply)?;
    send(stream, reveal).await?;
    secure(stream, &result, true)?;
    Ok(result)
}

async fn host_exchange(stream: &mut Stream, sk: &[u8], pk: &[u8]) -> ResultType<Outcome> {
    let hello = receive(stream).await?;
    let (start, reply) = host_reply(&hello, sk, pk)?;
    send(stream, reply).await?;
    let reveal = receive(stream).await?;
    let result = host_finish(start, &reveal)?;
    secure(stream, &result, false)?;
    Ok(result)
}

/// Côté contrôleur. Rend la clé d'identité de l'hôte ; le code se lit avec [`last_code`].
pub async fn client(stream: &mut Stream, peer: &str) -> ResultType<Vec<u8>> {
    let result = client_exchange(stream).await?;
    LAST_CODE
        .lock()
        .unwrap()
        .insert(peer.to_owned(), result.code.clone());
    Ok(result.host_identity)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// Côté hôte. Publie le code pour l'écran d'accueil : « code|adresse|heure ».
pub async fn host(stream: &mut Stream, from: IpAddr) -> ResultType<()> {
    let (sk, pk) = Config::get_key_pair();
    let result = host_exchange(stream, &sk, &pk).await?;
    let shown = Config::get_option(OPTION_PAIRING);
    let shown_at: u64 = shown
        .rsplit('|')
        .next()
        .and_then(|t| t.parse().ok())
        .unwrap_or_default();
    if now().saturating_sub(shown_at) >= CODE_HOLD_SECS {
        Config::set_option(
            OPTION_PAIRING.to_owned(),
            format!("{}|{}|{}", result.code, from, now()),
        );
    }
    Ok(())
}

pub fn last_code(peer: &str) -> String {
    LAST_CODE
        .lock()
        .unwrap()
        .get(peer)
        .cloned()
        .unwrap_or_default()
}

fn trusted_hosts() -> HashMap<String, String> {
    hbb_common::serde_json::from_str(&LocalConfig::get_option(OPTION_TRUSTED)).unwrap_or_default()
}

#[derive(Debug, PartialEq)]
pub enum Trust {
    Known,
    New,
    /// Cette adresse répondait avec une autre clé.
    Changed,
}

fn judge(hosts: &HashMap<String, String>, peer: &str, identity: &str) -> Trust {
    match hosts.get(peer) {
        Some(known) if known == identity => Trust::Known,
        Some(_) => Trust::Changed,
        // Machine déjà confirmée sous une autre adresse (réseau local puis VPN).
        None if hosts.values().any(|known| known == identity) => Trust::Known,
        None => Trust::New,
    }
}

/// Sans serveur, un identifiant RustDesk ne mène nulle part : un appareil trouvé sur le réseau est désigné
/// par son adresse. Un nombre seul serait même lu comme une adresse IP d'Internet.
pub fn lan_peer_id(announced: String, from: IpAddr) -> String {
    if crate::is_rustdesk() {
        announced
    } else {
        from.to_string()
    }
}

/// Vrai si cette entrée de la découverte locale permet de joindre l'appareil (écarte les anciens identifiants).
pub fn is_lan_id_usable(id: &str) -> bool {
    crate::is_rustdesk() || id.parse::<IpAddr>().is_ok()
}

pub fn trust_of(peer: &str, identity: &[u8]) -> Trust {
    judge(&trusted_hosts(), peer, &crate::encode64(identity))
}

pub fn remember(peer: &str, identity: &[u8]) {
    let mut hosts = trusted_hosts();
    hosts.insert(peer.to_owned(), crate::encode64(identity));
    if let Ok(json) = hbb_common::serde_json::to_string(&hosts) {
        LocalConfig::set_option(OPTION_TRUSTED.to_owned(), json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbb_common::{tcp::FramedStream, tokio};

    fn identity() -> (Vec<u8>, Vec<u8>) {
        let (pk, sk) = sign::gen_keypair();
        (sk.0.to_vec(), pk.0.to_vec())
    }

    #[test]
    fn both_sides_get_the_same_key_and_code() {
        let (sk, pk) = identity();
        let (client, hello) = client_hello();
        let (host, reply) = host_reply(&hello, &sk, &pk).unwrap();
        let (reveal, at_client) = client_finish(client, &reply).unwrap();
        let at_host = host_finish(host, &reveal).unwrap();
        assert_eq!(at_client.key.0, at_host.key.0);
        assert_eq!(at_client.code, at_host.code);
        assert_eq!(at_client.code.len(), 7);
        assert_eq!(at_client.host_identity, pk);
    }

    #[test]
    fn a_reply_with_a_swapped_key_is_refused() {
        let (sk, pk) = identity();
        let (client, hello) = client_hello();
        let (_, mut reply) = host_reply(&hello, &sk, &pk).unwrap();
        let eph = MAGIC.len() + sign::PUBLICKEYBYTES;
        reply[eph] ^= 1;
        assert!(client_finish(client, &reply).is_err());
    }

    #[test]
    fn a_reveal_that_breaks_the_commitment_is_refused() {
        let (sk, pk) = identity();
        let (client, hello) = client_hello();
        let (host, reply) = host_reply(&hello, &sk, &pk).unwrap();
        let (mut reveal, _) = client_finish(client, &reply).unwrap();
        *reveal.last_mut().unwrap() ^= 1;
        assert!(host_finish(host, &reveal).is_err());
    }

    #[test]
    fn a_plain_rustdesk_message_is_refused() {
        let (sk, pk) = identity();
        assert!(host_reply(b"\x0a\x04test", &sk, &pk).is_err());
        assert!(host_reply(b"", &sk, &pk).is_err());
    }

    #[test]
    fn a_device_found_on_the_network_is_named_by_its_address() {
        *hbb_common::config::APP_NAME.write().unwrap() = "mREMOTE".to_owned();
        let from: IpAddr = "192.0.2.10".parse().unwrap();
        assert_eq!(lan_peer_id("123456789".to_owned(), from), "192.0.2.10");
        assert!(is_lan_id_usable("192.0.2.10"));
        assert!(!is_lan_id_usable("123456789"));
    }

    #[test]
    fn a_new_key_on_a_known_address_is_flagged() {
        let mut hosts = HashMap::new();
        assert_eq!(judge(&hosts, "a", "k1"), Trust::New);
        hosts.insert("a".to_owned(), "k1".to_owned());
        assert_eq!(judge(&hosts, "a", "k1"), Trust::Known);
        assert_eq!(judge(&hosts, "vpn", "k1"), Trust::Known);
        assert_eq!(judge(&hosts, "a", "k2"), Trust::Changed);
    }

    #[tokio::test]
    async fn traffic_is_encrypted_both_ways_over_tcp() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let host = tokio::spawn(async move {
            let (socket, peer) = listener.accept().await.unwrap();
            let mut stream = Stream::Tcp(FramedStream::from(socket, peer));
            let (sk, pk) = identity();
            let result = host_exchange(&mut stream, &sk, &pk).await.unwrap();
            assert!(stream.is_secured());
            let got = receive(&mut stream).await.unwrap();
            send(&mut stream, b"unused".to_vec()).await.unwrap();
            stream.send_raw(got.clone()).await.unwrap();
            (result.code, got)
        });
        let socket = tokio::net::TcpStream::connect(addr).await.unwrap();
        let mut stream = Stream::Tcp(FramedStream::from(socket, addr));
        let result = client_exchange(&mut stream).await.unwrap();
        assert!(stream.is_secured());
        stream.send_raw(b"mot de passe".to_vec()).await.unwrap();
        // Le message « unused » part en clair : il ne doit pas passer pour un message chiffré.
        assert!(stream.next_timeout(TIMEOUT_MS).await.unwrap().is_err());
        let (code, got) = host.await.unwrap();
        assert_eq!(code, result.code);
        assert_eq!(got, b"mot de passe");
    }
}
