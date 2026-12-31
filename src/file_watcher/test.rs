use std::time::Duration;

use lazy_regex::regex;

use crate::{
    app::{Dimension, Dispatch::*},
    buffer::BufferOwner,
    components::editor::{DispatchEditor, Movement},
    grid::{IndexedHighlightGroup, StyleKey},
    test_app::{
        execute_test_custom,
        ExpectKind::{self, *},
        RunTestOptions, State,
        Step::{self, *},
    },
};
use serial_test::serial;

use DispatchEditor::*;

fn execute_file_watcher_test(callback: impl Fn(State) -> Box<[Step]>) -> anyhow::Result<()> {
    execute_test_custom(
        RunTestOptions {
            enable_lsp: false,
            enable_syntax_highlighting: false,
            enable_file_watcher: true,
        },
        callback,
    )
}

#[test]
fn file_modified_externally() -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            // Modify file externally
            WaitForDuration(Duration::from_secs(1)),
            Shell(
                "bash",
                [
                    "-c".to_string(),
                    format!(
                        "echo external changes >> {}",
                        s.main_rs().display_absolute(),
                    ),
                ]
                .to_vec(),
            ),
            WaitForDuration(Duration::from_secs(1)),
            WaitForAppMessage(regex!("FileWatcherEvent.*ContentModified")),
            Expect(CurrentComponentContentMatches(regex!("external changes"))),
        ])
    })
}

#[test]
fn expect_no_file_notifications_for_unopened_files() -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            // Open main.rs
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            // Modify foo.rs externally
            WaitForDuration(Duration::from_secs(1)),
            Shell(
                "bash",
                [
                    "-c".to_string(),
                    format!("echo external changes >> {}", s.foo_rs().display_absolute(),),
                ]
                .to_vec(),
            ),
            WaitForDuration(Duration::from_secs(1)),
            Expect(AppMessageNotReceived {
                matches: regex!("FileWatcherEvent.*ContentModified"),
                timeout: Duration::from_secs(5),
            }),
        ])
    })
}

#[test]
fn expect_no_file_notifications_for_closed_files() -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            // Open main.rs
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            // Close main.rs
            App(CloseCurrentWindow),
            // Modify main.rs externally
            WaitForDuration(Duration::from_secs(1)),
            Shell(
                "bash",
                [
                    "-c".to_string(),
                    format!(
                        "echo external changes >> {}",
                        s.main_rs().display_absolute(),
                    ),
                ]
                .to_vec(),
            ),
            WaitForDuration(Duration::from_secs(1)),
            Expect(AppMessageNotReceived {
                matches: regex!("FileWatcherEvent.*ContentModified"),
                timeout: Duration::from_secs(5),
            }),
        ])
    })
}

#[test]
fn path_removal_should_refresh_explorer() -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            App(RevealInExplorer(s.main_rs())),
            Expect(CurrentComponentContentMatches(regex!("main.rs"))),
            WaitForDuration(Duration::from_secs(1)),
            Shell("rm", [s.main_rs().display_absolute()].to_vec()),
            WaitForAppMessage(regex!("FileWatcherEvent.*PathRemoved")),
            Expect(Not(Box::new(CurrentComponentContentMatches(regex!(
                "main.rs"
            ))))),
        ])
    })
}

#[test]
fn path_rename_should_refresh_explorer() -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            App(RevealInExplorer(s.main_rs())),
            Expect(Not(Box::new(CurrentComponentContentMatches(regex!(
                "renamed.rs"
            ))))),
            WaitForDuration(Duration::from_secs(2)),
            Shell(
                "mv",
                [
                    s.main_rs().display_absolute(),
                    s.new_path("src/renamed.rs").display().to_string(),
                ]
                .to_vec(),
            ),
            WaitForDuration(Duration::from_secs(2)),
            WaitForAppMessage(regex!("FileWatcherEvent.*PathRenamed")),
            Expect(CurrentComponentContentMatches(regex!("renamed.rs"))),
        ])
    })
}

#[test]
fn path_modified_under_a_non_expanded_folder_should_not_refresh_explorer(
) -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            App(RevealInExplorer(s.gitignore())),
            // Expect "src" folder is not expanded,
            Expect(CurrentComponentContent(
                "
 - ../
 - 📁  .git/ :
 - 📁  src/ :
 - 🙈  .gitignore
 - 🔒  Cargo.lock
 - 📄  Cargo.toml
"
                .trim_matches('\n'),
            )),
            WaitForDuration(Duration::from_secs(2)),
            // Rename "src/main.rs" to "src/renamed.rs"
            Shell(
                "mv",
                [
                    s.main_rs().display_absolute(),
                    s.new_path("src/renamed.rs").display().to_string(),
                ]
                .to_vec(),
            ),
            WaitForDuration(Duration::from_secs(2)),
            Expect(AppMessageNotReceived {
                matches: regex!("FileWatcherEvent.*PathRenamed"),
                timeout: Duration::from_secs(5),
            }),
        ])
    })
}

#[test]
fn path_modified_under_current_working_directory_should_refresh_explorer(
) -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            App(RevealInExplorer(s.main_rs())),
            Expect(Not(Box::new(CurrentComponentContentMatches(regex!(
                "renamed"
            ))))),
            WaitForDuration(Duration::from_secs(1)),
            Shell(
                "mv",
                [
                    s.gitignore().display_absolute(),
                    s.new_path("renamed").display().to_string(),
                ]
                .to_vec(),
            ),
            WaitForAppMessage(regex!("FileWatcherEvent.*PathRenamed")),
            Expect(CurrentComponentContentMatches(regex!("renamed"))),
        ])
    })
}

#[serial]
#[test]
fn saving_a_file_should_not_refreshes_the_buffer_due_to_incoming_file_modified_notification(
) -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(MatchLiteral("mod".to_string())),
            Editor(DeleteWithMovement(Movement::Right)),
            Editor(Save),
            WaitForDuration(Duration::from_secs(2)),
            WaitForAppMessage(regex!("FileWatcherEvent.*ContentModified")),
            Editor(FineUndo),
            Expect(CurrentSelectedTexts(&["mod"])),
        ])
    })
}

#[test]
fn file_reloading_due_to_file_watcher_event_should_recompute_syntax_highlighting(
) -> Result<(), anyhow::Error> {
    let options = RunTestOptions {
        enable_lsp: false,
        enable_syntax_highlighting: true,
        enable_file_watcher: true,
    };
    execute_test_custom(options, |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            App(TerminalDimensionChanged(Dimension {
                height: 20,
                width: 50,
            })),
            // Modify file externally
            WaitForDuration(Duration::from_secs(1)),
            Shell(
                "bash",
                [
                    "-c".to_string(),
                    format!(
                        "echo '// new comment' >> {}",
                        s.main_rs().display_absolute(),
                    ),
                ]
                .to_vec(),
            ),
            WaitForDuration(Duration::from_secs(1)),
            WaitForAppMessage(regex!("FileWatcherEvent.*ContentModified")),
            Expect(CurrentComponentContentMatches(regex!("// new comment"))),
            WaitForAppMessage(regex!("SyntaxHighlightResponse")),
            Expect(RangeStyleKey(
                "// new comment",
                Some(StyleKey::Syntax(
                    IndexedHighlightGroup::from_str("comment").unwrap(),
                )),
            )),
        ])
    })
}

#[test]
fn path_rename_should_refresh_file_marks() -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            App(ToggleFileMark),
            Expect(ExpectKind::MarkedFiles([s.main_rs()].to_vec())),
            App(OpenFile {
                path: s.foo_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            WaitForDuration(Duration::from_secs(2)),
            Shell(
                "mv",
                [
                    s.main_rs().display_absolute(),
                    s.new_path("src/renamed.rs").display().to_string(),
                ]
                .to_vec(),
            ),
            WaitForDuration(Duration::from_secs(2)),
            WaitForAppMessage(regex!("FileWatcherEvent.*PathRenamed")),
            ExpectLater(Box::new(move || {
                MarkedFiles(
                    [s.clone()
                        .temp_dir()
                        .join("src")
                        .unwrap()
                        .join("renamed.rs")
                        .unwrap()]
                    .to_vec(),
                )
            })),
        ])
    })
}

#[test]
fn path_rename_should_update_active_buffer() -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            WaitForDuration(Duration::from_secs(2)),
            Shell(
                "mv",
                [
                    s.main_rs().display_absolute(),
                    s.new_path("src/renamed.rs").display().to_string(),
                ]
                .to_vec(),
            ),
            WaitForDuration(Duration::from_secs(2)),
            WaitForAppMessage(regex!("FileWatcherEvent.*PathRenamed")),
            ExpectLater(Box::new(move || {
                CurrentComponentPath(Some(
                    s.clone()
                        .temp_dir()
                        .join("src")
                        .unwrap()
                        .join("renamed.rs")
                        .unwrap(),
                ))
            })),
        ])
    })
}

/// Some programs (e.g. Visual Studio) save a file by renaming the original file to a
/// temporary backup, then putting the new content at the original path.
#[test]
fn atomic_save_by_other_program_should_reload_buffer_without_changing_its_path(
) -> Result<(), anyhow::Error> {
    execute_file_watcher_test(|s| {
        let main_rs = s.main_rs();
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            WaitForDuration(Duration::from_secs(2)),
            Shell(
                "bash",
                [
                    "-c".to_string(),
                    // The delay ensures that the watcher observes the moment
                    // where the original path does not exist
                    format!(
                        "mv {path} {path}~RF1.TMP && sleep 0.3 && echo 'external changes' > {path}",
                        path = s.main_rs().display_absolute(),
                    ),
                ]
                .to_vec(),
            ),
            WaitForDuration(Duration::from_secs(2)),
            WaitForAppMessage(regex!("FileWatcherEvent.*(ContentModified|PathRenamed)")),
            ExpectLater(Box::new(move || {
                CurrentComponentPath(Some(main_rs.clone()))
            })),
            Expect(CurrentComponentContentMatches(regex!("external changes"))),
        ])
    })
}
