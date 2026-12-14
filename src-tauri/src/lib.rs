mod db;
mod notes;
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

    let mut app = builder
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            notes::commands::create_note,
            notes::commands::get_note,
            notes::commands::update_note,
            notes::commands::set_note_color,
            notes::commands::delete_note
        ])
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let database = db::Database::open_in_dir(&data_dir)?;
            app.manage(database);
            tray::setup(app)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    tray::configure_app(&mut app);
    app.run(tray::handle_run_event);
}
