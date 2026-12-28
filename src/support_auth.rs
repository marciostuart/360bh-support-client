use hbb_common::{
    anyhow::{anyhow, bail},
    base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine as _},
    config::{LocalConfig, Config},
    password_security::{decrypt_str_or_original, encrypt_str_or_original},
    sodiumoxide::{crypto::sign, randombytes::randombytes},
    ResultType,
};
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PUBLIC_KEY: [u8; 32] = [
    0x33,0xda,0xd2,0x31,0x66,0xde,0x58,0x2c,0x60,0x7c,0x49,0x2b,0xcd,0x8b,0xbd,0x98,
    0x08,0xfb,0xe0,0x15,0xcd,0x9e,0x08,0xc6,0x74,0xf1,0x37,0xc1,0xb7,0x51,0x7d,0x99,
];
const TOKEN_OPTION: &str = "360bh-agent-credential";
const PROOF_CONTEXT: &[u8] = b"360bh-agent-proof-v1\n";

pub fn challenge() -> Vec<u8> { randombytes(32) }

pub fn set_token(token: &str) {
    if token.is_empty() {
        LocalConfig::set_option(TOKEN_OPTION.to_owned(), String::new());
    } else if token.len() == 43 && token.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
        let encrypted = encrypt_str_or_original(token, "00", 128);
        if encrypted != token && encrypted.starts_with("00") {
            LocalConfig::set_option(TOKEN_OPTION.to_owned(), encrypted);
        }
    }
}
fn token() -> Option<String> {
    let stored = LocalConfig::get_option_from_file(TOKEN_OPTION);
    let (plain, ok, _) = decrypt_str_or_original(&stored, "00");
    if ok && plain.len() == 43 { Some(plain) } else { None }
}
pub fn has_token() -> bool { token().is_some() }

#[derive(Serialize, Deserialize)]
struct Envelope { payload: String, signature: String, #[serde(default)] proof: String }
#[derive(Deserialize)]
struct Claims {
    v: u32, agent: u64, target: String, challenge: String, agent_key: String,
    iat: u64, exp: u64, jti: String,
}
fn proof_bytes(payload: &[u8]) -> Vec<u8> {
    [PROOF_CONTEXT, payload].concat()
}
pub async fn acquire(target: &str, challenge: &[u8]) -> ResultType<Vec<u8>> {
    if challenge.len() != 32 { bail!("Desafio de suporte inválido"); }
    let credential = token().ok_or_else(|| anyhow!("Entre como agente 360BH nas configurações do aplicativo."))?;
    let _ = hbb_common::sodiumoxide::init();
    let (pk, sk) = sign::gen_keypair();
    let client = reqwest::Client::builder().timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none()).build()?;
    let res = client.post("https://suporte.360bh.cloud/agentes/api/ticket")
        .bearer_auth(credential).json(&serde_json::json!({
            "target": target, "challenge": B64.encode(challenge), "agent_key": B64.encode(pk.0)
        })).send().await?;
    if !res.status().is_success() { bail!("Credencial de agente inválida ou expirada. Gere outra no portal 360BH."); }
    let mut envelope: Envelope = res.json().await?;
    let payload = B64.decode(&envelope.payload)?;
    envelope.proof = B64.encode(sign::sign_detached(&proof_bytes(&payload), &sk).to_bytes());
    Ok(serde_json::to_vec(&envelope)?)
}
pub fn verify(wire: &[u8], challenge: &[u8]) -> bool {
    fn check(wire: &[u8], challenge: &[u8]) -> Option<()> {
        if wire.len() > 4096 || challenge.len() != 32 { return None; }
        let _ = hbb_common::sodiumoxide::init();
        let env: Envelope = serde_json::from_slice(wire).ok()?;
        let payload = B64.decode(env.payload).ok()?;
        let sig = sign::Signature::from_bytes(&B64.decode(env.signature).ok()?).ok()?;
        if !sign::verify_detached(&sig, &payload, &sign::PublicKey(PUBLIC_KEY)) { return None; }
        let c: Claims = serde_json::from_slice(&payload).ok()?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        if c.v != 1 || c.agent == 0 || c.jti.len() < 20 || c.target != Config::get_id()
            || B64.decode(c.challenge).ok()? != challenge || c.iat > now + 15
            || c.exp <= now || c.exp <= c.iat || c.exp - c.iat > 90 { return None; }
        let pk = sign::PublicKey::from_slice(&B64.decode(c.agent_key).ok()?)?;
        let proof = sign::Signature::from_bytes(&B64.decode(env.proof).ok()?).ok()?;
        if !sign::verify_detached(&proof, &proof_bytes(&payload), &pk) { return None; }
        Some(())
    }
    check(wire, challenge).is_some()
}
