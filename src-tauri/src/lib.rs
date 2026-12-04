mod commands;
mod comparisons;
mod settings;
mod store;
mod updates;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // Used from Rust only; the web view is granted no clipboard permissions.
        .plugin(tauri_plugin_clipboard_manager::init())
        // Used from Rust only, through the update commands; the web view is granted nothing.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(comparisons::Comparisons::default())
        .manage(comparisons::CurrentInspection::default())
        .manage(updates::PendingUpdate::default())
        .setup(|app| {
            // Without a data folder, comparisons still work; settings and history say why they cannot.
            let store = match app.path().app_data_dir() {
                Ok(dir) => store::Store::open(&dir.join("fileverge.sqlite3")),
                Err(error) => store::Store::unavailable(error.to_string()),
            };
            app.manage(store);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::inspect_location,
            commands::validate_selection,
            commands::start_comparison,
            commands::cancel_comparison,
            commands::query_results,
            commands::reveal_entry,
            commands::inspect_entry,
            commands::cancel_inspection,
            commands::copy_text,
            commands::discard_comparison,
            commands::get_settings,
            commands::save_settings,
            commands::list_history,
            commands::open_history,
            commands::delete_history,
            commands::clear_history,
            commands::export_report,
            updates::app_version,
            updates::check_for_update,
            updates::install_update,
            updates::open_release_page,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Fileverge");
}
