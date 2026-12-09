pub mod commands;
pub mod dto;
pub mod engine;

use std::sync::Mutex;

use engine::scene::Scene;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(Scene::default()))
        .invoke_handler(tauri::generate_handler![
            commands::get_scene,
            commands::create_cell,
            commands::move_cell,
            commands::delete_cells,
            commands::assemble,
            commands::assemble_neg,
            commands::cancel_assembly,
            commands::evaluate,
            commands::open_cell,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
