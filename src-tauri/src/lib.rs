mod analysis;
mod commands;
mod core;
mod io;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::preview_file,
            commands::read_text_file,
            commands::import_map,
            commands::import_matrix,
            commands::matrix_grid,
            commands::interpolate_grid,
            commands::resolve_levels,
            commands::build_map,
            commands::analyze_limit,
            commands::smooth_series,
            commands::list_colormaps,
            commands::save_colormap,
            commands::build_wot,
            commands::build_surface,
            commands::const_section,
            commands::curve_section,
            commands::map_operation,
            commands::combine_efficiency_maps,
            commands::combine_by_formula,
            commands::extract_optimal_curve,
            commands::save_project,
            commands::load_project,
            commands::write_export,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
