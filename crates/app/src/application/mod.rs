mod background_events;
mod floating_layer_focus;
mod keyboard_shortcuts;
mod text_inputs;

pub(crate) use background_events::BackgroundEvent;
pub(crate) use floating_layer_focus::FloatingLayer;
pub(crate) use keyboard_shortcuts::bind_application_shortcuts;
pub(crate) use text_inputs::ApplicationTextInputs;

use crate::controls::text_input::TextInputEvent;
use crate::departure::Departure;
use crate::generation::BatchKind;
use crate::lyrics::{LyricLineEdit, OffsetScope, TimestampDrag};
use crate::main_screen::SidePanel;
use crate::model_connection::ModelConnectionState;
use crate::notifications::Notification;
use crate::songs::RemovedSongs;
use crate::theme::Theme;
use gpui::{Context, FocusHandle, Focusable, ScrollHandle, Window};
use lyrics_audio::audio_playback::AudioPlaybackHandle;
use lyrics_core::song_queue::{GenerationTranscriptBlock, SongQueueItem};
use lyrics_runtime::batch::{BatchEvent, BatchRunnerHandle};
use lyrics_runtime::updater::{AvailableUpdate, VerifiedUpdateDownload};
use lyrics_storage::app_paths::AppPaths;
use lyrics_storage::app_settings::{
    font_scale_multiplier, load_settings, AppSettings, SettingsLoadWarning,
};
use lyrics_storage::application_log::append_application_log;
use lyrics_storage::localization::translate;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AppScreen {
    Main,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenMenu {
    OutputLanguage,
    Model,
    SaveLyrics,
    TimestampOffset { line_index: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DraggedSlider {
    PlaybackPosition,
    PlaybackVolume,
    FontScale,
}

pub struct LyricsTranscriberApp {
    pub(crate) focus_handle: FocusHandle,
    pub(crate) floating_layer_focus_handle: FocusHandle,
    pub(crate) focused_floating_layer: Option<FloatingLayer>,
    pub(crate) focus_before_floating_layer: Option<FocusHandle>,
    pub(crate) paths: AppPaths,
    pub(crate) settings: AppSettings,
    pub(crate) text_inputs: ApplicationTextInputs,
    pub(crate) active_screen: AppScreen,
    pub(crate) open_side_panel: Option<SidePanel>,
    pub(crate) open_menu: Option<OpenMenu>,
    pub(crate) dragged_slider: Option<DraggedSlider>,
    pub(crate) notifications: Vec<Notification>,
    pub(crate) next_notification_id: u64,
    pub(crate) background_event_sender: async_channel::Sender<BackgroundEvent>,

    pub(crate) songs: Vec<SongQueueItem>,
    pub(crate) selected_song_id: Option<Uuid>,
    pub(crate) running_song_scans: usize,
    pub(crate) removed_songs: HashMap<u64, RemovedSongs>,

    pub(crate) batch_event_sender: async_channel::Sender<BatchEvent>,
    pub(crate) batch_runner: BatchRunnerHandle,
    pub(crate) running_batch: Option<(BatchKind, Vec<Uuid>)>,
    pub(crate) batch_is_stopping: bool,
    pub(crate) generation_started_at: HashMap<Uuid, Instant>,
    pub(crate) generation_transcripts: HashMap<Uuid, Vec<GenerationTranscriptBlock>>,
    pub(crate) thinking_expanded: bool,
    pub(crate) thinking_scroll_handle: ScrollHandle,

    pub(crate) selected_line_index: Option<usize>,
    pub(crate) lyric_line_edit: Option<LyricLineEdit>,
    pub(crate) timestamp_drag: Option<TimestampDrag>,
    pub(crate) last_timestamp_scroll: Option<(usize, Instant)>,
    pub(crate) offset_scope: OffsetScope,
    pub(crate) offset_input_invalid: bool,
    pub(crate) tap_to_sync_active: bool,
    pub(crate) lyrics_scroll_handle: ScrollHandle,

    pub(crate) playback: AudioPlaybackHandle,
    pub(crate) playback_song_id: Option<Uuid>,
    pub(crate) playback_position_milliseconds: u64,
    pub(crate) playback_error: Option<String>,
    pub(crate) playback_volume: f32,
    pub(crate) playback_volume_before_mute: f32,
    pub(crate) follow_playing_line: bool,
    pub(crate) last_followed_line: Option<usize>,

    pub(crate) refining_song_id: Option<Uuid>,
    pub(crate) refinement_cancelled: Option<Arc<AtomicBool>>,
    pub(crate) refinement_generation: u64,
    pub(crate) refinement_error: Option<(Uuid, String)>,
    pub(crate) refinement_scroll_handle: ScrollHandle,

    pub(crate) export_selected_song_ids: HashSet<Uuid>,
    pub(crate) failed_export_song_ids: HashSet<Uuid>,
    pub(crate) output_file_name_pattern_invalid: bool,
    pub(crate) export_folder_picker_open: bool,

    pub(crate) model_connection: ModelConnectionState,

    pub(crate) font_scale_preview_percent: Option<u16>,
    pub(crate) available_update: Option<AvailableUpdate>,
    pub(crate) update_check_running: bool,
    pub(crate) update_download_running: bool,
    pub(crate) update_download_progress: Option<(u64, u64)>,
    pub(crate) update_download_cancelled: Option<Arc<AtomicBool>>,
    pub(crate) downloaded_update: Option<VerifiedUpdateDownload>,
    pub(crate) departure_to_confirm: Option<Departure>,
}

impl LyricsTranscriberApp {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text_inputs = ApplicationTextInputs::new(cx);
        let paths = AppPaths::resolve().expect("application paths must resolve");
        if let Err(error) = paths.ensure_directories() {
            eprintln!("failed to create application directories: {error}");
        }
        let loaded_settings = load_settings(&paths);
        let settings = loaded_settings.settings;
        let settings_warning = loaded_settings.warning;
        log_application_start(&paths, settings_warning.as_ref());
        let playback_volume = settings.playback_volume.clamp(0.0, 1.5);
        let playback = AudioPlaybackHandle::spawn();
        playback.set_volume(playback_volume);
        let (background_event_sender, background_events) = async_channel::bounded(256);
        let (batch_event_sender, batch_events) = async_channel::bounded(256);
        forward_events(background_events, Self::handle_background_event, cx);
        forward_events(batch_events, Self::handle_batch_event, cx);
        forward_events(playback.events.clone(), Self::handle_playback_event, cx);
        let mut app = Self {
            focus_handle: cx.focus_handle(),
            floating_layer_focus_handle: cx.focus_handle(),
            focused_floating_layer: None,
            focus_before_floating_layer: None,
            paths,
            settings,
            text_inputs,
            active_screen: AppScreen::Main,
            open_side_panel: None,
            open_menu: None,
            dragged_slider: None,
            notifications: Vec::new(),
            next_notification_id: 1,
            background_event_sender,
            songs: Vec::new(),
            selected_song_id: None,
            running_song_scans: 0,
            removed_songs: HashMap::new(),
            batch_event_sender,
            batch_runner: BatchRunnerHandle::new(),
            running_batch: None,
            batch_is_stopping: false,
            generation_started_at: HashMap::new(),
            generation_transcripts: HashMap::new(),
            thinking_expanded: false,
            thinking_scroll_handle: ScrollHandle::new(),
            selected_line_index: None,
            lyric_line_edit: None,
            timestamp_drag: None,
            last_timestamp_scroll: None,
            offset_scope: OffsetScope::ThisLine,
            offset_input_invalid: false,
            tap_to_sync_active: false,
            lyrics_scroll_handle: ScrollHandle::new(),
            playback,
            playback_song_id: None,
            playback_position_milliseconds: 0,
            playback_error: None,
            playback_volume,
            playback_volume_before_mute: playback_volume.max(0.05),
            follow_playing_line: true,
            last_followed_line: None,
            refining_song_id: None,
            refinement_cancelled: None,
            refinement_generation: 0,
            refinement_error: None,
            refinement_scroll_handle: ScrollHandle::new(),
            export_selected_song_ids: HashSet::new(),
            failed_export_song_ids: HashSet::new(),
            output_file_name_pattern_invalid: false,
            export_folder_picker_open: false,
            model_connection: ModelConnectionState::default(),
            font_scale_preview_percent: None,
            available_update: None,
            update_check_running: false,
            update_download_running: false,
            update_download_progress: None,
            update_download_cancelled: None,
            downloaded_update: None,
            departure_to_confirm: None,
        };
        app.apply_input_theme(cx);
        app.apply_input_placeholders(cx);
        app.show_active_profile(cx);
        if !app.model_connection_is_ready() {
            app.open_model_setup(cx);
        }
        if settings_warning.is_some() {
            app.warn_about_reset_settings(cx);
        }
        app.sync_output_file_name_pattern_text(cx);
        app.subscribe_to_text_inputs(window, cx);
        if app.settings.updates.check_updates_on_startup {
            app.start_update_check(cx, false);
        }
        app
    }

    fn subscribe_to_text_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [
            self.text_inputs.lyric_line.clone(),
            self.text_inputs.lyric_timestamp.clone(),
        ] {
            cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
                TextInputEvent::Submitted => {
                    this.commit_lyric_line_edit(cx);
                    this.focus_main_screen(window, cx);
                }
                TextInputEvent::Cancelled => {
                    this.cancel_lyric_line_edit(cx);
                    this.focus_main_screen(window, cx);
                }
                TextInputEvent::Edited => {}
            })
            .detach();
            let input_focus = input.focus_handle(cx);
            cx.on_blur(&input_focus, window, |this, _, cx| {
                this.commit_lyric_line_edit(cx)
            })
            .detach();
        }
        cx.subscribe_in(
            &self.text_inputs.timestamp_offset.clone(),
            window,
            |this, _, event, window, cx| match event {
                TextInputEvent::Submitted => this.apply_typed_offset(cx),
                TextInputEvent::Cancelled => {
                    this.dismiss_topmost(window, cx);
                }
                TextInputEvent::Edited => this.offset_input_invalid = false,
            },
        )
        .detach();
        cx.subscribe_in(
            &self.text_inputs.refinement_request.clone(),
            window,
            |this, _, event, window, cx| match event {
                TextInputEvent::Submitted => this.start_refinement(cx),
                TextInputEvent::Cancelled => {
                    this.dismiss_topmost(window, cx);
                }
                TextInputEvent::Edited => cx.notify(),
            },
        )
        .detach();
        cx.subscribe_in(
            &self.text_inputs.reference_lyrics.clone(),
            window,
            |this, _, event, window, cx| match event {
                TextInputEvent::Edited => this.save_typed_reference_lyrics(cx),
                TextInputEvent::Cancelled => {
                    this.dismiss_topmost(window, cx);
                }
                TextInputEvent::Submitted => {}
            },
        )
        .detach();
        cx.subscribe_in(
            &self.text_inputs.output_file_name_pattern.clone(),
            window,
            |this, _, event, window, cx| match event {
                TextInputEvent::Edited => this.save_typed_output_file_name_pattern(cx),
                TextInputEvent::Cancelled => {
                    this.dismiss_topmost(window, cx);
                }
                TextInputEvent::Submitted => this.focus_main_screen(window, cx),
            },
        )
        .detach();
        self.subscribe_to_connection_inputs(window, cx);
        cx.on_focus_lost(window, |this, window, cx| {
            this.focus_main_screen(window, cx)
        })
        .detach();
    }

    fn subscribe_to_connection_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.subscribe_in(
            &self.text_inputs.api_key.clone(),
            window,
            |this, _, event, window, cx| match event {
                TextInputEvent::Submitted => this.submit_connection_field(window, cx),
                TextInputEvent::Cancelled => {
                    this.clear_typed_api_key(cx);
                    this.focus_main_screen(window, cx);
                }
                TextInputEvent::Edited => cx.notify(),
            },
        )
        .detach();
        cx.subscribe_in(
            &self.text_inputs.server_address.clone(),
            window,
            |this, _, event, window, cx| match event {
                TextInputEvent::Submitted => this.submit_connection_field(window, cx),
                TextInputEvent::Cancelled => this.focus_main_screen(window, cx),
                TextInputEvent::Edited => this.save_typed_server_address(cx),
            },
        )
        .detach();
        cx.subscribe_in(
            &self.text_inputs.request_timeout.clone(),
            window,
            |this, _, event, window, cx| match event {
                TextInputEvent::Submitted | TextInputEvent::Cancelled => {
                    this.focus_main_screen(window, cx)
                }
                TextInputEvent::Edited => this.save_typed_request_timeout(cx),
            },
        )
        .detach();
        cx.subscribe_in(
            &self.text_inputs.model_search.clone(),
            window,
            |this, _, event, window, cx| match event {
                TextInputEvent::Submitted => this.submit_model_search(window, cx),
                TextInputEvent::Cancelled => {
                    this.dismiss_topmost(window, cx);
                }
                TextInputEvent::Edited => cx.notify(),
            },
        )
        .detach();
        for input in [&self.text_inputs.api_key, &self.text_inputs.server_address] {
            let input_focus = input.focus_handle(cx);
            cx.on_blur(&input_focus, window, |this, _, cx| {
                this.commit_typed_api_key(cx);
                this.load_models_when_possible(cx);
            })
            .detach();
        }
    }

    pub(crate) fn text(&self, key: &str) -> &'static str {
        translate(key, self.settings.ui.language)
    }

    pub(crate) fn text_with(&self, key: &str, values: &[(&str, &str)]) -> String {
        values
            .iter()
            .fold(self.text(key).to_string(), |text, (name, value)| {
                text.replace(&format!("{{{name}}}"), value)
            })
    }

    pub(crate) fn counted_text(&self, key: &str, count: usize) -> String {
        let singular_key = format!("{key}-one");
        self.text_with(
            if count == 1 { &singular_key } else { key },
            &[("count", &count.to_string())],
        )
    }

    pub(crate) fn theme(&self, window: &Window) -> Theme {
        Theme {
            font_scale: font_scale_multiplier(self.settings.ui.font_scale_percent),
            ..Theme::resolve(self.settings.ui.theme, window.appearance())
        }
    }

    pub(crate) fn focus_main_screen(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(crate) fn show_screen(&mut self, screen: AppScreen, cx: &mut Context<Self>) {
        self.commit_typed_api_key(cx);
        self.active_screen = screen;
        self.open_menu = None;
        self.tap_to_sync_active = false;
        if screen == AppScreen::Settings {
            self.load_models_when_possible(cx);
        }
        cx.notify();
    }
}

impl Focusable for LyricsTranscriberApp {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn forward_events<Event: 'static>(
    events: async_channel::Receiver<Event>,
    handle: fn(&mut LyricsTranscriberApp, Event, &mut Context<LyricsTranscriberApp>),
    cx: &mut Context<LyricsTranscriberApp>,
) {
    cx.spawn(async move |this, cx| {
        while let Ok(event) = events.recv().await {
            if this.update(cx, |app, cx| handle(app, event, cx)).is_err() {
                break;
            }
        }
    })
    .detach();
}

fn log_application_start(paths: &AppPaths, warning: Option<&SettingsLoadWarning>) {
    append_application_log(
        paths,
        "info",
        &format!(
            "application starting; version {}; storage mode {:?}",
            env!("CARGO_PKG_VERSION"),
            paths.storage_mode
        ),
    );
    if let Some(warning) = warning {
        append_application_log(
            paths,
            "warning",
            &format!(
                "settings recovered from a corrupted file: {}",
                warning.message
            ),
        );
    }
}
