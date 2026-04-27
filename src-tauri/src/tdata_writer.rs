use std::fs;
use std::path::{Path, PathBuf};

use getrandom::getrandom;
use grammers_crypto::aes::ige_encrypt;
use hermes_tdata::crypto::{create_local_key, AuthKey, LOCAL_ENCRYPT_SALT_SIZE};
use hermes_tdata::AUTH_KEY_SIZE;
use md5::{Digest as Md5Digest, Md5};
use sha1::Sha1;

const DEFAULT_TDATA_VERSION: u32 = 3_004_000;
const TDATA_MAGIC: [u8; 4] = [0x54, 0x44, 0x46, 0x24];
const DEFAULT_KEY_FILE: &str = "data";
const PRIMARY_ACCOUNT_INDEX: i32 = 0;
const MTP_AUTHORIZATION_BLOCK_ID: i32 = 0x4B;
const WIDE_IDS_TAG_PART: i32 = -1;

pub fn write_auth_key_tdata_folder(
    output_root: &Path,
    dc_id: i32,
    user_id: i64,
    auth_key: &[u8],
) -> Result<PathBuf, String> {
    if auth_key.len() != AUTH_KEY_SIZE {
        return Err(format!(
            "auth key size mismatch: expected {AUTH_KEY_SIZE}, got {}",
            auth_key.len()
        ));
    }

    let tdata_path = output_root.join("tdata");
    let account_storage_name = file_key(DEFAULT_KEY_FILE);
    let account_auth_path = tdata_path.join(format!("{account_storage_name}s"));
    let account_dir_path = tdata_path.join(&account_storage_name);
    let key_data_path = tdata_path.join("key_datas");

    fs::create_dir_all(&tdata_path).map_err(|error| format!("create dir failed: {error}"))?;
    fs::create_dir_all(&account_dir_path)
        .map_err(|error| format!("create dir failed: {error}"))?;

    let local_key = generate_random_auth_key()?;
    let salt = random_bytes(LOCAL_ENCRYPT_SALT_SIZE)?;
    let passcode_key = create_local_key(&salt, b"");

    let key_data_file = build_key_data_file(&salt, &passcode_key, &local_key)?;
    let mtp_data_file = build_mtp_data_file(dc_id, user_id, auth_key, &local_key)?;

    fs::write(&key_data_path, key_data_file).map_err(|error| format!("write failed: {error}"))?;
    fs::write(&account_auth_path, mtp_data_file)
        .map_err(|error| format!("write failed: {error}"))?;

    Ok(tdata_path)
}

fn build_key_data_file(
    salt: &[u8],
    passcode_key: &AuthKey,
    local_key: &AuthKey,
) -> Result<Vec<u8>, String> {
    let key_encrypted = encrypt_local(local_key.as_bytes(), passcode_key)?;
    let info_encrypted = encrypt_local(&build_account_info_payload(), local_key)?;

    let mut payload = Vec::new();
    write_qbytearray(&mut payload, salt);
    write_qbytearray(&mut payload, &key_encrypted);
    write_qbytearray(&mut payload, &info_encrypted);

    Ok(wrap_tdf_file(DEFAULT_TDATA_VERSION, &payload))
}

fn build_mtp_data_file(
    dc_id: i32,
    user_id: i64,
    auth_key: &[u8],
    local_key: &AuthKey,
) -> Result<Vec<u8>, String> {
    let serialized = build_mtp_serialized_payload(dc_id, user_id, auth_key);

    let mut payload = Vec::new();
    write_i32_be(&mut payload, MTP_AUTHORIZATION_BLOCK_ID);
    write_qbytearray(&mut payload, &serialized);

    let encrypted = encrypt_local(&payload, local_key)?;
    let mut file_payload = Vec::new();
    write_qbytearray(&mut file_payload, &encrypted);

    Ok(wrap_tdf_file(DEFAULT_TDATA_VERSION, &file_payload))
}

fn build_account_info_payload() -> Vec<u8> {
    let mut payload = Vec::new();
    write_i32_be(&mut payload, 1);
    write_i32_be(&mut payload, PRIMARY_ACCOUNT_INDEX);
    write_i32_be(&mut payload, PRIMARY_ACCOUNT_INDEX);
    payload
}

fn build_mtp_serialized_payload(dc_id: i32, user_id: i64, auth_key: &[u8]) -> Vec<u8> {
    let mut payload = Vec::new();
    write_i32_be(&mut payload, WIDE_IDS_TAG_PART);
    write_i32_be(&mut payload, WIDE_IDS_TAG_PART);
    write_i64_be(&mut payload, user_id);
    write_i32_be(&mut payload, dc_id);
    write_i32_be(&mut payload, 1);
    write_i32_be(&mut payload, dc_id);
    payload.extend_from_slice(auth_key);
    write_i32_be(&mut payload, 0);
    payload
}

fn encrypt_local(decrypted: &[u8], local_key: &AuthKey) -> Result<Vec<u8>, String> {
    let padded = pad_encrypted_payload(decrypted)?;
    let msg_key = sha1_prefix_16(&padded);
    let (aes_key, aes_iv) = prepare_aes_oldmtp_for_encrypt(local_key.as_bytes(), &msg_key);

    let mut encrypted = padded;
    ige_encrypt(&mut encrypted, &aes_key, &aes_iv);

    let mut result = Vec::with_capacity(16 + encrypted.len());
    result.extend_from_slice(&msg_key);
    result.extend_from_slice(&encrypted);
    Ok(result)
}

fn pad_encrypted_payload(data: &[u8]) -> Result<Vec<u8>, String> {
    let original_len = 4 + data.len();
    let padded_len = round_up_to_block_size(original_len);
    let mut payload = Vec::with_capacity(padded_len);
    payload.extend_from_slice(&(original_len as u32).to_le_bytes());
    payload.extend_from_slice(data);

    let padding_len = padded_len.saturating_sub(original_len);
    if padding_len > 0 {
        payload.extend_from_slice(&random_bytes(padding_len)?);
    }

    Ok(payload)
}

fn round_up_to_block_size(value: usize) -> usize {
    let remainder = value % 16;
    if remainder == 0 {
        value
    } else {
        value + (16 - remainder)
    }
}

fn prepare_aes_oldmtp_for_encrypt(auth_key: &[u8], msg_key: &[u8; 16]) -> ([u8; 32], [u8; 32]) {
    let x = 8usize;
    let sha1_a = sha1_concat(&[msg_key, &auth_key[x..x + 32]]);
    let sha1_b = sha1_concat(&[
        &auth_key[32 + x..48 + x],
        msg_key,
        &auth_key[48 + x..64 + x],
    ]);
    let sha1_c = sha1_concat(&[&auth_key[64 + x..96 + x], msg_key]);
    let sha1_d = sha1_concat(&[msg_key, &auth_key[96 + x..128 + x]]);

    let mut key = [0u8; 32];
    let mut iv = [0u8; 32];

    key[0..8].copy_from_slice(&sha1_a[0..8]);
    key[8..20].copy_from_slice(&sha1_b[8..20]);
    key[20..32].copy_from_slice(&sha1_c[4..16]);

    iv[0..12].copy_from_slice(&sha1_a[8..20]);
    iv[12..20].copy_from_slice(&sha1_b[0..8]);
    iv[20..24].copy_from_slice(&sha1_c[16..20]);
    iv[24..32].copy_from_slice(&sha1_d[0..8]);

    (key, iv)
}

fn wrap_tdf_file(version: u32, payload: &[u8]) -> Vec<u8> {
    let payload_len = payload.len() as u32;
    let mut file = Vec::with_capacity(8 + payload.len() + 16);
    file.extend_from_slice(&TDATA_MAGIC);
    file.extend_from_slice(&version.to_le_bytes());
    file.extend_from_slice(payload);
    file.extend_from_slice(&telegram_file_hash(payload, payload_len, version));
    file
}

fn telegram_file_hash(payload: &[u8], payload_len: u32, version: u32) -> [u8; 16] {
    let mut hasher = Md5::new();
    hasher.update(payload);
    hasher.update(payload_len.to_le_bytes());
    hasher.update(version.to_le_bytes());
    hasher.update(TDATA_MAGIC);
    hasher.finalize().into()
}

fn file_key(data_name: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(data_name.as_bytes());
    let digest: [u8; 16] = hasher.finalize().into();
    digest[..8]
        .iter()
        .flat_map(|value| {
            let low = value & 0x0F;
            let high = value >> 4;
            [to_upper_hex(low), to_upper_hex(high)]
        })
        .collect()
}

fn to_upper_hex(value: u8) -> char {
    match value {
        0..=9 => (b'0' + value) as char,
        10..=15 => (b'A' + (value - 10)) as char,
        _ => unreachable!("hex nibble out of range"),
    }
}

fn generate_random_auth_key() -> Result<AuthKey, String> {
    let bytes = random_bytes(AUTH_KEY_SIZE)?;
    AuthKey::from_bytes(&bytes).map_err(|error| format!("local key init failed: {error}"))
}

fn random_bytes(length: usize) -> Result<Vec<u8>, String> {
    let mut bytes = vec![0u8; length];
    getrandom(&mut bytes).map_err(|error| format!("random bytes failed: {error}"))?;
    Ok(bytes)
}

fn sha1_prefix_16(data: &[u8]) -> [u8; 16] {
    let hash = sha1_concat(&[data]);
    let mut prefix = [0u8; 16];
    prefix.copy_from_slice(&hash[..16]);
    prefix
}

fn sha1_concat(parts: &[&[u8]]) -> [u8; 20] {
    let mut hasher = Sha1::new();
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize().into()
}

fn write_i32_be(buffer: &mut Vec<u8>, value: i32) {
    buffer.extend_from_slice(&value.to_be_bytes());
}

fn write_i64_be(buffer: &mut Vec<u8>, value: i64) {
    buffer.extend_from_slice(&value.to_be_bytes());
}

fn write_u32_be(buffer: &mut Vec<u8>, value: u32) {
    buffer.extend_from_slice(&value.to_be_bytes());
}

fn write_qbytearray(buffer: &mut Vec<u8>, data: &[u8]) {
    write_u32_be(buffer, data.len() as u32);
    buffer.extend_from_slice(data);
}

