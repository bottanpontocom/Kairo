#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;

use kairo::{
    i18n::Locale,
    storage::{config_path, load_config, Config},
};
use std::{io, path::PathBuf};

#[cfg(test)]
mod tests {
    #[test]
    fn viewport_uses_the_bundled_window_icon() {
        let viewport = super::main_viewport();
        let icon = viewport.icon.expect("window icon must be set");
        let expected =
            eframe::icon_data::from_png_bytes(include_bytes!("../assets/kairo-icon-192.png"))
                .unwrap();
        assert_eq!((icon.width, icon.height), (192, 192));
        assert_eq!(icon.rgba, expected.rgba);
    }
}

fn main_viewport() -> eframe::egui::ViewportBuilder {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/kairo-icon-192.png"))
        .expect("bundled Kairo window icon is invalid");
    eframe::egui::ViewportBuilder::default()
        .with_icon(icon)
        .with_inner_size([390.0, 780.0])
        .with_min_inner_size([320.0, 480.0])
}

fn main() -> eframe::Result {
    let system_locale = Locale::system();
    let config_file = config_path();
    let (mut config, config_error) = match load_config(&config_file) {
        Ok(config) => (config, None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (Config::default(), None),
        Err(e) => (
            Config::default(),
            Some(format!("{}: {e}", config_file.display())),
        ),
    };
    let locale = config.locale.resolve();
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            println!("Kairo\n\n--open PATH (repeatable)\n--stream1 PATH\n--stream2 PATH");
            return Ok(());
        }
        let index = if arg == "--open" {
            None
        } else if arg == "--stream1" {
            Some(0)
        } else if arg == "--stream2" {
            Some(1)
        } else {
            eprintln!(
                "{}: {}",
                system_locale.text("unknown_argument"),
                arg.to_string_lossy()
            );
            std::process::exit(2);
        };
        let Some(path) = args.next() else {
            eprintln!("{} {}", locale.text("missing_path"), arg.to_string_lossy());
            std::process::exit(2);
        };
        let path = PathBuf::from(path);
        if let Some(index) = index.filter(|&index| index < config.open_tabs.len()) {
            if let Some(existing) = config
                .open_tabs
                .iter()
                .position(|p| kairo::storage::same_path(p, &path))
            {
                config.select_tab(existing);
            } else {
                config.open_tabs[index] = path;
                config.active_tab = Some(index);
            }
        } else {
            config.open_tab(path);
        }
    }
    let options = eframe::NativeOptions {
        viewport: main_viewport(),
        ..Default::default()
    };
    eframe::run_native(
        "Kairo",
        options,
        Box::new(move |cc| {
            Ok(Box::new(ui::Kairo::new(
                cc,
                config,
                config_file,
                config_error,
                locale,
            )))
        }),
    )
}
