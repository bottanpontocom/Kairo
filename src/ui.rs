use chrono::Local;
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, Sense, Stroke, Vec2,
};
use kairo::{
    i18n::Locale,
    state::{Stream, Task},
    storage::{load_stream, save_config, save_stream, Config},
};
use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};

const BASE: Color32 = Color32::from_rgb(24, 26, 31);
const SURFACE: Color32 = Color32::from_rgb(31, 35, 43);
const MUTED: Color32 = Color32::from_rgb(130, 140, 155);

struct Slot {
    stream: Option<Stream>,
    error: Option<String>,
    dirty: bool,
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
        Err(e) if e.kind() == io::ErrorKind::NotFound => Slot {
            stream: Some(Stream::new(date)),
            error: None,
            dirty: false,
        },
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
    slots: [Slot; 2],
    current: usize,
    locale: Locale,
    input: String,
    selected: Option<usize>,
    dragging: Option<usize>,
    settings_open: bool,
    settings_paths: [String; 2],
    settings_hex: String,
    settings_error: Option<String>,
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
        fonts.font_data.insert(
            "jetbrains".into(),
            FontData::from_static(include_bytes!(env!("KAIRO_MONO_FONT"))).into(),
        );
        fonts.font_data.insert(
            "plex".into(),
            FontData::from_static(include_bytes!(env!("KAIRO_HEADING_FONT"))).into(),
        );
        fonts
            .families
            .get_mut(&FontFamily::Monospace)
            .unwrap()
            .insert(0, "jetbrains".into());
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "plex".into());
        cc.egui_ctx.set_fonts(fonts);
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = BASE;
        style.visuals.window_fill = SURFACE;
        style.visuals.extreme_bg_color = SURFACE;
        style.visuals.override_text_color = Some(Color32::from_rgb(229, 231, 235));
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
        cc.egui_ctx.set_style(style);
        let date = today();
        let mut slots = [
            open_slot(&config.stream_paths[0], &date),
            open_slot(&config.stream_paths[1], &date),
        ];
        if same_path(&config.stream_paths[0], &config.stream_paths[1]) {
            slots[1] = Slot {
                stream: None,
                error: Some(locale.text("invalid_paths").into()),
                dirty: false,
            };
        }
        for i in 0..2 {
            if same_path(&config.stream_paths[i], &config_file) {
                slots[i] = Slot {
                    stream: None,
                    error: Some(locale.text("config_path_conflict").into()),
                    dirty: false,
                };
            }
        }
        let mut app = Self {
            settings_paths: config
                .stream_paths
                .each_ref()
                .map(|p| p.to_string_lossy().into_owned()),
            settings_hex: format!(
                "#{:02X}{:02X}{:02X}",
                config.accent[0], config.accent[1], config.accent[2]
            ),
            config,
            config_file,
            config_error,
            slots,
            current: 0,
            locale,
            input: String::new(),
            selected: None,
            dragging: None,
            settings_open: false,
            settings_error: None,
        };
        app.persist(0);
        app.persist(1);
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
                match save_stream(&self.config.stream_paths[index], stream) {
                    Ok(()) => {
                        slot.dirty = false;
                        slot.error = None;
                    }
                    Err(e) => {
                        slot.error = Some(format!(
                            "{}: {e}",
                            self.config.stream_paths[index].display()
                        ))
                    }
                }
            }
        }
    }

    fn settings(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let mut open = true;
        let mut apply = false;
        let mut cancel = false;
        egui::Window::new(self.t("settings"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_min_width(280.0);
                for i in 0..2 {
                    ui.label(self.t(if i == 0 { "path1" } else { "path2" }));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.settings_paths[i])
                            .desired_width(f32::INFINITY),
                    );
                }
                ui.label(self.t("accent"));
                ui.horizontal(|ui| {
                    let mut color = parse_hex(&self.settings_hex).unwrap_or(self.config.accent);
                    if ui.color_edit_button_srgb(&mut color).changed() {
                        self.settings_hex =
                            format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
                    }
                    ui.add(egui::TextEdit::singleline(&mut self.settings_hex).desired_width(100.0));
                });
                if let Some(error) = &self.settings_error {
                    ui.colored_label(Color32::LIGHT_RED, error);
                }
                ui.horizontal(|ui| {
                    apply = ui.button(self.t("save")).clicked();
                    cancel = ui.button(self.t("cancel")).clicked();
                });
            });
        if cancel || !open {
            self.settings_open = false;
        }
        if apply {
            let Some(accent) = parse_hex(&self.settings_hex) else {
                self.settings_error = Some(self.t("invalid_color").into());
                return;
            };
            let paths = self
                .settings_paths
                .each_ref()
                .map(|p| PathBuf::from(p.trim()));
            if !valid_paths(&paths, &self.config_file) {
                self.settings_error = Some(
                    self.t(if paths.iter().any(|p| same_path(p, &self.config_file)) {
                        "config_path_conflict"
                    } else {
                        "invalid_paths"
                    })
                    .into(),
                );
                return;
            }
            if self.slots.iter().any(|slot| slot.dirty) {
                self.settings_error = Some(self.t("error").into());
                return;
            }
            let date = today();
            let new_slots = [open_slot(&paths[0], &date), open_slot(&paths[1], &date)];
            if let Some(error) = new_slots.iter().find_map(|s| s.error.clone()) {
                self.settings_error = Some(error);
                return;
            }
            let new_config = Config {
                stream_paths: paths,
                accent,
            };
            if let Err(e) = save_config(&self.config_file, &new_config) {
                self.settings_error = Some(format!("{}: {e}", self.config_file.display()));
                return;
            }
            self.config = new_config;
            self.slots = new_slots;
            self.config_error = None;
            self.selected = None;
            self.dragging = None;
            self.settings_open = false;
            self.persist(0);
            self.persist(1);
        }
    }
}

fn valid_paths(paths: &[PathBuf; 2], config_file: &Path) -> bool {
    !paths
        .iter()
        .any(|p| p.as_os_str().is_empty() || same_path(p, config_file))
        && !same_path(&paths[0], &paths[1])
}

fn same_path(a: &Path, b: &Path) -> bool {
    fn normalized(path: &Path) -> PathBuf {
        if let Ok(path) = path.canonicalize() {
            return path;
        }
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(path)
        };
        let mut result = PathBuf::new();
        for component in absolute.components() {
            match component {
                std::path::Component::CurDir => {}
                std::path::Component::ParentDir => {
                    result.pop();
                }
                other => result.push(other.as_os_str()),
            }
        }
        result
    }
    let a = normalized(a);
    let b = normalized(b);
    if cfg!(windows) {
        a.to_string_lossy()
            .eq_ignore_ascii_case(&b.to_string_lossy())
    } else {
        a == b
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
    fn stream_paths_cannot_alias_each_other_or_configuration() {
        let config = PathBuf::from("config.json");
        assert!(!valid_paths(
            &[PathBuf::from("a.json"), PathBuf::from(".").join("a.json")],
            &config
        ));
        assert!(!valid_paths(
            &[config.clone(), PathBuf::from("b.json")],
            &config
        ));
        assert!(valid_paths(
            &[PathBuf::from("a.json"), PathBuf::from("b.json")],
            &config
        ));
    }
}

impl eframe::App for Kairo {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_secs(30));
        let date = today();
        for i in 0..2 {
            if let Some(stream) = &mut self.slots[i].stream {
                if stream.rollover(&date) {
                    self.slots[i].dirty = true;
                    self.persist(i);
                }
            }
        }
        let accent = self.accent();
        ctx.style_mut(|style| {
            style.visuals.selection.bg_fill = accent.gamma_multiply(0.35);
            style.visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, accent);
            style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent);
        });

        egui::TopBottomPanel::bottom("footer")
            .exact_height(28.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .small_button("↗")
                        .on_hover_text(self.t("open_github"))
                        .clicked()
                    {
                        ctx.open_url(egui::OpenUrl::new_tab("https://github.com/bottanpontocom"));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("bottanpontocom").size(10.0).color(MUTED));
                    });
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(13.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Kairo")
                        .font(FontId::proportional(27.0))
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("⚙").on_hover_text(self.t("settings")).clicked() {
                        self.settings_paths = self
                            .config
                            .stream_paths
                            .each_ref()
                            .map(|p| p.to_string_lossy().into_owned());
                        self.settings_hex = format!(
                            "#{:02X}{:02X}{:02X}",
                            self.config.accent[0], self.config.accent[1], self.config.accent[2]
                        );
                        self.settings_error = None;
                        self.settings_open = true;
                    }
                });
            });
            ui.label(RichText::new(self.t("subtitle")).size(10.0).color(MUTED));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                for i in 0..2 {
                    let label = self.t(if i == 0 { "stream1" } else { "stream2" });
                    let button =
                        egui::Button::new(RichText::new(label).color(if self.current == i {
                            accent
                        } else {
                            MUTED
                        }))
                        .fill(if self.current == i {
                            Color32::from_rgb(38, 43, 54)
                        } else {
                            BASE
                        })
                        .stroke(if self.current == i {
                            Stroke::new(1.0_f32, accent)
                        } else {
                            Stroke::NONE
                        });
                    if ui.add_sized([100.0, 30.0], button).clicked() {
                        self.current = i;
                        self.selected = None;
                        self.dragging = None;
                    }
                }
            });
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(self.t("today"))
                        .font(FontId::proportional(22.0))
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(&date).size(11.0).color(MUTED));
                });
            });
            if let Some(error) = self.config_error.clone() {
                ui.colored_label(Color32::LIGHT_RED, format!("{}: {error}", self.t("error")));
            }
            if let Some(error) = self.slots[self.current].error.clone() {
                ui.colored_label(Color32::LIGHT_RED, format!("{}: {error}", self.t("error")));
                if ui.button(self.t("retry")).clicked() {
                    if self.slots[self.current].stream.is_some() {
                        self.persist(self.current);
                    } else {
                        self.slots[self.current] =
                            open_slot(&self.config.stream_paths[self.current], &date);
                        if same_path(&self.config.stream_paths[0], &self.config.stream_paths[1]) {
                            self.slots[self.current] = Slot {
                                stream: None,
                                error: Some(self.t("invalid_paths").into()),
                                dirty: false,
                            };
                        }
                        if same_path(&self.config.stream_paths[self.current], &self.config_file) {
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
                let response = ui.add_sized(
                    [ui.available_width() - 52.0, 32.0],
                    egui::TextEdit::singleline(&mut self.input).hint_text(hint),
                );
                let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let add = ui
                    .add_sized(
                        [44.0, 32.0],
                        egui::Button::new(RichText::new("+").color(BASE)).fill(accent),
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
                        .push(Task { text, done: false });
                    self.slots[self.current].dirty = true;
                    self.persist(self.current);
                    if enter {
                        response.request_focus();
                    }
                }
            });
            ui.label(RichText::new(self.t("help")).size(10.0).color(MUTED));
            ui.add_space(8.0);
            self.task_list(ui);
        });
        self.settings(ctx);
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
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let stream = self.slots[current].stream.as_mut().unwrap();
                if stream.tasks.is_empty() {
                    ui.add_space(15.0);
                    ui.label(RichText::new(locale.text("empty")).color(MUTED).italics());
                }
                for (index, task) in stream.tasks.iter_mut().enumerate() {
                    let row = egui::Frame::new()
                        .fill(SURFACE)
                        .corner_radius(5.0)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let drag = ui
                                    .add(
                                        egui::Label::new(RichText::new("⠿").color(MUTED))
                                            .sense(Sense::click_and_drag()),
                                    )
                                    .on_hover_text(locale.text("drag"));
                                if drag.drag_started() {
                                    self.dragging = Some(index);
                                    self.selected = Some(index);
                                }
                                if drag.clicked() {
                                    self.selected = Some(index);
                                }
                                if ui.checkbox(&mut task.done, "").changed() {
                                    changed = true;
                                }
                                let available = (ui.available_width() - 38.0).max(40.0);
                                let text = ui.add_sized(
                                    [available, 25.0],
                                    egui::TextEdit::singleline(&mut task.text)
                                        .id(egui::Id::new(("task-edit", current, index)))
                                        .frame(false)
                                        .text_color(if task.done {
                                            MUTED
                                        } else {
                                            Color32::from_rgb(243, 244, 246)
                                        }),
                                );
                                if text.changed() {
                                    changed = true;
                                }
                                if text.has_focus() || text.clicked() {
                                    self.selected = Some(index);
                                }
                                if ui
                                    .small_button("×")
                                    .on_hover_text(locale.text("delete"))
                                    .clicked()
                                {
                                    delete = Some(index);
                                }
                            });
                        });
                    rects.push(row.response.rect);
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
                        if ui.input(|i| i.pointer.any_released()) {
                            drop_at = Some(insertion);
                        }
                    }
                }
                if !stream.ghosts.is_empty() {
                    ui.add_space(18.0);
                    ui.label(RichText::new(locale.text("ghosts")).size(10.0).color(MUTED));
                    for (i, ghost) in stream.ghosts.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [(ui.available_width() - 150.0).max(40.0), 25.0],
                                egui::Label::new(RichText::new(ghost).color(MUTED).italics())
                                    .truncate(),
                            );
                            if ui
                                .small_button(RichText::new(locale.text("add")).color(accent))
                                .clicked()
                            {
                                ghost_action = Some((i, true));
                            }
                            if ui
                                .small_button("×")
                                .on_hover_text(locale.text("dismiss"))
                                .clicked()
                            {
                                ghost_action = Some((i, false));
                            }
                        });
                    }
                }
            });
        let stream = self.slots[current].stream.as_mut().unwrap();
        if let Some(index) = delete {
            stream.tasks.remove(index);
            self.selected = None;
            self.dragging = None;
            changed = true;
        }
        if let Some((index, add)) = ghost_action {
            let text = stream.ghosts.remove(index);
            if add {
                stream.tasks.push(Task { text, done: false });
            }
            changed = true;
        }
        if let (Some(from), Some(insertion)) =
            (self.dragging.take_if(|_| drop_at.is_some()), drop_at)
        {
            if stream.reorder(from, insertion) {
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
