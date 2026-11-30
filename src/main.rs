#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;

use kairo::{
    i18n::Locale,
    storage::{config_path, load_config, Config},
};
use std::{io, path::PathBuf};

fn main() -> eframe::Result {
    let locale = Locale::system();
    let config_file = config_path();
    let (mut config, config_error) = match load_config(&config_file) {
        Ok(config) => (config, None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (Config::default(), None),
        Err(e) => (
            Config::default(),
            Some(format!("{}: {e}", config_file.display())),
        ),
    };
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            println!("Kairo\n\n--stream1 PATH\n--stream2 PATH");
            return Ok(());
        }
        let index = if arg == "--stream1" {
            0
        } else if arg == "--stream2" {
            1
        } else {
            eprintln!(
                "{}: {}",
                locale.text("unknown_argument"),
                arg.to_string_lossy()
            );
            std::process::exit(2);
        };
        let Some(path) = args.next() else {
            eprintln!("{} {}", locale.text("missing_path"), arg.to_string_lossy());
            std::process::exit(2);
        };
        config.stream_paths[index] = PathBuf::from(path);
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([390.0, 780.0])
            .with_min_inner_size([320.0, 480.0]),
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
