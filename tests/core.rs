use kairo::{
    i18n::Locale,
    state::{Stream, Task},
    storage::{
        create_stream, link_stream, load_config, load_stream, save_config, save_stream, tab_title,
        Config, LocaleSetting,
    },
};

#[test]
fn dynamic_tabs_open_switch_close_and_start_empty() {
    let mut config = Config::default();
    assert!(config.open_tabs.is_empty());
    assert_eq!(config.active_tab, None);
    config.open_tab("one.json".into());
    config.open_tab(std::path::PathBuf::from(".").join("one.json"));
    config.open_tab("two.json".into());
    config.open_tab("three.json".into());
    config.open_tab("one.json".into());
    assert_eq!(config.open_tabs.len(), 3);
    assert_eq!(config.active_tab, Some(0));
    config.select_tab(2);
    config.close_tab(0);
    assert_eq!(config.active_tab, Some(1));
    config.close_tab(1);
    assert_eq!(config.active_tab, Some(0));
    config.close_tab(0);
    assert_eq!(config.active_tab, None);
    assert!(config.open_tabs.is_empty());
}

#[test]
fn tab_titles_and_file_initialization_are_safe() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("work.json");
    assert_eq!(tab_title(&path), "work");
    create_stream(&path, "2026-11-30").unwrap();
    assert_eq!(load_stream(&path).unwrap(), Stream::new("2026-11-30"));
    assert!(create_stream(&path, "2026-12-01").is_err());
    assert_eq!(load_stream(&path).unwrap().date, "2026-11-30");
    let mut old = Stream::new("2026-11-29");
    old.tasks.push(task("unfinished", false));
    save_stream(&path, &old).unwrap();
    let linked = link_stream(&path, "2026-11-30").unwrap();
    assert_eq!(linked.ghosts, ["unfinished"]);
    assert_eq!(load_stream(&path).unwrap(), linked);
    assert!(link_stream(&dir.path().join("missing.json"), "2026-11-30").is_err());
}

#[test]
fn legacy_two_stream_config_migrates_without_losing_paths() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(
        &path,
        r#"{"stream_paths":["a.json","b.json"],"accent":[1,2,3]}"#,
    )
    .unwrap();
    let config = load_config(&path).unwrap();
    assert_eq!(config.open_tabs.len(), 2);
    assert_eq!(config.open_tabs[0], std::path::PathBuf::from("a.json"));
    assert_eq!(config.active_tab, Some(0));
    assert_eq!(config.accent, [1, 2, 3]);
}

fn task(text: &str, done: bool) -> Task {
    Task {
        text: text.into(),
        done,
        recurring: false,
    }
}

#[test]
fn legacy_tasks_default_to_non_recurring() {
    let task: Task = serde_json::from_str(r#"{"text":"old","done":false}"#).unwrap();
    assert!(!task.recurring);
}

#[test]
fn recurring_tasks_return_unchecked_without_becoming_ghosts() {
    let mut stream: Stream = serde_json::from_str(
        r#"{"date":"2026-11-29","tasks":[
            {"text":"daily done","done":true,"recurring":true},
            {"text":"unfinished","done":false},
            {"text":"daily pending","done":false,"recurring":true},
            {"text":"finished","done":true}
        ],"ghosts":["older"]}"#,
    )
    .unwrap();
    assert!(stream.rollover("2026-12-02"));
    assert_eq!(stream.date, "2026-12-02");
    assert_eq!(stream.ghosts, ["older", "unfinished"]);
    assert_eq!(stream.tasks.len(), 2);
    assert_eq!(stream.tasks[0].text, "daily done");
    assert_eq!(stream.tasks[1].text, "daily pending");
    assert!(stream.tasks.iter().all(|task| task.recurring && !task.done));
    assert!(!stream.rollover("2026-12-02"));
    assert_eq!(stream.tasks.len(), 2);
}

#[test]
fn priority_actions_and_recurring_toggle_handle_boundaries() {
    let mut stream = Stream::new("2026-11-30");
    stream.tasks = vec![task("a", false), task("b", false), task("c", false)];
    assert!(stream.move_to_top(2));
    assert_eq!(
        stream
            .tasks
            .iter()
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>(),
        ["c", "a", "b"]
    );
    assert!(!stream.move_up(0));
    assert!(stream.move_down(0));
    assert!(stream.move_to_bottom(0));
    assert_eq!(
        stream
            .tasks
            .iter()
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>(),
        ["c", "b", "a"]
    );
    assert!(stream.move_up(2));
    assert_eq!(
        stream
            .tasks
            .iter()
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>(),
        ["c", "a", "b"]
    );
    assert!(!stream.move_down(2));
    assert!(!stream.move_to_top(9));
    assert!(!stream.move_to_bottom(9));
    assert!(!stream.toggle_recurring(9));
    assert!(stream.toggle_recurring(1));
    assert!(stream.tasks[1].recurring);
    assert!(stream.toggle_recurring(1));
    assert!(!stream.tasks[1].recurring);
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
        open_tabs: vec![dir.path().join("a.json"), dir.path().join("b.json")],
        active_tab: Some(1),
        accent: [1, 2, 3],
        locale: LocaleSetting::PtBr,
        default_folder: dir.path().join("lists"),
        ..Config::default()
    };
    save_config(&path, &config).unwrap();
    let loaded = load_config(&path).unwrap();
    assert_eq!(loaded.open_tabs, config.open_tabs);
    assert_eq!(loaded.active_tab, Some(1));
    assert_eq!(loaded.accent, config.accent);
    assert_eq!(loaded.locale, LocaleSetting::PtBr);
    assert_eq!(loaded.default_folder, config.default_folder);
}

#[test]
fn locale_selection_is_portuguese_or_english() {
    assert_eq!(Locale::from_locale("pt-BR"), Locale::PtBr);
    assert_eq!(Locale::from_locale("pt_PT.UTF-8"), Locale::PtBr);
    assert_eq!(Locale::from_locale("en-US"), Locale::En);
    assert_eq!(Locale::from_locale("fr-FR"), Locale::En);
    assert_eq!(Locale::from_locale("ptolemy"), Locale::En);
}

#[test]
fn task_placeholder_is_localized() {
    assert_eq!(Locale::En.text("new_task"), "Add a task...");
    assert_eq!(Locale::PtBr.text("new_task"), "Adicionar uma tarefa...");
}
