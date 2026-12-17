mod bootstrapper;
mod commands;
mod fps_cap;
mod gpu_detect;
mod fastflags;
mod game_media;
mod models;
mod paths;
mod power;
mod render_pipeline;
mod roblox_api;
mod session;
mod update;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Watch RobloxPlayerBeta.exe lifecycle; restores the original
            // power plan automatically when the game exits and toggles
            // the frontend gpu-paused state for the session duration.
            power::recover_on_startup();
            session::spawn_monitor(app.handle().clone());
            Ok(())
        })
        .on_window_event(|_window, event| {
            // Launcher closing while the game still runs: restore now.
            if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                power::end_session();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::launch_game,
            commands::get_profile_flags,
            commands::list_games,
            commands::upsert_game,
            commands::delete_game,
            commands::select_game,
            commands::get_selected_game_id,
            commands::get_settings,
            commands::save_settings,
            commands::reset_all,
            commands::list_regions,
            commands::ping_regions,
            commands::scan_cache,
            commands::clean_cache,
            commands::save_custom_font,
            commands::get_custom_font,
            commands::delete_custom_font,
            commands::open_path,
            commands::get_app_info,
            gpu_detect::get_gpu_info,
            game_media::get_game_media,
            roblox_api::get_game_info,
            fps_cap::get_fps_cap,
            fps_cap::set_fps_cap,
            fps_cap::reset_fps_cap,
            power::get_power_status,
            session::clean_prelaunch,
            update::check_update,
            update::open_update_download,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ObsiLite");
}
