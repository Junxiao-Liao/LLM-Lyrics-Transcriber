use super::{AppScreen, LyricsTranscriberApp};
use crate::controls::text_input::key_binding;
use gpui::{actions, App, Context, InteractiveElement, KeyDownEvent, Window};

actions!(
    lyrics_transcriber_app,
    [
        ShowMainScreen,
        ShowSettings,
        AddSongs,
        GenerateLyrics,
        StopBatch,
        ExportLyrics,
        UndoLyricChange,
        RedoLyricChange,
        FocusNextControl,
        FocusPreviousControl,
    ]
);

const KEY_CONTEXT: &str = "LyricsTranscriberApp";
const KEYBOARD_SEEK_MILLISECONDS: i64 = 5_000;
const KEYBOARD_VOLUME_STEP: f32 = 0.05;

pub(crate) fn bind_application_shortcuts(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        key_binding("secondary-1", ShowMainScreen, context, cx),
        key_binding("secondary-2", ShowSettings, context, cx),
        key_binding("secondary-3", ShowSettings, context, cx),
        key_binding("secondary-,", ShowSettings, context, cx),
        key_binding("secondary-i", AddSongs, context, cx),
        key_binding("secondary-g", GenerateLyrics, context, cx),
        key_binding("secondary-shift-c", StopBatch, context, cx),
        key_binding("secondary-e", ExportLyrics, context, cx),
        key_binding("secondary-z", UndoLyricChange, context, cx),
        key_binding("secondary-shift-z", RedoLyricChange, context, cx),
        key_binding("tab", FocusNextControl, context, cx),
        key_binding("shift-tab", FocusPreviousControl, context, cx),
    ]);
}

impl LyricsTranscriberApp {
    pub(crate) fn with_keyboard_shortcuts<Element: InteractiveElement>(
        element: Element,
        cx: &mut Context<Self>,
    ) -> Element {
        element
            .key_context(KEY_CONTEXT)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_action(
                cx.listener(|this, _: &ShowMainScreen, _, cx| {
                    this.show_screen(AppScreen::Main, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &ShowSettings, _, cx| {
                this.show_screen(AppScreen::Settings, cx)
            }))
            .on_action(cx.listener(|this, _: &AddSongs, _, cx| {
                this.show_screen(AppScreen::Main, cx);
                this.open_file_picker(cx);
            }))
            .on_action(cx.listener(|this, _: &GenerateLyrics, _, cx| {
                this.show_screen(AppScreen::Main, cx);
                this.start_batch_generation(cx);
            }))
            .on_action(cx.listener(|this, _: &StopBatch, _, cx| this.stop_running_work(cx)))
            .on_action(cx.listener(|this, _: &ExportLyrics, _, cx| {
                this.show_screen(AppScreen::Main, cx);
                this.open_export_or_start(cx);
            }))
            .on_action(cx.listener(|this, _: &UndoLyricChange, _, cx| {
                if this.active_screen == AppScreen::Main {
                    this.undo_lyric_change(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &RedoLyricChange, _, cx| {
                if this.active_screen == AppScreen::Main {
                    this.redo_lyric_change(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &FocusNextControl, window, cx| {
                this.move_control_focus(true, window, cx)
            }))
            .on_action(cx.listener(|this, _: &FocusPreviousControl, window, cx| {
                this.move_control_focus(false, window, cx)
            }))
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let handled = self.handle_escape_key(event, window, cx)
            || self.handle_floating_layer_keys(event, window, cx)
            || self.handle_volume_keys(event, cx)
            || self.handle_song_keys(event, window, cx);
        if handled {
            cx.stop_propagation();
        }
    }

    fn handle_escape_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        event.keystroke.key == "escape"
            && !event.keystroke.modifiers.modified()
            && self.dismiss_topmost(window, cx)
    }

    fn handle_floating_layer_keys(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.keystroke.modifiers.modified() || !self.floating_layer_has_focus(window, cx) {
            return false;
        }
        match event.keystroke.key.as_str() {
            "down" => self.move_control_focus(true, window, cx),
            "up" => self.move_control_focus(false, window, cx),
            _ => return false,
        }
        true
    }

    fn handle_volume_keys(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let modifiers = event.keystroke.modifiers;
        if !modifiers.secondary(cx) || modifiers.number_of_modifiers() != 1 || event.is_held {
            return false;
        }
        let step = match event.keystroke.key.as_str() {
            "up" => KEYBOARD_VOLUME_STEP,
            "down" => -KEYBOARD_VOLUME_STEP,
            _ => return false,
        };
        self.adjust_playback_volume(step, cx);
        true
    }

    fn handle_song_keys(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.active_screen != AppScreen::Main
            || !self.focus_handle.is_focused(window)
            || event.keystroke.modifiers.modified()
        {
            return false;
        }
        match (event.keystroke.key.as_str(), event.is_held) {
            ("up", _) => self.move_line_selection(-1, cx),
            ("down", _) => self.move_line_selection(1, cx),
            (_, true) => return false,
            ("t", _) => self.stamp_tap_to_sync_line(cx),
            ("enter", _) if self.tap_to_sync_active => self.stamp_tap_to_sync_line(cx),
            ("enter", _) => self.edit_selected_line_text(window, cx),
            ("space", _) => self.toggle_playback(cx),
            ("left", _) => self.seek_playback_by_milliseconds(-KEYBOARD_SEEK_MILLISECONDS, cx),
            ("right", _) => self.seek_playback_by_milliseconds(KEYBOARD_SEEK_MILLISECONDS, cx),
            ("delete", _) => self.delete_selected_line(cx),
            _ => return false,
        }
        true
    }

    pub(crate) fn dismiss_topmost(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.departure_to_confirm.take().is_some() {
            cx.notify();
            return true;
        }
        if self.active_screen != AppScreen::Main {
            if self.open_menu.take().is_none() {
                self.show_screen(AppScreen::Main, cx);
            }
            self.focus_main_screen(window, cx);
            return true;
        }
        let dismissed = self.open_menu.take().is_some()
            || self.timestamp_drag.take().is_some()
            || self.open_side_panel.take().is_some()
            || std::mem::take(&mut self.tap_to_sync_active)
            || self.selected_line_index.take().is_some();
        self.focus_main_screen(window, cx);
        dismissed
    }
}
