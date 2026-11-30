use crate::state::Stream;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocaleSetting {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "pt-BR")]
    PtBr,
}

impl LocaleSetting {
    pub fn resolve(self) -> crate::i18n::Locale {
        match self {
            Self::Auto => crate::i18n::Locale::system(),
            Self::En => crate::i18n::Locale::En,
            Self::PtBr => crate::i18n::Locale::PtBr,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub open_tabs: Vec<PathBuf>,
    pub active_tab: Option<usize>,
    pub accent: [u8; 3],
    pub locale: LocaleSetting,
    pub default_folder: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        let base = dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Kairo");
        Self {
            open_tabs: Vec::new(),
            active_tab: None,
            accent: [56, 189, 248],
            locale: LocaleSetting::Auto,
            default_folder: base,
        }
    }
}

impl Config {
    pub fn open_tab(&mut self, path: PathBuf) -> bool {
        if let Some(index) = self.open_tabs.iter().position(|p| same_path(p, &path)) {
            self.active_tab = Some(index);
            return false;
        }
        self.open_tabs.push(path);
        self.active_tab = Some(self.open_tabs.len() - 1);
        true
    }

    pub fn select_tab(&mut self, index: usize) {
        if index < self.open_tabs.len() {
            self.active_tab = Some(index);
        }
    }

    pub fn close_tab(&mut self, index: usize) {
        if index >= self.open_tabs.len() {
            return;
        }
        self.open_tabs.remove(index);
        self.active_tab = if self.open_tabs.is_empty() {
            None
        } else {
            Some(match self.active_tab.unwrap_or(0) {
                active if active > index => active - 1,
                active if active == index => index.min(self.open_tabs.len() - 1),
                active => active.min(self.open_tabs.len() - 1),
            })
        };
    }
}

pub fn tab_title(path: &Path) -> String {
    path.file_stem()
        .or_else(|| path.file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

pub fn same_path(a: &Path, b: &Path) -> bool {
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

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Kairo")
        .join("config.json")
}

fn read_json<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    let file = fs::File::open(path)?;
    serde_json::from_reader(file).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn load_config(path: &Path) -> io::Result<Config> {
    let value: serde_json::Value = read_json(path)?;
    let mut config: Config = serde_json::from_value(value.clone())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if value.get("open_tabs").is_none() {
        if let Some(paths) = value.get("stream_paths") {
            config.open_tabs = serde_json::from_value(paths.clone())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            config.active_tab = (!config.open_tabs.is_empty()).then_some(0);
        }
    }
    if config.open_tabs.is_empty() {
        config.active_tab = None;
    } else if config
        .active_tab
        .is_none_or(|i| i >= config.open_tabs.len())
    {
        config.active_tab = Some(0);
    }
    Ok(config)
}

pub fn save_config(path: &Path, config: &Config) -> io::Result<()> {
    save_json(path, config)
}

pub fn load_stream(path: &Path) -> io::Result<Stream> {
    let stream: Stream = read_json(path)?;
    let date = chrono::NaiveDate::parse_from_str(&stream.date, "%Y-%m-%d")
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if date.format("%Y-%m-%d").to_string() != stream.date {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "date must be YYYY-MM-DD",
        ));
    }
    Ok(stream)
}

pub fn save_stream(path: &Path, stream: &Stream) -> io::Result<()> {
    save_json(path, stream)
}

pub fn link_stream(path: &Path, date: &str) -> io::Result<Stream> {
    let mut stream = load_stream(path)?;
    if stream.rollover(date) {
        save_stream(path, &stream)?;
    }
    Ok(stream)
}

pub fn create_stream(path: &Path, date: &str) -> io::Result<Stream> {
    let stream = Stream::new(date);
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut temporary, &stream)?;
    temporary.write_all(b"\n")?;
    temporary.flush()?;
    temporary.as_file().sync_all()?;
    temporary.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(stream)
}

fn save_json<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut temporary, value)?;
    temporary.write_all(b"\n")?;
    temporary.flush()?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|e| e.error)?;
    Ok(())
}
