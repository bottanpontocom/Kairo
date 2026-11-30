use crate::state::Stream;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub stream_paths: [PathBuf; 2],
    pub accent: [u8; 3],
}

impl Default for Config {
    fn default() -> Self {
        let base = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Kairo");
        Self {
            stream_paths: [base.join("stream1.json"), base.join("stream2.json")],
            accent: [56, 189, 248],
        }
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
    read_json(path)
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
