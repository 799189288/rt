use gpui::{App, Global, Timer};
use std::{
    sync::mpsc::{self, Receiver},
    time::Duration,
};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

struct TrayState {
    _icon: TrayIcon,
}

impl Global for TrayState {}

pub fn init(cx: &mut App) -> anyhow::Result<Receiver<()>> {
    let menu = Menu::new();
    let show = MenuItem::new("显示主界面", true, None);
    let separator = PredefinedMenuItem::separator();
    let quit = MenuItem::new("退出", true, None);
    menu.append(&show)?;
    menu.append(&separator)?;
    menu.append(&quit)?;

    let icon = TrayIconBuilder::new()
        .with_tooltip("划词翻译")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_icon(make_icon()?)
        .build()?;

    let (show_tx, show_rx) = mpsc::channel();
    let show_id = show.id().clone();
    let quit_id = quit.id().clone();
    let _ = show_tx.send(());
    cx.set_global(TrayState { _icon: icon });
    cx.spawn(async move |cx| {
        loop {
            Timer::after(Duration::from_millis(100)).await;

            while let Ok(event) = TrayIconEvent::receiver().try_recv() {
                if matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                ) {
                    let _ = show_tx.send(());
                }
            }

            let mut should_quit = false;
            while let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == show_id {
                    let _ = show_tx.send(());
                } else if event.id == quit_id {
                    should_quit = true;
                }
            }

            if should_quit {
                let _ = cx.update(|cx| cx.quit());
                break;
            }
        }
    })
    .detach();

    Ok(show_rx)
}

fn make_icon() -> Result<Icon, tray_icon::BadIcon> {
    const SIZE: u32 = 32;
    let mut rgba = vec![0; (SIZE * SIZE * 4) as usize];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let corner_x = if x < 6 {
                6 - x
            } else if x > 25 {
                x - 25
            } else {
                0
            };
            let corner_y = if y < 6 {
                6 - y
            } else if y > 25 {
                y - 25
            } else {
                0
            };
            if corner_x * corner_x + corner_y * corner_y > 36 {
                continue;
            }

            let index = ((y * SIZE + x) * 4) as usize;
            rgba[index..index + 4].copy_from_slice(&[15, 118, 110, 255]);

            let is_top = (7..=24).contains(&x) && (7..=11).contains(&y);
            let is_stem = (14..=17).contains(&x) && (10..=24).contains(&y);
            if is_top || is_stem {
                rgba[index..index + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
    }

    Icon::from_rgba(rgba, SIZE, SIZE)
}
