#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(panic = "unwind"))]
compile_error!("AltTabio requires panic=unwind to contain panics at native callback boundaries");

#[cfg(windows)]
mod app_icon;
#[cfg(windows)]
mod app_messages;
#[cfg(windows)]
mod clipboard;
#[cfg(windows)]
mod dialog_host;
#[cfg(windows)]
mod filter_popup;
#[cfg(windows)]
mod hook;
#[cfg(windows)]
mod layered_surface;
#[cfg(windows)]
mod native_drawing;
#[cfg(windows)]
mod native_theme;
#[cfg(windows)]
mod preview;
#[cfg(windows)]
mod process_info;
#[cfg(windows)]
mod renderer;
#[cfg(windows)]
mod settings_dialog;
#[cfg(windows)]
mod settings_io;
#[cfg(windows)]
mod shell_menu;
#[cfg(windows)]
mod single_instance;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod switcher_font;
#[cfg(windows)]
mod task_icon;
#[cfg(windows)]
mod task_query;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod ui_language;
#[cfg(windows)]
mod update_window;
#[cfg(windows)]
mod win32;
#[cfg(windows)]
mod win_events;
#[cfg(windows)]
mod windows_app;
#[cfg(windows)]
mod windows_updater;

#[cfg(windows)]
fn main() {
    ui_language::initialize_system();
    let arguments = std::env::args_os().collect::<Vec<_>>();
    if windows_updater::run_helper(&arguments) {
        return;
    }
    let preview_mode = arguments.iter().any(|argument| argument == "--preview");
    let dwm_preview = !arguments
        .iter()
        .any(|argument| argument == "--no-dwm-preview");
    let (settings_store, mut settings) = match settings_io::SettingsStore::load_adjacent() {
        Ok(loaded) => loaded,
        Err(error) => {
            windows_app::show_fatal_error(&error);
            return;
        }
    };
    if preview_mode
        && arguments
            .iter()
            .any(|argument| argument == "--full-desktop-preview")
    {
        settings.appearance.full_desktop_preview = true;
    }
    alttabio::localization::set_language(settings.general.language);
    if let Err(error) = windows_app::run(preview_mode, dwm_preview, settings, settings_store) {
        windows_app::show_fatal_error(&error.to_string());
    }
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("AltTabio requires Windows.");
    std::process::ExitCode::FAILURE
}
