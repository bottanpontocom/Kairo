use chrono::Local;
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, Sense, Stroke, Vec2,
};
use kairo::{
    i18n::Locale,
    state::{Stream, Task},
    storage::{
        create_stream, link_stream, load_stream, same_path, save_config, save_stream, tab_title,
        Config, LocaleSetting,
    },
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const BASE: Color32 = Color32::from_rgb(22, 23, 28);
const SURFACE: Color32 = Color32::from_rgb(30, 32, 40);
const ELEVATED: Color32 = Color32::from_rgb(37, 40, 50);
const BORDER: Color32 = Color32::from_rgb(34, 39, 50);
const TEXT: Color32 = Color32::from_rgb(243, 244, 246);
const MUTED: Color32 = Color32::from_rgb(130, 140, 155);
const OUTLINE: Color32 = Color32::from_rgb(42, 46, 57);
const GHOST_SURFACE: Color32 = Color32::from_rgb(30, 34, 43);
const GHOST_BORDER: Color32 = Color32::from_rgb(43, 48, 60);
const GHOST_TEXT: Color32 = Color32::from_rgb(125, 133, 150);
const FOOTER: Color32 = Color32::from_rgb(20, 22, 28);

fn close_button(ui: &mut egui::Ui, tooltip: &str) -> egui::Response {
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = Vec2::ZERO;
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        widgets.inactive.bg_fill = Color32::TRANSPARENT;
        widgets.hovered.weak_bg_fill = ELEVATED;
        widgets.hovered.bg_fill = ELEVATED;
        widgets.active.weak_bg_fill = ELEVATED;
        widgets.active.bg_fill = ELEVATED;
        ui.add_sized(
            [24.0, 24.0],
            egui::Button::new(
                RichText::new("×")
                    .font(FontId::monospace(20.0))
                    .color(MUTED),
            )
            .stroke(Stroke::NONE)
            .corner_radius(6.0),
        )
    })
    .inner
    .on_hover_text(tooltip)
}

fn settings_card(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(Color32::from_rgb(27, 30, 38))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(42, 47, 60)))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            contents(ui);
        });
}

fn settings_heading(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(FontId::proportional(15.0))
            .color(TEXT)
            .strong(),
    );
}

fn contrast_text(color: [u8; 3]) -> Color32 {
    let linear = |component: u8| {
        let value = f32::from(component) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance =
        0.2126 * linear(color[0]) + 0.7152 * linear(color[1]) + 0.0722 * linear(color[2]);
    if luminance > 0.179 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

fn install_font(
    fonts: &mut FontDefinitions,
    name: &str,
    bytes: &'static [u8],
    family: FontFamily,
) -> bool {
    if ab_glyph::FontRef::try_from_slice(bytes).is_err() {
        eprintln!("Kairo: warning: could not load bundled font {name}; using fallback");
        return false;
    }
    fonts
        .font_data
        .insert(name.into(), FontData::from_static(bytes).into());
    fonts
        .families
        .entry(family)
        .or_default()
        .insert(0, name.into());
    true
}

fn apply_theme(ctx: &egui::Context, accent: Color32) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BASE;
    style.visuals.window_fill = SURFACE;
    style.visuals.extreme_bg_color = SURFACE;
    style.visuals.override_text_color = Some(Color32::from_rgb(229, 231, 235));
    style.visuals.widgets.noninteractive.bg_fill = SURFACE;
    style.visuals.widgets.inactive.bg_fill = SURFACE;
    style.visuals.widgets.hovered.bg_fill = ELEVATED;
    style.visuals.widgets.active.bg_fill = ELEVATED;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent);
    style.visuals.selection.bg_fill = accent;
    style.visuals.selection.stroke = Stroke::new(1.5_f32, BASE);
    style.spacing.item_spacing = Vec2::new(8.0, 10.0);
    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::monospace(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, FontId::monospace(12.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, FontId::monospace(10.0));
    ctx.set_style(style);
}

fn task_input(ui: &mut egui::Ui, input: &mut String, hint: &str) -> egui::Response {
    ui.add_sized(
        [(ui.available_width() - 52.0).max(0.0), 32.0],
        egui::TextEdit::singleline(input)
            .hint_text(hint)
            .vertical_align(egui::Align::Center)
            .margin(egui::Margin::symmetric(10, 4)),
    )
}

struct Slot {
    stream: Option<Stream>,
    error: Option<String>,
    dirty: bool,
}

#[derive(Clone, Copy)]
enum TaskAction {
    ToggleRecurring,
    Top,
    Up,
    Down,
    Bottom,
    Delete,
}

fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn open_slot(path: &Path, date: &str) -> Slot {
    match load_stream(path) {
        Ok(mut stream) => {
            let dirty = stream.rollover(date);
            Slot {
                stream: Some(stream),
                error: None,
                dirty,
            }
        }
        Err(e) => Slot {
            stream: None,
            error: Some(format!("{}: {e}", path.display())),
            dirty: false,
        },
    }
}

pub struct Kairo {
    config: Config,
    config_file: PathBuf,
    config_error: Option<String>,
    action_error: Option<String>,
    slots: Vec<Slot>,
    current: usize,
    locale: Locale,
    input: String,
    selected: Option<usize>,
    dragging: Option<usize>,
    context_task: Option<usize>,
    settings_open: bool,
    settings_folder: String,
    settings_locale: LocaleSetting,
    settings_hex: String,
    settings_error: Option<String>,
    new_tab_open: bool,
}

impl Kairo {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        config_file: PathBuf,
        config_error: Option<String>,
        locale: Locale,
    ) -> Self {
        let mut fonts = FontDefinitions::default();
        install_font(
            &mut fonts,
            "JetBrains Mono",
            include_bytes!(env!("KAIRO_MONO_FONT")),
            FontFamily::Monospace,
        );
        install_font(
            &mut fonts,
            "IBM Plex Sans",
            include_bytes!(env!("KAIRO_HEADING_FONT")),
            FontFamily::Proportional,
        );
        cc.egui_ctx.set_fonts(fonts);
        apply_theme(
            &cc.egui_ctx,
            Color32::from_rgb(config.accent[0], config.accent[1], config.accent[2]),
        );
        let date = today();
        let slots = config
            .open_tabs
            .iter()
            .enumerate()
            .map(|(i, path)| {
                if same_path(path, &config_file)
                    || config.open_tabs[..i]
                        .iter()
                        .any(|other| same_path(path, other))
                {
                    Slot {
                        stream: None,
                        error: Some(locale.text("config_path_conflict").into()),
                        dirty: false,
                    }
                } else {
                    open_slot(path, &date)
                }
            })
            .collect();
        let current = config.active_tab.unwrap_or(0);
        let mut app = Self {
            settings_folder: config.default_folder.to_string_lossy().into_owned(),
            settings_locale: config.locale,
            settings_hex: format!(
                "#{:02X}{:02X}{:02X}",
                config.accent[0], config.accent[1], config.accent[2]
            ),
            config,
            config_file,
            config_error,
            action_error: None,
            slots,
            current,
            locale,
            input: String::new(),
            selected: None,
            dragging: None,
            context_task: None,
            settings_open: false,
            settings_error: None,
            new_tab_open: false,
        };
        for index in 0..app.slots.len() {
            app.persist(index);
        }
        app
    }

    fn accent(&self) -> Color32 {
        Color32::from_rgb(
            self.config.accent[0],
            self.config.accent[1],
            self.config.accent[2],
        )
    }
    fn t(&self, key: &str) -> &'static str {
        self.locale.text(key)
    }

    fn persist(&mut self, index: usize) {
        let slot = &mut self.slots[index];
        if slot.dirty {
            if let Some(stream) = &slot.stream {
                match save_stream(&self.config.open_tabs[index], stream) {
                    Ok(()) => {
                        slot.dirty = false;
                        slot.error = None;
                    }
                    Err(e) => {
                        slot.error =
                            Some(format!("{}: {e}", self.config.open_tabs[index].display()))
                    }
                }
            }
        }
    }

    fn persist_config(&mut self) {
        if self.config_error.is_some() {
            return;
        }
        if let Err(e) = save_config(&self.config_file, &self.config) {
            self.action_error = Some(format!("{}: {e}", self.config_file.display()));
        }
    }

    fn select_tab(&mut self, index: usize) {
        self.config.select_tab(index);
        self.current = self.config.active_tab.unwrap_or(0);
        self.selected = None;
        self.dragging = None;
        self.context_task = None;
        self.persist_config();
    }

    fn close_tab(&mut self, index: usize) {
        self.persist(index);
        if self.slots[index].dirty {
            self.current = index;
            self.config.select_tab(index);
            self.selected = None;
            self.dragging = None;
            self.context_task = None;
            self.persist_config();
            return;
        }
        self.slots.remove(index);
        self.config.close_tab(index);
        self.current = self.config.active_tab.unwrap_or(0);
        self.selected = None;
        self.dragging = None;
        self.context_task = None;
        self.persist_config();
    }

    fn choose_tab(&mut self, create: bool) {
        if create {
            if let Err(e) = std::fs::create_dir_all(&self.config.default_folder) {
                self.action_error = Some(format!("{}: {e}", self.config.default_folder.display()));
                return;
            }
        }
        let dialog = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .set_directory(&self.config.default_folder);
        let path = if create {
            dialog.set_file_name("untitled.json").save_file()
        } else {
            dialog.pick_file()
        };
        let Some(mut path) = path else { return };
        if create && path.extension().is_none() {
            path.set_extension("json");
        }
        if !path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            self.action_error = Some(self.t("invalid_file_type").into());
            return;
        }
        if same_path(&path, &self.config_file) {
            self.action_error = Some(self.t("config_path_conflict").into());
            return;
        }
        if let Some(index) = self
            .config
            .open_tabs
            .iter()
            .position(|p| same_path(p, &path))
        {
            if !create {
                self.select_tab(index);
                self.new_tab_open = false;
            } else {
                self.action_error = Some(format!("{}: {}", path.display(), self.t("file_exists")));
            }
            return;
        }
        let slot = if create {
            match create_stream(&path, &today()) {
                Ok(stream) => Slot {
                    stream: Some(stream),
                    error: None,
                    dirty: false,
                },
                Err(e) => {
                    self.action_error = Some(format!("{}: {e}", path.display()));
                    return;
                }
            }
        } else {
            match link_stream(&path, &today()) {
                Ok(stream) => Slot {
                    stream: Some(stream),
                    error: None,
                    dirty: false,
                },
                Err(e) => {
                    self.action_error = Some(format!("{}: {e}", path.display()));
                    return;
                }
            }
        };
        self.config.open_tab(path);
        self.slots.push(slot);
        self.current = self.slots.len() - 1;
        self.selected = None;
        self.dragging = None;
        self.context_task = None;
        self.persist(self.current);
        self.persist_config();
        self.new_tab_open = false;
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        let mut apply = false;
        let mut cancel = false;
        let mut close_tab = None;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.t("settings"))
                    .font(FontId::proportional(22.0))
                    .color(TEXT)
                    .strong(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if close_button(ui, self.t("cancel")).clicked() {
                    cancel = true;
                }
            });
        });
        ui.add_space(12.0);
        let footer_height = if self.settings_error.is_some() {
            80.0
        } else {
            48.0
        };
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height((ui.available_height() - footer_height).max(0.0))
            .show(ui, |ui| {
                settings_card(ui, |ui| {
                    settings_heading(ui, self.t("accent"));
                    ui.horizontal(|ui| {
                        let mut color = parse_hex(&self.settings_hex).unwrap_or(self.config.accent);
                        if ui.color_edit_button_srgb(&mut color).changed() {
                            self.settings_hex =
                                format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
                        }
                        ui.add_sized(
                            [120.0, 28.0],
                            egui::TextEdit::singleline(&mut self.settings_hex)
                                .vertical_align(egui::Align::Center),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        for color in [
                            [0x38, 0xBD, 0xF8],
                            [0xA7, 0x8B, 0xFA],
                            [0xF4, 0x72, 0xB6],
                            [0xFB, 0x92, 0x3C],
                            [0x4A, 0xDE, 0x80],
                            [0x2D, 0xD4, 0xBF],
                        ] {
                            let selected = parse_hex(&self.settings_hex) == Some(color);
                            let fill = Color32::from_rgb(color[0], color[1], color[2]);
                            let hex = format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
                            if ui
                                .add_sized(
                                    [24.0, 24.0],
                                    egui::Button::new("")
                                        .fill(fill)
                                        .stroke(Stroke::new(
                                            if selected { 2.0_f32 } else { 0.0_f32 },
                                            contrast_text(color),
                                        ))
                                        .corner_radius(6.0),
                                )
                                .on_hover_text(&hex)
                                .clicked()
                            {
                                self.settings_hex = hex;
                            }
                        }
                    });
                });
                ui.add_space(2.0);
                settings_card(ui, |ui| {
                    settings_heading(ui, self.t("language"));
                    egui::ComboBox::from_id_salt("settings-language")
                        .selected_text(match self.settings_locale {
                            LocaleSetting::Auto => "Auto",
                            LocaleSetting::En => "English",
                            LocaleSetting::PtBr => "Português (Brasil)",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.settings_locale,
                                LocaleSetting::Auto,
                                "Auto",
                            );
                            ui.selectable_value(
                                &mut self.settings_locale,
                                LocaleSetting::En,
                                "English",
                            );
                            ui.selectable_value(
                                &mut self.settings_locale,
                                LocaleSetting::PtBr,
                                "Português (Brasil)",
                            );
                        });
                });
                ui.add_space(2.0);
                settings_card(ui, |ui| {
                    settings_heading(ui, self.t("default_folder"));
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 42.0).max(20.0);
                        ui.add_sized(
                            [width, 28.0],
                            egui::TextEdit::singleline(&mut self.settings_folder)
                                .vertical_align(egui::Align::Center),
                        )
                        .on_hover_text(self.settings_folder.clone());
                        if ui.add_sized([34.0, 28.0], egui::Button::new("…")).clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_directory(&self.settings_folder)
                                .pick_folder()
                            {
                                self.settings_folder = path.to_string_lossy().into_owned();
                            }
                        }
                    });
                });
                ui.add_space(2.0);
                settings_card(ui, |ui| {
                    settings_heading(ui, self.t("linked_files"));
                    egui::ScrollArea::vertical()
                        .max_height(140.0)
                        .show(ui, |ui| {
                            for (i, path) in self.config.open_tabs.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    let name = path
                                        .file_name()
                                        .unwrap_or(path.as_os_str())
                                        .to_string_lossy();
                                    ui.add_sized(
                                        [(ui.available_width() - 34.0).max(20.0), 24.0],
                                        egui::Label::new(RichText::new(name).color(TEXT))
                                            .truncate(),
                                    )
                                    .on_hover_text(path.display().to_string());
                                    if close_button(ui, self.t("close_tab")).clicked() {
                                        close_tab = Some(i);
                                    }
                                });
                            }
                        });
                });
            });
        if let Some(index) = close_tab {
            self.close_tab(index);
        }
        let preview = parse_hex(&self.settings_hex).unwrap_or(self.config.accent);
        let preview_color = Color32::from_rgb(preview[0], preview[1], preview[2]);
        if ui.ctx().style().visuals.selection.bg_fill != preview_color {
            apply_theme(ui.ctx(), preview_color);
        }
        if let Some(error) = &self.settings_error {
            ui.colored_label(Color32::LIGHT_RED, error);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            apply = ui
                .add_sized(
                    [100.0, 32.0],
                    egui::Button::new(RichText::new(self.t("save")).color(contrast_text(preview)))
                        .fill(preview_color)
                        .corner_radius(6.0),
                )
                .clicked();
            cancel |= ui
                .add_sized(
                    [100.0, 32.0],
                    egui::Button::new(self.t("cancel"))
                        .fill(SURFACE)
                        .stroke(Stroke::new(1.0_f32, OUTLINE))
                        .corner_radius(6.0),
                )
                .clicked();
        });
        if cancel {
            apply_theme(ui.ctx(), self.accent());
            self.settings_open = false;
        }
        if apply {
            let Some(accent) = parse_hex(&self.settings_hex) else {
                self.settings_error = Some(self.t("invalid_color").into());
                return;
            };
            let folder = self.settings_folder.trim();
            if folder.is_empty() {
                self.settings_error = Some(self.t("invalid_folder").into());
                return;
            }
            let mut new_config = self.config.clone();
            new_config.accent = accent;
            new_config.locale = self.settings_locale;
            new_config.default_folder = PathBuf::from(folder);
            if let Err(e) = save_config(&self.config_file, &new_config) {
                self.settings_error = Some(format!("{}: {e}", self.config_file.display()));
                return;
            }
            self.config = new_config;
            apply_theme(ui.ctx(), self.accent());
            self.locale = self.config.locale.resolve();
            self.config_error = None;
            self.selected = None;
            self.dragging = None;
            self.context_task = None;
            self.settings_open = false;
        }
    }
}

fn parse_hex(value: &str) -> Option<[u8; 3]> {
    let value = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if value.len() != 6 || !value.is_ascii() {
        return None;
    }
    Some([
        u8::from_str_radix(&value[0..2], 16).ok()?,
        u8::from_str_radix(&value[2..4], 16).ok()?,
        u8::from_str_radix(&value[4..6], 16).ok()?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_input_centers_text_and_placeholder() {
        for value in ["", "A task"] {
            let ctx = egui::Context::default();
            let mut input = value.to_owned();
            let mut rect = egui::Rect::NOTHING;
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(390.0, 780.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        rect = task_input(ui, &mut input, "Add a task...").rect;
                    });
                },
            );
            let text = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => Some(text),
                    _ => None,
                })
                .expect("input text or placeholder is painted");
            let text_center = text.pos.y + text.galley.size().y / 2.0;
            assert!((rect.center().y - text_center).abs() <= 1.0);
        }
    }

    #[test]
    fn theme_keeps_graphite_surfaces_when_accent_changes() {
        let ctx = egui::Context::default();
        apply_theme(&ctx, Color32::from_rgb(50, 150, 200));
        assert_eq!(
            ctx.style().visuals.panel_fill,
            Color32::from_rgb(22, 23, 28)
        );
        assert_eq!(
            ctx.style().visuals.selection.bg_fill,
            Color32::from_rgb(50, 150, 200)
        );

        apply_theme(&ctx, Color32::from_rgb(200, 80, 60));
        assert_eq!(
            ctx.style().visuals.panel_fill,
            Color32::from_rgb(22, 23, 28)
        );
        assert_eq!(
            ctx.style().visuals.widgets.inactive.bg_fill,
            Color32::from_rgb(30, 32, 40)
        );
        assert_eq!(
            ctx.style().visuals.selection.bg_fill,
            Color32::from_rgb(200, 80, 60)
        );
        assert_eq!(
            ctx.style().visuals.widgets.active.bg_stroke.color,
            Color32::from_rgb(200, 80, 60)
        );
    }

    #[test]
    fn invalid_font_data_is_not_installed() {
        let mut fonts = FontDefinitions::default();
        assert!(!install_font(
            &mut fonts,
            "bad",
            b"not a font",
            FontFamily::Monospace
        ));
        assert!(!fonts.font_data.contains_key("bad"));
        assert!(install_font(
            &mut fonts,
            "jetbrains",
            include_bytes!(env!("KAIRO_MONO_FONT")),
            FontFamily::Monospace,
        ));
    }

    #[test]
    fn settings_swatches_preview_and_cancel_without_saving() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("work.json");
        save_stream(&path, &Stream::new(&today())).unwrap();
        let config = Config {
            open_tabs: vec![path.clone()],
            active_tab: Some(0),
            ..Default::default()
        };
        let original = config.accent;
        let mut app = Kairo {
            slots: vec![open_slot(&path, &today())],
            config,
            config_file: dir.path().join("config.json"),
            config_error: None,
            action_error: None,
            current: 0,
            locale: Locale::En,
            input: String::new(),
            selected: None,
            dragging: None,
            context_task: None,
            settings_open: true,
            settings_folder: dir.path().to_string_lossy().into_owned(),
            settings_locale: LocaleSetting::Auto,
            settings_hex: format!("#{:02X}{:02X}{:02X}", original[0], original[1], original[2]),
            settings_error: None,
            new_tab_open: false,
        };
        let ctx = egui::Context::default();
        apply_theme(
            &ctx,
            Color32::from_rgb(original[0], original[1], original[2]),
        );
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(390.0, 780.0),
            )),
            ..Default::default()
        };
        let render = |app: &mut Kairo| ctx.run(input(), |ctx| app.render(ctx));
        let click = |pos, app: &mut Kairo| {
            for pressed in [true, false] {
                let mut frame = input();
                frame.events = vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                let _ = ctx.run(frame, |ctx| app.render(ctx));
            }
        };
        let output = render(&mut app);
        let text = |value: &str| {
            output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == value => Some(text.pos),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(text("Language").len(), 1);
        assert_eq!(text("work.json").len(), 1);
        let preset = Color32::from_rgb(0x38, 0xBD, 0xF8);
        let swatch = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) if rect.fill == preset => Some(rect.rect.center()),
                _ => None,
            })
            .expect("quick-select accent swatch is displayed");
        click(swatch, &mut app);
        assert_eq!(app.settings_hex, "#38BDF8");
        assert_eq!(app.config.accent, original);
        assert_eq!(ctx.style().visuals.selection.bg_fill, preset);
        let output = render(&mut app);
        let cancel = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "Cancel" => Some(text.pos),
                _ => None,
            })
            .unwrap();
        click(cancel + Vec2::new(2.0, 2.0), &mut app);
        assert!(!app.settings_open);
        assert_eq!(app.config.accent, original);
        assert_eq!(
            ctx.style().visuals.selection.bg_fill,
            Color32::from_rgb(original[0], original[1], original[2])
        );

        app.settings_open = true;
        app.settings_hex = format!("#{:02X}{:02X}{:02X}", original[0], original[1], original[2]);
        let output = render(&mut app);
        let swatch = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) if rect.fill == preset => Some(rect.rect.center()),
                _ => None,
            })
            .unwrap();
        click(swatch, &mut app);
        let output = render(&mut app);
        let save = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "Save" => Some(text.pos),
                _ => None,
            })
            .unwrap();
        click(save + Vec2::new(2.0, 2.0), &mut app);
        assert!(!app.settings_open);
        assert_eq!(
            kairo::storage::load_config(&app.config_file)
                .unwrap()
                .accent,
            [0x38, 0xBD, 0xF8]
        );

        app.settings_open = true;
        app.locale = Locale::PtBr;
        let output = render(&mut app);
        let filename_y = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "work.json" => Some(text.pos.y),
                _ => None,
            })
            .unwrap();
        assert_eq!(output.shapes.iter().filter(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == "Idioma")).count(), 1);
        let unlink = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text)
                    if text.galley.text() == "×" && (text.pos.y - filename_y).abs() < 5.0 =>
                {
                    Some(text.pos)
                }
                _ => None,
            })
            .unwrap();
        click(unlink + Vec2::new(2.0, 2.0), &mut app);
        assert!(path.exists());
        assert!(kairo::storage::load_config(&app.config_file)
            .unwrap()
            .open_tabs
            .is_empty());
    }

    #[test]
    fn accent_button_text_is_readable_for_light_and_dark_colors() {
        assert_eq!(contrast_text([255, 255, 255]), Color32::BLACK);
        assert_eq!(contrast_text([0, 0, 0]), Color32::WHITE);
        assert_eq!(contrast_text([0x38, 0xBD, 0xF8]), Color32::BLACK);
        assert_eq!(contrast_text([0x20, 0x20, 0x70]), Color32::WHITE);
    }

    #[test]
    fn task_and_ghost_close_targets_extend_beyond_the_glyph() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        let mut stream = Stream::new(&today());
        stream.tasks.push(Task {
            text: "Recurring task".into(),
            done: false,
            recurring: true,
        });
        stream.ghosts.push("Ghost task".into());
        save_stream(&path, &stream).unwrap();
        let config = Config {
            open_tabs: vec![path.clone()],
            active_tab: Some(0),
            ..Default::default()
        };
        let mut app = Kairo {
            slots: vec![open_slot(&path, &today())],
            config,
            config_file: dir.path().join("config.json"),
            config_error: None,
            action_error: None,
            current: 0,
            locale: Locale::En,
            input: String::new(),
            selected: None,
            dragging: None,
            context_task: None,
            settings_open: false,
            settings_folder: String::new(),
            settings_locale: LocaleSetting::Auto,
            settings_hex: String::new(),
            settings_error: None,
            new_tab_open: false,
        };
        let ctx = egui::Context::default();
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(320.0, 480.0),
            )),
            ..Default::default()
        };
        let render = |app: &mut Kairo| ctx.run(input(), |ctx| app.render(ctx));
        let click = |pos, app: &mut Kairo| {
            for pressed in [true, false] {
                let mut frame = input();
                frame.events = vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                let _ = ctx.run(frame, |ctx| app.render(ctx));
            }
        };
        let close_positions = |output: &egui::FullOutput| {
            output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == "×" => Some(text.pos),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let output = render(&mut app);
        let closes = close_positions(&output);
        assert_eq!(closes.len(), 3);
        let hover_pos = closes[1] + Vec2::new(-4.0, 6.0);
        let mut frame = input();
        frame.events.push(egui::Event::PointerMoved(hover_pos));
        let hovered = ctx.run(frame, |ctx| app.render(ctx));
        let target = hovered
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect)
                    if rect.fill == ELEVATED
                        && rect.rect.contains(hover_pos)
                        && rect.rect.width() >= 24.0
                        && rect.rect.height() >= 24.0 =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .expect("task delete has a 24px hover target");
        let badge_right = hovered
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "↻" => {
                    Some(text.pos.x + text.galley.size().x)
                }
                _ => None,
            })
            .unwrap();
        assert!(
            target.left() - badge_right >= 5.0,
            "recurring badge is separated from delete: target {}, badge {}",
            target.left(),
            badge_right,
        );
        assert!(
            target.right() <= 320.0,
            "delete target fits the narrow window"
        );
        click(closes[2] + Vec2::new(-4.0, 6.0), &mut app);
        let saved = load_stream(&path).unwrap();
        assert!(
            saved.ghosts.is_empty(),
            "click beside ghost glyph dismisses it"
        );
        assert_eq!(saved.tasks.len(), 1);
        let output = render(&mut app);
        let closes = close_positions(&output);
        click(closes[1] + Vec2::new(-4.0, 6.0), &mut app);
        assert!(load_stream(&path).unwrap().tasks.is_empty());
        assert!(!output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Text(text) if text.galley.text().contains("Drag or use Alt")
        )));
    }

    #[test]
    fn recurring_and_regular_task_actions_align_at_the_right_edge() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        let mut stream = Stream::new(&today());
        for (text, recurring) in [("Recurring task", true), ("Ordinary task", false)] {
            stream.tasks.push(Task {
                text: text.into(),
                done: false,
                recurring,
            });
        }
        save_stream(&path, &stream).unwrap();
        let config = Config {
            open_tabs: vec![path.clone()],
            active_tab: Some(0),
            ..Default::default()
        };
        let mut app = Kairo {
            slots: vec![open_slot(&path, &today())],
            config,
            config_file: dir.path().join("config.json"),
            config_error: None,
            action_error: None,
            current: 0,
            locale: Locale::En,
            input: String::new(),
            selected: None,
            dragging: None,
            context_task: None,
            settings_open: false,
            settings_folder: String::new(),
            settings_locale: LocaleSetting::Auto,
            settings_hex: String::new(),
            settings_error: None,
            new_tab_open: false,
        };
        for width in [320.0, 390.0] {
            let ctx = egui::Context::default();
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(width, 780.0),
                    )),
                    ..Default::default()
                },
                |ctx| app.render(ctx),
            );
            let icons: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text)
                        if ["×", "+", "↻", "⚙"].contains(&text.galley.text()) =>
                    {
                        Some(text)
                    }
                    _ => None,
                })
                .collect();
            let closes: Vec<_> = icons
                .iter()
                .filter(|text| text.galley.text() == "×")
                .collect();
            assert_eq!(closes.len(), 3);
            assert!(
                (closes[1].pos.x - closes[2].pos.x).abs() <= 1.0,
                "task delete icons align at width {width}: {} vs {}",
                closes[1].pos.x,
                closes[2].pos.x
            );
            for icon in icons {
                assert_eq!(
                    icon.galley.job.sections[0].format.font_id.size,
                    20.0,
                    "icon {}",
                    icon.galley.text()
                );
            }
        }
    }

    #[test]
    fn right_click_task_actions_are_inline_and_persisted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        let mut stream = Stream::new(&today());
        for text in ["First", "Second"] {
            stream.tasks.push(Task {
                text: text.into(),
                done: false,
                recurring: false,
            });
        }
        save_stream(&path, &stream).unwrap();
        let config = Config {
            open_tabs: vec![path.clone()],
            active_tab: Some(0),
            ..Default::default()
        };
        let mut app = Kairo {
            slots: vec![open_slot(&path, &today())],
            config,
            config_file: dir.path().join("config.json"),
            config_error: None,
            action_error: None,
            current: 0,
            locale: Locale::En,
            input: String::new(),
            selected: None,
            dragging: None,
            context_task: None,
            settings_open: false,
            settings_folder: String::new(),
            settings_locale: LocaleSetting::Auto,
            settings_hex: String::new(),
            settings_error: None,
            new_tab_open: false,
        };
        let ctx = egui::Context::default();
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(390.0, 780.0),
            )),
            ..Default::default()
        };
        let text_position = |output: &egui::FullOutput, value: &str| {
            output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == value => Some(text.pos),
                _ => None,
            })
        };
        let click = |pos, button, app: &mut Kairo| {
            for pressed in [true, false] {
                let mut frame = input();
                frame.events = vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                let _ = ctx.run(frame, |ctx| app.render(ctx));
            }
        };
        let initial = ctx.run(input(), |ctx| app.render(ctx));
        click(
            text_position(&initial, "Second").unwrap() + Vec2::new(2.0, 2.0),
            egui::PointerButton::Secondary,
            &mut app,
        );
        let menu = ctx.run(input(), |ctx| app.render(ctx));
        let recurring = text_position(&menu, "Recurring").expect("right-click opens task actions");
        assert_eq!(
            ctx.layer_id_at(recurring).unwrap().order,
            egui::Order::Background
        );
        click(
            recurring + Vec2::new(2.0, 2.0),
            egui::PointerButton::Primary,
            &mut app,
        );
        assert!(load_stream(&path).unwrap().tasks[1].recurring);
        let list = ctx.run(input(), |ctx| app.render(ctx));
        assert!(text_position(&list, "↻").is_some());
        assert!(text_position(&list, "Recurring").is_none());
        click(
            text_position(&list, "Second").unwrap() + Vec2::new(2.0, 2.0),
            egui::PointerButton::Secondary,
            &mut app,
        );
        let menu = ctx.run(input(), |ctx| app.render(ctx));
        ctx.memory_mut(|memory| memory.request_focus(egui::Id::new(("task-edit", 0, 1))));
        click(
            text_position(&menu, "Move to Top").unwrap() + Vec2::new(2.0, 2.0),
            egui::PointerButton::Primary,
            &mut app,
        );
        let saved = load_stream(&path).unwrap();
        assert_eq!(saved.tasks[0].text, "Second");
        assert!(saved.tasks[0].recurring);
        let list = ctx.run(input(), |ctx| app.render(ctx));
        assert_eq!(
            app.selected,
            Some(0),
            "keyboard selection follows the moved task"
        );
        click(
            text_position(&list, "Second").unwrap() + Vec2::new(2.0, 2.0),
            egui::PointerButton::Secondary,
            &mut app,
        );
        let menu = ctx.run(input(), |ctx| app.render(ctx));
        assert!(text_position(&menu, "Recurring").is_some());
        click(
            text_position(&menu, "Today").unwrap() + Vec2::new(2.0, 2.0),
            egui::PointerButton::Primary,
            &mut app,
        );
        let list = ctx.run(input(), |ctx| app.render(ctx));
        assert!(text_position(&list, "Recurring").is_none());
    }

    #[test]
    fn new_tab_and_settings_render_inside_the_main_panel() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config::default();
        let mut app = Kairo {
            slots: Vec::new(),
            config,
            config_file: dir.path().join("config.json"),
            config_error: None,
            action_error: None,
            current: 0,
            locale: Locale::En,
            input: String::new(),
            selected: None,
            dragging: None,
            context_task: None,
            settings_open: false,
            settings_folder: String::new(),
            settings_locale: LocaleSetting::Auto,
            settings_hex: String::new(),
            settings_error: None,
            new_tab_open: false,
        };
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.0);
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(320.0, 480.0),
            )),
            ..Default::default()
        };
        let text_position = |output: &egui::FullOutput, value: &str| {
            output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == value => Some(text.pos),
                _ => None,
            })
        };
        let click = |pos, app: &mut Kairo| {
            for pressed in [true, false] {
                let mut frame = input();
                frame.events = vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                let _ = ctx.run(frame, |ctx| app.render(ctx));
            }
        };
        let home = ctx.run(input(), |ctx| app.render(ctx));
        let home_y = text_position(&home, "Your space").unwrap().y;
        click(
            text_position(&home, "+").unwrap() + Vec2::new(2.0, 2.0),
            &mut app,
        );
        assert!(app.new_tab_open);
        let card = ctx.run(input(), |ctx| app.render(ctx));
        let card_pos = text_position(&card, "New Tab").unwrap();
        assert!(text_position(&card, "Your space").unwrap().y > home_y);
        assert_eq!(
            ctx.layer_id_at(card_pos).unwrap().order,
            egui::Order::Background
        );
        let close_pos = text_position(&card, "×").unwrap() + Vec2::new(2.0, 2.0);
        click(close_pos, &mut app);
        assert!(!app.new_tab_open);
        let home = ctx.run(input(), |ctx| app.render(ctx));
        click(
            text_position(&home, "⚙").unwrap() + Vec2::new(2.0, 2.0),
            &mut app,
        );
        assert!(app.settings_open);
        let settings = ctx.run(input(), |ctx| app.render(ctx));
        let settings_pos = text_position(&settings, "Settings").unwrap();
        assert!(text_position(&settings, "Your space").is_none());
        assert_eq!(
            ctx.layer_id_at(settings_pos).unwrap().order,
            egui::Order::Background
        );
        let close_pos = text_position(&settings, "×").unwrap() + Vec2::new(2.0, 2.0);
        click(close_pos, &mut app);
        assert!(!app.settings_open);
        let home = ctx.run(input(), |ctx| app.render(ctx));
        click(
            text_position(&home, "⚙").unwrap() + Vec2::new(2.0, 2.0),
            &mut app,
        );
        app.settings_hex = "#123456".into();
        let settings = ctx.run(input(), |ctx| app.render(ctx));
        click(
            text_position(&settings, "Save").unwrap() + Vec2::new(2.0, 2.0),
            &mut app,
        );
        assert!(!app.settings_open);
        assert_eq!(
            kairo::storage::load_config(&app.config_file)
                .unwrap()
                .accent,
            [0x12, 0x34, 0x56]
        );
    }

    #[test]
    fn switching_and_closing_tabs_persist_without_deleting_files() {
        let dir = tempfile::tempdir().unwrap();
        let paths = vec![dir.path().join("work.json"), dir.path().join("home.json")];
        for path in &paths {
            save_stream(path, &Stream::new("2026-11-30")).unwrap();
        }
        let config_file = dir.path().join("config.json");
        let config = Config {
            open_tabs: paths.clone(),
            active_tab: Some(0),
            ..Default::default()
        };
        let mut app = Kairo {
            slots: paths.iter().map(|p| open_slot(p, "2026-11-30")).collect(),
            config,
            config_file: config_file.clone(),
            config_error: None,
            action_error: None,
            current: 0,
            locale: Locale::En,
            input: String::new(),
            selected: None,
            dragging: None,
            context_task: None,
            settings_open: false,
            settings_folder: String::new(),
            settings_locale: LocaleSetting::Auto,
            settings_hex: String::new(),
            settings_error: None,
            new_tab_open: false,
        };
        app.context_task = Some(0);
        app.select_tab(1);
        assert!(app.context_task.is_none());
        assert_eq!(
            kairo::storage::load_config(&config_file)
                .unwrap()
                .active_tab,
            Some(1)
        );
        app.close_tab(1);
        assert!(paths[1].exists());
        assert_eq!(
            kairo::storage::load_config(&config_file).unwrap().open_tabs,
            [paths[0].clone()]
        );
        app.close_tab(0);
        assert!(paths[0].exists());
        let saved = kairo::storage::load_config(&config_file).unwrap();
        assert!(saved.open_tabs.is_empty());
        assert_eq!(saved.active_tab, None);
    }

    #[test]
    fn tab_bar_controls_remain_aligned_when_switching_tabs() {
        let dir = tempfile::tempdir().unwrap();
        let paths = vec![
            dir.path().join("pessoal.json"),
            dir.path().join("trabalho.json"),
        ];
        for path in &paths {
            save_stream(path, &Stream::new(&today())).unwrap();
        }
        let config = Config {
            open_tabs: paths.clone(),
            active_tab: Some(0),
            ..Default::default()
        };
        let mut app = Kairo {
            slots: paths.iter().map(|p| open_slot(p, &today())).collect(),
            config,
            config_file: dir.path().join("config.json"),
            config_error: None,
            action_error: None,
            current: 0,
            locale: Locale::En,
            input: String::new(),
            selected: None,
            dragging: None,
            context_task: None,
            settings_open: false,
            settings_folder: String::new(),
            settings_locale: LocaleSetting::Auto,
            settings_hex: String::new(),
            settings_error: None,
            new_tab_open: false,
        };
        for width in [320.0, 390.0, 600.0] {
            let ctx = egui::Context::default();
            let mut fonts = FontDefinitions::default();
            assert!(install_font(
                &mut fonts,
                "JetBrains Mono",
                include_bytes!(env!("KAIRO_MONO_FONT")),
                FontFamily::Monospace,
            ));
            ctx.set_fonts(fonts);
            apply_theme(&ctx, app.accent());
            let mut previous = None;
            for active in [0, 1] {
                app.select_tab(active);
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(width, 780.0),
                        )),
                        ..Default::default()
                    },
                    |ctx| app.render(ctx),
                );
                let mut rectangles = Vec::new();
                for label in ["pessoal", "trabalho", "+", "⚙"] {
                    let pos = output
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            egui::Shape::Text(text) if text.galley.text() == label => {
                                Some(text.pos + Vec2::splat(1.0))
                            }
                            _ => None,
                        })
                        .unwrap();
                    let rect = output
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            egui::Shape::Rect(rect)
                                if rect.fill == SURFACE
                                    && rect.rect.contains(pos)
                                    && if label == "+" || label == "⚙" {
                                        (30.0..=45.0).contains(&rect.rect.width())
                                    } else {
                                        rect.rect.width() > 80.0
                                    } =>
                            {
                                Some(rect.rect)
                            }
                            _ => None,
                        })
                        .unwrap();
                    rectangles.push(rect);
                }
                assert!(
                    (rectangles[0].height() - rectangles[1].height()).abs() < 0.1,
                    "tab heights differ at width {width}: {:?}",
                    rectangles
                );
                for rect in &rectangles[1..] {
                    assert!(
                        (rect.center().y - rectangles[0].center().y).abs() <= 0.5,
                        "top bar centers differ at width {width}: {:?}",
                        rectangles
                    );
                }
                if let Some(previous) = previous {
                    for (rect, old) in rectangles.iter().zip(previous) {
                        assert_eq!(*rect, old, "tab switch moved a bar item");
                    }
                }
                previous = Some(rectangles);
            }
            if width == 600.0 {
                for (title, expected) in [("pessoal", 0), ("trabalho", 1)] {
                    let input = || egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(width, 780.0),
                        )),
                        ..Default::default()
                    };
                    let output = ctx.run(input(), |ctx| app.render(ctx));
                    let pos = output
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            egui::Shape::Text(text) if text.galley.text() == title => {
                                Some(text.pos + Vec2::splat(2.0))
                            }
                            _ => None,
                        })
                        .unwrap();
                    for pressed in [true, false] {
                        let mut frame = input();
                        frame.events = vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ];
                        let _ = ctx.run(frame, |ctx| app.render(ctx));
                    }
                    assert_eq!(app.current, expected);
                }
            }
        }
    }
}

impl eframe::App for Kairo {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render(ctx);
    }
}

impl Kairo {
    fn render(&mut self, ctx: &egui::Context) {
        ctx.request_repaint_after(Duration::from_secs(30));
        let date = today();
        for i in 0..self.slots.len() {
            if let Some(stream) = &mut self.slots[i].stream {
                if stream.rollover(&date) {
                    self.slots[i].dirty = true;
                    if i == self.current {
                        self.selected = None;
                        self.dragging = None;
                        self.context_task = None;
                    }
                    self.persist(i);
                }
            }
        }
        let accent = self.accent();
        egui::TopBottomPanel::bottom("footer")
            .exact_height(24.0)
            .frame(
                egui::Frame::new()
                    .fill(FOOTER)
                    .inner_margin(egui::Margin::symmetric(8, 2)),
            )
            .show(ctx, |ui| {
                let top = ui.max_rect().top() - 2.0;
                ui.painter().line_segment(
                    [
                        egui::pos2(ui.max_rect().left() - 8.0, top),
                        egui::pos2(ui.max_rect().right() + 8.0, top),
                    ],
                    Stroke::new(1.0_f32, BORDER),
                );
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    let (icon, _) = ui.allocate_exact_size(Vec2::new(12.0, 12.0), Sense::hover());
                    let p = icon.min;
                    ui.painter().add(egui::Shape::closed_line(
                        vec![
                            p + Vec2::new(1.0, 4.0),
                            p + Vec2::new(2.0, 1.0),
                            p + Vec2::new(4.0, 2.5),
                            p + Vec2::new(8.0, 2.5),
                            p + Vec2::new(10.0, 1.0),
                            p + Vec2::new(11.0, 4.0),
                            p + Vec2::new(10.0, 9.0),
                            p + Vec2::new(7.5, 11.0),
                            p + Vec2::new(4.5, 11.0),
                            p + Vec2::new(2.0, 9.0),
                        ],
                        Stroke::new(1.0_f32, Color32::from_rgb(197, 204, 216)),
                    ));
                    ui.add(egui::Hyperlink::from_label_and_url(
                        RichText::new("https://github.com/bottanpontocom")
                            .font(FontId::monospace(8.0))
                            .color(Color32::from_rgb(197, 204, 216)),
                        "https://github.com/bottanpontocom",
                    ))
                    .on_hover_text(self.t("open_github"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("bottanpontocom")
                                .font(FontId::monospace(8.0))
                                .color(Color32::from_rgb(138, 147, 165)),
                        );
                    });
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);
            if self.settings_open {
                self.settings(ui);
                return;
            }
            let tab_bar_height = ui
                .fonts(|fonts| fonts.row_height(&FontId::monospace(20.0)))
                .max(24.0)
                + 8.0;
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), tab_bar_height),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    let width = (ui.available_width() - 80.0).max(80.0);
                    let mut selected = None;
                    let mut closed = None;
                    egui::ScrollArea::horizontal()
                        .max_width(width)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_height(tab_bar_height);
                            ui.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    for (i, path) in self.config.open_tabs.iter().enumerate() {
                                        let active = self.current == i;
                                        let tab_width =
                                            90.0 + 24.0 + ui.spacing().item_spacing.x + 12.0;
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(tab_width, tab_bar_height),
                                            egui::Layout::top_down(egui::Align::Min),
                                            |ui| {
                                                egui::Frame::new()
                                                    .fill(SURFACE)
                                                    .stroke(Stroke::new(
                                                        1.0_f32,
                                                        if active { accent } else { OUTLINE },
                                                    ))
                                                    .corner_radius(6.0)
                                                    .inner_margin(egui::Margin::symmetric(5, 3))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            let label = egui::Label::new(
                                                                RichText::new(tab_title(path))
                                                                    .color(if active {
                                                                        accent
                                                                    } else {
                                                                        MUTED
                                                                    }),
                                                            )
                                                            .truncate()
                                                            .sense(Sense::click());
                                                            if ui
                                                                .add_sized([90.0, 24.0], label)
                                                                .on_hover_text(
                                                                    path.display().to_string(),
                                                                )
                                                                .clicked()
                                                            {
                                                                selected = Some(i);
                                                            }
                                                            if close_button(ui, self.t("close_tab"))
                                                                .clicked()
                                                            {
                                                                closed = Some(i);
                                                            }
                                                        });
                                                    });
                                            },
                                        );
                                    }
                                },
                            );
                        });
                    if let Some(i) = closed {
                        self.close_tab(i);
                    } else if let Some(i) = selected {
                        self.select_tab(i);
                    }
                    if ui
                        .add_sized(
                            [32.0, 32.0],
                            egui::Button::new(
                                RichText::new("+")
                                    .font(FontId::monospace(20.0))
                                    .color(accent),
                            )
                            .fill(SURFACE)
                            .stroke(Stroke::new(1.0_f32, OUTLINE))
                            .corner_radius(6.0),
                        )
                        .on_hover_text(self.t("new_tab"))
                        .clicked()
                    {
                        self.new_tab_open = !self.new_tab_open;
                        self.context_task = None;
                    }
                    if ui
                        .add_sized(
                            [32.0, 32.0],
                            egui::Button::new(
                                RichText::new("⚙")
                                    .font(FontId::monospace(20.0))
                                    .color(accent),
                            )
                            .fill(SURFACE)
                            .stroke(Stroke::new(1.0_f32, OUTLINE))
                            .corner_radius(6.0),
                        )
                        .on_hover_text(self.t("settings"))
                        .clicked()
                    {
                        self.settings_folder =
                            self.config.default_folder.to_string_lossy().into_owned();
                        self.settings_locale = self.config.locale;
                        self.settings_hex = format!(
                            "#{:02X}{:02X}{:02X}",
                            self.config.accent[0], self.config.accent[1], self.config.accent[2]
                        );
                        self.settings_error = None;
                        self.settings_open = true;
                        self.new_tab_open = false;
                        self.context_task = None;
                    }
                },
            );
            let mut card = egui::collapsing_header::CollapsingState::load_with_default_open(
                ctx,
                ui.id().with("new-tab-card"),
                false,
            );
            card.set_open(self.new_tab_open);
            let mut choice = None;
            card.show_body_unindented(ui, |ui| {
                ui.add_space(8.0);
                egui::Frame::new()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0_f32, OUTLINE))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(self.t("new_tab"))
                                    .font(FontId::proportional(16.0))
                                    .color(TEXT)
                                    .strong(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if close_button(ui, self.t("cancel")).clicked() {
                                        self.new_tab_open = false;
                                    }
                                },
                            );
                        });
                        if ui.button(self.t("link_existing")).clicked() {
                            choice = Some(false);
                        }
                        if ui.button(self.t("new_blank")).clicked() {
                            choice = Some(true);
                        }
                    });
            });
            if let Some(create) = choice {
                self.choose_tab(create);
            }
            if self.settings_open {
                return;
            }
            ui.add_space(12.0);
            let mut subtitle = egui::text::LayoutJob::default();
            subtitle.append(
                self.t("subtitle"),
                0.0,
                egui::TextFormat {
                    font_id: FontId::monospace(10.0),
                    color: Color32::from_rgb(122, 130, 148),
                    extra_letter_spacing: 0.8,
                    ..Default::default()
                },
            );
            ui.label(subtitle);
            ui.add_space(14.0);
            if let Some(error) = self.config_error.clone() {
                ui.colored_label(Color32::LIGHT_RED, format!("{}: {error}", self.t("error")));
            }
            if let Some(error) = self.action_error.clone() {
                ui.colored_label(Color32::LIGHT_RED, format!("{}: {error}", self.t("error")));
                if ui.button(self.t("dismiss")).clicked() {
                    self.action_error = None;
                }
            }
            if self.slots.is_empty() {
                ui.label(
                    RichText::new(self.t("home_title"))
                        .font(FontId::proportional(22.0))
                        .color(TEXT)
                        .strong(),
                );
                ui.label(RichText::new(self.t("home_hint")).color(MUTED));
                ui.add_space(8.0);
                if ui.button(self.t("link_existing")).clicked() {
                    self.choose_tab(false);
                }
                if ui.button(self.t("new_blank")).clicked() {
                    self.choose_tab(true);
                }
                return;
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(self.t("today"))
                        .font(FontId::proportional(22.0))
                        .color(TEXT)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(&date)
                            .font(FontId::monospace(11.0))
                            .color(Color32::from_rgb(142, 150, 168)),
                    );
                });
            });
            if let Some(error) = self.slots[self.current].error.clone() {
                ui.colored_label(Color32::LIGHT_RED, format!("{}: {error}", self.t("error")));
                if ui.button(self.t("retry")).clicked() {
                    if self.slots[self.current].stream.is_some() {
                        self.persist(self.current);
                    } else {
                        self.slots[self.current] =
                            open_slot(&self.config.open_tabs[self.current], &date);
                        if self.config.open_tabs.iter().enumerate().any(|(i, path)| {
                            i != self.current
                                && same_path(path, &self.config.open_tabs[self.current])
                        }) {
                            self.slots[self.current] = Slot {
                                stream: None,
                                error: Some(self.t("invalid_paths").into()),
                                dirty: false,
                            };
                        }
                        if same_path(&self.config.open_tabs[self.current], &self.config_file) {
                            self.slots[self.current] = Slot {
                                stream: None,
                                error: Some(self.t("config_path_conflict").into()),
                                dirty: false,
                            };
                        }
                        self.persist(self.current);
                    }
                }
            }
            if self.slots[self.current].stream.is_none() {
                return;
            }
            let hint = self.t("new_task");
            ui.horizontal(|ui| {
                let response = task_input(ui, &mut self.input, hint);
                let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let add = ui
                    .add_sized(
                        [44.0, 32.0],
                        egui::Button::new(
                            RichText::new("+").font(FontId::monospace(20.0)).color(BASE),
                        )
                        .fill(accent),
                    )
                    .clicked();
                if (enter || add) && !self.input.trim().is_empty() {
                    let text = self.input.trim().to_owned();
                    self.input.clear();
                    self.slots[self.current]
                        .stream
                        .as_mut()
                        .unwrap()
                        .tasks
                        .push(Task {
                            text,
                            done: false,
                            recurring: false,
                        });
                    self.slots[self.current].dirty = true;
                    self.persist(self.current);
                    if enter {
                        response.request_focus();
                    }
                }
            });
            ui.add_space(8.0);
            self.task_list(ui);
        });
    }
}

impl Kairo {
    fn task_list(&mut self, ui: &mut egui::Ui) {
        let accent = self.accent();
        let current = self.current;
        let locale = self.locale;
        let mut changed = false;
        let mut delete = None;
        let mut ghost_action = None;
        let mut drop_at = None;
        let mut rects = Vec::new();
        let mut menu_action = None;
        let mut menu_rect = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let stream = self.slots[current].stream.as_mut().unwrap();
                if stream.tasks.is_empty() {
                    ui.add_space(15.0);
                    ui.label(RichText::new(locale.text("empty")).color(MUTED).italics());
                }
                let task_count = stream.tasks.len();
                for (index, task) in stream.tasks.iter_mut().enumerate() {
                    let row = egui::Frame::new()
                        .fill(SURFACE)
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (grip, drag) = ui.allocate_exact_size(
                                    Vec2::new(12.0, 24.0),
                                    Sense::click_and_drag(),
                                );
                                for x in [4.0, 8.0] {
                                    for y in [8.0, 12.0, 16.0] {
                                        ui.painter().circle_filled(
                                            grip.min + Vec2::new(x, y),
                                            1.0,
                                            MUTED,
                                        );
                                    }
                                }
                                let drag = drag.on_hover_text(locale.text("drag"));
                                if drag.drag_started() {
                                    self.dragging = Some(index);
                                    self.selected = Some(index);
                                    self.context_task = None;
                                }
                                if drag.clicked() {
                                    self.selected = Some(index);
                                }
                                let checked = task.done;
                                let checkbox = ui.scope(|ui| {
                                    ui.spacing_mut().icon_width = 17.0;
                                    let widgets = &mut ui.style_mut().visuals.widgets;
                                    for visuals in [
                                        &mut widgets.inactive,
                                        &mut widgets.hovered,
                                        &mut widgets.active,
                                    ] {
                                        visuals.corner_radius = 4.into();
                                        if checked {
                                            visuals.bg_fill = accent;
                                            visuals.bg_stroke = Stroke::new(1.0_f32, accent);
                                            visuals.fg_stroke = Stroke::new(1.5_f32, BASE);
                                        } else {
                                            visuals.bg_fill = SURFACE;
                                            visuals.bg_stroke = Stroke::new(
                                                1.0_f32,
                                                Color32::from_rgb(125, 133, 150),
                                            );
                                        }
                                    }
                                    ui.checkbox(&mut task.done, "")
                                });
                                if checkbox.inner.changed() {
                                    changed = true;
                                }
                                let spacing = ui.spacing().item_spacing.x;
                                let trailing = 24.0
                                    + spacing
                                    + if task.recurring { 20.0 + spacing } else { 0.0 };
                                let text = ui.add_sized(
                                    [(ui.available_width() - trailing).max(0.0), 25.0],
                                    egui::TextEdit::singleline(&mut task.text)
                                        .id(egui::Id::new(("task-edit", current, index)))
                                        .frame(false)
                                        .text_color(if task.done { MUTED } else { TEXT }),
                                );
                                if text.changed() {
                                    changed = true;
                                }
                                if text.has_focus() || text.clicked() {
                                    self.selected = Some(index);
                                }
                                if task.recurring {
                                    ui.add_sized(
                                        [20.0, 24.0],
                                        egui::Label::new(
                                            RichText::new("↻")
                                                .font(FontId::monospace(20.0))
                                                .color(MUTED),
                                        ),
                                    )
                                    .on_hover_text(locale.text("recurring"));
                                }
                                if close_button(ui, locale.text("delete")).clicked() {
                                    delete = Some(index);
                                }
                            });
                        });
                    rects.push(row.response.rect);
                    if ui.input(|input| {
                        input.pointer.button_pressed(egui::PointerButton::Secondary)
                            && input.pointer.interact_pos().is_some_and(|pos| {
                                row.response.rect.contains(pos) && ui.clip_rect().contains(pos)
                            })
                    }) {
                        self.context_task = Some(index);
                        self.selected = Some(index);
                        self.dragging = None;
                    }
                    if self.context_task == Some(index) {
                        let panel = egui::Frame::new()
                            .fill(GHOST_SURFACE)
                            .stroke(Stroke::new(1.0_f32, GHOST_BORDER))
                            .corner_radius(8.0)
                            .inner_margin(egui::Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let mut recurring = task.recurring;
                                    if ui
                                        .checkbox(&mut recurring, locale.text("recurring"))
                                        .changed()
                                    {
                                        menu_action = Some((index, TaskAction::ToggleRecurring));
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if close_button(ui, locale.text("cancel")).clicked() {
                                                self.context_task = None;
                                            }
                                        },
                                    );
                                });
                                ui.horizontal_wrapped(|ui| {
                                    for (key, action, enabled) in [
                                        ("move_top", TaskAction::Top, index > 0),
                                        ("move_up", TaskAction::Up, index > 0),
                                        ("move_down", TaskAction::Down, index + 1 < task_count),
                                        ("move_bottom", TaskAction::Bottom, index + 1 < task_count),
                                        ("delete_action", TaskAction::Delete, true),
                                    ] {
                                        if ui
                                            .add_enabled(
                                                enabled,
                                                egui::Button::new(locale.text(key)),
                                            )
                                            .clicked()
                                        {
                                            menu_action = Some((index, action));
                                        }
                                    }
                                });
                            });
                        menu_rect = Some(panel.response.rect);
                    }
                }
                if let (Some(_), Some(pointer)) = (self.dragging, ui.ctx().pointer_interact_pos()) {
                    if !rects.is_empty() {
                        let insertion = rects
                            .iter()
                            .position(|rect| pointer.y < rect.center().y)
                            .unwrap_or(rects.len());
                        let y = if insertion == rects.len() {
                            rects.last().unwrap().bottom() + 3.0
                        } else {
                            rects[insertion].top() - 3.0
                        };
                        ui.painter().line_segment(
                            [
                                egui::pos2(rects[0].left(), y),
                                egui::pos2(rects[0].right(), y),
                            ],
                            Stroke::new(2.5_f32, accent),
                        );
                        ui.painter()
                            .circle_filled(egui::pos2(rects[0].left(), y), 3.0, accent);
                        if ui.input(|i| i.pointer.any_released()) {
                            drop_at = Some(insertion);
                        }
                    }
                }
                if !stream.ghosts.is_empty() {
                    ui.add_space(18.0);
                    ui.label(
                        RichText::new(locale.text("ghosts"))
                            .font(FontId::proportional(16.0))
                            .color(Color32::from_rgb(216, 222, 233))
                            .strong(),
                    );
                    for (i, ghost) in stream.ghosts.iter().enumerate() {
                        egui::Frame::new()
                            .fill(GHOST_SURFACE)
                            .stroke(Stroke::new(1.0_f32, GHOST_BORDER))
                            .corner_radius(8.0)
                            .inner_margin(egui::Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (icon, _) = ui
                                        .allocate_exact_size(Vec2::new(14.0, 18.0), Sense::hover());
                                    let p = icon.min;
                                    ui.painter().add(egui::Shape::closed_line(
                                        vec![
                                            p + Vec2::new(2.0, 15.0),
                                            p + Vec2::new(2.0, 7.0),
                                            p + Vec2::new(3.0, 4.0),
                                            p + Vec2::new(5.0, 2.0),
                                            p + Vec2::new(9.0, 2.0),
                                            p + Vec2::new(11.0, 4.0),
                                            p + Vec2::new(12.0, 7.0),
                                            p + Vec2::new(12.0, 15.0),
                                            p + Vec2::new(9.5, 13.0),
                                            p + Vec2::new(7.0, 15.0),
                                            p + Vec2::new(4.5, 13.0),
                                        ],
                                        Stroke::new(1.0_f32, GHOST_TEXT),
                                    ));
                                    ui.painter().circle_filled(
                                        p + Vec2::new(5.0, 8.0),
                                        0.8,
                                        GHOST_TEXT,
                                    );
                                    ui.painter().circle_filled(
                                        p + Vec2::new(9.0, 8.0),
                                        0.8,
                                        GHOST_TEXT,
                                    );
                                    ui.add_sized(
                                        [(ui.available_width() - 140.0).max(20.0), 25.0],
                                        egui::Label::new(RichText::new(ghost).color(GHOST_TEXT))
                                            .truncate(),
                                    );
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(locale.text("add")).color(accent),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        ghost_action = Some((i, true));
                                    }
                                    if close_button(ui, locale.text("dismiss")).clicked() {
                                        ghost_action = Some((i, false));
                                    }
                                });
                            });
                    }
                }
            });
        let stream = self.slots[current].stream.as_mut().unwrap();
        if let Some((index, action)) = menu_action {
            let moved = match action {
                TaskAction::ToggleRecurring => stream.toggle_recurring(index),
                TaskAction::Top => stream.move_to_top(index),
                TaskAction::Up => stream.move_up(index),
                TaskAction::Down => stream.move_down(index),
                TaskAction::Bottom => stream.move_to_bottom(index),
                TaskAction::Delete => {
                    stream.tasks.remove(index);
                    true
                }
            };
            if moved {
                self.selected = match action {
                    TaskAction::Top => Some(0),
                    TaskAction::Up => Some(index - 1),
                    TaskAction::Down => Some(index + 1),
                    TaskAction::Bottom => Some(stream.tasks.len() - 1),
                    TaskAction::Delete => None,
                    TaskAction::ToggleRecurring => Some(index),
                };
                changed = true;
            }
            self.context_task = None;
            self.dragging = None;
        } else if ui.input(|input| {
            input.pointer.primary_clicked()
                && input
                    .pointer
                    .interact_pos()
                    .is_some_and(|pos| menu_rect.is_some_and(|rect| !rect.contains(pos)))
        }) {
            self.context_task = None;
        }
        if let Some(index) = delete {
            stream.tasks.remove(index);
            self.selected = None;
            self.dragging = None;
            self.context_task = None;
            changed = true;
        }
        if let Some((index, add)) = ghost_action {
            let text = stream.ghosts.remove(index);
            if add {
                stream.tasks.push(Task {
                    text,
                    done: false,
                    recurring: false,
                });
            }
            changed = true;
        }
        if let (Some(from), Some(insertion)) =
            (self.dragging.take_if(|_| drop_at.is_some()), drop_at)
        {
            if stream.reorder(from, insertion) {
                self.context_task = None;
                self.selected = Some(if insertion > from {
                    insertion - 1
                } else {
                    insertion
                });
                changed = true;
            }
        }
        if ui.input(|i| i.pointer.any_released()) {
            self.dragging = None;
        }
        let key = if self.settings_open {
            0
        } else {
            ui.input(|i| {
                if i.modifiers.alt && i.key_pressed(egui::Key::ArrowUp) {
                    -1
                } else if i.modifiers.alt && i.key_pressed(egui::Key::ArrowDown) {
                    1
                } else {
                    0
                }
            })
        };
        if let Some(index) = self.selected {
            let insertion = if key == -1 && index > 0 {
                Some(index - 1)
            } else if key == 1 && index + 1 < stream.tasks.len() {
                Some(index + 2)
            } else {
                None
            };
            if let Some(insertion) = insertion {
                if stream.reorder(index, insertion) {
                    self.context_task = None;
                    let selected = if key < 0 { index - 1 } else { index + 1 };
                    self.selected = Some(selected);
                    ui.memory_mut(|memory| {
                        memory.request_focus(egui::Id::new(("task-edit", current, selected)))
                    });
                    changed = true;
                }
            }
        }
        if changed {
            self.slots[current].dirty = true;
            self.persist(current);
        }
    }
}
