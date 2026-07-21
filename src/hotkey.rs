use clipboard::{ClipboardContext, ClipboardProvider};
use rdev::{Event, EventType, Key, listen, simulate};
use std::{
    sync::{Arc, Mutex, mpsc::Sender},
    time::Duration,
};

pub struct SelectionTrigger {
    pub text: String,
    pub mouse: (f64, f64),
}

pub fn start_listener(trigger_tx: Sender<SelectionTrigger>) {
    std::thread::spawn(move || run_listener(trigger_tx));
}

fn run_listener(trigger_tx: Sender<SelectionTrigger>) {
    let alt_pressed = Arc::new(Mutex::new(false));
    let ctrl_pressed = Arc::new(Mutex::new(false));
    let mouse_position = Arc::new(Mutex::new((0.0_f64, 0.0_f64)));
    let (copy_tx, copy_rx) = std::sync::mpsc::channel::<(f64, f64)>();

    std::thread::spawn(move || {
        while let Ok(mouse) = copy_rx.recv() {
            if let Some(text) = copy_current_selection() {
                let _ = trigger_tx.send(SelectionTrigger { text, mouse });
            }
        }
    });

    let callback_alt = alt_pressed.clone();
    let callback_ctrl = ctrl_pressed.clone();
    let callback_mouse = mouse_position.clone();

    listen(move |event: Event| match event.event_type {
        EventType::MouseMove { x, y } => {
            *callback_mouse.lock().expect("mouse state poisoned") = (x, y);
        }
        EventType::KeyPress(key) => match key {
            Key::Alt | Key::AltGr => {
                *callback_alt.lock().expect("alt state poisoned") = true;
            }
            Key::ControlLeft | Key::ControlRight => {
                *callback_ctrl.lock().expect("ctrl state poisoned") = true;
            }
            Key::KeyQ if *callback_ctrl.lock().expect("ctrl state poisoned") => {
                std::process::exit(0);
            }
            Key::KeyQ if *callback_alt.lock().expect("alt state poisoned") => {
                let mouse = *callback_mouse.lock().expect("mouse state poisoned");
                let _ = copy_tx.send(mouse);
            }
            _ => {}
        },
        EventType::KeyRelease(key) => match key {
            Key::Alt | Key::AltGr => {
                *callback_alt.lock().expect("alt state poisoned") = false;
            }
            Key::ControlLeft | Key::ControlRight => {
                *callback_ctrl.lock().expect("ctrl state poisoned") = false;
            }
            _ => {}
        },
        _ => {}
    })
    .expect("全局快捷键监听失败");
}

fn copy_current_selection() -> Option<String> {
    let before = clipboard_text().unwrap_or_default();
    simulate_copy();

    let mut last_value = String::new();
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(20));
        if let Ok(current) = clipboard_text() {
            let current = current.trim().to_owned();
            if !current.is_empty() && current != before.trim() {
                return Some(current);
            }
            last_value = current;
        }
    }

    (!last_value.is_empty()).then_some(last_value)
}

fn clipboard_text() -> Result<String, Box<dyn std::error::Error>> {
    let mut clipboard: ClipboardContext = ClipboardProvider::new()?;
    clipboard.get_contents()
}

fn simulate_copy() {
    let _ = simulate(&EventType::KeyRelease(Key::Alt));
    let _ = simulate(&EventType::KeyRelease(Key::KeyQ));
    std::thread::sleep(Duration::from_millis(30));

    for event in [
        EventType::KeyPress(Key::ControlLeft),
        EventType::KeyPress(Key::KeyC),
        EventType::KeyRelease(Key::KeyC),
        EventType::KeyRelease(Key::ControlLeft),
    ] {
        let _ = simulate(&event);
        std::thread::sleep(Duration::from_millis(15));
    }
}
