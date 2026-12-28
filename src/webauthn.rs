use base64::engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Debug)]
pub struct VerifiedRegistration {
    pub credential_id_b64: String,
    pub public_key_x_b64: String,
    pub public_key_y_b64: String,
    pub sign_count: i64,
    pub aaguid: Option<String>,
}

#[derive(Debug)]
pub struct VerifiedAssertion {
    pub new_sign_count: i64,
}

#[derive(Debug, Deserialize)]
struct ClientData {
    #[serde(rename = "type")]
    kind: String,
    challenge: String,
    origin: String,
    #[serde(rename = "crossOrigin")]
    cross_origin: Option<bool>,
}

pub fn decode_b64url(raw: &str) -> Result<Vec<u8>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Empty base64url field".to_string());
    }
    URL_SAFE_NO_PAD
        .decode(trimmed)
        .or_else(|_| URL_SAFE.decode(trimmed))
        .map_err(|_| "Invalid base64url encoding".to_string())
}

fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    let out = h.finalize();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

fn format_aaguid(bytes: &[u8]) -> Option<String> {
    if bytes.len() != 16 || bytes.iter().all(|&b| b == 0) {
        return None;
    }
    let h = hex::encode(bytes);
    Some(format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    ))
}

fn pad_coord_32(raw: &[u8]) -> Result<[u8; 32], String> {
    if raw.is_empty() || raw.len() > 32 {
        return Err("Invalid EC2 coordinate length".to_string());
    }
    let mut out = [0u8; 32];
    out[32 - raw.len()..].copy_from_slice(raw);
    Ok(out)
}

fn verify_client_data(
    client_data_b64: &str,
    expected_type: &str,
    expected_challenge: &str,
    expected_origin: &str,
) -> Result<Vec<u8>, String> {
    let raw_bytes = decode_b64url(client_data_b64)?;
    if raw_bytes.len() > 8192 {
        return Err("clientDataJSON too large".to_string());
    }
    let parsed: ClientData =
        serde_json::from_slice(&raw_bytes).map_err(|_| "Invalid clientDataJSON".to_string())?;
    if parsed.kind != expected_type {
        return Err("WebAuthn clientData type mismatch".to_string());
    }
    if parsed.challenge != expected_challenge {
        return Err("WebAuthn challenge mismatch".to_string());
    }
    if parsed.origin != expected_origin {
        return Err(format!(
            "WebAuthn origin mismatch (expected {}, got {})",
            expected_origin, parsed.origin
        ));
    }
    if parsed.cross_origin == Some(true) {
        return Err("Cross-origin WebAuthn request rejected".to_string());
    }
    Ok(raw_bytes)
}

pub fn verify_registration_response(
    client_data_b64: &str,
    attestation_object_b64: &str,
    raw_id_b64: &str,
    expected_challenge: &str,
    expected_origin: &str,
    expected_rp_id: &str,
) -> Result<VerifiedRegistration, String> {
    let _ = verify_client_data(
        client_data_b64,
        "webauthn.create",
        expected_challenge,
        expected_origin,
    )?;

    let att_bytes = decode_b64url(attestation_object_b64)?;
    if att_bytes.len() > 65_536 {
        return Err("attestationObject too large".to_string());
    }
    let (att_val, _) = decode_cbor(&att_bytes, 0, 0)?;
    let auth_data = att_val
        .map_get_text("authData")
        .and_then(|v| v.as_bytes())
        .ok_or_else(|| "attestationObject missing authData".to_string())?;

    if auth_data.len() < 55 {
        return Err("authenticatorData too short for attestation".to_string());
    }

    let expected_rp_hash = sha256_bytes(expected_rp_id.as_bytes());
    if auth_data[0..32] != expected_rp_hash {
        return Err("WebAuthn rpIdHash mismatch".to_string());
    }

    let flags = auth_data[32];
    if (flags & 0x01) == 0 {
        return Err("User presence flag (UP) not set".to_string());
    }
    if (flags & 0x04) == 0 {
        return Err("User verification flag (UV) not set".to_string());
    }
    if (flags & 0x40) == 0 {
        return Err("Attested credential data flag (AT) not set".to_string());
    }

    let sign_count = u32::from_be_bytes([
        auth_data[33],
        auth_data[34],
        auth_data[35],
        auth_data[36],
    ]) as i64;

    let aaguid = format_aaguid(&auth_data[37..53]);
    let cred_id_len = u16::from_be_bytes([auth_data[53], auth_data[54]]) as usize;
    if cred_id_len == 0 || cred_id_len > 1023 || 55 + cred_id_len >= auth_data.len() {
        return Err("Invalid credentialId length in authenticatorData".to_string());
    }

    let cred_id_bytes = &auth_data[55..55 + cred_id_len];
    let cred_id_b64 = URL_SAFE_NO_PAD.encode(cred_id_bytes);
    if !raw_id_b64.trim().is_empty() {
        let provided_raw = decode_b64url(raw_id_b64)?;
        if provided_raw != cred_id_bytes {
            return Err("credential rawId does not match authenticatorData".to_string());
        }
    }

    let cose_offset = 55 + cred_id_len;
    let (cose_val, _) = decode_cbor(auth_data, cose_offset, 0)?;

    let kty = cose_val.map_get_int(1).and_then(|v| v.as_int());
    let alg = cose_val.map_get_int(3).and_then(|v| v.as_int());
    let crv = cose_val.map_get_int(-1).and_then(|v| v.as_int());
    let x_raw = cose_val.map_get_int(-2).and_then(|v| v.as_bytes());
    let y_raw = cose_val.map_get_int(-3).and_then(|v| v.as_bytes());

    if kty != Some(2) || alg != Some(-7) || crv != Some(1) {
        return Err("Unsupported passkey algorithm (ES256 / P-256 required)".to_string());
    }
    let (Some(x_raw), Some(y_raw)) = (x_raw, y_raw) else {
        return Err("Missing P-256 public key coordinates".to_string());
    };

    let x = pad_coord_32(x_raw)?;
    let y = pad_coord_32(y_raw)?;

    // Validate point lies on P-256 curve
    let mut sec1 = [0u8; 65];
    sec1[0] = 0x04;
    sec1[1..33].copy_from_slice(&x);
    sec1[33..65].copy_from_slice(&y);
    VerifyingKey::from_sec1_bytes(&sec1).map_err(|_| "Invalid P-256 public key".to_string())?;

    Ok(VerifiedRegistration {
        credential_id_b64: cred_id_b64,
        public_key_x_b64: URL_SAFE_NO_PAD.encode(x),
        public_key_y_b64: URL_SAFE_NO_PAD.encode(y),
        sign_count,
        aaguid,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn verify_assertion_response(
    client_data_b64: &str,
    authenticator_data_b64: &str,
    signature_b64: &str,
    stored_x_b64: &str,
    stored_y_b64: &str,
    stored_sign_count: i64,
    expected_challenge: &str,
    expected_origin: &str,
    expected_rp_id: &str,
) -> Result<VerifiedAssertion, String> {
    let client_data_bytes = verify_client_data(
        client_data_b64,
        "webauthn.get",
        expected_challenge,
        expected_origin,
    )?;

    let auth_data = decode_b64url(authenticator_data_b64)?;
    if auth_data.len() < 37 || auth_data.len() > 16_384 {
        return Err("Invalid authenticatorData length".to_string());
    }

    let expected_rp_hash = sha256_bytes(expected_rp_id.as_bytes());
    if auth_data[0..32] != expected_rp_hash {
        return Err("WebAuthn rpIdHash mismatch".to_string());
    }

    let flags = auth_data[32];
    if (flags & 0x01) == 0 {
        return Err("User presence flag (UP) not set".to_string());
    }
    if (flags & 0x04) == 0 {
        return Err("User verification flag (UV) not set".to_string());
    }

    let new_sign_count = u32::from_be_bytes([
        auth_data[33],
        auth_data[34],
        auth_data[35],
        auth_data[36],
    ]) as i64;

    // Apple iCloud Keychain synced passkeys keep sign_count = 0.
    // Only enforce strict monotonic increment when either side is non-zero.
    if (stored_sign_count > 0 || new_sign_count > 0) && new_sign_count <= stored_sign_count {
        return Err("Authenticator signCount replay detected".to_string());
    }

    let x_vec = decode_b64url(stored_x_b64)?;
    let y_vec = decode_b64url(stored_y_b64)?;
    let x = pad_coord_32(&x_vec)?;
    let y = pad_coord_32(&y_vec)?;
    let mut sec1 = [0u8; 65];
    sec1[0] = 0x04;
    sec1[1..33].copy_from_slice(&x);
    sec1[33..65].copy_from_slice(&y);
    let verifying_key = VerifyingKey::from_sec1_bytes(&sec1)
        .map_err(|_| "Corrupted stored passkey".to_string())?;

    let sig_bytes = decode_b64url(signature_b64)?;
    let parsed_sig =
        Signature::from_der(&sig_bytes).map_err(|_| "Invalid DER ECDSA signature".to_string())?;
    let normalized_sig = parsed_sig.normalize_s().unwrap_or(parsed_sig);

    let client_data_hash = sha256_bytes(&client_data_bytes);
    let mut signed_msg = Vec::with_capacity(auth_data.len() + 32);
    signed_msg.extend_from_slice(&auth_data);
    signed_msg.extend_from_slice(&client_data_hash);

    verifying_key
        .verify(&signed_msg, &normalized_sig)
        .map_err(|_| "Passkey signature verification failed".to_string())?;

    Ok(VerifiedAssertion { new_sign_count })
}

// =========================================================================
// Minimal RFC 8949 CBOR decoder (safe bounds & depth checks, zero extra deps)
// =========================================================================

#[derive(Debug)]
enum CborValue {
    Int(i64),
    Bytes(Vec<u8>),
    Text(String),
    #[allow(dead_code)]
    Array(Vec<CborValue>),
    Map(Vec<(CborValue, CborValue)>),
    Other,
}

impl CborValue {
    fn as_int(&self) -> Option<i64> {
        match self {
            CborValue::Int(n) => Some(*n),
            _ => None,
        }
    }

    fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            CborValue::Bytes(b) => Some(b.as_slice()),
            _ => None,
        }
    }

    fn map_get_text(&self, key: &str) -> Option<&CborValue> {
        let CborValue::Map(entries) = self else {
            return None;
        };
        entries.iter().find_map(|(k, v)| match k {
            CborValue::Text(s) if s == key => Some(v),
            _ => None,
        })
    }

    fn map_get_int(&self, key: i64) -> Option<&CborValue> {
        let CborValue::Map(entries) = self else {
            return None;
        };
        entries.iter().find_map(|(k, v)| match k {
            CborValue::Int(n) if *n == key => Some(v),
            _ => None,
        })
    }
}

fn read_cbor_arg(buf: &[u8], pos: usize, additional: u8) -> Result<(u64, usize), String> {
    match additional {
        0..=23 => Ok((additional as u64, pos)),
        24 => {
            if pos + 1 > buf.len() {
                return Err("CBOR unexpected EOF (u8)".to_string());
            }
            Ok((buf[pos] as u64, pos + 1))
        }
        25 => {
            if pos + 2 > buf.len() {
                return Err("CBOR unexpected EOF (u16)".to_string());
            }
            let val = u16::from_be_bytes([buf[pos], buf[pos + 1]]) as u64;
            Ok((val, pos + 2))
        }
        26 => {
            if pos + 4 > buf.len() {
                return Err("CBOR unexpected EOF (u32)".to_string());
            }
            let val =
                u32::from_be_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]]) as u64;
            Ok((val, pos + 4))
        }
        27 => {
            if pos + 8 > buf.len() {
                return Err("CBOR unexpected EOF (u64)".to_string());
            }
            let val = u64::from_be_bytes([
                buf[pos],
                buf[pos + 1],
                buf[pos + 2],
                buf[pos + 3],
                buf[pos + 4],
                buf[pos + 5],
                buf[pos + 6],
                buf[pos + 7],
            ]);
            Ok((val, pos + 8))
        }
        _ => Err("Unsupported CBOR additional info".to_string()),
    }
}

fn decode_cbor(buf: &[u8], pos: usize, depth: usize) -> Result<(CborValue, usize), String> {
    if depth > 16 {
        return Err("CBOR nesting limit exceeded".to_string());
    }
    if pos >= buf.len() {
        return Err("CBOR unexpected EOF".to_string());
    }
    let initial = buf[pos];
    let major = initial >> 5;
    let additional = initial & 0x1f;
    let next = pos + 1;

    match major {
        0 => {
            let (n, end) = read_cbor_arg(buf, next, additional)?;
            let signed = i64::try_from(n).map_err(|_| "CBOR integer overflow".to_string())?;
            Ok((CborValue::Int(signed), end))
        }
        1 => {
            let (n, end) = read_cbor_arg(buf, next, additional)?;
            let signed =
                i64::try_from(n).map_err(|_| "CBOR negative integer overflow".to_string())?;
            Ok((CborValue::Int(-1 - signed), end))
        }
        2 => {
            let (len, start) = read_cbor_arg(buf, next, additional)?;
            let len_usize = usize::try_from(len).map_err(|_| "CBOR length overflow".to_string())?;
            if len_usize > buf.len().saturating_sub(start) {
                return Err("CBOR byte string out of bounds".to_string());
            }
            Ok((
                CborValue::Bytes(buf[start..start + len_usize].to_vec()),
                start + len_usize,
            ))
        }
        3 => {
            let (len, start) = read_cbor_arg(buf, next, additional)?;
            let len_usize = usize::try_from(len).map_err(|_| "CBOR length overflow".to_string())?;
            if len_usize > buf.len().saturating_sub(start) {
                return Err("CBOR text string out of bounds".to_string());
            }
            let s = std::str::from_utf8(&buf[start..start + len_usize])
                .map_err(|_| "CBOR invalid UTF-8".to_string())?
                .to_string();
            Ok((CborValue::Text(s), start + len_usize))
        }
        4 => {
            let (count, mut cursor) = read_cbor_arg(buf, next, additional)?;
            let count_usize =
                usize::try_from(count).map_err(|_| "CBOR array overflow".to_string())?;
            if count_usize > 2048 || count_usize > buf.len().saturating_sub(cursor) {
                return Err("CBOR array too large".to_string());
            }
            let mut items = Vec::with_capacity(count_usize);
            for _ in 0..count_usize {
                let (v, next_c) = decode_cbor(buf, cursor, depth + 1)?;
                items.push(v);
                cursor = next_c;
            }
            Ok((CborValue::Array(items), cursor))
        }
        5 => {
            let (count, mut cursor) = read_cbor_arg(buf, next, additional)?;
            let count_usize =
                usize::try_from(count).map_err(|_| "CBOR map overflow".to_string())?;
            if count_usize > 1024 || count_usize * 2 > buf.len().saturating_sub(cursor) {
                return Err("CBOR map too large".to_string());
            }
            let mut entries = Vec::with_capacity(count_usize);
            for _ in 0..count_usize {
                let (k, c1) = decode_cbor(buf, cursor, depth + 1)?;
                let (v, c2) = decode_cbor(buf, c1, depth + 1)?;
                entries.push((k, v));
                cursor = c2;
            }
            Ok((CborValue::Map(entries), cursor))
        }
        6 => {
            let (_, inner_start) = read_cbor_arg(buf, next, additional)?;
            decode_cbor(buf, inner_start, depth + 1)
        }
        7 => match additional {
            0..=23 => Ok((CborValue::Other, next)),
            24 => {
                if next + 1 > buf.len() {
                    return Err("CBOR unexpected EOF (simple)".to_string());
                }
                Ok((CborValue::Other, next + 1))
            }
            25 => {
                if next + 2 > buf.len() {
                    return Err("CBOR unexpected EOF (f16)".to_string());
                }
                Ok((CborValue::Other, next + 2))
            }
            26 => {
                if next + 4 > buf.len() {
                    return Err("CBOR unexpected EOF (f32)".to_string());
                }
                Ok((CborValue::Other, next + 4))
            }
            27 => {
                if next + 8 > buf.len() {
                    return Err("CBOR unexpected EOF (f64)".to_string());
                }
                Ok((CborValue::Other, next + 8))
            }
            _ => Err("Unsupported CBOR simple/break value".to_string()),
        },
        _ => Err("Invalid CBOR major type".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::Signer;
    use p256::ecdsa::SigningKey;

    fn cbor_bytes(b: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        if b.len() < 24 {
            out.push(0x40 | (b.len() as u8));
        } else if b.len() < 256 {
            out.push(0x58);
            out.push(b.len() as u8);
        } else {
            out.push(0x59);
            out.extend_from_slice(&(b.len() as u16).to_be_bytes());
        }
        out.extend_from_slice(b);
        out
    }

    fn cbor_text(s: &str) -> Vec<u8> {
        let mut out = Vec::new();
        out.push(0x60 | (s.len() as u8));
        out.extend_from_slice(s.as_bytes());
        out
    }

    #[test]
    fn roundtrip_registration_and_assertion_es256() {
        let sk = SigningKey::random(&mut rand::thread_rng());
        let vk = sk.verifying_key();
        let point = vk.to_encoded_point(false);
        let x = &point.x().unwrap()[..];
        let y = &point.y().unwrap()[..];

        let rp_id = "panel.example.com";
        let origin = "https://panel.example.com";
        let reg_challenge = "reg_challenge_123";
        let cred_id = b"test-cred-id-1234";

        // Build COSE EC2 P-256 map: {1: 2, 3: -7, -1: 1, -2: x, -3: y}
        let mut cose = vec![0xa5]; // map(5)
        cose.extend_from_slice(&[0x01, 0x02]); // 1: 2 (EC2)
        cose.extend_from_slice(&[0x03, 0x26]); // 3: -7 (ES256)
        cose.extend_from_slice(&[0x20, 0x01]); // -1: 1 (P-256)
        cose.push(0x21); // -2
        cose.extend_from_slice(&cbor_bytes(x));
        cose.push(0x22); // -3
        cose.extend_from_slice(&cbor_bytes(y));

        // Build authenticatorData with UP|UV|AT = 0x45, signCount=0, Apple iCloud AAGUID
        let aaguid_bytes = hex::decode("fbfc3007154e4ecc8c0b6e020557d7bd").unwrap();
        let mut auth_data = Vec::new();
        auth_data.extend_from_slice(&sha256_bytes(rp_id.as_bytes()));
        auth_data.push(0x45);
        auth_data.extend_from_slice(&0u32.to_be_bytes());
        auth_data.extend_from_slice(&aaguid_bytes);
        auth_data.extend_from_slice(&(cred_id.len() as u16).to_be_bytes());
        auth_data.extend_from_slice(cred_id);
        auth_data.extend_from_slice(&cose);

        // Build attestationObject CBOR map: {"fmt": "none", "authData": auth_data}
        let mut att = vec![0xa2];
        att.extend_from_slice(&cbor_text("fmt"));
        att.extend_from_slice(&cbor_text("none"));
        att.extend_from_slice(&cbor_text("authData"));
        att.extend_from_slice(&cbor_bytes(&auth_data));

        let cd_reg = serde_json::json!({
            "type": "webauthn.create",
            "challenge": reg_challenge,
            "origin": origin,
            "crossOrigin": false
        })
        .to_string();

        let reg = verify_registration_response(
            &URL_SAFE_NO_PAD.encode(cd_reg.as_bytes()),
            &URL_SAFE_NO_PAD.encode(&att),
            &URL_SAFE_NO_PAD.encode(cred_id),
            reg_challenge,
            origin,
            rp_id,
        )
        .expect("registration must succeed");

        assert_eq!(reg.aaguid.as_deref(), Some("fbfc3007-154e-4ecc-8c0b-6e020557d7bd"));
        assert_eq!(reg.sign_count, 0);

        // Now verify assertion with iCloud synced signCount=0
        let login_challenge = "login_challenge_456";
        let cd_login = serde_json::json!({
            "type": "webauthn.get",
            "challenge": login_challenge,
            "origin": origin,
            "crossOrigin": false
        })
        .to_string();

        let mut login_auth_data = Vec::new();
        login_auth_data.extend_from_slice(&sha256_bytes(rp_id.as_bytes()));
        login_auth_data.push(0x05); // UP | UV
        login_auth_data.extend_from_slice(&0u32.to_be_bytes());

        let mut signed_msg = login_auth_data.clone();
        signed_msg.extend_from_slice(&sha256_bytes(cd_login.as_bytes()));
        let sig: Signature = sk.sign(&signed_msg);
        let der = sig.to_der();

        let ass = verify_assertion_response(
            &URL_SAFE_NO_PAD.encode(cd_login.as_bytes()),
            &URL_SAFE_NO_PAD.encode(&login_auth_data),
            &URL_SAFE_NO_PAD.encode(der.as_bytes()),
            &reg.public_key_x_b64,
            &reg.public_key_y_b64,
            0,
            login_challenge,
            origin,
            rp_id,
        )
        .expect("assertion must succeed");
        assert_eq!(ass.new_sign_count, 0);

        // Wrong origin must fail
        assert!(verify_assertion_response(
            &URL_SAFE_NO_PAD.encode(cd_login.as_bytes()),
            &URL_SAFE_NO_PAD.encode(&login_auth_data),
            &URL_SAFE_NO_PAD.encode(der.as_bytes()),
            &reg.public_key_x_b64,
            &reg.public_key_y_b64,
            0,
            login_challenge,
            "https://evil.example.com",
            rp_id,
        )
        .is_err());

        // Non-zero sign_count replay must fail
        assert!(verify_assertion_response(
            &URL_SAFE_NO_PAD.encode(cd_login.as_bytes()),
            &URL_SAFE_NO_PAD.encode(&login_auth_data),
            &URL_SAFE_NO_PAD.encode(der.as_bytes()),
            &reg.public_key_x_b64,
            &reg.public_key_y_b64,
            5,
            login_challenge,
            origin,
            rp_id,
        )
        .is_err());
    }
}
