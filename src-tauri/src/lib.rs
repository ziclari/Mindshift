mod baskets;
mod db;
mod notes;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            baskets::create_basket,
            baskets::list_baskets,
            baskets::list_baskets_in_parent,
            baskets::get_basket,
            baskets::update_basket,
            baskets::delete_basket,
            notes::create_note,
            notes::list_notes,
            notes::list_notes_in_basket,
            notes::list_all_notes,
            notes::get_note,
            notes::update_note,
            notes::move_note_command,
            notes::delete_note,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
