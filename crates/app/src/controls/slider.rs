use crate::theme::{with_alpha, Theme};
use gpui::{
    canvas, div, fill, point, prelude::*, px, size, AnyElement, App, Bounds, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Window,
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
pub(crate) enum SliderEvent {
    Started(f32),
    Moved(f32),
    Finished,
}

pub(crate) struct SliderTrack {
    pub fraction: f32,
    pub tick_fractions: Vec<f32>,
    pub dragging: bool,
    pub enabled: bool,
}

pub(crate) fn slider(
    theme: Theme,
    track: SliderTrack,
    on_event: impl Fn(&SliderEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let on_event = Rc::new(on_event);
    let height = theme.control_size(24.0);
    let thumb_size = theme.control_size(14.0);
    let enabled = track.enabled;
    div()
        .w_full()
        .h(height)
        .when(enabled, |element| element.cursor_pointer())
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_track(theme, &track, bounds, thumb_size, window);
                    if enabled {
                        listen_for_drag(bounds, thumb_size, track.dragging, on_event, window);
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}

fn paint_track(
    theme: Theme,
    track: &SliderTrack,
    bounds: Bounds<Pixels>,
    thumb_size: Pixels,
    window: &mut Window,
) {
    let rail_height = px(4.0);
    let center_y = bounds.center().y;
    let travel = bounds.size.width - thumb_size;
    let position_at =
        |fraction: f32| bounds.left() + thumb_size / 2.0 + travel * fraction.clamp(0.0, 1.0);
    let filled_color = if track.enabled {
        theme.accent_text
    } else {
        theme.border_default
    };
    let mut paint_bar = |left: Pixels, right: Pixels, color| {
        window.paint_quad(
            fill(
                Bounds::new(
                    point(left, center_y - rail_height / 2.0),
                    size((right - left).max(px(0.0)), rail_height),
                ),
                color,
            )
            .corner_radii(rail_height / 2.0),
        );
    };
    let thumb_center = position_at(track.fraction);
    paint_bar(bounds.left(), bounds.right(), theme.selected);
    if track.enabled {
        paint_bar(bounds.left(), thumb_center, filled_color);
    }
    for tick_fraction in &track.tick_fractions {
        let passed = *tick_fraction <= track.fraction && track.enabled;
        window.paint_quad(fill(
            Bounds::new(
                point(position_at(*tick_fraction), center_y + px(5.0)),
                size(px(1.5), px(5.0)),
            ),
            if passed {
                theme.accent_text
            } else {
                with_alpha(theme.text_secondary, 0.55)
            },
        ));
    }
    if track.enabled {
        window.paint_quad(
            fill(
                Bounds::new(
                    point(thumb_center - thumb_size / 2.0, center_y - thumb_size / 2.0),
                    size(thumb_size, thumb_size),
                ),
                filled_color,
            )
            .corner_radii(thumb_size / 2.0),
        );
    }
}

fn listen_for_drag(
    bounds: Bounds<Pixels>,
    thumb_size: Pixels,
    dragging: bool,
    on_event: Rc<impl Fn(&SliderEvent, &mut Window, &mut App) + 'static>,
    window: &mut Window,
) {
    let fraction_at = move |x: Pixels| {
        let travel = f32::from(bounds.size.width - thumb_size).max(1.0);
        (f32::from(x - bounds.left() - thumb_size / 2.0) / travel).clamp(0.0, 1.0)
    };
    window.on_mouse_event({
        let on_event = on_event.clone();
        move |event: &MouseDownEvent, phase, window, cx| {
            if phase.bubble()
                && event.button == MouseButton::Left
                && bounds.contains(&event.position)
            {
                on_event(
                    &SliderEvent::Started(fraction_at(event.position.x)),
                    window,
                    cx,
                );
            }
        }
    });
    if dragging {
        window.on_mouse_event({
            let on_event = on_event.clone();
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase.bubble() {
                    let slider_event = if event.dragging() {
                        SliderEvent::Moved(fraction_at(event.position.x))
                    } else {
                        SliderEvent::Finished
                    };
                    on_event(&slider_event, window, cx);
                }
            }
        });
        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
            if phase.capture() {
                on_event(&SliderEvent::Finished, window, cx);
            }
        });
    }
}
