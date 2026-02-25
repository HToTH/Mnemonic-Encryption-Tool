use bip39::Language;
use egui::{Align, Color32, FontId, Layout, RichText, TextEdit, Ui};

use crate::{bip39_ops, crypto, i18n};

#[derive(PartialEq, Clone, Copy)]
pub enum Mode {
    Encrypt,
    Decrypt,
}

#[derive(PartialEq, Clone, Copy)]
pub enum OutputLanguage {
    English,
    ChineseSimplified,
}

impl OutputLanguage {
    fn to_bip39(self) -> Language {
        match self {
            OutputLanguage::English => Language::English,
            OutputLanguage::ChineseSimplified => Language::SimplifiedChinese,
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum UiLang {
    Chinese,
    English,
}

impl UiLang {
    fn lang(self) -> &'static i18n::Lang {
        match self {
            UiLang::Chinese => &i18n::ZH,
            UiLang::English => &i18n::EN,
        }
    }
}

pub struct MnemonicApp {
    mode: Mode,
    output_language: OutputLanguage,
    ui_lang: UiLang,
    input_mnemonic: String,
    password: String,
    show_password: bool,
    reveal_input: bool,
    reveal_result: bool,
    result_mnemonic: String,
    error_message: Option<String>,
    copied: bool,
}

impl MnemonicApp {
    pub fn new() -> Self {
        Self {
            mode: Mode::Encrypt,
            output_language: OutputLanguage::English,
            ui_lang: UiLang::Chinese,
            input_mnemonic: String::new(),
            password: String::new(),
            show_password: false,
            reveal_input: false,
            reveal_result: false,
            result_mnemonic: String::new(),
            error_message: None,
            copied: false,
        }
    }

    /// Returns the active language strings. The reference is `'static` so it
    /// does not hold a borrow on `self` after the call returns.
    fn lang(&self) -> &'static i18n::Lang {
        self.ui_lang.lang()
    }

    fn run_encrypt(&mut self) {
        self.error_message = None;
        self.result_mnemonic.clear();
        self.copied = false;
        let lang = self.lang();

        let entropy = match bip39_ops::parse_mnemonic(&self.input_mnemonic, lang) {
            Ok(e) => e,
            Err(e) => { self.error_message = Some(e); return; }
        };

        let encrypted_entropy = match crypto::encrypt_entropy(&entropy, &self.password, lang) {
            Ok(e) => e,
            Err(e) => { self.error_message = Some(e); return; }
        };

        match bip39_ops::entropy_to_mnemonic(&encrypted_entropy, self.output_language.to_bip39(), lang) {
            Ok(m) => self.result_mnemonic = m,
            Err(e) => self.error_message = Some(e),
        }
    }

    fn run_decrypt(&mut self) {
        self.error_message = None;
        self.result_mnemonic.clear();
        self.copied = false;
        self.reveal_result = false;
        let lang = self.lang();

        let encrypted_entropy = match bip39_ops::parse_mnemonic(&self.input_mnemonic, lang) {
            Ok(e) => e,
            Err(e) => { self.error_message = Some(e); return; }
        };

        let decrypted_entropy = match crypto::decrypt_entropy(&encrypted_entropy, &self.password, lang) {
            Ok(e) => e,
            Err(e) => { self.error_message = Some(e); return; }
        };

        match bip39_ops::entropy_to_mnemonic(&decrypted_entropy, self.output_language.to_bip39(), lang) {
            Ok(m) => self.result_mnemonic = m,
            Err(e) => self.error_message = Some(e),
        }
    }

    fn show_top_bar(&mut self, ui: &mut Ui) {
        let lang = self.lang();
        ui.horizontal(|ui| {
            // Left: mode selector
            ui.label(lang.mode_label);
            let enc = ui.selectable_value(&mut self.mode, Mode::Encrypt, lang.mode_encrypt);
            let dec = ui.selectable_value(&mut self.mode, Mode::Decrypt, lang.mode_decrypt);
            if enc.changed() || dec.changed() {
                self.input_mnemonic.clear();
                self.result_mnemonic.clear();
                self.error_message = None;
                self.copied = false;
                self.reveal_input = false;
                self.reveal_result = false;
            }

            // Right: word list selector
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.selectable_value(&mut self.output_language, OutputLanguage::ChineseSimplified, lang.wordlist_zh);
                ui.selectable_value(&mut self.output_language, OutputLanguage::English, lang.wordlist_en);
                ui.label(lang.wordlist_label);
            });
        });
    }

    fn show_input_mnemonic(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let lang = self.lang();
        match self.mode {
            Mode::Encrypt => {
                ui.label(lang.input_original);
                let output = TextEdit::multiline(&mut self.input_mnemonic)
                    .password(!self.reveal_input)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .hint_text(lang.input_hint)
                    .show(ui);
                clear_clipboard_after_paste(&output.response, ctx);

                let btn = ui.button(lang.hold_to_show);
                update_reveal(&mut self.reveal_input, &btn, ctx);
            }
            Mode::Decrypt => {
                ui.label(lang.input_disguised);
                let output = TextEdit::multiline(&mut self.input_mnemonic)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .hint_text(lang.input_hint)
                    .show(ui);
                clear_clipboard_after_paste(&output.response, ctx);
            }
        }
    }

    fn show_password_field(&mut self, ui: &mut Ui) {
        let lang = self.lang();
        ui.horizontal(|ui| {
            ui.label(lang.password_label);
            ui.add(
                TextEdit::singleline(&mut self.password)
                    .password(!self.show_password)
                    .desired_width(300.0)
                    .hint_text(lang.password_hint),
            );
            let toggle = if self.show_password { lang.btn_hide } else { lang.btn_show };
            if ui.button(toggle).clicked() {
                self.show_password = !self.show_password;
            }
        });
    }

    fn show_error(&self, ui: &mut Ui) {
        if let Some(ref msg) = self.error_message {
            ui.separator();
            ui.label(RichText::new(format!("❌ {msg}")).color(Color32::RED));
        }
    }

    fn show_result(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        if self.result_mnemonic.is_empty() {
            return;
        }
        let lang = self.lang();
        ui.separator();

        match self.mode {
            Mode::Encrypt => {
                ui.label(RichText::new(lang.result_disguised).color(Color32::from_rgb(0, 160, 80)).strong());
                ui.add(
                    TextEdit::multiline(&mut self.result_mnemonic)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                );
            }
            Mode::Decrypt => {
                ui.label(RichText::new(lang.result_original).color(Color32::from_rgb(0, 160, 80)).strong());
                ui.add(
                    TextEdit::multiline(&mut self.result_mnemonic)
                        .password(!self.reveal_result)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                );
                let btn = ui.button(lang.hold_to_show);
                update_reveal(&mut self.reveal_result, &btn, ctx);
            }
        }

        ui.label(RichText::new(lang.warn_verify).color(Color32::from_rgb(200, 100, 0)).small());

        ui.horizontal(|ui| {
            if ui.button(lang.btn_copy).clicked() {
                ctx.copy_text(self.result_mnemonic.clone());
                self.copied = true;
            }
            if ui.button(lang.btn_clear).clicked() {
                self.result_mnemonic.clear();
                self.copied = false;
                self.reveal_result = false;
            }
            if self.copied {
                ui.label(RichText::new(lang.copied).color(Color32::from_rgb(0, 160, 80)));
            }
        });
    }
}

/// Returns true every frame the primary mouse button is held down over `response`'s rect.
/// Latch-based "hold to reveal":
/// - Locks ON when the primary button is pressed while the pointer is over `btn`.
/// - Locks OFF when the primary button is released anywhere.
/// - Requests a repaint every frame while revealed so the state stays current.
///
/// This avoids the "early dismiss" bug that occurs when the cursor drifts slightly
/// off the button while holding, which would break a hover-dependent check.
/// Latch-based "hold to reveal":
/// - Arms when the primary button is pressed while the pointer is over `btn`.
/// - Disarms by checking `primary_down()` — a **continuous state** that is true
///   every frame the physical button is held. This avoids the "early dismiss" bug
///   caused by `primary_released()` (an event that fires once, and can be
///   triggered by OTHER button clicks unrelated to this widget).
fn update_reveal(reveal: &mut bool, btn: &egui::Response, ctx: &egui::Context) {
    let primary_down = ctx.input(|i| i.pointer.primary_down());

    // Arm: pressed while hovering over this button
    if ctx.input(|i| {
        i.pointer.any_pressed()
            && i.pointer.hover_pos().map_or(false, |p| btn.rect.contains(p))
    }) {
        *reveal = true;
    }

    // Disarm: physical button is no longer held (continuous check, never misses)
    if !primary_down {
        *reveal = false;
    }

    if *reveal {
        ctx.request_repaint();
    }
}

/// Overwrite clipboard with empty string immediately after a paste into `response`.
fn clear_clipboard_after_paste(response: &egui::Response, ctx: &egui::Context) {
    if response.has_focus() {
        let pasted = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))));
        if pasted {
            ctx.copy_text(String::new());
        }
    }
}

impl eframe::App for MnemonicApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // Title row: heading on the left, UI language toggle on the right
            ui.horizontal(|ui| {
                ui.heading(self.lang().title);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let lang = self.lang();
                    ui.selectable_value(&mut self.ui_lang, UiLang::English, lang.ui_lang_en);
                    ui.selectable_value(&mut self.ui_lang, UiLang::Chinese, lang.ui_lang_zh);
                });
            });
            ui.label(RichText::new(self.lang().subtitle).color(Color32::GRAY).small());
            ui.separator();

            self.show_top_bar(ui);
            ui.separator();

            self.show_input_mnemonic(ui, ctx);
            ui.add_space(4.0);
            self.show_password_field(ui);
            ui.add_space(6.0);

            let btn_label = match self.mode {
                Mode::Encrypt => self.lang().btn_encrypt,
                Mode::Decrypt => self.lang().btn_decrypt,
            };
            if ui.button(RichText::new(btn_label).font(FontId::proportional(16.0))).clicked() {
                match self.mode {
                    Mode::Encrypt => self.run_encrypt(),
                    Mode::Decrypt => self.run_decrypt(),
                }
            }

            self.show_error(ui);
            self.show_result(ui, ctx);
        });
    }
}
