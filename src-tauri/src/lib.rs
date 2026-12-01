mod commands;
mod comparisons;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(comparisons::Comparisons::default())
        .invoke_handler(tauri::generate_handler![
            commands::inspect_location,
            commands::validate_selection,
            commands::start_comparison,
            commands::cancel_comparison,
            commands::get_results,
            commands::discard_comparison,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Fileverge");
}
