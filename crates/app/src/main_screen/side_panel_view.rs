use crate::application::LyricsTranscriberApp;
use crate::controls::{icon_button, view_title, IconButton};
use crate::icons::Icon;
use crate::theme::Theme;
use gpui::{div, prelude::*, AnyElement, Context};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SidePanel {
    GenerateOptions,
    Export,
    Refine,
}

impl SidePanel {
    fn title_key(self) -> &'static str {
        match self {
            Self::GenerateOptions => "generation-options",
            Self::Export => "export-options",
            Self::Refine => "refine-lyrics",
        }
    }
}

impl LyricsTranscriberApp {
    pub(crate) fn toggle_side_panel(&mut self, panel: SidePanel, cx: &mut Context<Self>) {
        self.commit_lyric_line_edit(cx);
        self.open_menu = None;
        self.open_side_panel = (self.open_side_panel != Some(panel)).then_some(panel);
        cx.notify();
    }

    pub(super) fn side_panel(
        &self,
        theme: Theme,
        covers_lyrics: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let panel = self.open_side_panel?;
        let content = match panel {
            SidePanel::GenerateOptions => self.generation_options_panel(theme, cx),
            SidePanel::Export => self.export_panel(theme, cx),
            SidePanel::Refine => self.refinement_panel(theme, cx),
        };
        Some(
            div()
                .when(covers_lyrics, |element| {
                    element.absolute().top_0().right_0().occlude().shadow_lg()
                })
                .flex_none()
                .w(theme.panel_size(328.0))
                .h_full()
                .flex()
                .flex_col()
                .bg(theme.panel)
                .border_l_1()
                .border_color(theme.border_subtle)
                .child(
                    div()
                        .flex_none()
                        .pl_4()
                        .pr_2()
                        .py_2()
                        .flex()
                        .items_center()
                        .child(
                            view_title(theme, self.text(panel.title_key()))
                                .flex_1()
                                .min_w_0(),
                        )
                        .child(icon_button(
                            theme,
                            IconButton::new("close-side-panel", Icon::X, self.text("close"))
                                .shortcut("escape"),
                            cx.listener(|this, _, window, cx| {
                                this.open_side_panel = None;
                                this.focus_main_screen(window, cx);
                            }),
                        )),
                )
                .child(
                    div()
                        .id("side-panel-content")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .px_4()
                        .pt_2()
                        .pb_4()
                        .child(content),
                )
                .into_any_element(),
        )
    }
}
