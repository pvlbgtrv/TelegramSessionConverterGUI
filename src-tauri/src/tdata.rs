use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine;
use hermes_tdata::{Account, TDesktop};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::tdata_writer;

const TELETHON_SESSION_SCHEMA: &str = "
CREATE TABLE version (version integer primary key);

CREATE TABLE sessions (
    dc_id integer primary key,
    server_address text,
    port integer,
    auth_key blob,
    takeout_id integer
);

CREATE TABLE entities (
    id integer primary key,
    hash integer not null,
    username text,
    phone integer,
    name text,
    date integer
);

CREATE TABLE sent_files (
    md5_digest blob,
    file_size integer,
    type integer,
    id integer,
    hash integer,
    primary key(md5_digest, file_size, type)
);

CREATE TABLE update_state (
    id integer primary key,
    pts integer,
    qts integer,
    date integer,
    seq integer
);
";

const PYROGRAM_SESSION_SCHEMA: &str = "
CREATE TABLE sessions (
    dc_id     INTEGER PRIMARY KEY,
    api_id    INTEGER,
    test_mode INTEGER,
    auth_key  BLOB,
    date      INTEGER NOT NULL,
    user_id   INTEGER,
    is_bot    INTEGER
);

CREATE TABLE peers (
    id             INTEGER PRIMARY KEY,
    access_hash    INTEGER,
    type           INTEGER NOT NULL,
    username       TEXT,
    phone_number   TEXT,
    last_update_on INTEGER NOT NULL DEFAULT (CAST(STRFTIME('%s', 'now') AS INTEGER))
);

CREATE TABLE version (
    number INTEGER PRIMARY KEY
);

CREATE INDEX idx_peers_id ON peers (id);
CREATE INDEX idx_peers_username ON peers (username);
CREATE INDEX idx_peers_phone_number ON peers (phone_number);

CREATE TRIGGER trg_peers_last_update_on
    AFTER UPDATE
    ON peers
BEGIN
    UPDATE peers
    SET last_update_on = CAST(STRFTIME('%s', 'now') AS INTEGER)
    WHERE id = NEW.id;
END;
";

const TELEGRAM_DESKTOP_API_ID: i32 = 17349;
const AUTH_KEY_SIZE_BYTES: usize = 256;
#[derive(Serialize)]
pub struct TdataJsonExport {
    source_format: &'static str,
    tdata_path: String,
    key_data_version: u32,
    has_passcode: bool,
    account_count: usize,
    accounts: Vec<TdataAccountExport>,
}

#[derive(Serialize)]
pub struct TdataAccountExport {
    index: usize,
    user_id: i64,
    dc_id: i32,
    auth_key_hex: String,
}

struct ManualSessionData {
    dc_id: i32,
    auth_key: Vec<u8>,
    user_id: Option<i64>,
}

struct TelethonSessionData {
    dc_id: i32,
    server_address: String,
    port: u16,
    auth_key: Vec<u8>,
}

struct PyrogramSessionData {
    dc_id: i32,
    auth_key: Vec<u8>,
    user_id: Option<i64>,
}

const TELETHON_STRING_SESSION_VERSION: char = '1';
const TELETHON_STRING_SESSION_IPV4_LENGTH: usize = 1 + 4 + 2 + AUTH_KEY_SIZE_BYTES;
const TELETHON_STRING_SESSION_IPV6_LENGTH: usize = 1 + 16 + 2 + AUTH_KEY_SIZE_BYTES;
const PYROGRAM_STRING_SESSION_LENGTH: usize = 1 + 4 + 1 + AUTH_KEY_SIZE_BYTES + 8 + 1;

pub fn convert_tdata_to_json_file(tdata_path: &str, output_path: &str) -> Result<(), String> {
    let output_path = normalize_json_output_path(output_path);
    let (tdesktop, tdata_path) = load_tdesktop(tdata_path)?;

    let accounts: Vec<TdataAccountExport> = tdesktop
        .accounts()
        .iter()
        .enumerate()
        .map(|(index, account)| TdataAccountExport {
            index,
            user_id: account.user_id(),
            dc_id: account.dc_id(),
            auth_key_hex: hex::encode(account.auth_key_bytes()),
        })
        .collect();

    if accounts.is_empty() {
        return Err("no accounts found".to_string());
    }

    let export = TdataJsonExport {
        source_format: "telegram-desktop-tdata",
        tdata_path: tdata_path.display().to_string(),
        key_data_version: tdesktop.app_version(),
        has_passcode: tdesktop.has_passcode(),
        account_count: accounts.len(),
        accounts,
    };

    let json = serde_json::to_string_pretty(&export)
        .map_err(|error| format!("json encode failed: {error}"))?;

    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|error| format!("create dir failed: {error}"))?;
        }
    }

    fs::write(&output_path, json).map_err(|error| format!("json save failed: {error}"))?;

    Ok(())
}

pub fn convert_tdata_to_telethon_session_file(
    tdata_path: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_telethon_output_path(output_path);
    let (tdesktop, _) = load_tdesktop(tdata_path)?;
    let account = tdesktop
        .main_account()
        .ok_or_else(|| "main account not found".to_string())?;

    write_telethon_session_file(account.dc_id(), account.auth_key_bytes(), &output_path)
}

pub fn convert_auth_key_to_telethon_session_file(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_telethon_output_path(output_path);
    let session_data = parse_manual_session_data(dc_id, auth_key_hex, user_id)?;

    write_telethon_session_file(session_data.dc_id, &session_data.auth_key, &output_path)
}

pub fn convert_tdata_to_telethon_string_session_file(
    tdata_path: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let (tdesktop, _) = load_tdesktop(tdata_path)?;
    let account = tdesktop
        .main_account()
        .ok_or_else(|| "main account not found".to_string())?;

    let (server_address, port) = dc_address(account.dc_id());
    let string_session = encode_telethon_string_session(
        account.dc_id(),
        server_address,
        port,
        account.auth_key_bytes(),
    )?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("telethon string save failed: {error}"))?;

    Ok(())
}

pub fn convert_auth_key_to_telethon_string_session_file(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let session_data = parse_manual_session_data(dc_id, auth_key_hex, user_id)?;
    let (server_address, port) = dc_address(session_data.dc_id);
    let string_session = encode_telethon_string_session(
        session_data.dc_id,
        server_address,
        port,
        &session_data.auth_key,
    )?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("telethon string save failed: {error}"))?;

    Ok(())
}

pub fn convert_tdata_to_pyrogram_session_file(
    tdata_path: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_pyrogram_output_path(output_path);
    let (tdesktop, _) = load_tdesktop(tdata_path)?;
    let account = load_main_account(&tdesktop)?;

    write_pyrogram_session_file(
        account.dc_id(),
        account.auth_key_bytes(),
        account.user_id(),
        &output_path,
    )
}

pub fn convert_auth_key_to_pyrogram_session_file(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_pyrogram_output_path(output_path);
    let session_data = parse_manual_session_data(dc_id, auth_key_hex, user_id)?;
    let user_id = require_manual_pyrogram_user_id(session_data.user_id)?;

    write_pyrogram_session_file(
        session_data.dc_id,
        &session_data.auth_key,
        user_id,
        &output_path,
    )
}

pub fn convert_tdata_to_pyrogram_string_session_file(
    tdata_path: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let (tdesktop, _) = load_tdesktop(tdata_path)?;
    let account = load_main_account(&tdesktop)?;
    let string_session = encode_pyrogram_string_session(
        account.dc_id(),
        account.auth_key_bytes(),
        account.user_id(),
    )?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("pyrogram string save failed: {error}"))?;

    Ok(())
}

pub fn convert_auth_key_to_pyrogram_string_session_file(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let session_data = parse_manual_session_data(dc_id, auth_key_hex, user_id)?;
    let user_id = require_manual_pyrogram_user_id(session_data.user_id)?;
    let string_session =
        encode_pyrogram_string_session(session_data.dc_id, &session_data.auth_key, user_id)?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("pyrogram string save failed: {error}"))?;

    Ok(())
}

pub fn convert_auth_key_to_tdata_folder(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<String, String> {
    let session_data = parse_manual_session_data(dc_id, auth_key_hex, user_id)?;
    let user_id = require_manual_tdata_user_id(session_data.user_id)?;
    let output_root = PathBuf::from(output_path);

    if output_root.is_file() {
        return Err("output path is a file".to_string());
    }

    let tdata_path = tdata_writer::write_auth_key_tdata_folder(
        &output_root,
        session_data.dc_id,
        user_id,
        &session_data.auth_key,
    )?;

    Ok(tdata_path.display().to_string())
}


pub fn convert_telethon_session_to_telethon_string_session_file(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let (session_data, _) = load_telethon_session(session_path)?;
    let string_session = encode_telethon_string_session(
        session_data.dc_id,
        &session_data.server_address,
        session_data.port,
        &session_data.auth_key,
    )?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("telethon string save failed: {error}"))?;

    Ok(())
}

pub fn convert_telethon_session_to_pyrogram_session_file(
    session_path: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_pyrogram_output_path(output_path);
    let (session_data, _) = load_telethon_session(session_path)?;
    let user_id = require_telethon_user_id(user_id, "Pyrogram")?;

    write_pyrogram_session_file(
        session_data.dc_id,
        &session_data.auth_key,
        user_id,
        &output_path,
    )
}

pub fn convert_telethon_session_to_pyrogram_string_session_file(
    session_path: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let (session_data, _) = load_telethon_session(session_path)?;
    let user_id = require_telethon_user_id(user_id, "Pyrogram")?;
    let string_session =
        encode_pyrogram_string_session(session_data.dc_id, &session_data.auth_key, user_id)?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("pyrogram string save failed: {error}"))?;

    Ok(())
}

pub fn convert_telethon_session_to_auth_key_file(
    session_path: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let (session_data, _) = load_telethon_session(session_path)?;
    let user_id = require_telethon_user_id(user_id, "Auth Key")?;

    write_auth_key_export_file(
        session_data.dc_id,
        &session_data.auth_key,
        user_id,
        &output_path,
    )
}

pub fn convert_telethon_session_to_tdata_folder(
    session_path: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<String, String> {
    let (session_data, _) = load_telethon_session(session_path)?;
    let user_id = require_telethon_user_id(user_id, "TDATA")?;
    let output_root = PathBuf::from(output_path);

    if output_root.is_file() {
        return Err("output path is a file".to_string());
    }

    let tdata_path = tdata_writer::write_auth_key_tdata_folder(
        &output_root,
        session_data.dc_id,
        user_id,
        &session_data.auth_key,
    )?;

    Ok(tdata_path.display().to_string())
}

pub fn convert_telethon_string_session_to_telethon_session_file(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_telethon_output_path(output_path);
    let session_data = parse_telethon_string_session(string_session)?;

    write_telethon_session_file(session_data.dc_id, &session_data.auth_key, &output_path)
}

pub fn convert_telethon_string_session_to_pyrogram_session_file(
    string_session: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_pyrogram_output_path(output_path);
    let session_data = parse_telethon_string_session(string_session)?;
    let user_id = require_telethon_string_user_id(user_id, "Pyrogram")?;

    write_pyrogram_session_file(
        session_data.dc_id,
        &session_data.auth_key,
        user_id,
        &output_path,
    )
}

pub fn convert_telethon_string_session_to_pyrogram_string_session_file(
    string_session: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let session_data = parse_telethon_string_session(string_session)?;
    let user_id = require_telethon_string_user_id(user_id, "Pyrogram")?;
    let string_session =
        encode_pyrogram_string_session(session_data.dc_id, &session_data.auth_key, user_id)?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("pyrogram string save failed: {error}"))?;

    Ok(())
}

pub fn convert_telethon_string_session_to_auth_key_file(
    string_session: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let session_data = parse_telethon_string_session(string_session)?;
    let user_id = require_telethon_string_user_id(user_id, "Auth Key")?;

    write_auth_key_export_file(
        session_data.dc_id,
        &session_data.auth_key,
        user_id,
        &output_path,
    )
}

pub fn convert_telethon_string_session_to_tdata_folder(
    string_session: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<String, String> {
    let session_data = parse_telethon_string_session(string_session)?;
    let user_id = require_telethon_string_user_id(user_id, "TDATA")?;
    let output_root = PathBuf::from(output_path);

    if output_root.is_file() {
        return Err("output path is a file".to_string());
    }

    let tdata_path = tdata_writer::write_auth_key_tdata_folder(
        &output_root,
        session_data.dc_id,
        user_id,
        &session_data.auth_key,
    )?;

    Ok(tdata_path.display().to_string())
}


pub fn convert_pyrogram_session_to_telethon_session_file(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_telethon_output_path(output_path);
    let (session_data, _) = load_pyrogram_session(session_path)?;

    write_telethon_session_file(session_data.dc_id, &session_data.auth_key, &output_path)
}

pub fn convert_pyrogram_session_to_telethon_string_session_file(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let (session_data, _) = load_pyrogram_session(session_path)?;
    let (server_address, port) = dc_address(session_data.dc_id);
    let string_session = encode_telethon_string_session(
        session_data.dc_id,
        server_address,
        port,
        &session_data.auth_key,
    )?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("telethon string save failed: {error}"))?;

    Ok(())
}

pub fn convert_pyrogram_session_to_pyrogram_string_session_file(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let (session_data, _) = load_pyrogram_session(session_path)?;
    let user_id = require_pyrogram_session_user_id(session_data.user_id, "Pyrogram session_string")?;
    let string_session =
        encode_pyrogram_string_session(session_data.dc_id, &session_data.auth_key, user_id)?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("pyrogram string save failed: {error}"))?;

    Ok(())
}

pub fn convert_pyrogram_session_to_auth_key_file(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let (session_data, _) = load_pyrogram_session(session_path)?;
    let user_id = require_pyrogram_session_user_id(session_data.user_id, "Auth Key")?;

    write_auth_key_export_file(
        session_data.dc_id,
        &session_data.auth_key,
        user_id,
        &output_path,
    )
}

pub fn convert_pyrogram_session_to_tdata_folder(
    session_path: &str,
    output_path: &str,
) -> Result<String, String> {
    let (session_data, _) = load_pyrogram_session(session_path)?;
    let user_id = require_pyrogram_session_user_id(session_data.user_id, "TDATA")?;
    let output_root = PathBuf::from(output_path);

    if output_root.is_file() {
        return Err("output path is a file".to_string());
    }

    let tdata_path = tdata_writer::write_auth_key_tdata_folder(
        &output_root,
        session_data.dc_id,
        user_id,
        &session_data.auth_key,
    )?;

    Ok(tdata_path.display().to_string())
}


pub fn convert_pyrogram_string_session_to_telethon_session_file(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_telethon_output_path(output_path);
    let session_data = parse_pyrogram_string_session(string_session)?;

    write_telethon_session_file(session_data.dc_id, &session_data.auth_key, &output_path)
}

pub fn convert_pyrogram_string_session_to_telethon_string_session_file(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let session_data = parse_pyrogram_string_session(string_session)?;
    let (server_address, port) = dc_address(session_data.dc_id);
    let string_session = encode_telethon_string_session(
        session_data.dc_id,
        server_address,
        port,
        &session_data.auth_key,
    )?;

    prepare_output_path(&output_path)?;
    fs::write(&output_path, string_session).map_err(|error| format!("telethon string save failed: {error}"))?;

    Ok(())
}

pub fn convert_pyrogram_string_session_to_pyrogram_session_file(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_pyrogram_output_path(output_path);
    let session_data = parse_pyrogram_string_session(string_session)?;
    let user_id =
        require_pyrogram_session_user_id(session_data.user_id, "Pyrogram session")?;

    write_pyrogram_session_file(
        session_data.dc_id,
        &session_data.auth_key,
        user_id,
        &output_path,
    )
}

pub fn convert_pyrogram_string_session_to_auth_key_file(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    let output_path = normalize_text_output_path(output_path);
    let session_data = parse_pyrogram_string_session(string_session)?;
    let user_id =
        require_pyrogram_string_user_id(session_data.user_id, "Auth Key")?;

    write_auth_key_export_file(
        session_data.dc_id,
        &session_data.auth_key,
        user_id,
        &output_path,
    )
}

pub fn convert_pyrogram_string_session_to_tdata_folder(
    string_session: &str,
    output_path: &str,
) -> Result<String, String> {
    let session_data = parse_pyrogram_string_session(string_session)?;
    let user_id = require_pyrogram_session_user_id(session_data.user_id, "TDATA")?;
    let output_root = PathBuf::from(output_path);

    if output_root.is_file() {
        return Err("output path is a file".to_string());
    }

    let tdata_path = tdata_writer::write_auth_key_tdata_folder(
        &output_root,
        session_data.dc_id,
        user_id,
        &session_data.auth_key,
    )?;

    Ok(tdata_path.display().to_string())
}


fn load_tdesktop(tdata_path: &str) -> Result<(TDesktop, PathBuf), String> {
    let tdata_path = PathBuf::from(tdata_path);

    if !tdata_path.exists() {
        return Err(format!("tdata not found: {}", tdata_path.display()));
    }

    let tdesktop =
        TDesktop::from_path(&tdata_path).map_err(|error| format!("tdata parse failed: {error}"))?;

    Ok((tdesktop, tdata_path))
}

fn load_telethon_session(session_path: &str) -> Result<(TelethonSessionData, PathBuf), String> {
    let session_path = PathBuf::from(session_path);

    if !session_path.exists() {
        return Err(format!("telethon session not found: {}", session_path.display()));
    }

    if !session_path.is_file() {
        return Err(format!(
            "telethon session path is not a file: {}",
            session_path.display()
        ));
    }

    let connection =
        Connection::open(&session_path).map_err(|error| format!("open telethon session failed: {error}"))?;
    let mut statement = connection
        .prepare(
            "SELECT dc_id, server_address, port, auth_key
             FROM sessions
             ORDER BY dc_id
             LIMIT 1",
        )
        .map_err(|error| format!("query telethon session failed: {error}"))?;
    let session_row = statement
        .query_row([], |row| {
            Ok((
                row.get::<_, i32>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Vec<u8>>(3)?,
            ))
        })
        .optional()
        .map_err(|error| format!("read telethon session failed: {error}"))?;

    let (dc_id, server_address, port, auth_key) =
        session_row.ok_or_else(|| "no active telethon session".to_string())?;

    if auth_key.len() != AUTH_KEY_SIZE_BYTES {
        return Err(format!(
            "auth key size mismatch: expected {AUTH_KEY_SIZE_BYTES}, got {}",
            auth_key.len()
        ));
    }

    if !(0..=u16::MAX as i64).contains(&port) {
        return Err(format!("invalid port: {port}"));
    }

    if server_address.trim().is_empty() {
        return Err("missing server address".to_string());
    }

    Ok((
        TelethonSessionData {
            dc_id,
            server_address,
            port: port as u16,
            auth_key,
        },
        session_path,
    ))
}

fn load_pyrogram_session(session_path: &str) -> Result<(PyrogramSessionData, PathBuf), String> {
    let session_path = PathBuf::from(session_path);

    if !session_path.exists() {
        return Err(format!("pyrogram session not found: {}", session_path.display()));
    }

    if !session_path.is_file() {
        return Err(format!(
            "pyrogram session path is not a file: {}",
            session_path.display()
        ));
    }

    let connection =
        Connection::open(&session_path).map_err(|error| format!("open pyrogram session failed: {error}"))?;
    let mut statement = connection
        .prepare(
            "SELECT dc_id, auth_key, user_id
             FROM sessions
             ORDER BY dc_id
             LIMIT 1",
        )
        .map_err(|error| format!("query pyrogram session failed: {error}"))?;
    let session_row = statement
        .query_row([], |row| {
            Ok((
                row.get::<_, i32>(0)?,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, Option<i64>>(2)?,
            ))
        })
        .optional()
        .map_err(|error| format!("read pyrogram session failed: {error}"))?;

    let (dc_id, auth_key, user_id) =
        session_row.ok_or_else(|| "no active pyrogram session".to_string())?;

    if auth_key.len() != AUTH_KEY_SIZE_BYTES {
        return Err(format!(
            "auth key size mismatch: expected {AUTH_KEY_SIZE_BYTES}, got {}",
            auth_key.len()
        ));
    }

    Ok((
        PyrogramSessionData {
            dc_id,
            auth_key,
            user_id,
        },
        session_path,
    ))
}

fn parse_telethon_string_session(string_session: &str) -> Result<TelethonSessionData, String> {
    let normalized = string_session.trim();

    if normalized.is_empty() {
        return Err("empty telethon string session".to_string());
    }

    let Some(payload) = normalized.strip_prefix(TELETHON_STRING_SESSION_VERSION) else {
        return Err(format!(
            "unsupported telethon string version: {}",
            TELETHON_STRING_SESSION_VERSION
        ));
    };

    let decoded = decode_url_safe_base64(payload)
        .map_err(|error| format!("telethon string decode failed: {error}"))?;

    let ip_length = match decoded.len() {
        TELETHON_STRING_SESSION_IPV4_LENGTH => 4,
        TELETHON_STRING_SESSION_IPV6_LENGTH => 16,
        _ => return Err(format!("invalid telethon string length: {}", decoded.len())),
    };

    let dc_id = i32::from(decoded[0]);
    let ip_bytes = &decoded[1..1 + ip_length];
    let port_offset = 1 + ip_length;
    let auth_key_offset = port_offset + 2;
    let port = u16::from_be_bytes([decoded[port_offset], decoded[port_offset + 1]]);
    let auth_key = decoded[auth_key_offset..].to_vec();

    let server_address = match ip_length {
        4 => std::net::Ipv4Addr::new(ip_bytes[0], ip_bytes[1], ip_bytes[2], ip_bytes[3])
            .to_string(),
        16 => {
            let mut octets = [0u8; 16];
            octets.copy_from_slice(ip_bytes);
            std::net::Ipv6Addr::from(octets).to_string()
        }
        _ => unreachable!("unsupported ip length"),
    };

    if auth_key.len() != AUTH_KEY_SIZE_BYTES {
        return Err(format!(
            "auth key size mismatch: expected {AUTH_KEY_SIZE_BYTES}, got {}",
            auth_key.len()
        ));
    }

    Ok(TelethonSessionData {
        dc_id,
        server_address,
        port,
        auth_key,
    })
}

fn parse_pyrogram_string_session(string_session: &str) -> Result<PyrogramSessionData, String> {
    let normalized = string_session.trim();

    if normalized.is_empty() {
        return Err("empty pyrogram string session".to_string());
    }

    let decoded = decode_url_safe_base64(normalized)
        .map_err(|error| format!("pyrogram string decode failed: {error}"))?;

    if decoded.len() != PYROGRAM_STRING_SESSION_LENGTH {
        return Err(format!("invalid pyrogram string length: {}", decoded.len()));
    }

    let dc_id = i32::from(decoded[0]);
    let auth_key_offset = 1 + 4 + 1;
    let user_id_offset = auth_key_offset + AUTH_KEY_SIZE_BYTES;
    let auth_key = decoded[auth_key_offset..user_id_offset].to_vec();
    let user_id_u64 = u64::from_be_bytes(
        decoded[user_id_offset..user_id_offset + 8]
            .try_into()
            .expect("fixed-size slice"),
    );
    let user_id =
        i64::try_from(user_id_u64).map_err(|_| format!("invalid user_id: {user_id_u64}"))?;

    if auth_key.len() != AUTH_KEY_SIZE_BYTES {
        return Err(format!(
            "auth key size mismatch: expected {AUTH_KEY_SIZE_BYTES}, got {}",
            auth_key.len()
        ));
    }

    Ok(PyrogramSessionData {
        dc_id,
        auth_key,
        user_id: Some(user_id),
    })
}

fn load_main_account(tdesktop: &TDesktop) -> Result<&Account, String> {
    tdesktop
        .main_account()
        .ok_or_else(|| "main account not found".to_string())
}

fn parse_manual_session_data(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
) -> Result<ManualSessionData, String> {
    if !(1..=5).contains(&dc_id) {
        return Err("invalid dc_id".to_string());
    }

    if let Some(user_id) = user_id {
        if user_id <= 0 {
            return Err("user_id must be positive".to_string());
        }
    }

    let normalized_auth_key = auth_key_hex
        .trim()
        .trim_start_matches("0x")
        .chars()
        .filter(|value| !value.is_whitespace())
        .collect::<String>();

    if normalized_auth_key.is_empty() {
        return Err("empty auth key".to_string());
    }

    let auth_key = hex::decode(&normalized_auth_key)
        .map_err(|error| format!("auth key hex decode failed: {error}"))?;

    if auth_key.len() != AUTH_KEY_SIZE_BYTES {
        return Err(format!(
            "auth key size mismatch: expected {AUTH_KEY_SIZE_BYTES}, got {}",
            auth_key.len()
        ));
    }

    Ok(ManualSessionData {
        dc_id,
        auth_key,
        user_id,
    })
}

fn write_telethon_session_file(
    dc_id: i32,
    auth_key: &[u8],
    output_path: &Path,
) -> Result<(), String> {
    let (server_address, port) = dc_address(dc_id);

    prepare_output_path(output_path)?;

    if output_path.exists() {
        fs::remove_file(output_path).map_err(|error| format!("overwrite failed: {error}"))?;
    }

    let connection =
        Connection::open(output_path).map_err(|error| format!("create session file failed: {error}"))?;

    connection
        .execute_batch(TELETHON_SESSION_SCHEMA)
        .map_err(|error| format!("create telethon schema failed: {error}"))?;

    connection
        .execute("INSERT INTO version (version) VALUES (?1)", params![7])
        .map_err(|error| format!("write telethon version failed: {error}"))?;

    connection
        .execute(
            "INSERT INTO sessions (dc_id, server_address, port, auth_key, takeout_id) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                dc_id,
                server_address,
                i64::from(port),
                auth_key,
                Option::<i64>::None
            ],
        )
        .map_err(|error| format!("write telethon data failed: {error}"))?;

    Ok(())
}

fn write_pyrogram_session_file(
    dc_id: i32,
    auth_key: &[u8],
    user_id: i64,
    output_path: &Path,
) -> Result<(), String> {
    prepare_output_path(output_path)?;

    if output_path.exists() {
        fs::remove_file(output_path).map_err(|error| format!("overwrite failed: {error}"))?;
    }

    let connection =
        Connection::open(output_path).map_err(|error| format!("create session file failed: {error}"))?;

    connection
        .execute_batch(PYROGRAM_SESSION_SCHEMA)
        .map_err(|error| format!("create pyrogram schema failed: {error}"))?;

    connection
        .execute(
            "INSERT INTO sessions (dc_id, api_id, test_mode, auth_key, date, user_id, is_bot) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                dc_id,
                TELEGRAM_DESKTOP_API_ID,
                false,
                auth_key,
                0_i64,
                user_id,
                false
            ],
        )
        .map_err(|error| format!("write pyrogram data failed: {error}"))?;

    connection
        .execute("INSERT INTO version (number) VALUES (?1)", params![3])
        .map_err(|error| format!("write pyrogram version failed: {error}"))?;

    Ok(())
}

fn encode_telethon_string_session(
    dc_id: i32,
    server_address: &str,
    port: u16,
    auth_key: &[u8],
) -> Result<String, String> {
    let dc_id = u8::try_from(dc_id).map_err(|_| format!("invalid dc_id: {dc_id}"))?;
    let ip = server_address
        .parse::<std::net::IpAddr>()
        .map_err(|error| format!("invalid dc address: {server_address}: {error}"))?;
    let packed_ip = match ip {
        std::net::IpAddr::V4(value) => value.octets().to_vec(),
        std::net::IpAddr::V6(value) => value.octets().to_vec(),
    };

    let mut payload = Vec::with_capacity(1 + packed_ip.len() + 2 + auth_key.len());
    payload.push(dc_id);
    payload.extend_from_slice(&packed_ip);
    payload.extend_from_slice(&port.to_be_bytes());
    payload.extend_from_slice(auth_key);

    let encoded = base64::engine::general_purpose::URL_SAFE.encode(payload);
    Ok(format!("1{encoded}"))
}

fn encode_pyrogram_string_session(
    dc_id: i32,
    auth_key: &[u8],
    user_id: i64,
) -> Result<String, String> {
    let dc_id = u8::try_from(dc_id).map_err(|_| format!("invalid dc_id: {dc_id}"))?;

    let mut payload = Vec::with_capacity(1 + 4 + 1 + 256 + 8 + 1);
    payload.push(dc_id);
    payload.extend_from_slice(&(TELEGRAM_DESKTOP_API_ID as u32).to_be_bytes());
    payload.push(0);
    payload.extend_from_slice(auth_key);
    payload.extend_from_slice(&(user_id as u64).to_be_bytes());
    payload.push(0);

    let encoded = base64::engine::general_purpose::URL_SAFE.encode(payload);
    Ok(encoded.trim_end_matches('=').to_string())
}

fn require_manual_pyrogram_user_id(user_id: Option<i64>) -> Result<i64, String> {
    user_id.ok_or_else(|| "user_id required for pyrogram".to_string())
}

fn require_manual_tdata_user_id(user_id: Option<i64>) -> Result<i64, String> {
    user_id.ok_or_else(|| "user_id required for tdata".to_string())
}

fn require_telethon_user_id(user_id: Option<i64>, target_name: &str) -> Result<i64, String> {
    let target_name = target_name.to_lowercase();
    user_id.ok_or_else(|| format!("user_id required for {target_name}"))
}

fn require_telethon_string_user_id(
    user_id: Option<i64>,
    target_name: &str,
) -> Result<i64, String> {
    let target_name = target_name.to_lowercase();
    user_id.ok_or_else(|| format!("user_id required for {target_name}"))
}

fn require_pyrogram_session_user_id(
    user_id: Option<i64>,
    target_name: &str,
) -> Result<i64, String> {
    let target_name = target_name.to_lowercase();
    user_id.ok_or_else(|| format!("user_id missing for {target_name}"))
}

fn require_pyrogram_string_user_id(
    user_id: Option<i64>,
    target_name: &str,
) -> Result<i64, String> {
    let target_name = target_name.to_lowercase();
    user_id.ok_or_else(|| format!("user_id missing for {target_name}"))
}

fn decode_url_safe_base64(value: &str) -> Result<Vec<u8>, base64::DecodeError> {
    let padding_len = (4 - (value.len() % 4)) % 4;
    let padded = format!("{value}{}", "=".repeat(padding_len));
    base64::engine::general_purpose::URL_SAFE.decode(padded)
}

fn normalize_json_output_path(output_path: &str) -> PathBuf {
    let path = PathBuf::from(output_path);

    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case("json") => path,
        _ => with_json_extension(&path),
    }
}

fn normalize_telethon_output_path(output_path: &str) -> PathBuf {
    let path = PathBuf::from(output_path);

    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case("session") => path,
        _ => with_extension(&path, "session"),
    }
}

fn normalize_pyrogram_output_path(output_path: &str) -> PathBuf {
    let path = PathBuf::from(output_path);

    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case("session") => path,
        _ => with_extension(&path, "session"),
    }
}

fn normalize_text_output_path(output_path: &str) -> PathBuf {
    let path = PathBuf::from(output_path);

    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case("txt") => path,
        _ => with_extension(&path, "txt"),
    }
}

fn write_auth_key_export_file(
    dc_id: i32,
    auth_key: &[u8],
    user_id: i64,
    output_path: &Path,
) -> Result<(), String> {
    prepare_output_path(output_path)?;

    let content = format!(
        "dc_id={dc_id}\nuser_id={user_id}\nauth_key={}\n",
        hex::encode(auth_key)
    );

    fs::write(output_path, content).map_err(|error| format!("auth key save failed: {error}"))?;

    Ok(())
}

fn prepare_output_path(output_path: &Path) -> Result<(), String> {
    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|error| format!("create dir failed: {error}"))?;
        }
    }

    Ok(())
}

fn dc_address(dc_id: i32) -> (&'static str, u16) {
    match dc_id {
        1 => ("149.154.175.53", 443),
        2 => ("149.154.167.51", 443),
        3 => ("149.154.175.100", 443),
        4 => ("149.154.167.91", 443),
        5 => ("91.108.56.130", 443),
        _ => ("149.154.167.51", 443),
    }
}

fn with_json_extension(path: &Path) -> PathBuf {
    with_extension(path, "json")
}

fn with_extension(path: &Path, extension: &str) -> PathBuf {
    let mut normalized = path.to_path_buf();
    normalized.set_extension(extension);
    normalized
}



