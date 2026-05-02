mod commands;
mod db;
mod error;
mod models;

use std::sync::Mutex;

use commands::AppState;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_dir = app.path().app_data_dir().expect("no app data dir");
            std::fs::create_dir_all(&app_dir).expect("cannot create app dir");
            let db_path = app_dir.join("novel-rewrite.db");
            let conn = db::init_db(&db_path).expect("db init failed");
            app.manage(AppState {
                db: Mutex::new(conn),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_workspace,
            commands::upsert_project,
            commands::upsert_volume,
            commands::upsert_chapter,
            commands::upsert_character,
            commands::upsert_relationship_card,
            commands::upsert_scene,
            commands::upsert_prompt_template,
            commands::upsert_model_profile,
            commands::save_chapter_version,
            commands::save_brief,
            commands::save_qa_report,
            commands::run_prompt,
            commands::import_chapter_file,
            commands::export_chapter,
            commands::save_api_key,
            commands::delete_api_key,
            commands::get_api_key_status,
            commands::list_run_logs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
