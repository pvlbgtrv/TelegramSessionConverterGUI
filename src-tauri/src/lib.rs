mod tdata;
mod tdata_writer;

#[tauri::command]
fn convert_tdata_to_json(tdata_path: &str, output_path: &str) -> Result<(), String> {
    tdata::convert_tdata_to_json_file(tdata_path, output_path)
}

#[tauri::command]
fn convert_tdata_to_telethon_session(tdata_path: &str, output_path: &str) -> Result<(), String> {
    tdata::convert_tdata_to_telethon_session_file(tdata_path, output_path)
}

#[tauri::command]
fn convert_auth_key_to_telethon_session(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_auth_key_to_telethon_session_file(dc_id, auth_key_hex, user_id, output_path)
}

#[tauri::command]
fn convert_tdata_to_telethon_string_session(
    tdata_path: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_tdata_to_telethon_string_session_file(tdata_path, output_path)
}

#[tauri::command]
fn convert_auth_key_to_telethon_string_session(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_auth_key_to_telethon_string_session_file(
        dc_id,
        auth_key_hex,
        user_id,
        output_path,
    )
}

#[tauri::command]
fn convert_tdata_to_pyrogram_session(tdata_path: &str, output_path: &str) -> Result<(), String> {
    tdata::convert_tdata_to_pyrogram_session_file(tdata_path, output_path)
}

#[tauri::command]
fn convert_auth_key_to_pyrogram_session(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_auth_key_to_pyrogram_session_file(dc_id, auth_key_hex, user_id, output_path)
}

#[tauri::command]
fn convert_tdata_to_pyrogram_string_session(
    tdata_path: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_tdata_to_pyrogram_string_session_file(tdata_path, output_path)
}

#[tauri::command]
fn convert_auth_key_to_pyrogram_string_session(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_auth_key_to_pyrogram_string_session_file(
        dc_id,
        auth_key_hex,
        user_id,
        output_path,
    )
}

#[tauri::command]
fn convert_auth_key_to_tdata_folder(
    dc_id: i32,
    auth_key_hex: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<String, String> {
    tdata::convert_auth_key_to_tdata_folder(dc_id, auth_key_hex, user_id, output_path)
}

#[tauri::command]
fn convert_telethon_session_to_telethon_string_session(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_telethon_session_to_telethon_string_session_file(session_path, output_path)
}

#[tauri::command]
fn convert_telethon_session_to_pyrogram_session(
    session_path: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_telethon_session_to_pyrogram_session_file(session_path, user_id, output_path)
}

#[tauri::command]
fn convert_telethon_session_to_pyrogram_string_session(
    session_path: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_telethon_session_to_pyrogram_string_session_file(
        session_path,
        user_id,
        output_path,
    )
}

#[tauri::command]
fn convert_telethon_session_to_auth_key(
    session_path: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_telethon_session_to_auth_key_file(session_path, user_id, output_path)
}

#[tauri::command]
fn convert_telethon_session_to_tdata_folder(
    session_path: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<String, String> {
    tdata::convert_telethon_session_to_tdata_folder(session_path, user_id, output_path)
}

#[tauri::command]
fn convert_telethon_string_session_to_telethon_session(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_telethon_string_session_to_telethon_session_file(string_session, output_path)
}

#[tauri::command]
fn convert_telethon_string_session_to_pyrogram_session(
    string_session: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_telethon_string_session_to_pyrogram_session_file(
        string_session,
        user_id,
        output_path,
    )
}

#[tauri::command]
fn convert_telethon_string_session_to_pyrogram_string_session(
    string_session: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_telethon_string_session_to_pyrogram_string_session_file(
        string_session,
        user_id,
        output_path,
    )
}

#[tauri::command]
fn convert_telethon_string_session_to_auth_key(
    string_session: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_telethon_string_session_to_auth_key_file(
        string_session,
        user_id,
        output_path,
    )
}

#[tauri::command]
fn convert_telethon_string_session_to_tdata_folder(
    string_session: &str,
    user_id: Option<i64>,
    output_path: &str,
) -> Result<String, String> {
    tdata::convert_telethon_string_session_to_tdata_folder(
        string_session,
        user_id,
        output_path,
    )
}

#[tauri::command]
fn convert_pyrogram_session_to_telethon_session(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_pyrogram_session_to_telethon_session_file(session_path, output_path)
}

#[tauri::command]
fn convert_pyrogram_session_to_telethon_string_session(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_pyrogram_session_to_telethon_string_session_file(session_path, output_path)
}

#[tauri::command]
fn convert_pyrogram_session_to_pyrogram_string_session(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_pyrogram_session_to_pyrogram_string_session_file(session_path, output_path)
}

#[tauri::command]
fn convert_pyrogram_session_to_auth_key(
    session_path: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_pyrogram_session_to_auth_key_file(session_path, output_path)
}

#[tauri::command]
fn convert_pyrogram_session_to_tdata_folder(
    session_path: &str,
    output_path: &str,
) -> Result<String, String> {
    tdata::convert_pyrogram_session_to_tdata_folder(session_path, output_path)
}

#[tauri::command]
fn convert_pyrogram_string_session_to_telethon_session(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_pyrogram_string_session_to_telethon_session_file(
        string_session,
        output_path,
    )
}

#[tauri::command]
fn convert_pyrogram_string_session_to_telethon_string_session(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_pyrogram_string_session_to_telethon_string_session_file(
        string_session,
        output_path,
    )
}

#[tauri::command]
fn convert_pyrogram_string_session_to_pyrogram_session(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_pyrogram_string_session_to_pyrogram_session_file(
        string_session,
        output_path,
    )
}

#[tauri::command]
fn convert_pyrogram_string_session_to_auth_key(
    string_session: &str,
    output_path: &str,
) -> Result<(), String> {
    tdata::convert_pyrogram_string_session_to_auth_key_file(string_session, output_path)
}

#[tauri::command]
fn convert_pyrogram_string_session_to_tdata_folder(
    string_session: &str,
    output_path: &str,
) -> Result<String, String> {
    tdata::convert_pyrogram_string_session_to_tdata_folder(string_session, output_path)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            convert_tdata_to_json,
            convert_tdata_to_telethon_session,
            convert_auth_key_to_telethon_session,
            convert_tdata_to_telethon_string_session,
            convert_auth_key_to_telethon_string_session,
            convert_tdata_to_pyrogram_session,
            convert_auth_key_to_pyrogram_session,
            convert_tdata_to_pyrogram_string_session,
            convert_auth_key_to_pyrogram_string_session,
            convert_auth_key_to_tdata_folder,
            convert_telethon_session_to_telethon_string_session,
            convert_telethon_session_to_pyrogram_session,
            convert_telethon_session_to_pyrogram_string_session,
            convert_telethon_session_to_auth_key,
            convert_telethon_session_to_tdata_folder,
            convert_telethon_string_session_to_telethon_session,
            convert_telethon_string_session_to_pyrogram_session,
            convert_telethon_string_session_to_pyrogram_string_session,
            convert_telethon_string_session_to_auth_key,
            convert_telethon_string_session_to_tdata_folder,
            convert_pyrogram_session_to_telethon_session,
            convert_pyrogram_session_to_telethon_string_session,
            convert_pyrogram_session_to_pyrogram_string_session,
            convert_pyrogram_session_to_auth_key,
            convert_pyrogram_session_to_tdata_folder,
            convert_pyrogram_string_session_to_telethon_session,
            convert_pyrogram_string_session_to_telethon_string_session,
            convert_pyrogram_string_session_to_pyrogram_session,
            convert_pyrogram_string_session_to_auth_key,
            convert_pyrogram_string_session_to_tdata_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
