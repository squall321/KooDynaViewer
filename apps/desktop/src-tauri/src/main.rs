//! KooDynaViewer Desktop Application
//!
//! Tauri-based desktop application for viewing LS-DYNA d3plot results.

#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod commands;

use commands::AppState;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn main() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "koodyna_desktop=debug,koodyna_parser=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting KooDynaViewer Desktop v{}", env!("CARGO_PKG_VERSION"));

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            // File operations
            commands::load_d3plot,
            commands::close_file,
            // Mesh queries
            commands::get_mesh_info,
            commands::get_parts,
            commands::get_nodes,
            commands::get_elements,
            commands::get_element_part_ids,
            commands::get_bounding_box,
            // State queries
            commands::get_state_count,
            commands::get_state_time,
            commands::get_displacements,
            commands::get_deformed_nodes,
            // Results queries
            commands::get_von_mises_stress,
            commands::get_plastic_strain,
            // Export
            commands::export_to_obj,
            commands::export_to_stl,
            commands::export_to_csv,
            // Misc
            commands::get_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
