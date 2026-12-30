use super::{LyricsTranscriberApp, OpenMenu};
use gpui::{Context, Window};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FloatingLayer {
    Menu(OpenMenu),
    DepartureConfirmation,
}

impl LyricsTranscriberApp {
    fn open_floating_layer(&self) -> Option<FloatingLayer> {
        self.departure_to_confirm
            .map(|_| FloatingLayer::DepartureConfirmation)
            .or(self.open_menu.map(FloatingLayer::Menu))
    }

    pub(crate) fn keep_focus_in_floating_layer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let layer = self.open_floating_layer();
        let previous_layer = std::mem::replace(&mut self.focused_floating_layer, layer);
        if layer == previous_layer {
            return;
        }
        if previous_layer.is_none() {
            self.focus_before_floating_layer = window.focused(cx);
        }
        match layer {
            Some(FloatingLayer::Menu(OpenMenu::Model)) => self.focus_model_search(window, cx),
            Some(_) => window.focus(&self.floating_layer_focus_handle, cx),
            None => {
                let returning_focus = self.focus_before_floating_layer.take();
                let focus_was_moved_elsewhere = window.focused(cx).is_some_and(|focused| {
                    focused != self.focus_handle
                        && !self.floating_layer_focus_handle.contains(&focused, window)
                });
                if !focus_was_moved_elsewhere {
                    window.focus(returning_focus.as_ref().unwrap_or(&self.focus_handle), cx);
                }
            }
        }
    }

    pub(super) fn move_control_focus(
        &self,
        forwards: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let step = |window: &mut Window, cx: &mut Context<Self>| {
            if forwards {
                window.focus_next(cx)
            } else {
                window.focus_prev(cx)
            }
        };
        step(window, cx);
        let layer_focus = &self.floating_layer_focus_handle;
        if self.open_floating_layer().is_some() && !layer_focus.contains_focused(window, cx) {
            if forwards {
                window.focus(layer_focus, cx);
            } else {
                window.blur(cx);
            }
            step(window, cx);
        }
        cx.notify();
    }

    pub(super) fn floating_layer_has_focus(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.open_floating_layer().is_some()
            && self
                .floating_layer_focus_handle
                .contains_focused(window, cx)
    }
}
