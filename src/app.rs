use crate::{
    hotkey::SelectionTrigger,
    translation::{
        TargetLanguage, TranslationRequest, TranslationResult, start_worker, suggested_target,
    },
};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, AppContext, ClipboardItem, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyBinding, MouseButton, ParentElement, Render, SharedString, Styled, Timer,
    Window, WindowControlArea, actions, div, px,
};
use gpui_component::{
    ActiveTheme, IconName, Sizable,
    button::{Button, ButtonVariants},
    h_flex,
    input::{Input, InputState},
    scroll::ScrollableElement as _,
    tab::{Tab, TabBar},
    v_flex,
};
use std::{sync::mpsc::Sender, time::Duration};

actions!(translator_popup, [HidePopup, Retranslate]);

const KEY_CONTEXT: &str = "TranslatorPopup";

pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", HidePopup, Some(KEY_CONTEXT)),
        KeyBinding::new("ctrl-enter", Retranslate, Some(KEY_CONTEXT)),
    ]);
}

enum TranslationStatus {
    Idle,
    Translating,
    Done(SharedString),
    Error(SharedString),
}

pub struct TranslatorView {
    input: Entity<InputState>,
    focus_handle: FocusHandle,
    target: TargetLanguage,
    status: TranslationStatus,
    request_tx: Sender<TranslationRequest>,
    next_request_id: u64,
    pending_request_id: u64,
}

impl TranslatorView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .rows(3)
                .soft_wrap(true)
                .placeholder("选中的文本会显示在这里")
        });
        let (request_tx, result_rx) = start_worker();

        window.on_window_should_close(cx, |_, _| true);

        cx.spawn_in(window, async move |view, window| {
            loop {
                Timer::after(Duration::from_millis(16)).await;

                let mut results = Vec::new();
                while let Ok(result) = result_rx.try_recv() {
                    results.push(result);
                }

                if results.is_empty() {
                    continue;
                }

                if view
                    .update_in(window, move |view, _window, cx| {
                        for result in results {
                            view.receive_result(result, cx);
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        Self {
            input,
            focus_handle: cx.focus_handle(),
            target: TargetLanguage::Chinese,
            status: TranslationStatus::Idle,
            request_tx,
            next_request_id: 0,
            pending_request_id: 0,
        }
    }

    pub fn show_selection(
        &mut self,
        trigger: SelectionTrigger,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.target = suggested_target(&trigger.text);
        self.input.update(cx, |input, cx| {
            input.set_value(trigger.text, window, cx);
        });
        self.focus_handle.focus(window);
        self.request_translation(cx);
    }

    fn request_translation(&mut self, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().trim().to_owned();
        if text.is_empty() {
            self.status = TranslationStatus::Idle;
            cx.notify();
            return;
        }

        self.next_request_id += 1;
        self.pending_request_id = self.next_request_id;
        self.status = TranslationStatus::Translating;
        let _ = self.request_tx.send(TranslationRequest {
            id: self.pending_request_id,
            text,
            target: self.target,
        });
        cx.notify();
    }

    fn receive_result(&mut self, result: TranslationResult, cx: &mut Context<Self>) {
        if result.id != self.pending_request_id {
            return;
        }
        self.status = match result.text {
            Ok(text) => TranslationStatus::Done(text.into()),
            Err(error) => TranslationStatus::Error(error.into()),
        };
        cx.notify();
    }

    fn select_language(&mut self, index: usize, cx: &mut Context<Self>) {
        let target = if index == 0 {
            TargetLanguage::Chinese
        } else {
            TargetLanguage::English
        };
        if target != self.target {
            self.target = target;
            self.request_translation(cx);
        }
    }

    fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.remove_window();
        self.status = TranslationStatus::Idle;
        cx.notify();
    }

    fn hide_action(&mut self, _: &HidePopup, window: &mut Window, cx: &mut Context<Self>) {
        self.hide(window, cx);
    }

    fn retranslate_action(&mut self, _: &Retranslate, _: &mut Window, cx: &mut Context<Self>) {
        self.request_translation(cx);
    }

    fn result_text(&self) -> Option<SharedString> {
        match &self.status {
            TranslationStatus::Done(text) => Some(text.clone()),
            _ => None,
        }
    }
}

impl Focusable for TranslatorView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for TranslatorView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let selected_language = usize::from(self.target == TargetLanguage::English);
        let is_translating = matches!(self.status, TranslationStatus::Translating);
        let copied_text = self.result_text();

        v_flex()
            .id("translator-popup")
            .key_context(KEY_CONTEXT)
            .on_action(cx.listener(Self::hide_action))
            .on_action(cx.listener(Self::retranslate_action))
            .size_full()
            .overflow_hidden()
            .rounded(px(8.0))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .p_2()
            .gap_1()
            .child(
                h_flex()
                    .w_full()
                    .h(px(26.0))
                    .justify_between()
                    .items_center()
                    .window_control_area(WindowControlArea::Drag)
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("划词翻译 (ALT + Q)"),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(
                                TabBar::new("target-language")
                                    .segmented()
                                    .small()
                                    .selected_index(selected_language)
                                    .on_click(cx.listener(|view, index: &usize, _, cx| {
                                        view.select_language(*index, cx);
                                    }))
                                    .child(Tab::new().label("中文"))
                                    .child(Tab::new().label("English")),
                            )
                            .child(
                                Button::new("close")
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::Close)
                                    .tooltip("关闭")
                                    .on_click(cx.listener(|view, _, window, cx| {
                                        view.hide(window, cx);
                                    })),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .track_focus(&self.focus_handle)
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("原文"),
                    )
                    .child(Input::new(&self.input).h(px(54.0))),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .min_h(px(64.0))
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.muted)
                    .p_2()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("译文"),
                    )
                    .child(
                        div()
                            .id("translation-result-scroll")
                            .w_full()
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scrollbar()
                            .child(match &self.status {
                                TranslationStatus::Idle => div().into_any_element(),
                                TranslationStatus::Translating => h_flex()
                                    .gap_2()
                                    .items_center()
                                    .text_sm()
                                    .text_color(theme.muted_foreground)
                                    .child(gpui_component::spinner::Spinner::new().small())
                                    .child("正在翻译…")
                                    .into_any_element(),
                                TranslationStatus::Done(text) => div()
                                    .pr_2()
                                    .text_base()
                                    .line_height(gpui::relative(1.45))
                                    .child(text.clone())
                                    .into_any_element(),
                                TranslationStatus::Error(error) => div()
                                    .pr_2()
                                    .text_sm()
                                    .text_color(theme.danger)
                                    .child(error.clone())
                                    .into_any_element(),
                            }),
                    ),
            )
            .child(
                h_flex()
                    .h(px(26.0))
                    .justify_between()
                    .items_center()
                    .child(
                        Button::new("retranslate")
                            .small()
                            .outline()
                            .icon(IconName::Redo2)
                            .label("重新翻译")
                            .loading(is_translating)
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.request_translation(cx);
                            })),
                    )
                    .when_some(copied_text, |row, text| {
                        row.child(
                            Button::new("copy-result")
                                .small()
                                .ghost()
                                .icon(IconName::Copy)
                                .tooltip("复制译文")
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        text.to_string(),
                                    ));
                                }),
                        )
                    }),
            )
    }
}
