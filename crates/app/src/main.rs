#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod application;
mod controls;
mod departure;
mod export;
mod generation;
mod icons;
mod lyrics;
mod main_screen;
mod model_connection;
mod notifications;
mod playback;
mod refinement;
mod settings;
mod songs;
mod theme;

use application::{bind_application_shortcuts, LyricsTranscriberApp};
use controls::text_input::bind_text_input_keys;
use gpui::{
    px, size, App, AppContext, Bounds, Focusable, TaskExt, TitlebarOptions, WindowBounds,
    WindowOptions,
};
use icons::EmbeddedIcons;
use lyrics_storage::app_paths::AppPaths;
use lyrics_storage::application_log::install_panic_log_hook;

fn main() {
    if let Ok(paths) = AppPaths::resolve() {
        let _ = paths.ensure_directories();
        install_panic_log_hook(paths);
    }
    prefer_x11_when_wsl_wayland_is_incompatible();
    gpui_platform::application()
        .with_assets(EmbeddedIcons)
        .run(|cx: &mut App| {
            bind_text_input_keys(cx);
            bind_application_shortcuts(cx);
            let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
            let opening_window = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(900.0), px(600.0))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("LLM Lyrics Transcriber".into()),
                        ..Default::default()
                    }),
                    app_id: Some("dev.lyrics-generator.app".to_string()),
                    focus: true,
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| LyricsTranscriberApp::new(window, cx)),
            );
            cx.spawn(async move |cx| {
                let window = opening_window.await?;
                cx.update(|cx| {
                    window.update(cx, |app, window, cx| {
                        cx.observe_window_appearance(window, |app, window, cx| {
                            app.apply_input_theme_for_appearance(window.appearance(), cx);
                        })
                        .detach();
                        let application = cx.entity().downgrade();
                        window.on_window_should_close(cx, move |_, cx| {
                            application
                                .update(cx, |app, cx| app.window_can_close(cx))
                                .unwrap_or(true)
                        });
                        window.focus(&app.focus_handle(cx), cx);
                        cx.activate(true);
                    })?;
                    anyhow::Ok(())
                })
            })
            .detach_and_log_err(cx);
        });
}

fn prefer_x11_when_wsl_wayland_is_incompatible() {
    #[cfg(target_os = "linux")]
    {
        let running_under_wsl = std::env::var_os("WSL_DISTRO_NAME").is_some()
            || std::fs::read_to_string("/proc/version")
                .map(|version| version.to_ascii_lowercase().contains("microsoft"))
                .unwrap_or(false);
        let x11_available = std::env::var_os("DISPLAY").is_some_and(|display| !display.is_empty());
        if running_under_wsl && x11_available {
            std::env::remove_var("WAYLAND_DISPLAY");
        }
    }
}
