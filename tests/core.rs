use kairo::{
    i18n::Locale,
    state::{Stream, Task},
    storage::{load_config, load_stream, save_config, save_stream, Config},
};

fn task(text: &str, done: bool) -> Task {
    Task {
        text: text.into(),
        done,
    }
}

#[test]
fn rollover_carries_only_unfinished_and_preserves_existing_ghosts() {
    let mut stream = Stream {
        date: "2026-11-29".into(),
        tasks: vec![task("unfinished", false), task("finished", true)],
        ghosts: vec!["older".into()],
    };
    assert!(stream.rollover("2026-11-30"));
    assert_eq!(stream.date, "2026-11-30");
    assert!(stream.tasks.is_empty());
    assert_eq!(stream.ghosts, ["older", "unfinished"]);
    assert!(!stream.rollover("2026-11-29"));
}

#[test]
fn rollover_does_not_change_a_future_date_or_repeat() {
    let mut stream = Stream::new("2026-12-01");
    stream.tasks.push(task("keep", false));
    assert!(!stream.rollover("2026-11-30"));
    assert!(!stream.rollover("2026-12-01"));
    assert_eq!(stream.tasks, [task("keep", false)]);
    assert!(stream.ghosts.is_empty());
}

#[test]
fn reorder_moves_to_insertion_index_without_losing_items() {
    let mut stream = Stream::new("2026-11-30");
    stream.tasks = vec![task("a", false), task("b", false), task("c", true)];
    assert!(stream.reorder(0, 3));
    assert_eq!(
        stream
            .tasks
            .iter()
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>(),
        ["b", "c", "a"]
    );
    assert!(stream.reorder(2, 0));
    assert_eq!(
        stream
            .tasks
            .iter()
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>(),
        ["a", "b", "c"]
    );
    assert!(!stream.reorder(0, 1));
    assert!(!stream.reorder(9, 0));
}

#[test]
fn stream_json_and_atomic_save_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stream.json");
    let mut stream = Stream::new("2026-11-30");
    stream.tasks.push(task("important", false));
    stream.ghosts.push("previous".into());
    save_stream(&path, &stream).unwrap();
    assert_eq!(load_stream(&path).unwrap(), stream);
    stream.tasks[0].done = true;
    save_stream(&path, &stream).unwrap();
    assert_eq!(load_stream(&path).unwrap(), stream);
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json["tasks"][0]["done"], true);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn malformed_stream_is_rejected_without_overwriting_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.json");
    let content = br#"{"date":"not-a-date","tasks":[],"ghosts":[]}"#;
    std::fs::write(&path, content).unwrap();
    assert_eq!(
        load_stream(&path).unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
    assert_eq!(std::fs::read(path).unwrap(), content);
}

#[test]
fn settings_persist_both_paths_and_accent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let config = Config {
        stream_paths: [dir.path().join("a.json"), dir.path().join("b.json")],
        accent: [1, 2, 3],
    };
    save_config(&path, &config).unwrap();
    let loaded = load_config(&path).unwrap();
    assert_eq!(loaded.stream_paths, config.stream_paths);
    assert_eq!(loaded.accent, config.accent);
}

#[test]
fn locale_selection_is_portuguese_or_english() {
    assert_eq!(Locale::from_locale("pt-BR"), Locale::PtBr);
    assert_eq!(Locale::from_locale("pt_PT.UTF-8"), Locale::PtBr);
    assert_eq!(Locale::from_locale("en-US"), Locale::En);
    assert_eq!(Locale::from_locale("fr-FR"), Locale::En);
    assert_eq!(Locale::from_locale("ptolemy"), Locale::En);
}
