use super::SidePanel;
use crate::application::LyricsTranscriberApp;
use crate::controls::{icon_button, view_title, IconButton};
use crate::icons::Icon;
use crate::songs::{song_artist, song_title};
use crate::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context};

impl LyricsTranscriberApp {
    pub(super) fn song_header(
        &self,
        theme: Theme,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex_none()
            .min_h(theme.control_size(60.0))
            .px_4()
            .py_2()
            .flex()
            .items_center()
            .gap_3()
            .border_b_1()
            .border_color(theme.border_subtle)
            .when(narrow, |header| header.flex_wrap())
            .map(|header| {
                if self.model_connection.setup_step.is_some() {
                    header
                        .justify_end()
                        .child(self.setup_language_choice(theme, cx))
                } else {
                    let tools = self
                        .selected_song()
                        .map(|_| self.song_tool_buttons(theme, cx));
                    let main_actions = self.main_action_buttons(theme, narrow, cx);
                    let header = header.child(self.song_heading(theme));
                    if narrow {
                        header.child(main_actions).children(
                            tools.map(|tools| div().w_full().flex().justify_end().child(tools)),
                        )
                    } else {
                        header.children(tools).child(main_actions)
                    }
                }
            })
            .into_any_element()
    }

    fn song_heading(&self, theme: Theme) -> AnyElement {
        let title = self.selected_song().map(song_title);
        let artist = self.selected_song().and_then(song_artist);
        div()
            .flex_1()
            .min_w_0()
            .children(title.map(|title| view_title(theme, title).truncate()))
            .children(artist.map(|artist| {
                div()
                    .truncate()
                    .text_size(theme.small_text_size())
                    .line_height(theme.small_text_size() * 1.45)
                    .text_color(theme.text_secondary)
                    .child(artist)
            }))
            .into_any_element()
    }

    fn song_tool_buttons(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let editable = self.selected_lyrics_are_editable();
        let (can_undo, can_redo) = self.selected_song().map_or((false, false), |song| {
            (!song.undo_history.is_empty(), !song.redo_history.is_empty())
        });
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(2.0))
            .child(icon_button(
                theme,
                IconButton::new("undo", Icon::Undo, self.text("undo"))
                    .shortcut("secondary-z")
                    .enabled(editable && can_undo),
                cx.listener(|this, _, _, cx| this.undo_lyric_change(cx)),
            ))
            .child(icon_button(
                theme,
                IconButton::new("redo", Icon::Redo, self.text("redo"))
                    .shortcut("secondary-shift-z")
                    .enabled(editable && can_redo),
                cx.listener(|this, _, _, cx| this.redo_lyric_change(cx)),
            ))
            .child(self.save_lyrics_button(theme, cx))
            .child(icon_button(
                theme,
                IconButton::new(
                    "generation-options",
                    Icon::Sliders,
                    self.text("generation-options"),
                )
                .selected(self.open_side_panel == Some(SidePanel::GenerateOptions)),
                cx.listener(|this, _, _, cx| {
                    this.toggle_side_panel(SidePanel::GenerateOptions, cx)
                }),
            ))
            .child(icon_button(
                theme,
                IconButton::new("refine-lyrics", Icon::Sparkles, self.text("refine-lyrics"))
                    .enabled(
                        self.selected_song()
                            .is_some_and(|song| song.editable_lyrics().is_some()),
                    )
                    .selected(self.open_side_panel == Some(SidePanel::Refine)),
                cx.listener(|this, _, window, cx| {
                    this.toggle_side_panel(SidePanel::Refine, cx);
                    if this.open_side_panel == Some(SidePanel::Refine)
                        && this.active_model_can_refine()
                    {
                        this.text_inputs
                            .refinement_request
                            .update(cx, |input, cx| input.focus_and_select_all(window, cx));
                    }
                }),
            ))
            .into_any_element()
    }
}
