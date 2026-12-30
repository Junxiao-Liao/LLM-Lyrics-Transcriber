use crate::application::LyricsTranscriberApp;
use crate::controls::{button_with_id, icon_button, ButtonTone, IconButton};
use crate::icons::{icon, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{div, point, prelude::*, px, AnyElement, BoxShadow, ClipboardItem, Context, Rgba};
use std::path::PathBuf;
use std::time::Duration;

const MAXIMUM_VISIBLE_NOTIFICATIONS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotificationKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub(crate) enum NotificationAction {
    RestoreRemovedSongs,
    RestoreRemovedProviderProfile,
    OpenFolder(PathBuf),
    CopyText(String),
}

#[derive(Clone, Debug)]
pub(crate) struct Notification {
    pub id: u64,
    kind: NotificationKind,
    message: String,
    action: Option<NotificationAction>,
}

impl NotificationKind {
    fn icon(self) -> Option<Icon> {
        match self {
            Self::Info => None,
            Self::Success => Some(Icon::CheckCircle),
            Self::Warning => Some(Icon::Warning),
            Self::Error => Some(Icon::ExclamationCircle),
        }
    }

    fn color(self, theme: Theme) -> Rgba {
        match self {
            Self::Info => theme.text_secondary,
            Self::Success => theme.status_success,
            Self::Warning => theme.status_warning,
            Self::Error => theme.status_error,
        }
    }
}

impl Notification {
    fn visible_seconds(&self) -> u64 {
        match (&self.action, self.kind) {
            (Some(_), _) => 10,
            (None, NotificationKind::Warning | NotificationKind::Error) => 8,
            (None, _) => 4,
        }
    }
}

impl LyricsTranscriberApp {
    pub(crate) fn notify_user(
        &mut self,
        kind: NotificationKind,
        message: impl Into<String>,
        cx: &mut Context<Self>,
    ) -> u64 {
        self.notify_user_with_action(kind, message, None, cx)
    }

    pub(crate) fn notify_user_with_action(
        &mut self,
        kind: NotificationKind,
        message: impl Into<String>,
        action: Option<NotificationAction>,
        cx: &mut Context<Self>,
    ) -> u64 {
        let notification = Notification {
            id: self.next_notification_id,
            kind,
            message: message.into(),
            action,
        };
        let id = notification.id;
        let visible_duration = Duration::from_secs(notification.visible_seconds());
        self.next_notification_id += 1;
        self.notifications.push(notification);
        let overflow = self
            .notifications
            .len()
            .saturating_sub(MAXIMUM_VISIBLE_NOTIFICATIONS);
        for dropped in self.notifications.drain(..overflow) {
            self.removed_songs.remove(&dropped.id);
            self.model_connection.removed_profiles.remove(&dropped.id);
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(visible_duration).await;
            let _ = this.update(cx, |app, cx| app.dismiss_notification(id, cx));
        })
        .detach();
        cx.notify();
        id
    }

    pub(crate) fn dismiss_notification(&mut self, id: u64, cx: &mut Context<Self>) {
        self.notifications
            .retain(|notification| notification.id != id);
        self.removed_songs.remove(&id);
        self.model_connection.removed_profiles.remove(&id);
        cx.notify();
    }

    fn run_notification_action(
        &mut self,
        id: u64,
        action: NotificationAction,
        cx: &mut Context<Self>,
    ) {
        match action {
            NotificationAction::RestoreRemovedSongs => self.restore_removed_songs(id, cx),
            NotificationAction::RestoreRemovedProviderProfile => {
                self.restore_removed_provider_profile(id, cx)
            }
            NotificationAction::OpenFolder(path) => self.open_storage_path(path, cx),
            NotificationAction::CopyText(text) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text))
            }
        }
        self.dismiss_notification(id, cx);
    }

    pub(crate) fn notification_overlay(
        &self,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        (!self.notifications.is_empty()).then(|| {
            div()
                .absolute()
                .bottom(theme.panel_size(if self.songs.is_empty() { 20.0 } else { 88.0 }))
                .left_0()
                .right_0()
                .px_4()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .children(
                    self.notifications
                        .iter()
                        .map(|notification| self.notification_card(theme, notification, cx)),
                )
                .into_any_element()
        })
    }

    fn notification_card(
        &self,
        theme: Theme,
        notification: &Notification,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = notification.id;
        let color = notification.kind.color(theme);
        let action_button = notification.action.clone().map(|action| {
            let label_key = match &action {
                NotificationAction::RestoreRemovedSongs
                | NotificationAction::RestoreRemovedProviderProfile => "undo",
                NotificationAction::OpenFolder(_) => "open-folder",
                NotificationAction::CopyText(_) => "copy-path",
            };
            button_with_id(
                theme,
                format!("notification-action-{id}").into(),
                self.text(label_key).into(),
                ButtonTone::Ghost,
                true,
                cx.listener(move |this, _, _, cx| {
                    this.run_notification_action(id, action.clone(), cx)
                }),
            )
            .text_color(theme.accent_text)
        });
        div()
            .occlude()
            .max_w(theme.panel_size(560.0))
            .pl_4()
            .pr_2()
            .py(px(6.0))
            .rounded(px(12.0))
            .border_1()
            .border_color(with_alpha(color, 0.45))
            .bg(theme.elevated)
            .shadow(vec![BoxShadow {
                color: theme.shadow.into(),
                offset: point(px(0.0), px(6.0)),
                blur_radius: px(24.0),
                spread_radius: px(0.0),
                inset: false,
            }])
            .flex()
            .items_center()
            .gap_3()
            .text_size(theme.body_text_size())
            .line_height(theme.body_text_size() * 1.4)
            .children(
                notification
                    .kind
                    .icon()
                    .map(|name| icon(name, theme.control_size(18.0), color)),
            )
            .child(div().flex_1().min_w_0().child(notification.message.clone()))
            .children(action_button)
            .child(icon_button(
                theme,
                IconButton::new(
                    format!("notification-dismiss-{id}"),
                    Icon::X,
                    self.text("dismiss"),
                ),
                cx.listener(move |this, _, _, cx| this.dismiss_notification(id, cx)),
            ))
            .into_any_element()
    }
}
