mod commands;
mod comparisons;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // Used from Rust only; the web view is granted no clipboard permissions.
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(comparisons::Comparisons::default())
        .manage(comparisons::CurrentInspection::default())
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running Fileverge");
}
