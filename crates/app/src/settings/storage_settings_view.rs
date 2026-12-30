use crate::application::LyricsTranscriberApp;
use crate::controls::{caption_text, icon_button, setting_row, settings_card, IconButton};
use crate::icons::Icon;
use crate::notifications::NotificationKind;
use crate::theme::Theme;
use gpui::{div, prelude::*, AnyElement, ClipboardItem, Context};
use std::path::PathBuf;

impl LyricsTranscriberApp {
    pub(super) fn storage_settings(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        settings_card(theme)
            .child(self.storage_folder_row(
                theme,
                "settings-folder",
                self.paths.config_dir.clone(),
                None,
                cx,
            ))
            .child(self.storage_folder_row(
                theme,
                "logs-folder",
                self.paths.logs_dir.clone(),
                None,
                cx,
            ))
            .child(
                self.storage_folder_row(
                    theme,
                    "cache-folder",
                    self.paths.cache_dir.clone(),
                    Some(
                        icon_button(
                            theme,
                            IconButton::new("clear-cache", Icon::Bin, self.text("clear-cache")),
                            cx.listener(|this, _, _, _| this.clear_cache()),
                        )
                        .into_any_element(),
                    ),
                    cx,
                ),
            )
            .into_any_element()
    }

    fn storage_folder_row(
        &self,
        theme: Theme,
        label_key: &'static str,
        path: PathBuf,
        extra_button: Option<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shown_path = path.display().to_string();
        let copied_path = shown_path.clone();
        setting_row(
            theme,
            Icon::Folder,
            self.text(label_key),
            div()
                .w_full()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    caption_text(theme, shown_path)
                        .flex_1()
                        .min_w_0()
                        .truncate(),
                )
                .children(extra_button)
                .child(icon_button(
                    theme,
                    IconButton::new(
                        format!("copy-{label_key}"),
                        Icon::Copy,
                        self.text("copy-path"),
                    ),
                    cx.listener(move |this, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copied_path.clone()));
                        this.notify_user(NotificationKind::Success, this.text("path-copied"), cx);
                    }),
                ))
                .child(icon_button(
                    theme,
                    IconButton::new(
                        format!("open-{label_key}"),
                        Icon::ExternalLink,
                        self.text("open-folder"),
                    ),
                    cx.listener(move |this, _, _, cx| this.open_storage_path(path.clone(), cx)),
                ))
                .into_any_element(),
        )
        .into_any_element()
    }
}
