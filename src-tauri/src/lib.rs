mod db;
mod fab;
mod geometry;
mod notes;
mod shortcuts;
mod tray;
mod windows;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();

    // Must be registered first: a second launch is redirected to this process
    // instead of starting another one (and a second SQLite writer).
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        // Surface the running instance by showing its hidden windows.
        tray::show_all(app);
    }));

    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_autostart::init(
        tauri_plugin_autostart::MacosLauncher::LaunchAgent,
        None,
    ));

    #[cfg(desktop)]
    let builder = builder.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(shortcuts::handle)
            .build(),
    );

    let mut app = builder
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            windows::note::on_window_event(window, event);
        })
        .invoke_handler(tauri::generate_handler![
            notes::commands::create_note,
            notes::commands::get_note,
            notes::commands::update_note,
            notes::commands::set_note_color,
            notes::commands::delete_note,
            notes::commands::list_notes,
            notes::commands::show_note,
            notes::commands::hide_note,
            notes::commands::list_deleted_notes,
            notes::commands::restore_note,
            notes::commands::purge_note,
            notes::commands::empty_trash,
            notes::commands::get_note_always_on_top,
            notes::commands::set_note_always_on_top,
            shortcuts::commands::list_shortcuts,
            shortcuts::commands::set_shortcut,
            shortcuts::commands::reset_shortcut,
            shortcuts::commands::suspend_shortcuts,
            shortcuts::commands::resume_shortcuts,
            fab::commands::fab_set_expanded,
            fab::commands::fab_run_action,
            fab::commands::fab_hide,
            fab::commands::fab_show_tip,
            fab::commands::fab_hide_tip,
            fab::commands::fab_get_settings,
            fab::commands::fab_update_settings
        ])
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let database = db::Database::open_in_dir(&data_dir)?;
            app.manage(database);
            // Drop notes that have been in "Recently Deleted" past the retention
            // period, before the tray lists them.
            if let Err(err) = notes::purge_expired(app.handle()) {
                eprintln!("failed to purge old deleted notes: {err}");
            }
            tray::setup(app)?;
            shortcuts::init(app.handle());
            fab::init(app.handle());
            notes::start_geometry_saver(app.handle());
            if let Err(err) = notes::restore_notes(app.handle()) {
                eprintln!("failed to restore notes: {err}");
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    tray::configure_app(&mut app);
    app.run(tray::handle_run_event);
}
