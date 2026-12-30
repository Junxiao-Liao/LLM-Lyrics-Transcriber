use super::SidePanel;
use crate::application::{AppScreen, LyricsTranscriberApp};
use crate::icons::{icon, Icon};
use crate::songs::sidebar_width;
use crate::theme::{with_alpha, Theme};
use gpui::{
    div, prelude::*, px, AnyElement, Context, ExternalPaths, MouseButton, MouseMoveEvent, Render,
    Window,
};

const NARROWEST_COMFORTABLE_CENTER: f32 = 560.0;
const NARROWEST_LYRICS_BESIDE_PANEL: f32 = 460.0;
const NARROWEST_SINGLE_ROW_HEADER: f32 = 560.0;
const NARROWEST_PLAYER_WITH_VOLUME: f32 = 640.0;

impl Render for LyricsTranscriberApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme(window);
        self.keep_focus_in_floating_layer(window, cx);
        let screen = match self.active_screen {
            AppScreen::Main => self.main_screen(theme, window, cx),
            AppScreen::Settings => self.settings_screen(theme, cx),
        };
        let root = div()
            .id("application")
            .track_focus(&self.focus_handle)
            .relative()
            .size_full()
            .bg(theme.canvas)
            .text_color(theme.text_primary)
            .text_size(theme.body_text_size())
            .on_mouse_move(cx.listener(Self::follow_timestamp_drag))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.release_timestamp(window, cx)),
            )
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.show_screen(AppScreen::Main, cx);
                this.add_song_paths(paths.paths().to_vec(), cx);
            }))
            .child(screen)
            .children(self.notification_overlay(theme, cx))
            .children(self.departure_confirmation(theme, cx))
            .when(cx.has_active_drag(), |element| {
                element.child(file_drop_highlight(
                    theme,
                    self.open_side_panel != Some(SidePanel::GenerateOptions),
                ))
            });
        Self::with_keyboard_shortcuts(root, cx)
    }
}

impl LyricsTranscriberApp {
    fn follow_timestamp_drag(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.timestamp_drag.is_none() {
            return;
        }
        if event.dragging() {
            self.update_timestamp_drag(event.position.x.into(), cx);
        } else {
            self.release_timestamp(window, cx);
        }
    }

    fn release_timestamp(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(line_index) = self.timestamp_drag.as_ref().map(|drag| drag.line_index) else {
            return;
        };
        if self.finish_timestamp_drag(cx) {
            self.focus_main_screen(window, cx);
        } else {
            self.begin_timestamp_edit(line_index, window, cx);
        }
    }

    fn main_screen(&mut self, theme: Theme, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let window_width = window.viewport_size().width;
        let panel_width = if self.open_side_panel.is_some() {
            theme.panel_size(328.0)
        } else {
            px(0.0)
        };
        let center_width =
            |compact: bool| window_width - panel_width - sidebar_width(theme, compact);
        let compact = self.songs.is_empty()
            || center_width(false) < theme.panel_size(NARROWEST_COMFORTABLE_CENTER);
        let narrow_header = window_width - sidebar_width(theme, compact)
            < theme.control_size(NARROWEST_SINGLE_ROW_HEADER);
        let center = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(self.song_header(theme, narrow_header, cx));
        let center = if let Some(step) = self.model_connection.setup_step {
            center.child(self.model_setup_view(theme, step, cx))
        } else if self.songs.is_empty() {
            center.child(self.empty_view(theme, cx))
        } else {
            let narrow_player = window_width - sidebar_width(theme, compact)
                < theme.panel_size(NARROWEST_PLAYER_WITH_VOLUME);
            let panel_covers_lyrics =
                center_width(compact) < theme.panel_size(NARROWEST_LYRICS_BESIDE_PANEL);
            center
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .child(self.lyrics_surface(theme, cx))
                        .children(self.side_panel(theme, panel_covers_lyrics, cx)),
                )
                .child(self.player_bar(theme, narrow_player, cx))
        };
        div()
            .size_full()
            .flex()
            .child(self.song_sidebar(theme, compact, cx))
            .child(center)
            .into_any_element()
    }
}

fn file_drop_highlight(theme: Theme, covers_screen: bool) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .p_3()
        .when(covers_screen, |element| {
            element.bg(with_alpha(theme.canvas, 0.94))
        })
        .child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(20.0))
                .border_2()
                .border_color(theme.accent_text)
                .when(covers_screen, |element| {
                    element.bg(theme.accent_subtle).child(icon(
                        Icon::AddNote,
                        theme.control_size(96.0),
                        theme.accent_text,
                    ))
                }),
        )
        .into_any_element()
}
