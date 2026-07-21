#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod hotkey;
mod translation;
#[cfg(target_os = "windows")]
mod tray;

use app::TranslatorView;
use gpui::*;
use gpui_component::{Root, Theme, ThemeMode, TitleBar};
use hotkey::{SelectionTrigger, start_listener};
use std::sync::mpsc;

const WINDOW_WIDTH: f32 = 340.0;
const WINDOW_HEIGHT: f32 = 240.0;

struct TrayHost;

impl Render for TrayHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn window_size() -> Size<Pixels> {
    size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT))
}

fn window_options(bounds: Bounds<Pixels>, display_id: Option<DisplayId>) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        display_id,
        titlebar: Some(TitleBar::title_bar_options()),
        focus: true,
        show: true,
        is_resizable: false,
        is_minimizable: false,
        is_movable: true,
        window_min_size: Some(size(px(320.0), px(220.0))),
        kind: WindowKind::Normal,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    }
}

fn selection_window_bounds(mouse: (f64, f64), cx: &App) -> (Option<DisplayId>, Bounds<Pixels>) {
    let scale = cx
        .primary_display()
        .and_then(|display| {
            let logical_width: f32 = display.bounds().size.width.into();
            let (physical_width, _) = rdev::display_size().ok()?;
            (logical_width > 0.0).then_some(physical_width as f32 / logical_width)
        })
        .filter(|scale| scale.is_finite() && *scale > 0.0)
        .unwrap_or(1.0);
    let cursor = point(px(mouse.0 as f32 / scale), px(mouse.1 as f32 / scale));
    let display = cx
        .displays()
        .into_iter()
        .find(|display| display.bounds().contains(&cursor))
        .or_else(|| cx.primary_display());
    let Some(display) = display else {
        return (None, Bounds::centered(None, window_size(), cx));
    };

    let screen = display.bounds();
    let size = window_size();
    let margin = px(8.0);
    let min_x = screen.origin.x + margin;
    let max_x = screen.origin.x + screen.size.width - size.width - margin;
    let min_y = screen.origin.y + margin;
    let max_y = screen.origin.y + screen.size.height - size.height - margin;
    let mut x = cursor.x + px(14.0);
    let mut y = cursor.y + px(20.0);

    x = x.clamp(min_x, max_x);
    if y > max_y {
        y = cursor.y - size.height - px(12.0);
    }
    y = y.clamp(min_y, max_y);

    (Some(display.id()), Bounds::new(point(x, y), size))
}

fn open_translator_window(
    cx: &mut AsyncApp,
    bounds: Bounds<Pixels>,
    display_id: Option<DisplayId>,
    trigger: Option<SelectionTrigger>,
) -> anyhow::Result<WindowHandle<Root>> {
    cx.open_window(window_options(bounds, display_id), move |window, cx| {
        let view = cx.new(|cx| TranslatorView::new(window, cx));
        if let Some(trigger) = trigger {
            view.update(cx, |view, cx| {
                view.show_selection(trigger, window, cx);
            });
        }
        cx.new(|cx| Root::new(view, window, cx))
    })
}

fn open_tray_host(cx: &mut AsyncApp) -> anyhow::Result<WindowHandle<TrayHost>> {
    let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(1.0), px(1.0)));
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            focus: false,
            show: true,
            is_resizable: false,
            is_minimizable: false,
            is_movable: false,
            kind: WindowKind::PopUp,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        },
        |_, cx| cx.new(|_| TrayHost),
    )
}

fn main() {
    let (trigger_tx, trigger_rx) = mpsc::channel();
    start_listener(trigger_tx);

    Application::new()
        .with_assets(gpui_component_assets::Assets)
        .run(move |cx| {
            gpui_component::init(cx);
            app::init(cx);
            #[cfg(target_os = "windows")]
            let show_rx = tray::init(cx).expect("failed to initialize system tray");
            #[cfg(not(target_os = "windows"))]
            let show_rx = {
                let (_, receiver) = mpsc::channel();
                receiver
            };
            Theme::global_mut(cx).mode = ThemeMode::Dark;

            let initial_bounds = Bounds::centered(None, window_size(), cx);

            cx.spawn(async move |cx| {
                let _tray_host = open_tray_host(cx)?;
                let mut window = open_translator_window(cx, initial_bounds, None, None)?;

                loop {
                    Timer::after(std::time::Duration::from_millis(16)).await;

                    let mut latest_trigger = None;
                    while let Ok(trigger) = trigger_rx.try_recv() {
                        latest_trigger = Some(trigger);
                    }
                    let mut show_requested = false;
                    while show_rx.try_recv().is_ok() {
                        show_requested = true;
                    }

                    if let Some(trigger) = latest_trigger {
                        let (display_id, bounds) =
                            cx.update(|cx| selection_window_bounds(trigger.mouse, cx))?;
                        let _ = window.update(cx, |_, window, _| window.remove_window());
                        Timer::after(std::time::Duration::from_millis(32)).await;

                        if let Ok(new_window) =
                            open_translator_window(cx, bounds, display_id, Some(trigger))
                        {
                            window = new_window;
                            let _ = window.update(cx, |_, window, _| window.activate_window());
                        }
                    } else if show_requested
                        && window
                            .update(cx, |_, window, _| window.activate_window())
                            .is_err()
                    {
                        let bounds = cx.update(|cx| Bounds::centered(None, window_size(), cx))?;
                        if let Ok(new_window) = open_translator_window(cx, bounds, None, None) {
                            window = new_window;
                        }
                    }
                }

                #[allow(unreachable_code)]
                Ok::<_, anyhow::Error>(())
            })
            .detach();
        });
}
