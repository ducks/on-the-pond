use std::{fs, process::Command};
#[test]
fn snapshots_are_safe_and_idempotent() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("lake");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_on-the-pond"))
            .current_dir(tmp.path())
            .args(args)
            .env_remove("GH_TOKEN")
            .output()
            .unwrap()
            .status
            .success()
    };
    assert!(!run(&[
        "census", "--github", "sample", "--date", "20261227", "--init"
    ]));
    assert!(!dir.exists());
    assert!(run(&["demo", "--until", "5"]));
    let file = dir.join("history.jsonl");
    let initial = fs::read(&file).unwrap();
    let m = file.metadata().unwrap().modified().unwrap();
    assert!(run(&["demo", "--until", "5"]));
    assert_eq!(m, file.metadata().unwrap().modified().unwrap());
    assert!(run(&["show", "0"]));
    assert!(run(&["log"]));
    assert!(run(&["diff", "0", "1"]));
    assert!(!run(&["show", "999"]));
    assert!(!run(&["demo", "--until", "4"]));
    assert!(!run(&[
        "census", "--github", "sample", "--date", "20261227"
    ]));
    assert_eq!(initial, fs::read(&file).unwrap());
    fs::write(dir.join("README.md"), "drift").unwrap();
    assert!(!run(&["check"]));
    assert!(run(&["render"]));
    assert!(run(&["check"]));
    fs::write(&file, "corrupt").unwrap();
    assert!(!run(&["demo"]));
    assert_eq!(fs::read(&file).unwrap(), b"corrupt");
}
