mod airac;
mod app;
mod commands;
mod config;
mod github_http;
mod plugin;
mod profile;
mod settings;
mod topsky;
mod utils;

use app::AppState;
use commands::*;
use tauri_plugin_log::{Target, TargetKind};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    Target::new(TargetKind::LogDir { file_name: Some("controller-pack-manager".into()) }),
                    Target::new(TargetKind::Stdout),
                ])
                .level(log::LevelFilter::Info)
                .build(),
        )
        .setup(|app| {
            app.handle().remove_menu()?;
            // Release builds have no console, so panics would vanish; send them to the log file.
            let default_hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                log::error!("panic: {}", info);
                default_hook(info);
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_detected_euroscope_config_dir,
            get_detected_installed_airac_version,
            refresh_detected_installed_airac_version,
            is_new_airac_version_available,
            refresh_airac_update_status,
            get_existing_profiles,
            get_hoppie_code,
            get_legacy_hoppie_code,
            update_hoppie_code,
            has_imported_airac_sector_files,
            import_airac_sector_zip,
            update_airac_version,
            get_latest_airac_changelog,
            get_latest_airac_version,
            update_plugin_version,
            get_latest_plugin_changelog,
            fetch_plugin_releases,
            set_euroscope_config_dir,
            clear_euroscope_config_dir_override,
            is_plugin_dev_releases_opted_in,
            set_plugin_dev_releases_opt_in_command,
            get_installed_plugin_version,
            get_latest_plugin_installable_version,
            update_profile,
            delete_profile,
            get_list_configs,
            save_layout,
            load_layout,
            save_screen_config,
            load_screen_config,
            load_boolean_list_configs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
