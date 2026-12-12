pub mod commands;
pub mod dto;
pub mod engine;

use std::sync::Mutex;

use commands::Workspace;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(Workspace::default()))
        .invoke_handler(tauri::generate_handler![
            commands::get_scene,
            commands::set_module,
            commands::create_cell,
            commands::create_var,
            commands::move_cell,
            commands::delete_cells,
            commands::assemble,
            commands::assemble_neg,
            commands::group,
            commands::assemble_power,
            commands::undo,
            commands::redo,
            commands::clear,
            commands::cancel_assembly,
            commands::evaluate,
            commands::assemble_equation,
            commands::check_equation,
            commands::new_challenge,
            commands::guess,
            commands::refine,
            commands::coarsen,
            commands::simplify,
            commands::open_cell,
            commands::lesson,
            commands::oficina_sheets,
            commands::oficina_solution,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
