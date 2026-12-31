use crate::app::{Dimension, HistoryNavigationMovement, LocalSearchConfigUpdate, Scope};
use crate::buffer::{BufferOwner, EditHistoryKind};
use crate::char_index_range::CharIndexRange;
use crate::clipboard::Texts;
use crate::components::editor::Reveal;
use crate::components::editor::{
    DispatchEditor::{self, *},
    Movement::*,
    PriorChange,
};
use crate::context::{Context, GlobalMode, LocalSearchConfigMode, Search};
use crate::git::DiffMode;
use crate::grid::IndexedHighlightGroup;
use crate::keymap_override::jump::JumpLandingAction;
use crate::list::grep::RegexConfig;
use crate::lsp::process::LspNotification;
use crate::quickfix_list::{Location, QuickfixListItem};
use crate::rectangle::Rectangle;
use crate::selection::CharIndex;
use crate::selection_mode::GetGapMovement;
use crate::style::Style;
use crate::test_app::*;

use crate::themes::GitGutterStyles;
use crate::ui_tree::ComponentKind;
use crate::{
    components::editor::{Direction, Mode, ViewAlignment},
    grid::StyleKey,
    position::Position,
    selection::SelectionMode,
    themes::Theme,
};

use itertools::Itertools;
use lazy_regex::regex;
use my_proc_macros::{hex, key, keys};
use serial_test::serial;

use SelectionMode::*;

use super::editor::IfCurrentNotFound;
use super::editor::SurroundKind;
use super::prompt::PromptHistoryKey;
use super::render_editor::markup_focused_tab;

#[test]
fn raise_bottom_node() -> anyhow::Result<()> {
    execute_test(|s| {
        let input = "fn main() { x + 1 }";
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(input.to_string())),
            Editor(MatchLiteral("x".to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::SyntaxNodeFine,
            )),
            Expect(CurrentSelectedTexts(&["x"])),
            Editor(Eat(Up)),
            Expect(CurrentComponentContent("fn main() { x }")),
        ])
    })
}

#[test]
fn toggle_visual_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn f(){ let x = S(a); let y = S(b); }".to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Next)),
            Expect(CurrentSelectedTexts(&["fn f("])),
            Editor(SwapExtensionAnchor),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["f("])),
            Editor(Reset),
            Expect(CurrentSelectedTexts(&["f"])),
            Editor(MoveSelection(Next)),
            Expect(CurrentSelectedTexts(&["("])),
        ])
    })
}

#[test]
/// Kill means delete until the next selection
fn delete_should_kill_if_possible_1() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() {}".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("main() {}")),
            Expect(CurrentSelectedTexts(&["main"])),
        ])
    })
}

#[test]
/// No gap between current and next selection
fn delete_should_kill_if_possible_2() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() {}".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Character)),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("n main() {}")),
            Expect(CurrentSelectedTexts(&["n"])),
        ])
    })
}

#[test]
/// No next selection
fn delete_should_kill_if_possible_3() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() {}".to_string())),
            Editor(MatchLiteral("}".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(DeleteWithMovement(Next)),
            Expect(CurrentComponentContent("fn main() {")),
        ])
    })
}

#[test]
/// The selection mode is contiguous
fn delete_should_kill_if_possible_4() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main(a:A,b:B) {}".to_string())),
            Editor(MatchLiteral("a:A".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("fn main(b:B) {}")),
            Expect(CurrentSelectedTexts(&["b:B"])),
        ])
    })
}

#[test]
/// Should delete backward if current selection is the last selection in the current selection mode
fn delete_should_kill_if_possible_5() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main(a:A,b:B) {}".to_string())),
            Editor(MatchLiteral("b:B".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("fn main(a:A) {}")),
            Expect(CurrentSelectedTexts(&["a:A"])),
        ])
    })
}

#[test]
/// If the current selection is the only selection in the selection mode
fn delete_should_not_kill_if_not_possible() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main(a:A) {}".to_string())),
            Editor(MatchLiteral("a:A".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("fn main() {}")),
            Expect(CurrentSelectedTexts(&[")"])),
        ])
    })
}

#[test]
fn toggle_untoggle_mark() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            App(ToggleSelectionMark),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Right)),
            App(ToggleSelectionMark),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["foo", "spam"])),
            Editor(CursorKeepPrimaryOnly),
            Expect(CurrentSelectedTexts(&["spam"])),
            App(ToggleSelectionMark),
            Editor(MoveSelection(Current(IfCurrentNotFound::LookForward))),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["foo"])),
        ])
    })
}

#[test]
fn test_delete_word_short_backward_from_end_of_file() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn snake_case(camelCase: String) {}".to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            // Go to the end of the file
            Editor(EnterInsertMode(Direction::End)),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent(
                "fn snake_case(camelCase: String) {",
            )),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent("fn snake_case(camelCase: String)")),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent("fn snake_case(camelCase: String")),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent("fn snake_case(camelCase:")),
        ])
    })
}

#[test]
fn test_delete_word_long() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("a_b . c".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            // Go to the end of the file
            Editor(EnterInsertMode(Direction::End)),
            Editor(DeleteWordBackward { short: false }),
            Expect(CurrentComponentContent("a_b .")),
            Editor(DeleteWordBackward { short: false }),
            Expect(CurrentComponentContent("a_b")),
            Editor(DeleteWordBackward { short: false }),
            Expect(CurrentComponentContent("")),
        ])
    })
}

#[test]
fn test_delete_word_backward_stops_at_indentation_instead_of_merging_lines() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn foo() {\n    bar\n}".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            // Move to the "    bar" line
            Editor(MoveSelection(Down)),
            Editor(EnterInsertMode(Direction::End)),
            Editor(DeleteWordBackward { short: false }),
            Expect(CurrentComponentContent("fn foo() {\n    \n}")),
        ])
    })
}

#[test]
fn test_delete_extended_selection_forward() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("who lives in a pineapple".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Right)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["lives in"])),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("who a pineapple")),
            Expect(CurrentSelectedTexts(&["a"])),
        ])
    })
}

#[test]
fn test_delete_extended_selection_backward() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("who lives in a pineapple".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Right)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["lives in"])),
            Editor(DeleteWithMovement(Left)),
            Expect(CurrentComponentContent("who a pineapple")),
            Expect(CurrentSelectedTexts(&["who"])),
        ])
    })
}

#[test]
fn extend_jump() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("apple banana cake durian egg".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["banana"])),
            Editor(EnableSelectionExtension),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            Editor(ShowJumps {
                use_current_selection_mode: true,
                prior_change: None,
                landing_action: JumpLandingAction::MoveSelection,
            }),
            App(HandleKeyEvents(keys!("d").to_vec())),
            Expect(CurrentSelectedTexts(&["banana cake durian"])),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["banana cake durian egg"])),
        ])
    })
}

#[test]
fn test_delete_extended_selection_is_last_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("who lives in".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Right)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["lives in"])),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("who")),
            Expect(CurrentSelectedTexts(&["who"])),
        ])
    })
}

#[test]
fn test_delete_extended_selection_is_first_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("who lives in".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["who lives"])),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("in")),
            Expect(CurrentSelectedTexts(&["in"])),
        ])
    })
}

#[test]
fn test_delete_extended_selection_whole_file() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("who lives\nin a\npineapple".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(MoveSelection(Right)),
            Editor(SelectAll),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("")),
            Expect(CurrentSelectedTexts(&[""])),
        ])
    })
}

#[test]
fn test_delete_word_short_backward_from_middle_of_file() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn snake_case(camelCase: String) {}".to_string(),
            )),
            Editor(MatchLiteral("camelCase".to_string())),
            Expect(CurrentSelectedTexts(&["camelCase"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnterInsertMode(Direction::End)),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent("fn snake_case(camel: String) {}")),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent("fn snake_case(: String) {}")),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent("fn snake_case: String) {}")),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent("fn snake_: String) {}")),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent("fn snake: String) {}")),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent("fn: String) {}")),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent(": String) {}")),
            Editor(DeleteWordBackward { short: true }),
            Expect(CurrentComponentContent(": String) {}")),
        ])
    })
}

#[test]
fn test_delete_subword_forward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello_world".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(DeleteWord {
                short: true,
                direction: Direction::End,
            }),
            Expect(CurrentComponentContent("_world")),
            Editor(DeleteWord {
                short: true,
                direction: Direction::End,
            }),
            Expect(CurrentComponentContent("world")),
            Editor(DeleteWord {
                short: true,
                direction: Direction::End,
            }),
            Expect(CurrentComponentContent("")),
        ])
    })
}

#[test]
fn test_delete_subword_forward_from_middle_of_file() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello_world yes".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["world"])),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(DeleteWord {
                short: true,
                direction: Direction::End,
            }),
            Expect(CurrentComponentContent("hello_yes")),
            Editor(DeleteWord {
                short: true,
                direction: Direction::End,
            }),
            Expect(CurrentComponentContent("hello_")),
        ])
    })
}

#[test]
fn move_word_forward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello_world".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(MoveWord {
                short: true,
                direction: Direction::End,
            }),
            Expect(EditorCursorPosition(Position::new(0, 5))),
            Editor(MoveWord {
                short: true,
                direction: Direction::End,
            }),
            Expect(EditorCursorPosition(Position::new(0, 6))),
            Editor(MoveWord {
                short: true,
                direction: Direction::End,
            }),
            Expect(EditorCursorPosition(Position::new(0, 11))),
            // The content itself should remain untouched, only the cursor moves
            Expect(CurrentComponentContent("hello_world")),
        ])
    })
}

#[test]
fn move_word_backward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello_world".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnterInsertMode(Direction::End)),
            Editor(MoveWord {
                short: true,
                direction: Direction::Start,
            }),
            Expect(EditorCursorPosition(Position::new(0, 6))),
            Editor(MoveWord {
                short: true,
                direction: Direction::Start,
            }),
            Expect(EditorCursorPosition(Position::new(0, 5))),
            Editor(MoveWord {
                short: true,
                direction: Direction::Start,
            }),
            Expect(EditorCursorPosition(Position::new(0, 0))),
            // The content itself should remain untouched, only the cursor moves
            Expect(CurrentComponentContent("hello_world")),
        ])
    })
}

#[test]
fn ctrl_left_right_backspace_delete_in_insert_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello_world".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnterInsertMode(Direction::Start)),
            // ctrl+left/right should move by word without editing the content
            App(HandleKeyEvent(key!("ctrl+right"))),
            Expect(EditorCursorPosition(Position::new(0, 5))),
            Expect(CurrentComponentContent("hello_world")),
            App(HandleKeyEvent(key!("ctrl+left"))),
            Expect(EditorCursorPosition(Position::new(0, 0))),
            Expect(CurrentComponentContent("hello_world")),
            // ctrl+delete deletes the word forward
            App(HandleKeyEvent(key!("ctrl+delete"))),
            Expect(CurrentComponentContent("_world")),
            // ctrl+backspace deletes the word backward
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvent(key!("ctrl+backspace"))),
            Expect(CurrentComponentContent("_")),
        ])
    })
}

#[test]
fn alt_left_right_in_insert_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello_world".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnterInsertMode(Direction::Start)),
            // alt+left/right should move by word, same as ctrl+left/right
            App(HandleKeyEvent(key!("alt+right"))),
            Expect(EditorCursorPosition(Position::new(0, 5))),
            Expect(CurrentComponentContent("hello_world")),
            App(HandleKeyEvent(key!("alt+left"))),
            Expect(EditorCursorPosition(Position::new(0, 0))),
            Expect(CurrentComponentContent("hello_world")),
        ])
    })
}

#[test]
fn move_word_backward_stops_at_word_start_across_whitespace() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("if (condition) {\n  auto foo\n}".to_string())),
            Editor(MatchLiteral("foo".to_string())),
            Editor(EnterInsertMode(Direction::End)),
            // First press should stop at the start of "foo", not skip past
            // it to the end of "auto".
            Editor(MoveWord {
                short: false,
                direction: Direction::Start,
            }),
            Expect(EditorCursorPosition(Position::new(1, 7))),
            // Second press should stop at the start of "auto".
            Editor(MoveWord {
                short: false,
                direction: Direction::Start,
            }),
            Expect(EditorCursorPosition(Position::new(1, 2))),
        ])
    })
}

#[test]
fn test_pipe_to_shell_1() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("snake_case".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(PipeToShell {
                command: "tr '_' ' '".to_string(),
            }),
            Expect(CurrentComponentContent("snake case")),
            Expect(CurrentSelectedTexts(&["snake case"])),
        ])
    })
}

#[test]
fn kill_line_to_end() -> anyhow::Result<()> {
    let input = "lala\nfoo bar spam\nyoyo";
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(input.to_string())),
            // Killing to the end of line WITH trailing newline character
            Editor(MatchLiteral("bar".to_string())),
            Editor(KillLine(Direction::End)),
            Editor(Insert("sparta".to_string())),
            Expect(CurrentComponentContent("lala\nfoo sparta\nyoyo")),
            Expect(CurrentMode(Mode::Insert)),
            Expect(CurrentSelectedTexts(&[""])),
            // Remove newline character if the character after cursor is a newline character
            Editor(KillLine(Direction::End)),
            Expect(CurrentComponentContent("lala\nfoo spartayoyo")),
            // Killing to the end of line WITHOUT trailing newline character
            Editor(KillLine(Direction::End)),
            Expect(CurrentComponentContent("lala\nfoo sparta")),
        ])
    })
}

#[test]
fn kill_line_to_start() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("lala\nfoo bar spam\nyoyo".to_string())),
            // Killing to the start of line WITH leading newline character
            Editor(MatchLiteral("bar".to_string())),
            Editor(KillLine(Direction::Start)),
            Editor(Insert("sparta".to_string())),
            Expect(CurrentComponentContent("lala\nspartabar spam\nyoyo")),
            Expect(CurrentMode(Mode::Insert)),
            Editor(KillLine(Direction::Start)),
            Expect(CurrentComponentContent("lala\nbar spam\nyoyo")),
            // Remove newline character if the character before cursor is a newline character
            Editor(KillLine(Direction::Start)),
            Expect(CurrentComponentContent("lalabar spam\nyoyo")),
            Expect(EditorCursorPosition(Position { line: 0, column: 4 })),
            // Killing to the start of line WITHOUT leading newline character
            Editor(KillLine(Direction::Start)),
            Expect(CurrentComponentContent("bar spam\nyoyo")),
        ])
    })
}

#[test]
fn multi_swap_sibling() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn f(x:a,y:b){} fn g(x:a,y:b){}".to_string())),
            Editor(MatchLiteral("fn f(x:a,y:b){}".to_string())),
            Expect(CurrentSelectedTexts(&["fn f(x:a,y:b){}"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&[
                "fn f(x:a,y:b){}",
                "fn g(x:a,y:b){}",
            ])),
            Editor(MoveSelection(Down)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&["x:a", "x:a"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Right)),
            Expect(CurrentComponentContent("fn f(y:b,x:a){} fn g(y:b,x:a){}")),
            Expect(CurrentSelectedTexts(&["x:a", "x:a"])),
            Editor(MoveSelection(Left)),
            Expect(CurrentComponentContent("fn f(x:a,y:b){} fn g(x:a,y:b){}")),
        ])
    })
}

#[test]
fn multicursor_swap_with_different_movements() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "&[(\"j\", Movement::Left), (\"l\", Movement::Right)]".to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&[
                "&[(\"j\", Movement::Left), (\"l\", Movement::Right)]",
            ])),
            Editor(MoveSelection(Down)),
            Editor(MoveSelection(Down)),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&[
                "(\"j\", Movement::Left)",
                "(\"l\", Movement::Right)",
            ])),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&["\"j\"", "\"l\""])),
            Editor(SwapExtensionAnchor),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Right)),
            Expect(CurrentComponentContent(
                "&[(Movement::Left, \"j\"), (Movement::Right, \"l\")]",
            )),
        ])
    })
}

#[test]
fn update_mark_position() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spim".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Right)),
            App(ToggleSelectionMark),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            Expect(CurrentSelectedTexts(&["spim"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Left)),
            Editor(MoveSelection(Left)),
            // Kill "foo"
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("bar spim")),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            // Expect mark position is updated, and still selects "spim"
            Expect(CurrentSelectedTexts(&["spim"])),
            // Remove "spim"
            Editor(Change),
            Expect(CurrentComponentContent("bar ")),
            Editor(EnterNormalMode),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Expect(CurrentSelectedTexts(&["bar"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            // Expect the "spim" mark is removed
            // By the fact that "bar" is still selected
            Expect(CurrentSelectedTexts(&["bar"])),
        ])
    })
}

#[test]
fn move_to_line_start_end() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello\nnext line".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(MoveToLineEnd),
            Editor(Insert(" world".to_string())),
            Expect(CurrentComponentContent("hello world\nnext line")),
            Editor(MoveToLineStart),
            Editor(Insert("hey ".to_string())),
            Expect(CurrentComponentContent("hey hello world\nnext line")),
        ])
    })
}

#[test]
fn swap_sibling() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main(x: usize, y: Vec<A>) {}".to_string())),
            // Select first statement
            Editor(MatchLiteral("x: usize".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Right)),
            Expect(CurrentComponentContent("fn main(y: Vec<A>, x: usize) {}")),
            Editor(MoveSelection(Left)),
            Expect(CurrentComponentContent("fn main(x: usize, y: Vec<A>) {}")),
        ])
    })
}

#[test]
fn swap_sibling_2() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("use a;\nuse b;\nuse c;".to_string())),
            // Select first statement
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["use a;"])),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Right)),
            Expect(CurrentComponentContent("use b;\nuse a;\nuse c;")),
            Editor(MoveSelection(Right)),
            Expect(CurrentComponentContent("use b;\nuse c;\nuse a;")),
        ])
    })
}

#[test]
fn select_character() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() { let x = 1; }".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Character)),
            Expect(CurrentSelectedTexts(&["f"])),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["n"])),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["f"])),
        ])
    })
}

#[test]
fn raise() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() { let x = a.b(c()); }".to_string())),
            Editor(MatchLiteral("c()".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(Eat(Expand)),
            Expect(CurrentComponentContent("fn main() { let x = c(); }")),
            Editor(Eat(Expand)),
            Expect(CurrentComponentContent("fn main() { c() }")),
        ])
    })
}

#[test]
/// After raise the node kind should be the same
/// Raising `(a).into()` in `Some((a).into())`
/// should result in `(a).into()`
/// not `Some(a).into()`
fn raise_preserve_current_node_structure() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() { Some((a).b()) }".to_string())),
            Editor(MatchLiteral("(a).b()".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(Eat(Expand)),
            Expect(CurrentComponentContent("fn main() { (a).b() }")),
        ])
    })
}

#[test]
fn multi_raise() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn f(){ let x = S(a); let y = S(b); }".to_string(),
            )),
            Editor(MatchLiteral("let x = S(a);".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(CursorAddToAllSelections),
            Editor(MoveSelection(Down)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Down)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Down)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["a", "b"])),
            Editor(Eat(Expand)),
            Expect(CurrentComponentContent("fn f(){ let x = a; let y = b; }")),
            Editor(FineUndo),
            Expect(CurrentComponentContent(
                "fn f(){ let x = S(a); let y = S(b); }",
            )),
            Expect(CurrentSelectedTexts(&["a", "b"])),
            Editor(FineRedo),
            Expect(CurrentComponentContent("fn f(){ let x = a; let y = b; }")),
            Expect(CurrentSelectedTexts(&["a", "b"])),
        ])
    })
}

#[test]
fn open_before_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn x(a:A, b:B){}".trim().to_string())),
            Editor(MatchLiteral("a:A".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(Open(GetGapMovement::Left)),
            Expect(CurrentMode(Mode::Insert)),
            Editor(Insert("c:C".to_string())),
            Expect(CurrentComponentContent("fn x(c:C, a:A, b:B){}".trim())),
            Editor(EnterNormalMode),
            Editor(MatchLiteral("b:B".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(Open(GetGapMovement::Left)),
            Editor(Insert("d:D".to_string())),
            Expect(CurrentComponentContent("fn x(c:C, a:A, d:D, b:B){}".trim())),
        ])
    })
}

#[test]
fn open_after_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn x(a:A, b:B){}".trim().to_string())),
            Editor(MatchLiteral("a:A".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(Open(GetGapMovement::Right)),
            Expect(CurrentMode(Mode::Insert)),
            Editor(Insert("c:C".to_string())),
            Expect(CurrentComponentContent("fn x(a:A, c:C, b:B){}".trim())),
            Editor(EnterNormalMode),
            Editor(MatchLiteral("b:B".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["b:B"])),
            Editor(Open(GetGapMovement::Right)),
            Editor(Insert("d:D".to_string())),
            Expect(CurrentComponentContent("fn x(a:A, c:C, b:B, d:D){}".trim())),
        ])
    })
}

#[test]
fn open_after_use_max_gap() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
  // hello
}
"
                .trim()
                .to_string(),
            )),
            Editor(MatchLiteral("hello".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Expect(CurrentSelectedTexts(&["// hello"])),
            Editor(Open(GetGapMovement::Right)),
            Editor(Insert("// world".to_string())),
            Expect(CurrentComponentContent(
                "
fn main() {
  // hello
  // world
}
"
                .trim(),
            )),
        ])
    })
}

#[test]
fn test_copy_current_file_path() -> anyhow::Result<()> {
    execute_test(|s| {
        // Multiline source code
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Expect(Not(Box::new(CurrentComponentContentMatches(regex!(
                "main.rs"
            ))))),
            Editor(CopyAbsolutePath),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContentMatches(regex!("main.rs"))),
        ])
    })
}

#[test]
fn swap_line() -> anyhow::Result<()> {
    execute_test(|s| {
        // Multiline source code
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
    let x = 1;
    let y = 2;
}"
                .trim()
                .to_string()
                .clone(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Expect(CurrentComponentContent(
                "
fn main() {
    let x = 1;
    let y = 2;
}"
                .trim(),
            )),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Right)),
            Expect(CurrentComponentContent(
                "
let x = 1;
    fn main() {
    let y = 2;
}"
                .trim(),
            )),
            Editor(MoveSelection(Left)),
            Expect(CurrentComponentContent(
                "
fn main() {
    let x = 1;
    let y = 2;
}"
                .trim(),
            )),
        ])
    })
}

#[test]
fn swap_character() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() { let x = 1; }".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Character)),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Right)),
            Expect(CurrentComponentContent("nf main() { let x = 1; }")),
            Editor(MoveSelection(Right)),
            Expect(CurrentComponentContent("n fmain() { let x = 1; }")),
            Editor(MoveSelection(Left)),
            Expect(CurrentComponentContent("nf main() { let x = 1; }")),
            Editor(MoveSelection(Left)),
            Expect(CurrentComponentContent("fn main() { let x = 1; }")),
        ])
    })
}

#[test]
fn multi_insert() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("struct A(usize, char)".to_string())),
            Editor(MatchLiteral("usize".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["usize", "char"])),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(Insert("pub ".to_string())),
            Expect(CurrentComponentContent("struct A(pub usize, pub char)")),
            Editor(Backspace),
            Expect(CurrentComponentContent("struct A(pubusize, pubchar)")),
            Expect(CurrentSelectedTexts(&["", ""])),
        ])
    })
}

#[test]
fn delete_character_forward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("struct A(usize, char)".to_string())),
            Editor(MatchLiteral("usize".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["usize", "char"])),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(Delete),
            Expect(CurrentComponentContent("struct A(size, har)")),
            Expect(CurrentSelectedTexts(&["", ""])),
        ])
    })
}

#[serial]
#[test]
fn paste_in_insert_mode_1() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            App(SetClipboardContent {
                copied_texts: Texts::one("haha".to_string()),
            }),
            Editor(MatchLiteral("bar".to_string())),
            Editor(EnterInsertMode(Direction::End)),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContent("foo barhaha spam")),
            Editor(Insert("Hello".to_string())),
            Expect(CurrentComponentContent("foo barhahaHello spam")),
        ])
    })
}

#[serial]
#[test]
fn paste_in_insert_mode_2() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main(a:A,b:B){}".to_string())),
            Editor(MatchLiteral("a:A".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(Copy),
            Editor(EnterInsertMode(Direction::End)),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContent("fn main(a:Aa:A,b:B){}")),
            Editor(Insert("Hello".to_string())),
            Expect(CurrentComponentContent("fn main(a:Aa:AHello,b:B){}")),
        ])
    })
}

#[serial]
#[test]
fn paste_after() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            App(SetClipboardContent {
                copied_texts: Texts::one("haha".to_string()),
            }),
            Editor(MatchLiteral("bar".to_string())),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContent("foo barhaha spam")),
            Expect(CurrentSelectedTexts(&["haha"])),
        ])
    })
}

#[serial]
#[test]
fn paste_after_line() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
    foo();
    bar();
}"
                .trim()
                .to_string(),
            )),
            Editor(MatchLiteral("bar();".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(Copy),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContent(
                "fn main() {
    foo();
    bar();
    bar();
}",
            )),
        ])
    })
}

#[serial]
#[test]
fn smart_paste_forward() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main(a:A, b:B) {}".to_string())),
            App(SetClipboardContent {
                copied_texts: Texts::one("c:C".to_string()),
            }),
            Editor(MatchLiteral("a:A".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["a:A"])),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContent("fn main(a:A, c:C, b:B) {}")),
            Expect(CurrentSelectedTexts(&["c:C"])),
        ])
    })
}

#[serial]
#[test]
fn paste_no_gap() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo\nbar".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(Copy),
            Editor(PasteWithMovement(GetGapMovement::AfterWithoutGap)),
            Expect(CurrentComponentContent("foofoo\nbar")),
        ])
    })
}

#[serial]
#[test]
fn smart_paste_backward() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main(a:A, b:B) {}".to_string())),
            App(SetClipboardContent {
                copied_texts: Texts::one("c:C".to_string()),
            }),
            Editor(MatchLiteral("a:A".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["a:A"])),
            Editor(PasteWithMovement(GetGapMovement::Left)),
            Expect(CurrentComponentContent("fn main(c:C, a:A, b:B) {}")),
            Expect(CurrentSelectedTexts(&["c:C"])),
        ])
    })
}

#[serial]
#[test]
fn paste_before() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            App(SetClipboardContent {
                copied_texts: Texts::one("haha".to_string()),
            }),
            Editor(MatchLiteral("bar".to_string())),
            Editor(PasteWithMovement(GetGapMovement::Left)),
            Expect(CurrentComponentContent("foo hahabar spam")),
            Expect(CurrentSelectedTexts(&["haha"])),
        ])
    })
}

#[serial]
#[test]
fn replace_from_clipboard() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn f(){ let x = S(a); let y = S(b); }".to_string(),
            )),
            App(SetClipboardContent {
                copied_texts: Texts::one("let z = S(c);".to_string()),
            }),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Word,
            )),
            Editor(ReplaceWithCopiedText { cut: false }),
            Expect(CurrentComponentContent(
                "let z = S(c); f(){ let x = S(a); let y = S(b); }",
            )),
        ])
    })
}

#[test]
fn enter_newline() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(Insert("hello".to_string())),
            App(HandleKeyEvent(key!("enter"))),
            Editor(Insert("world".to_string())),
            Expect(CurrentComponentContent("hello\nworld")),
            App(HandleKeyEvent(key!("left"))),
            App(HandleKeyEvent(key!("enter"))),
            Expect(CurrentComponentContent("hello\nworl\nd")),
        ])
    })
}

#[test]
fn enter_newline_auto_indent_python() -> anyhow::Result<()> {
    // POC for issue #525: pressing Enter right after a Python line that
    // opens a new block (ends with `:`) should indent one level deeper,
    // instead of only copying the current line's own indentation.
    execute_test(|s| {
        let path = s.temp_dir().join("test.py").unwrap();
        std::fs::write(path.to_path_buf(), "").unwrap();
        Box::new([
            App(OpenFile {
                path,
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("def foo():\n    if x:".to_string())),
            Editor(MoveToLastChar),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvent(key!("enter"))),
            Expect(CurrentComponentContent("def foo():\n    if x:\n        ")),
        ])
    })
}

#[test]
fn enter_newline_auto_indent_python_typed_within_insert_session() -> anyhow::Result<()> {
    // Regression test: unlike `enter_newline_auto_indent_python` above, this types the
    // whole compound statement via insert-mode keystrokes -- without ever leaving insert
    // mode before pressing Enter -- matching how a user actually types it. The tree is
    // not eagerly reparsed on every insert-mode edit, so `enter_newline` must force a
    // reparse itself before computing the indent, rather than relying on a tree that is
    // only refreshed on leaving insert mode.
    execute_test(|s| {
        let path = s.temp_dir().join("test_typed.py").unwrap();
        std::fs::write(path.to_path_buf(), "").unwrap();
        Box::new([
            App(OpenFile {
                path,
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(Insert("def foo():\n    if x:".to_string())),
            App(HandleKeyEvent(key!("enter"))),
            Expect(CurrentComponentContent("def foo():\n    if x:\n        ")),
        ])
    })
}

#[test]
fn enter_newline_auto_indent_python_outdents_closing_bracket() -> anyhow::Result<()> {
    // POC follow-up: pressing Enter right after `(`, with the matching `)` immediately
    // following the cursor, should push `)` onto its own line *without* indenting it --
    // `indents.scm`'s `@outdent` on `)`/`]`/`}` is what tells `compute_indent_for_new_line`
    // to drop the level the (still-open) `argument_list` would otherwise add.
    execute_test(|s| {
        let path = s.temp_dir().join("test_outdent.py").unwrap();
        std::fs::write(path.to_path_buf(), "").unwrap();
        Box::new([
            App(OpenFile {
                path,
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo()".to_string())),
            Editor(MoveToLastChar),
            Editor(MoveCharacterBack), // cursor now between `(` and `)`
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvent(key!("enter"))),
            Expect(CurrentComponentContent("foo(\n)")),
        ])
    })
}

#[test]
fn typing_elif_outdents_it_to_match_its_if() -> anyhow::Result<()> {
    // POC follow-up: pressing Enter after `pass` auto-indents the new line to 4 spaces
    // (matching `pass`, the normal continuation level) -- and Python's grammar can only
    // recognize `elif` as an `elif_clause` once it is dedented back to `if`'s own column, so
    // typing it out at that (currently wrong) 4-space column must correct the line in place,
    // one keystroke at a time via `insert_char`, not just when Enter is pressed.
    execute_test(|s| {
        let path = s.temp_dir().join("test_elif.py").unwrap();
        std::fs::write(path.to_path_buf(), "").unwrap();
        Box::new([
            App(OpenFile {
                path,
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("if x:\n    pass".to_string())),
            Editor(MoveToLastChar),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvent(key!("enter"))),
            Expect(CurrentComponentContent("if x:\n    pass\n    ")),
            App(HandleKeyEvent(key!("e"))),
            App(HandleKeyEvent(key!("l"))),
            App(HandleKeyEvent(key!("i"))),
            App(HandleKeyEvent(key!("f"))),
            Expect(CurrentComponentContent("if x:\n    pass\nelif")),
        ])
    })
}

#[test]
fn insert_mode_start() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() {}".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(Insert("hello".to_string())),
            Expect(CurrentComponentContent("hellofn main() {}")),
        ])
    })
}

#[test]
fn insert_mode_end() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() {}".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(EnterInsertMode(Direction::End)),
            Editor(Insert("hello".to_string())),
            Expect(CurrentComponentContent("fnhello main() {}")),
        ])
    })
}

#[test]
fn insert_mode_down_moves_to_next_line_same_column() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("abc\ndefgh\nij".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            Expect(EditorCursorPosition(Position::new(0, 2))),
            App(HandleKeyEvent(key!("down"))),
            Expect(CurrentMode(Mode::Insert)),
            Expect(EditorCursorPosition(Position::new(1, 2))),
            Expect(CurrentComponentContent("abc\ndefgh\nij")),
        ])
    })
}

#[test]
fn insert_mode_up_moves_to_previous_line_same_column() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("abc\ndefgh\nij".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvent(key!("down"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            Expect(EditorCursorPosition(Position::new(1, 2))),
            App(HandleKeyEvent(key!("up"))),
            Expect(CurrentMode(Mode::Insert)),
            Expect(EditorCursorPosition(Position::new(0, 2))),
            Expect(CurrentComponentContent("abc\ndefgh\nij")),
        ])
    })
}

#[test]
fn insert_mode_down_clamps_column_when_next_line_shorter() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("abcdefgh\nxy\nzzzzzzzz".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            Expect(EditorCursorPosition(Position::new(0, 6))),
            App(HandleKeyEvent(key!("down"))),
            // Line "xy" only has 2 columns, so the cursor should clamp to its end
            Expect(EditorCursorPosition(Position::new(1, 2))),
        ])
    })
}

#[test]
fn insert_mode_up_clamps_column_when_previous_line_shorter() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("xy\nabcdefgh".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvent(key!("down"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            Expect(EditorCursorPosition(Position::new(1, 6))),
            App(HandleKeyEvent(key!("up"))),
            // Line "xy" only has 2 columns, so the cursor should clamp to its end
            Expect(EditorCursorPosition(Position::new(0, 2))),
        ])
    })
}

#[test]
fn insert_mode_up_on_first_line_does_nothing() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("abc\ndef".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvent(key!("right"))),
            Expect(EditorCursorPosition(Position::new(0, 1))),
            App(HandleKeyEvent(key!("up"))),
            Expect(EditorCursorPosition(Position::new(0, 1))),
            Expect(CurrentComponentContent("abc\ndef")),
        ])
    })
}

#[test]
fn insert_mode_down_on_last_line_does_nothing() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("abc\ndef".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvent(key!("down"))),
            App(HandleKeyEvent(key!("right"))),
            Expect(EditorCursorPosition(Position::new(1, 1))),
            App(HandleKeyEvent(key!("down"))),
            Expect(EditorCursorPosition(Position::new(1, 1))),
            Expect(CurrentComponentContent("abc\ndef")),
        ])
    })
}

#[test]
fn insert_mode_down_remembers_sticky_column_across_short_line() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("abcdefgh\nxy\nzzzzzzzzzz".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("right"))),
            Expect(EditorCursorPosition(Position::new(0, 6))),
            App(HandleKeyEvent(key!("down"))),
            // Clamped to the short line's end
            Expect(EditorCursorPosition(Position::new(1, 2))),
            App(HandleKeyEvent(key!("down"))),
            // The original desired column (6) should be remembered and
            // restored once a long-enough line is reached again
            Expect(EditorCursorPosition(Position::new(2, 6))),
        ])
    })
}

#[test]
fn insert_mode_typing_after_moving_inserts_at_new_position() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("abc\ndef".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvent(key!("right"))),
            App(HandleKeyEvent(key!("down"))),
            Expect(EditorCursorPosition(Position::new(1, 1))),
            Editor(Insert("X".to_string())),
            Expect(CurrentComponentContent("abc\ndXef")),
        ])
    })
}

#[test]
fn delete_extended_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() {}".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["fn main"])),
            Editor(DeleteWithMovement(Next)),
            Expect(CurrentSelectedTexts(&["("])),
        ])
    })
}

#[test]
fn delete_extended_selection_2() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
    foo
       .bar(
           spam
       );
}
"
                .to_string(),
            )),
            Editor(MatchLiteral("spam".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(MoveSelection(Up)),
            Editor(EnableSelectionExtension),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Expect(CurrentSelectedTexts(&[".bar(\n           spam\n       )"])),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentSelectedTexts(&[""])),
            Expect(CurrentComponentContent(
                "
fn main() {
    foo
       ;
}
",
            )),
        ])
    })
}

#[test]
fn multicursor_add_all() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "mod m { fn a(j:J){} fn b(k:K,l:L){} fn c(m:M,n:N,o:O){} }".to_string(),
            )),
            Editor(MatchLiteral("fn a".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["fn a(j:J){}"])),
            Editor(CursorAddToAllSelections),
            Editor(MoveSelection(Down)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&["j:J", "k:K", "m:M"])),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&[
                "j:J", "k:K", "l:L", "m:M", "n:N", "o:O",
            ])),
        ])
    })
}

#[test]
fn enter_normal_mode_should_highlight_one_character() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn\nmain()\n{ x.y(); x.y(); x.y(); }".to_string(),
            )),
            Editor(MatchLiteral("x.y()".to_string())),
            Editor(EnterInsertMode(Direction::End)),
            Editor(EnterNormalMode),
            Expect(CurrentSelectedTexts(&[")"])),
        ])
    })
}

#[test]
fn change_extended_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello world yo".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["hello world"])),
            Editor(Change),
            Editor(Insert("wow".to_string())),
            Expect(CurrentSelectedTexts(&[""])),
            Expect(CurrentComponentContent("wow yo")),
        ])
    })
}

#[test]
fn scroll_page() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("1\n2 hey\n3".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 3,
            })),
            Editor(ScrollPageDown),
            Expect(CurrentLine("2 hey")),
            Editor(ScrollPageDown),
            Editor(MatchLiteral("hey".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Expect(CurrentSelectedTexts(&["hey"])),
            Editor(ScrollPageDown),
            Expect(CurrentLine("3")),
            Expect(CurrentSelectedTexts(&["3"])),
            Editor(ScrollPageDown),
            Expect(CurrentLine("3")),
            Expect(CurrentSelectedTexts(&["3"])),
            Editor(ScrollPageUp),
            Expect(CurrentLine("2 hey")),
            Expect(CurrentSelectedTexts(&["2"])),
            Editor(ScrollPageUp),
            Expect(CurrentLine("1")),
            Expect(CurrentSelectedTexts(&["1"])),
            Editor(ScrollPageUp),
            Expect(CurrentLine("1")),
            Expect(CurrentSelectedTexts(&["1"])),
            Expect(CurrentSelectionMode(Word)),
        ])
    })
}

#[test]
fn scroll_offset() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("alpha\nbeta\ngamma\nlok".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 3,
            })),
            Editor(MatchLiteral("gamma".to_string())),
            Editor(SetScrollOffset(2)),
            Expect(EditorGrid("[:] 🦀  main.rs\n3│█amma\n4│lok")),
        ])
    })
}

#[test]
fn jump() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "Who lives on sea shore?\n yonky donkey".to_string(),
            )),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            // In jump mode, the first stage labels each selection using their starting character,
            // On subsequent stages, the labels are random alphabets
            Expect(JumpChars(&[])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(ShowJumps {
                use_current_selection_mode: false,
                prior_change: None,
                landing_action: JumpLandingAction::MoveSelection,
            }),
            // Expect the jump to be the first character of each subword
            // Note 'y' and 'd' are excluded because they are out of view,
            // since the viewbox has only height of 1
            Expect(JumpChars(&['w', 'l', 'o', 's', 's', '?'])),
            App(HandleKeyEvent(key!("s"))),
            Expect(JumpChars(&['d', 'k'])),
            App(HandleKeyEvent(key!("d"))),
            Expect(JumpChars(&[])),
            Expect(CurrentSelectedTexts(&["sea"])),
        ])
    })
}

#[test]
fn jump_to_hidden_parent_lines() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
  alpha()
  beta()
}
"
                .trim()
                .to_string(),
            )),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 14,
                height: 4,
            })),
            Editor(MatchLiteral("beta".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 21,
                height: 4,
            })),
            Editor(SwitchViewAlignment),
            // The "long" of "too long" is not shown, because it exceeded the view width
            Expect(EditorGrid(
                "
 [:] 🦀  main.rs
1│fn main() {
3│  █eta()
4│}
"
                .trim(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Expect(CurrentSelectedTexts(&["beta()"])),
            Editor(ShowJumps {
                use_current_selection_mode: true,
                prior_change: None,
                landing_action: JumpLandingAction::MoveSelection,
            }),
            Expect(JumpChars(&['b', 'f', '}'])),
            App(HandleKeyEvent(key!("f"))),
            Expect(CurrentSelectedTexts(&["fn main() {"])),
        ])
    })
}

#[test]
fn extend_and_jump() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "Who lives on sea shore?\n yonky donkey".to_string(),
            )),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["lives"])),
            Editor(EnableSelectionExtension),
            Editor(ShowJumps {
                use_current_selection_mode: false,
                prior_change: None,
                landing_action: JumpLandingAction::MoveSelection,
            }),
            // Expect the jump to be the first character of each word
            // Note 'y' and 'd' are excluded because they are out of view,
            // since the viewbox has only height of 1
            Expect(JumpChars(&['w', 'l', 'o', 's', 's', '?'])),
            App(HandleKeyEvent(key!("s"))),
            App(HandleKeyEvent(key!("k"))),
            Expect(CurrentSelectedTexts(&["lives on sea shore"])),
        ])
    })
}

#[test]
fn jump_all_selection_start_with_same_char() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("who who who who".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(ShowJumps {
                use_current_selection_mode: false,
                prior_change: None,
                landing_action: JumpLandingAction::MoveSelection,
            }),
            // Expect the jump to NOT be the first character of each word
            // Since, the first character of each selection are the same, which is 'w'
            Expect(JumpChars(&['d', 'k', 's', 'l'])),
        ])
    })
}

#[test]
fn jump_inside_delete_momentary_layer() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("apple banana cake durian egg".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            // Holding "r" activates the Delete momentary layer, "m" (within that layer)
            // triggers Jump, and "d" lands on "durian" (its subword starts with a unique
            // character), deleting from the current selection up to the jump target.
            App(HandleKeyEvents(keys!("r m d release-r").to_vec())),
            Expect(CurrentComponentContent("durian egg")),
            Expect(CurrentSelectedTexts(&["durian"])),
            // The Jump override (and the outer Delete momentary layer) should both be
            // dismissed, so the editor is back to plain Normal mode.
            Expect(JumpChars(&[])),
        ])
    })
}

#[test]
fn jump_inside_delete_momentary_layer_release_before_target() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("apple banana cake durian egg".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            // Same as `jump_inside_delete_momentary_layer`, except "r" is released right
            // after "m" is pressed, before the jump target key "d" is typed. Pressing "m"
            // already swaps the Delete momentary layer override for the Jump override, so
            // the later release of "r" is a no-op and the result should be identical.
            App(HandleKeyEvents(keys!("r m release-r d").to_vec())),
            Expect(CurrentComponentContent("durian egg")),
            Expect(CurrentSelectedTexts(&["durian"])),
            Expect(JumpChars(&[])),
        ])
    })
}

#[test]
fn jump_swap_returns_to_normal_mode_after_landing() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("apple banana cake durian egg".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            // "t" activates the Swap momentary layer, "m" triggers Jump Swap, and "d"
            // lands on "durian", swapping it with "apple".
            App(HandleKeyEvents(keys!("t m release-t d").to_vec())),
            Expect(CurrentComponentContent("durian banana cake apple egg")),
            Expect(CurrentSelectedTexts(&["apple"])),
            Expect(JumpChars(&[])),
            Expect(CurrentMode(Mode::Normal)),
            // A subsequent movement should move the selection, not swap it.
            App(HandleKeyEvent(key!("l"))),
            Expect(CurrentComponentContent("durian banana cake apple egg")),
            Expect(CurrentSelectedTexts(&["egg"])),
        ])
    })
}

#[test]
fn jump_swap_returns_to_normal_mode_after_cancel() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("apple banana cake durian egg".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            App(HandleKeyEvents(keys!("t m release-t esc").to_vec())),
            Expect(JumpChars(&[])),
            Expect(CurrentMode(Mode::Normal)),
            // A subsequent movement should move the selection, not swap it.
            App(HandleKeyEvent(key!("l"))),
            Expect(CurrentComponentContent("apple banana cake durian egg")),
            Expect(CurrentSelectedTexts(&["banana"])),
        ])
    })
}

#[test]
fn jump_add_cursor_returns_to_normal_mode_after_landing() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("apple banana cake durian egg".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            // "b" activates the Multi-cursor momentary layer, "m" triggers Jump Add Curs,
            // and "d" adds a cursor at "durian".
            App(HandleKeyEvents(keys!("b m release-b d").to_vec())),
            Expect(CurrentSelectedTexts(&["apple", "durian"])),
            Expect(JumpChars(&[])),
            Expect(CurrentMode(Mode::Normal)),
            // A subsequent movement should move all cursors, not add another cursor.
            App(HandleKeyEvent(key!("l"))),
            Expect(CurrentSelectedTexts(&["banana", "egg"])),
        ])
    })
}

#[test]
fn jump_inside_cut_momentary_layer() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("apple banana cake durian egg".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            // Holding "x" activates the Cut momentary layer, "m" (within that layer)
            // triggers Jump, and "d" lands on "durian" (its subword starts with a unique
            // character), cutting from the current selection up to the jump target.
            App(HandleKeyEvents(keys!("x m d release-x").to_vec())),
            Expect(CurrentComponentContent("durian egg")),
            Expect(CurrentSelectedTexts(&["durian"])),
            // The Jump override (and the outer Cut momentary layer) should both be
            // dismissed, so the editor is back to plain Normal mode.
            Expect(JumpChars(&[])),
        ])
    })
}

#[test]
fn jump_inside_eat_momentary_layer() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("apple banana cake durian egg".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            // Unlike Delete/Cut (which only care about the *start* of the current
            // selection), Eat re-inserts the current selection's own text verbatim, so
            // its content must be pinned to "apple" rather than left at the default
            // (Line) mode's selection.
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Expect(CurrentSelectedTexts(&["apple"])),
            // Holding "r" activates the Delete/Eat momentary layer, "space" swaps it into
            // Eat, "m" (within that layer) triggers Jump, and "d" lands on "durian" (its
            // subword starts with a unique character), eating everything between the
            // current selection ("apple") and the jump target, keeping "apple".
            App(HandleKeyEvents(keys!("r space m d release-r").to_vec())),
            Expect(CurrentComponentContent("apple egg")),
            Expect(CurrentSelectedTexts(&["apple"])),
            Expect(JumpChars(&[])),
        ])
    })
}

#[test]
fn jump_inside_swap_momentary_layer_closes_legend_so_all_visible_targets_get_labels(
) -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            App(TerminalDimensionChanged(Dimension {
                width: 60,
                height: 15,
            })),
            Editor(SetContent((0..12).map(|n| format!("line{n}")).join("\n"))),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            // Holding "t" opens the Swap momentary layer, whose legend reserves
            // space at the bottom of the screen, shrinking the editor.
            App(HandleKeyEvents(keys!("t").to_vec())),
            Expect(ComponentCount(2)),
            // Pressing "m" (Jump) must give the space back to the editor, so that
            // targets that would have been hidden behind the legend are labelled.
            App(HandleKeyEvents(keys!("m").to_vec())),
            Expect(ComponentCount(1)),
            Expect(JumpChars(&[
                ';', 'a', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 's',
            ])),
        ])
    })
}

#[test]
fn switch_view_alignment() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "abcde"
                    .split("")
                    .collect_vec()
                    .join("\n")
                    .trim()
                    .to_string(),
            )),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 4,
            })),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["c"])),
            Expect(CurrentViewAlignment(None)),
            Editor(SwitchViewAlignment),
            Expect(CurrentViewAlignment(Some(ViewAlignment::Top))),
            Editor(SwitchViewAlignment),
            Expect(CurrentViewAlignment(Some(ViewAlignment::Center))),
            Editor(SwitchViewAlignment),
            Expect(CurrentViewAlignment(Some(ViewAlignment::Bottom))),
            Editor(MoveSelection(Left)),
            Expect(CurrentViewAlignment(None)),
        ])
    })
}

#[test]
fn get_grid_parent_line() -> anyhow::Result<()> {
    let parent_lines_background = hex!("#badbad");
    let mark_background_color = hex!("#cebceb");
    let theme = {
        let mut theme = Theme::default();
        theme.ui.parent_lines_background = parent_lines_background;
        theme.ui.mark = Style::default().background_color(mark_background_color);
        theme
    };
    let width = 20;
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
// hello
fn main() {
  let x = 1;
  let y = 2; // too long, wrapped
  for a in b {
    let z = 4;
    print()
  }
}
"
                .trim()
                .to_string(),
            )),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width,
                height: 7,
            })),
            App(SetTheme(theme.clone())),
            // Go to "print()" and skip the first 3 lines for rendering
            Editor(MatchLiteral("print()".to_string())),
            Editor(SetScrollOffset(3)),
            // Expect `fn main()` is visible although it is out of view,
            // because it is amongst the parent lines of the current selection
            Expect(EditorGrid(
                "
 [:] 🦀  main.rs
2│fn main() {
4│  let y = 2; //
↪│too long, wrapped
5│  for a in b {
6│    let z = 4;
7│    █rint()
"
                .trim(),
            )),
            // Bookmart "z"
            Editor(MatchLiteral("z".to_string())),
            App(ToggleSelectionMark),
            // Expect the parent lines of the current selections are highlighted with parent_lines_background,
            // regardless of whether the parent lines are inbound or outbound
            ExpectMulti(
                // Line 1 = `fn main() {`
                // Line 4 = `for a in b`
                [(1, 12), (4, 15)]
                    .into_iter()
                    .flat_map(|(row_index, max_column)| {
                        let line_number_ui_width = 2;
                        (0..max_column).map(move |column_index| {
                            GridCellBackground(
                                row_index,
                                column_index + line_number_ui_width as usize,
                                parent_lines_background,
                            )
                        })
                    })
                    .collect(),
            ),
            // Expect the current line is not treated as parent line
            ExpectMulti(
                (0..width - 1)
                    .map(|column_index| {
                        Not(Box::new(GridCellBackground(
                            5,
                            column_index,
                            parent_lines_background,
                        )))
                    })
                    .collect(),
            ),
            // Mark the "fn" word
            Editor(MatchLiteral("fn".to_string())),
            App(ToggleSelectionMark),
            // Go to "print()" and skip the first 3 lines for rendering
            Editor(MatchLiteral("print()".to_string())),
            Editor(SetScrollOffset(3)),
            Expect(EditorGrid(
                "
[÷] 🦀  main.rs
2│fn main() {
4│  let y = 2; //
↪│too long, wrapped
5│  for a in b {
6│    let z = 4;
7│    █rint()"
                    .trim(),
            )),
            // Expect the marks of outbound parent lines are rendered properly
            // In this case, the outbound parent line is "fn main() {"
            ExpectMulti(
                [2, 3]
                    .into_iter()
                    .map(|column_index| {
                        GridCellBackground(1, column_index as usize, mark_background_color)
                    })
                    .collect(),
            ),
            // Expect the marks of inbound lines are rendered properly
            // In this case, we want to check that the mark on "z" is rendered
            Expect(GridCellBackground(5, 10, mark_background_color)),
            // Expect no cells of the line `let y = 2` is not decorated with
            // `mark_background_color`
            ExpectMulti(
                (0..12)
                    .map(|column_index| {
                        Not(Box::new(GridCellBackground(
                            2,
                            column_index,
                            mark_background_color,
                        )))
                    })
                    .collect(),
            ),
        ])
    })
}

#[test]
fn test_wrapped_lines() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
// hellohello worldworld\n heyhey
"
                .trim()
                .to_string(),
            )),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 22,
                height: 4,
            })),
            Editor(MatchLiteral("world".to_string())),
            Editor(EnterInsertMode(Direction::End)),
            Expect(EditorGrid(
                "
[:] 🦀  main.rs
1│// hellohello
↪│world█orld
2│ heyhey"
                    .trim(),
            )),
            // Expect the cursor is after 'd'
            Expect(EditorGridCursorPosition(Position { line: 2, column: 7 })),
        ])
    })
}

#[test]
fn diagnostics_range_updated_by_edit() -> anyhow::Result<()> {
    execute_test(|s| {
        let hello = &"hello";
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() { let x = 123 }".trim().to_string())),
            App(HandleLspNotification(LspNotification::PublishDiagnostics(
                lsp_types::PublishDiagnosticsParams {
                    uri: s.main_rs().to_url().unwrap(),
                    diagnostics: [lsp_types::Diagnostic {
                        range: lsp_types::Range::new(
                            lsp_types::Position {
                                line: 0,
                                character: 3,
                            },
                            lsp_types::Position {
                                line: 0,
                                character: 7,
                            },
                        ),
                        ..Default::default()
                    }]
                    .to_vec(),
                    version: None,
                },
            ))),
            Expect(ExpectKind::DiagnosticsRanges(
                [CharIndexRange::from(CharIndex(3)..CharIndex(7))].to_vec(),
            )),
            Editor(MatchLiteral("fn".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(Insert(hello.to_string())),
            Expect(ExpectKind::DiagnosticsRanges(
                [CharIndexRange::from(
                    CharIndex(3 + hello.len())..CharIndex(7 + hello.len()),
                )]
                .to_vec(),
            )),
        ])
    })
}

#[test]
fn quickfix_list_items_updated_by_edit() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
  let x = 123
}
"
                .trim()
                .to_string(),
            )),
            App(SetQuickfixList(
                crate::quickfix_list::QuickfixListType::Items(
                    [QuickfixListItem::new(
                        Location {
                            path: s.main_rs(),
                            range: (CharIndex(2)..CharIndex(5)).into(),
                        },
                        None,
                        None,
                    )]
                    .to_vec(),
                ),
            )),
            Expect(ExpectKind::BufferQuickfixListItems(
                [(CharIndex(2)..CharIndex(5)).into()].to_vec(),
            )),
            // Testing edit that affects the line of the quickfix item
            Editor(MatchLiteral("fn".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(Insert("hello".to_string())),
            // The position range should be updated
            Expect(ExpectKind::BufferQuickfixListItems(
                [(CharIndex(7)..CharIndex(10)).into()].to_vec(),
            )),
        ])
    })
}

#[test]
fn syntax_highlight_spans_updated_by_edit() -> anyhow::Result<()> {
    let options = RunTestOptions {
        enable_lsp: false,
        enable_syntax_highlighting: true,
        enable_file_watcher: false,
    };
    execute_test_custom(options, |s| {
        let theme = Theme::default();
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            App(SetTheme(theme.clone())),
            Editor(SetContent(
                "
/* hello */ fn main() { let x = 123 }
// range of highlight spans of this line should not be updated as they are out of visible range
                "
                .trim()
                .to_string(),
            )),
            Editor(SetLanguage(Box::new(
                crate::config::from_extension("rs").unwrap(),
            ))),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 2,
            })),
            WaitForAppMessage(regex!("SyntaxHighlightResponse")),
            Expect(ExpectKind::HighlightSpans(
                0..11,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("comment").unwrap()),
            )),
            Expect(ExpectKind::HighlightSpans(
                12..14,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("keyword.function").unwrap()),
            )),
            Expect(ExpectKind::HighlightSpans(
                36..37,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("punctuation.bracket").unwrap()),
            )),
            Expect(ExpectKind::HighlightSpans(
                38..133,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("comment").unwrap()),
            )),
            Editor(MatchLiteral("fn".to_string())),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(Insert("bqoxu".to_string())),
            // Expect the range of highlight spans of `/* hello */` is not updated,
            // because the edit range is beyond its range
            Expect(ExpectKind::HighlightSpans(
                0..11,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("comment").unwrap()),
            )),
            // Expect the range of highlight spans of `fn` and `}`
            // are updated because they are in visible line ranges
            Expect(ExpectKind::HighlightSpans(
                17..19,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("keyword.function").unwrap()),
            )),
            // Expect the last comment highlight span is not updated as it is not within visible view
            Expect(ExpectKind::HighlightSpans(
                38..133,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("comment").unwrap()),
            )),
        ])
    })
}

#[test]
fn syntax_highlight_doc_comment() -> anyhow::Result<()> {
    let options = RunTestOptions {
        enable_lsp: false,
        enable_syntax_highlighting: true,
        enable_file_watcher: false,
    };
    execute_test_custom(options, |s| {
        let theme = Theme::default();
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            App(SetTheme(theme.clone())),
            Editor(SetContent(
                "
/// Doc comment.
fn main() { let foo = 1; }
                "
                .trim()
                .to_string(),
            )),
            Editor(SetLanguage(Box::new(
                crate::config::from_extension("rs").unwrap(),
            ))),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 29,
                height: 2,
            })),
            WaitForAppMessage(regex!("SyntaxHighlightResponse")),
            Expect(ExpectKind::HighlightSpans(
                0..2,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("comment.documentation").unwrap()),
            )),
            Expect(ExpectKind::HighlightSpans(
                2..3,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("comment.documentation").unwrap()),
            )),
            Expect(ExpectKind::HighlightSpans(
                3..17,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("comment.documentation").unwrap()),
            )),
            Expect(ExpectKind::HighlightSpans(
                17..19,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("keyword.function").unwrap()),
            )),
            Expect(ExpectKind::HighlightSpans(
                42..43,
                StyleKey::Syntax(IndexedHighlightGroup::from_str("punctuation.bracket").unwrap()),
            )),
        ])
    })
}

#[test]
fn syntax_highlighting() -> anyhow::Result<()> {
    let options = RunTestOptions {
        enable_lsp: false,
        enable_syntax_highlighting: true,
        enable_file_watcher: false,
    };
    execute_test_custom(options, |s| {
        let theme = Theme::default();
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            App(SetTheme(theme.clone())),
            Editor(SetContent(
                "
fn main() { // too long
  let foo = 1;
  let bar = baba; let wrapped = coco;
}
"
                .trim()
                .to_string(),
            )),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 14,
                height: 4,
            })),
            Editor(SetLanguage(Box::new(
                crate::config::from_extension("rs").unwrap(),
            ))),
            Editor(MatchLiteral("bar".to_string())),
            WaitForAppMessage(regex!("SyntaxHighlightResponse")),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 21,
                height: 4,
            })),
            Editor(SwitchViewAlignment),
            // The "long" of "too long" is not shown, because it exceeded the view width
            Expect(EditorGrid(
                "
[:] 🦀  main.rs
1│fn main() { // too
3│  let █ar = baba;
↪│let wrapped = coco
"
                .trim(),
            )),
            ExpectMulti(
                [
                    //
                    // Expect the `fn` keyword of the outbound parent line "fn main() { // too long" is highlighted properly
                    Position::new(1, 2),
                    Position::new(1, 3),
                ]
                .into_iter()
                .map(|position| {
                    ExpectKind::GridCellStyleKey(
                        position,
                        Some(StyleKey::Syntax(
                            IndexedHighlightGroup::from_str("keyword.function").unwrap(),
                        )),
                    )
                })
                .collect(),
            ),
            Expect(
                // Expect the left parenthesis of the outbound parent line "fn main() { // too long" is highlighted properly
                ExpectKind::GridCellStyleKey(
                    Position::new(1, 9),
                    Some(StyleKey::Syntax(
                        IndexedHighlightGroup::from_str("punctuation.bracket").unwrap(),
                    )),
                ),
            ),
            ExpectMulti(
                [
                    // Expect the `let` keyword of line 3 (which is inbound and not wrapped) is highlighted properly
                    Position::new(2, 4),
                    Position::new(2, 5),
                    Position::new(2, 6),
                    //
                    // Expect the `let` keyword of line 3 (which is inbound but wrapped) is highlighted properly
                    Position::new(3, 2),
                    Position::new(3, 3),
                    Position::new(3, 4),
                ]
                .into_iter()
                .map(|position| {
                    ExpectKind::GridCellStyleKey(
                        position,
                        Some(StyleKey::Syntax(
                            IndexedHighlightGroup::from_str("keyword").unwrap(),
                        )),
                    )
                })
                .collect(),
            ),
            // Expect decorations overrides syntax highlighting
            Editor(MatchLiteral("fn".to_string())),
            App(ToggleSelectionMark),
            // Move cursor to next line, so that "fn" is not selected,
            //  so that we can test the style applied to "fn" ,
            // otherwise the style of primary selection anchors will override the mark style
            Editor(MatchLiteral("let".to_string())),
            Expect(EditorGrid(
                "
[÷] 🦀  main.rs
1│fn main() { // too
↪│ long
2│  █et foo = 1;
"
                .trim(),
            )),
            ExpectMulti(
                [Position::new(1, 2), Position::new(1, 3)]
                    .into_iter()
                    .map(|position| ExpectKind::GridCellStyleKey(position, Some(StyleKey::UiMark)))
                    .collect(),
            ),
        ])
    })
}

#[test]
fn empty_content_should_have_one_line() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 20,
                height: 2,
            })),
            Editor(SetContent("".to_string())),
            Expect(EditorGrid(
                "
[:] 🦀  main.rs
1│█
"
                .trim(),
            )),
        ])
    })
}

#[test]
fn update_mark_position_with_undo_and_redo() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spim".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Right)),
            App(ToggleSelectionMark),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            Expect(CurrentSelectedTexts(&["spim"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Left)),
            Editor(MoveSelection(Left)),
            // Kill "foo"
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("bar spim")),
            // Expect mark position is updated (still selects "spim")
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            Expect(CurrentSelectedTexts(&["spim"])),
            Editor(FineUndo),
            Expect(CurrentComponentContent("foo bar spim")),
            // Expect mark position is updated (still selects "spim")
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            Expect(CurrentSelectedTexts(&["spim"])),
            Editor(FineRedo),
            // Expect mark position is updated (still selects "spim")
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            Expect(CurrentSelectedTexts(&["spim"])),
        ])
    })
}

#[test]
fn saving_should_not_destroy_mark_if_selections_not_modified() -> anyhow::Result<()> {
    let input = "// foo bar spim\n    fn foo() {}\n";

    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(input.to_string())),
            Editor(SetLanguage(Box::new(
                crate::config::from_extension("rs").unwrap(),
            ))),
            Editor(MatchLiteral("bar".to_string())),
            App(ToggleSelectionMark),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            Editor(ForceSave),
            // Expect the content is formatted (second line dedented)
            Expect(CurrentComponentContent("// foo bar spim\nfn foo() {}\n")),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Character)),
            Expect(CurrentSelectedTexts(&["b"])),
            // Expect the mark on "bar" is not destroyed
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
            Expect(CurrentSelectedTexts(&["bar"])),
        ])
    })
}

#[test]
fn surround() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() { x.y() }".to_string())),
            Editor(MatchLiteral("x.y()".to_string())),
            App(HandleKeyEvents(keys!(", s m").to_vec())),
            Expect(CurrentComponentContent("fn main() { (x.y()) }")),
            Expect(SelectionExtensionEnabled(false)),
        ])
    })
}

#[test]
fn swap_cursor_with_anchor() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 20,
                height: 3,
            })),
            Editor(SetContent("fn main() { x.y() }  // hello ".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(SwapCursor),
            Expect(EditorGrid(
                "
[:] 🦀  main.rs
1│fn main() { x.y
↪│() █  // hello
"
                .trim(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Character)),
            Expect(CurrentSelectedTexts(&["}"])),
            // Expect cursor direction is reset to `Start` if selection mode is changed
            Expect(CurrentCursorDirection(Direction::Start)),
        ])
    })
}

#[test]
/// Line with emoji: not wrapped
fn consider_unicode_width() -> anyhow::Result<()> {
    let content = "👩 abc";
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            App(TerminalDimensionChanged(crate::app::Dimension {
                height: 10,
                // Set width longer than content so that there's no wrapping
                width: 20,
            })),
            Editor(SetContent(content.to_string())),
            Editor(MatchLiteral("a".to_string())),
            // Expect the cursor is on the letter 'a'
            // Expect an extra space is added between 'a' and the emoji
            // because, the unicode width of the emoji is 2
            Expect(EditorGrid("[:] 🦀  main.rs\n1│👩  █bc\n\n\n\n\n\n\n")),
        ])
    })
}

#[test]
fn delete_backward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello world yo".to_string())),
            Editor(MatchLiteral("world".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Expect(CurrentSelectedTexts(&["world"])),
            Editor(DeleteWithMovement(Left)),
            Expect(CurrentSelectedTexts(&["hello"])),
            Expect(CurrentComponentContent("hello yo")),
        ])
    })
}

#[test]
fn tree_sitter_should_not_reparse_in_insert_mode() -> anyhow::Result<()> {
    let mut editor = crate::components::editor::Editor::from_text(
        Some(tree_sitter_md::LANGUAGE.into()),
        "fn main() {}",
    );
    let context = Context::default();
    let _ = editor.enter_insert_mode(Direction::End, &context)?;

    let current_range = editor.buffer().tree().unwrap().root_node().range();
    let _ = editor.insert("fn hello() {}", &context, EditHistoryKind::Coarse)?;
    // Modifying the content in insert mode should not cause the tree to be reparsed
    let new_range = editor.buffer().tree().unwrap().root_node().range();
    assert_eq!(current_range, new_range);

    // Entering normal mode should reparse the tree
    editor.enter_normal_mode(&context)?;
    let new_range = editor.buffer().tree().unwrap().root_node().range();
    assert_ne!(current_range, new_range);

    Ok(())
}

#[test]
fn next_prev_after_current_selection_is_deleted() -> anyhow::Result<()> {
    let run_test = |next: bool| {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("1 a 2 b 3 c".to_string())),
                Editor(MatchLiteral(if next { "1" } else { "3" }.to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Find {
                        search: crate::context::Search {
                            mode: LocalSearchConfigMode::Regex(RegexConfig {
                                escaped: false,
                                case_sensitive: false,
                                match_whole_word: false,
                            }),
                            search: r"\d+".to_string(),
                        },
                    },
                )),
                Editor(DeleteOne),
                Editor(MoveSelection(if next { Right } else { Left })),
                Expect(CurrentSelectedTexts(&["2"])),
            ])
        })
    };
    run_test(true)?;
    run_test(false)
}

#[test]
fn entering_insert_mode_from_visual_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello world hey".to_string())),
            Editor(MatchLiteral("world".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["world hey"])),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("x x space").to_vec())),
            Expect(CurrentComponentContent("hello xx world hey")),
            Expect(CurrentSelectedTexts(&[""])),
        ])
    })
}

#[test]
fn modifying_editor_causes_dirty_state() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Expect(Not(Box::new(EditorIsDirty()))),
            Expect(CurrentComponentTitle(markup_focused_tab(
                " [ ] 🦀 main.rs ",
            ))),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("a a esc").to_vec())),
            Expect(EditorIsDirty()),
            Expect(CurrentComponentTitle(markup_focused_tab(
                " [:] 🦀 main.rs ",
            ))),
        ])
    })
}

#[test]
fn saving_editor_clears_dirty_state() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Expect(Not(Box::new(EditorIsDirty()))),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("a a esc").to_vec())),
            Expect(EditorIsDirty()),
            Expect(CurrentComponentTitle(markup_focused_tab(
                " [:] 🦀 main.rs ",
            ))),
            Editor(Save),
            Expect(Not(Box::new(EditorIsDirty()))),
            Expect(CurrentComponentTitle(markup_focused_tab(
                " [ ] 🦀 main.rs ",
            ))),
        ])
    })
}

#[test]
fn after_save_select_current() -> anyhow::Result<()> {
    fn test(
        selection_mode: SelectionMode,
        expected_selected_texts: &'static [&'static str],
    ) -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(
                    "
fn main() {
     let foo = 1;
}
"
                    .trim()
                    .to_string(),
                )),
                Editor(SetLanguage(Box::new(
                    crate::config::from_extension("rs").unwrap(),
                ))),
                Editor(MatchLiteral("let foo = 1;".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    selection_mode.clone(),
                )),
                Editor(ForceSave),
                Expect(CurrentComponentContent(
                    "
fn main() {
    let foo = 1;
}
"
                    .trim_start(),
                )),
                Expect(CurrentSelectedTexts(expected_selected_texts)),
            ])
        })
    }
    // The SyntaxNode selection mode is contiguous, thus it should select current after save
    test(SyntaxNode, &["let foo = 1;"])?;

    // The Find selection mode is not contigouos, thus it should not select current after save
    test(
        SelectionMode::Find {
            search: crate::context::Search {
                search: "let foo = 1;".to_string(),
                mode: LocalSearchConfigMode::Regex(RegexConfig {
                    escaped: true,
                    case_sensitive: false,
                    match_whole_word: false,
                }),
            },
        },
        &["et foo = 1;\n"],
    )
}

#[serial]
#[test]
fn undo_till_empty_should_not_crash_in_insert_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("".to_string())),
            App(SetClipboardContent {
                copied_texts: Texts::one("foo".to_string()),
            }),
            Editor(EnterInsertMode(Direction::Start)),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContent("foo")),
            Editor(FineUndo),
            Expect(CurrentComponentContent("")),
        ])
    })
}

#[test]
fn selection_set_history() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Expect(CurrentSelectedTexts(&["mod foo;"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Character)),
            Expect(CurrentSelectedTexts(&["m"])),
            App(ToEditor(GoBack)),
            Expect(CurrentSelectedTexts(&["mod foo;"])),
            App(ToEditor(GoForward)),
            Expect(CurrentSelectedTexts(&["m"])),
        ])
    })
}

#[test]
fn select_surround_inside_with_multiwidth_character() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("(hello (w🦀orld))".to_string())),
            Editor(MatchLiteral("rl".to_string())),
            Editor(SelectSurround {
                enclosure: crate::surround::EnclosureKind::Parentheses,
                kind: SurroundKind::Inside,
            }),
            Expect(CurrentSelectedTexts(&["w🦀orld"])),
            Expect(CurrentSelectionMode(SelectionMode::Custom)),
        ])
    })
}

#[test]
fn select_surround_inside() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("(hello (world))".to_string())),
            Editor(MatchLiteral("rl".to_string())),
            App(HandleKeyEvents(keys!(", d m").to_vec())),
            Expect(CurrentSelectedTexts(&["world"])),
            Expect(CurrentSelectionMode(SelectionMode::Custom)),
        ])
    })
}

#[test]
fn select_surround_around() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("(hello (world))".to_string())),
            Editor(MatchLiteral("rl".to_string())),
            App(HandleKeyEvents(keys!(", e m").to_vec())),
            Expect(CurrentSelectedTexts(&["(world)"])),
            Expect(CurrentSelectionMode(SelectionMode::Custom)),
        ])
    })
}

#[test]
fn select_surround_inside_same_symbols() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello 'world'".to_string())),
            Editor(MatchLiteral("rl".to_string())),
            Editor(DeleteSurround(crate::surround::EnclosureKind::SingleQuotes)),
            Expect(CurrentSelectedTexts(&["world"])),
            Expect(CurrentSelectionMode(SelectionMode::Custom)),
        ])
    })
}

#[test]
fn delete_surround() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("(hello (world))".to_string())),
            Editor(MatchLiteral("rl".to_string())),
            App(HandleKeyEvents(keys!(", r m").to_vec())),
            Expect(CurrentSelectedTexts(&["world"])),
            Expect(CurrentSelectionMode(SelectionMode::Custom)),
            Expect(CurrentComponentContent("(hello world)")),
        ])
    })
}

#[test]
fn change_surround_selection_not_on_enclosure() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("(hello (world))".to_string())),
            Editor(MatchLiteral("rl".to_string())),
            App(HandleKeyEvents(keys!(", f m .").to_vec())),
            Expect(CurrentSelectedTexts(&["{world}"])),
            Expect(CurrentSelectionMode(SelectionMode::Custom)),
            Expect(CurrentComponentContent("(hello {world})")),
        ])
    })
}

#[test]
fn change_surround_selection_on_enclosure() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("(hello)".to_string())),
            Editor(MatchLiteral("(hello)".to_string())),
            App(HandleKeyEvents(keys!(", f m .").to_vec())),
            Expect(CurrentSelectedTexts(&["{hello}"])),
        ])
    })
}

#[test]
fn replace_with_pattern() -> Result<(), anyhow::Error> {
    fn run_test(
        mode: LocalSearchConfigMode,
        content: &str,
        search_pattern: &str,
        replace_pattern: &str,
        expected_content: &'static str,
        expected_selected_text: &'static [&'static str],
    ) -> anyhow::Result<()> {
        execute_test(|s| {
            {
                Box::new([
                    App(OpenFile {
                        path: s.main_rs(),
                        owner: BufferOwner::User,
                        focus: true,
                    }),
                    Editor(SetContent(content.to_string())),
                    App(UpdateLocalSearchConfig {
                        update: LocalSearchConfigUpdate::Mode(mode),
                        scope: Scope::Local,
                        if_current_not_found: IfCurrentNotFound::LookForward,
                        run_search_after_config_updated: true,
                    }),
                    App(UpdateLocalSearchConfig {
                        update: LocalSearchConfigUpdate::Search(search_pattern.to_string()),
                        scope: Scope::Local,
                        if_current_not_found: IfCurrentNotFound::LookForward,
                        run_search_after_config_updated: true,
                    }),
                    App(UpdateLocalSearchConfig {
                        update: LocalSearchConfigUpdate::Replacement(replace_pattern.to_string()),
                        scope: Scope::Local,
                        if_current_not_found: IfCurrentNotFound::LookForward,
                        run_search_after_config_updated: true,
                    }),
                    Editor(DispatchEditor::ReplaceWithPattern(Scope::Local)),
                    Expect(CurrentComponentContent(expected_content)),
                    Expect(CurrentSelectedTexts(expected_selected_text)),
                ])
            }
        })
    }
    run_test(
        LocalSearchConfigMode::NamingConventionAgnostic,
        "aBull aCow TheBull theBull",
        "TheBull",
        "the mummy",
        "aBull aCow TheMummy theBull",
        &["TheMummy"],
    )?;
    run_test(
        LocalSearchConfigMode::Regex(RegexConfig {
            escaped: false,
            case_sensitive: false,
            match_whole_word: false,
        }),
        "ali_123 abu_456 adam_99",
        r"abu_(\d+)",
        "boodan_$1",
        "ali_123 boodan_456 adam_99",
        &["boodan_456"],
    )?;
    run_test(
        LocalSearchConfigMode::AstGrep,
        "fn main() {let x = f(y); f(y)}",
        r"f($A)",
        "g($A,$A)",
        "fn main() {let x = g(y,y); f(y)}",
        &["g(y,y)"],
    )?;
    Ok(())
}

#[test]
fn replace_extended_selection_should_not_derail_selection_range() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("foo bar spam".to_string())),
                App(SetClipboardContent {
                    copied_texts: Texts::one("x".to_string()),
                }),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
                Editor(EnableSelectionExtension),
                Editor(MoveSelection(Right)),
                Expect(CurrentSelectedTexts(&["foo bar"])),
                Editor(ReplaceWithCopiedText { cut: false }),
                Expect(CurrentSelectedTexts(&["x"])),
                Expect(CurrentComponentContent("x spam")),
            ])
        }
    })
}

#[test]
fn move_left_right() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("ho".to_string())),
                Editor(EnterInsertMode(Direction::Start)),
                Editor(MoveCharacterForward),
                Editor(MoveCharacterForward),
                Editor(MoveCharacterForward),
                Editor(Insert("x".to_string())),
                Expect(CurrentComponentContent("hox")),
                Editor(MoveCharacterBack),
                Editor(MoveCharacterBack),
                Editor(MoveCharacterBack),
                Editor(MoveCharacterBack),
                Editor(Insert("y".to_string())),
                Expect(CurrentComponentContent("yhox")),
            ])
        }
    })
}

#[serial]
#[test]
fn yank_ring() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(
                    "
a1 a2 a3
b1 b2 b3
c1 c2 c3"
                        .trim()
                        .to_string(),
                )),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
                Editor(CursorAddToAllSelections),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
                Expect(CurrentSelectedTexts(&["a1", "b1", "c1"])),
                Editor(Copy),
                Editor(MoveSelection(Right)),
                Expect(CurrentSelectedTexts(&["a2", "b2", "c2"])),
                Editor(Copy),
                Editor(MoveSelection(Right)),
                Editor(Copy),
                Expect(CurrentSelectedTexts(&["a3", "b3", "c3"])),
                Editor(PasteWithMovement(GetGapMovement::Right)),
                Editor(ReplaceWithPreviousCopiedText),
                Expect(CurrentSelectedTexts(&["a2", "b2", "c2"])),
                Expect(CurrentComponentContent(
                    "
a1 a2 a3 a2
b1 b2 b3 b2
c1 c2 c3 c2"
                        .trim(),
                )),
                Editor(ReplaceWithPreviousCopiedText),
                Expect(CurrentSelectedTexts(&["a1", "b1", "c1"])),
                Expect(CurrentComponentContent(
                    "
a1 a2 a3 a1
b1 b2 b3 b1
c1 c2 c3 c1"
                        .trim(),
                )),
                Editor(ReplaceWithPreviousCopiedText),
                Expect(CurrentSelectedTexts(&["a3", "b3", "c3"])),
                Expect(CurrentComponentContent(
                    "
a1 a2 a3 a3
b1 b2 b3 b3
c1 c2 c3 c3"
                        .trim(),
                )),
                Editor(ReplaceWithNextCopiedText),
                Expect(CurrentSelectedTexts(&["a1", "b1", "c1"])),
                Expect(CurrentComponentContent(
                    "
a1 a2 a3 a1
b1 b2 b3 b1
c1 c2 c3 c1"
                        .trim(),
                )),
                Expect(CurrentCopiedTextHistoryOffset(-2)),
                // Moving the selection should reset the copied text history offset,
                Editor(MoveSelection(Left)),
                Expect(CurrentCopiedTextHistoryOffset(0)),
            ])
        }
    })
}

#[test]
/// Primary cursor should remain in position when entering insert mode
fn multi_cursor_insert() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("hello world".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
                Editor(MoveSelectionWithPriorChange(
                    Right,
                    Some(PriorChange::EnterMultiCursorMode),
                )),
                Expect(CurrentSelectedTexts(&["hello", "world"])),
                Editor(EnterInsertMode(Direction::End)),
                App(HandleKeyEvent(key!("x"))),
                Editor(EnterNormalMode),
                Editor(CursorKeepPrimaryOnly),
                Editor(MoveSelection(Current(IfCurrentNotFound::LookForward))),
                Expect(CurrentSelectedTexts(&["worldx"])),
            ])
        }
    })
}

#[test]
fn movement_current_look_forward_backward() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("hello world is good".to_string())),
                Editor(MatchLiteral("hello".to_string())),
                App(ToggleSelectionMark),
                Editor(MatchLiteral("good".to_string())),
                App(ToggleSelectionMark),
                Editor(MatchLiteral("world".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
                Expect(CurrentSelectedTexts(&["good"])),
                Editor(MatchLiteral("world".to_string())),
                Expect(CurrentSelectedTexts(&["world"])),
                Editor(SetSelectionMode(IfCurrentNotFound::LookBackward, Mark)),
                Expect(CurrentSelectedTexts(&["hello"])),
            ])
        }
    })
}

#[test]
fn search_backward() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("fo_b xxx FoB".to_string())),
                Editor(MatchLiteral("xxx".to_string())),
                App(HandleKeyEvents(keys!("/").to_vec())),
                // Expect((IfCurrentNotFound::LookBackward)),
                App(HandleKeyEvents(keys!("n d").to_vec())),
                // Naming-convention agnostic search "n fo_b"
                App(HandleKeyEvents(keys!("n space f o _ b").to_vec())),
                App(HandleKeyEvents(keys!("enter").to_vec())),
                // App(HandleKeyEvents(keys!("/ n d ( enter").to_vec())),
                Expect(CurrentSelectedTexts(&["fo_b"])),
            ])
        }
    })
}

#[test]
fn selection_set_history_updates_upon_edit() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("foo bar spam".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
                Editor(MoveSelection(Right)),
                Editor(MoveSelection(Right)),
                Expect(CurrentSelectedTexts(&["spam"])),
                Editor(MoveSelection(Left)),
                Expect(CurrentSelectedTexts(&["bar"])),
                Editor(DeleteWithMovement(Right)),
                Expect(CurrentComponentContent("foo spam")),
                Editor(GoBack),
                Expect(CurrentSelectedTexts(&["spam"])),
            ])
        }
    })
}

#[test]
fn show_current_tree_sitter_node_sexp() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("fn main() {}".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
                Editor(ShowCurrentTreeSitterNodeSexp),
                App(OtherWindow),
                Expect(CurrentComponentContent(
                    "(function_item name: (identifier) parameters: (parameters) body: (block))",
                )),
            ])
        }
    })
}

#[serial]
#[test]
fn copy_paste_extended_selection() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("who lives in a".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
                Editor(EnableSelectionExtension),
                Editor(MoveSelection(Right)),
                Expect(CurrentSelectedTexts(&["who lives"])),
                Editor(Copy),
                Editor(PasteWithMovement(GetGapMovement::Right)),
                Expect(CurrentComponentContent("who lives who lives in a")),
                Expect(CurrentSelectedTexts(&["who lives"])),
                Editor(EnterInsertMode(Direction::End)),
                Editor(Insert("foo".to_string())),
                Editor(EnterInsertMode(Direction::End)),
                Expect(CurrentComponentContent("who lives who livesfoo in a")),
            ])
        }
    })
}

#[test]
fn last_contiguous_selection_mode() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("who lives in a".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
                App(ToggleSelectionMark),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Mark)),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
                Expect(CurrentSelectedTexts(&["who"])),
                Editor(MoveSelection(Right)),
                Expect(CurrentSelectedTexts(&["lives"])),
                App(UseLastNonContiguousSelectionMode(
                    IfCurrentNotFound::LookForward,
                )),
                Expect(CurrentSelectedTexts(&["who"])),
                Expect(CurrentSelectionMode(Mark)),
            ])
        }
    })
}

#[test]
fn test_indent_dedent() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
    foo()
}
"
                .to_string(),
            )),
            Editor(MatchLiteral("fn".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(Indent),
            Expect(CurrentComponentContent(
                "
    fn main() {
        foo()
    }
",
            )),
            Expect(CurrentSelectedTexts(&["fn main() {
        foo()
    }"])),
            Editor(Dedent),
            Expect(CurrentComponentContent(
                "
fn main() {
    foo()
}
",
            )),
            Expect(CurrentSelectedTexts(&["fn main() {
    foo()
}"])),
        ])
    })
}

#[test]
fn test_indent_dedent_empty_line() -> anyhow::Result<()> {
    let run = |initial: &'static str, indented: &'static str, inserted: &'static str| {
        execute_test(move |s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(initial.to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
                Editor(MoveSelection(Next)),
                Expect(CurrentSelectedTexts(&[""])),
                Expect(EditorCursorPosition(Position::new(1, 0))),
                Editor(Indent),
                Expect(CurrentComponentContent(indented)),
                Expect(EditorCursorPosition(Position::new(1, 4))),
                Editor(Dedent),
                Expect(CurrentComponentContent(initial)),
                Expect(EditorCursorPosition(Position::new(1, 0))),
                Editor(Indent),
                Editor(EnterInsertMode(Direction::Start)),
                Editor(Insert("x".to_string())),
                Expect(CurrentComponentContent(inserted)),
            ])
        })
    };
    run(
        "first line\n\nsecond line",
        "first line\n    \nsecond line",
        "first line\n    x\nsecond line",
    )?;
    // The last line is empty and has no trailing newline
    run("first line\n", "first line\n    ", "first line\n    x")
}

#[test]
fn test_dedent_in_column_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fom".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Character)),
            Expect(CurrentSelectedTexts(&["f"])),
            Editor(Indent),
            Expect(CurrentComponentContent("    fom")),
            Expect(CurrentSelectedTexts(&["f"])),
            Editor(Dedent),
            Expect(CurrentComponentContent("fom")),
            Expect(CurrentSelectedTexts(&["f"])),
        ])
    })
}

#[test]
fn test_over_dedent() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
    foo()
}
"
                .to_string(),
            )),
            Editor(MatchLiteral("fn".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(Dedent),
            Expect(CurrentSelectedTexts(&["fn main() {
foo()
}"])),
        ])
    })
}

#[test]
fn cycle_primary_selection_forward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(CursorAddToAllSelections),
            Expect(CurrentPrimarySelection("foo")),
            Editor(CyclePrimarySelection(Direction::End)),
            Expect(CurrentPrimarySelection("bar")),
            Editor(CyclePrimarySelection(Direction::End)),
            Expect(CurrentPrimarySelection("spam")),
            Editor(CyclePrimarySelection(Direction::End)),
            Expect(CurrentPrimarySelection("foo")),
        ])
    })
}

#[test]
fn cycle_primary_selection_backward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(CursorAddToAllSelections),
            Expect(CurrentPrimarySelection("foo")),
            Editor(CyclePrimarySelection(Direction::Start)),
            Expect(CurrentPrimarySelection("spam")),
            Editor(CyclePrimarySelection(Direction::Start)),
            Expect(CurrentPrimarySelection("bar")),
            Editor(CyclePrimarySelection(Direction::Start)),
            Expect(CurrentPrimarySelection("foo")),
        ])
    })
}

#[test]
fn cycle_primary_selection_should_based_on_range_order() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Right)),
            Expect(CurrentPrimarySelection("spam")),
            Editor(MoveSelectionWithPriorChange(
                Left,
                Some(PriorChange::EnterMultiCursorMode),
            )),
            Editor(MoveSelection(Left)),
            Editor(EnterNormalMode),
            Expect(CurrentPrimarySelection("foo")),
            Editor(CyclePrimarySelection(Direction::End)),
            Expect(CurrentPrimarySelection("bar")),
            Editor(CyclePrimarySelection(Direction::End)),
            Expect(CurrentPrimarySelection("spam")),
        ])
    })
}

#[test]
fn insert_mode_enter_auto_indent() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
foo bar
  spam
  hey"
                .trim()
                .to_string(),
            )),
            Editor(MatchLiteral("spam".to_string())),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvents(keys!("enter enter").to_vec())),
            Editor(Insert("baz".to_string())),
            Expect(CurrentComponentContent(
                "foo bar\n  spam\n  \n  baz\n  hey".trim(),
            )),
        ])
    })
}

#[test]
fn expand_to_nearest_enclosure_1_inside() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello (world yo)".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["world yo"])),
        ])
    })
}

#[test]
fn expand_to_nearest_enclosure_1_inside_2() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello (world yo)".to_string())),
            Editor(MatchLiteral("yo".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Expect(CurrentSelectedTexts(&["yo"])),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["world yo"])),
        ])
    })
}

#[test]
fn expand_to_nearest_enclosure_2_around() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello ((world_yo))".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["world_yo"])),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["(world_yo)"])),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["((world_yo))"])),
        ])
    })
}

#[test]
fn expand_to_nearest_enclosure_3_nested_brackets() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("{hello (world yo)}".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["hello (world yo)"])),
        ])
    })
}

#[test]
fn expand_to_nearest_enclosure_4_brackets_and_quotes() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello '{World Foo} bar'".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["World Foo"])),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["{World Foo}"])),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["{World Foo} bar"])),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["'{World Foo} bar'"])),
        ])
    })
}

#[test]
/// Quotes expansion must be between an odd-position quote with an even-position quote
/// never the other way around
fn expand_to_nearest_enclosure_5() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("'hello world' (foo bar 'spam baz')".to_string())),
            Editor(MatchLiteral("foo".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["foo bar 'spam baz'"])),
        ])
    })
}

#[test]
fn expand_to_nearest_enclosure_6_with_escaped_quotes() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                r#"result1.query.contains("\"require\" @keyword.import")"#.to_string(),
            )),
            Editor(MatchLiteral("require".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&[r#"\"require\" @keyword.import"#])),
        ])
    })
}

#[test]
fn expand_to_nearest_enclosure_7_cursor_on_open_enclosure() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(r#"foo bar (hello world)"#.to_string())),
            Editor(MatchLiteral("(".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["(hello world)"])),
        ])
    })
}

#[test]
fn expand_to_nearest_enclosure_8_cursor_on_close_enclosure() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(r#"foo bar (hello world)"#.to_string())),
            Editor(MatchLiteral(")".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Expand)),
            Expect(CurrentSelectedTexts(&["(hello world)"])),
        ])
    })
}

#[test]
fn split_selections() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fooz bar fooy
bar foox foow
foov foou bar
"
                .trim()
                .to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(MoveSelectionWithPriorChange(
                Right,
                Some(PriorChange::EnterMultiCursorMode),
            )),
            Expect(CurrentSelectedTexts(&["fooz bar fooy", "bar foox foow"])),
            Editor(MatchLiteral("foo".to_string())),
            Expect(CurrentSelectionMode(SelectionMode::Find {
                search: Search {
                    mode: LocalSearchConfigMode::Regex(RegexConfig {
                        escaped: true,
                        case_sensitive: false,
                        match_whole_word: false,
                    }),
                    search: "foo".to_string(),
                },
            })),
            Expect(CurrentMode(Mode::Normal)),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Expect(CurrentSelectedTexts(&["fooz", "fooy", "foox", "foow"])),
        ])
    })
}

#[test]
fn select_next_line_when_cursor_is_at_last_space_of_current_line() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("abc \n yo".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Character)),
            Editor(MoveSelection(Next)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&[" "])),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["c"])),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&[" "])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Expect(CurrentSelectedTexts(&["yo"])),
        ])
    })
}

#[test]
fn first_last_char() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(" babyHelloCamp\n".to_string())),
            Editor(MatchLiteral("Hello".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Character)),
            Editor(MoveSelection(Last)),
            Expect(CurrentSelectedTexts(&["\n"])),
            Editor(MoveSelection(First)),
            Expect(CurrentSelectedTexts(&[" "])),
        ])
    })
}

#[test]
fn first_last_word() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello HTTPNetworkRequest yo".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["HTTP"])),
            Editor(MoveSelection(Last)),
            Expect(CurrentSelectedTexts(&["Request"])),
            Editor(MoveSelection(First)),
            Expect(CurrentSelectedTexts(&["HTTP"])),
        ])
    })
}

#[test]
fn swap_till_last() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn main(foo: T, apple: T, banana: T, coffee: T) {}".to_string(),
            )),
            Editor(MatchLiteral("apple: T".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["apple: T"])),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Last)),
            Expect(CurrentComponentContent(
                "fn main(foo: T, banana: T, coffee: T, apple: T) {}",
            )),
        ])
    })
}

#[test]
fn swap_till_first() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn main(foo: T, apple: T, banana: T, coffee: T) {}".to_string(),
            )),
            Editor(MatchLiteral("banana: T".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["banana: T"])),
            Editor(EnterSwapMode),
            Editor(MoveSelection(First)),
            Expect(CurrentComponentContent(
                "fn main(banana: T, foo: T, apple: T, coffee: T) {}",
            )),
        ])
    })
}

#[test]
fn add_cursor_till_first() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn main(foo: T, apple: T, banana: T, coffee: T) {}".to_string(),
            )),
            Editor(MatchLiteral("banana: T".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["banana: T"])),
            Editor(MoveSelectionWithPriorChange(
                First,
                Some(PriorChange::EnterMultiCursorMode),
            )),
            Expect(CurrentSelectedTexts(&["foo: T", "apple: T", "banana: T"])),
        ])
    })
}

#[test]
fn add_cursor_till_last() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn main(foo: T, apple: T, banana: T, coffee: T) {}".to_string(),
            )),
            Editor(MatchLiteral("apple: T".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["apple: T"])),
            Editor(MoveSelectionWithPriorChange(
                Last,
                Some(PriorChange::EnterMultiCursorMode),
            )),
            Expect(CurrentSelectedTexts(&[
                "apple: T",
                "banana: T",
                "coffee: T",
            ])),
        ])
    })
}

#[test]
fn delete_cursor_forward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn main(foo: T, apple: T, coffee: T) {}".to_string(),
            )),
            Editor(MatchLiteral("apple: T".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["apple: T"])),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["foo: T", "apple: T", "coffee: T"])),
            Editor(CyclePrimarySelection(Direction::End)),
            Expect(CurrentPrimarySelection("apple: T")),
            Editor(DeleteCurrentCursor(Direction::End)),
            Expect(CurrentSelectedTexts(&["foo: T", "coffee: T"])),
            Expect(CurrentPrimarySelection("coffee: T")),
            Editor(DeleteCurrentCursor(Direction::End)),
            Expect(CurrentSelectedTexts(&["foo: T"])),
            Expect(CurrentPrimarySelection("foo: T")),
            Editor(DeleteCurrentCursor(Direction::End)),
            Expect(CurrentSelectedTexts(&["foo: T"])),
            Expect(CurrentPrimarySelection("foo: T")),
        ])
    })
}

#[test]
fn delete_cursor_backward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "fn main(foo: T, apple: T, coffee: T) {}".to_string(),
            )),
            Editor(MatchLiteral("apple: T".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["apple: T"])),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["foo: T", "apple: T", "coffee: T"])),
            Editor(CyclePrimarySelection(Direction::End)),
            Expect(CurrentPrimarySelection("apple: T")),
            Editor(DeleteCurrentCursor(Direction::Start)),
            Expect(CurrentSelectedTexts(&["foo: T", "coffee: T"])),
            Expect(CurrentPrimarySelection("foo: T")),
            Editor(DeleteCurrentCursor(Direction::Start)),
            Expect(CurrentSelectedTexts(&["coffee: T"])),
            Expect(CurrentPrimarySelection("coffee: T")),
            Editor(DeleteCurrentCursor(Direction::Start)),
            Expect(CurrentSelectedTexts(&["coffee: T"])),
            Expect(CurrentPrimarySelection("coffee: T")),
        ])
    })
}

#[test]
fn break_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello world\n\tbar spam".to_string())),
            Editor(MatchLiteral("spam".to_string())),
            Editor(BreakSelection),
            Editor(BreakSelection),
            Expect(CurrentSelectedTexts(&["spam"])),
            Expect(CurrentComponentContent("hello world\n\tbar\n\t\n\tspam")),
        ])
    })
}

#[test]
fn join_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo\n    spam bar".to_string())),
            Editor(MatchLiteral("bar".to_string())),
            Editor(JoinSelection),
            Expect(CurrentComponentContent("foospam bar")),
            Expect(CurrentSelectedTexts(&["bar"])),
            // Join again shouldn't do anything since "bar" is already on the first line of the file
            Editor(JoinSelection),
            Expect(CurrentSelectedTexts(&["bar"])),
            Expect(CurrentComponentContent("foospam bar")),
        ])
    })
}

#[test]
fn delete_empty_lines() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
hello

world

yo"
                .trim()
                .to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(MoveSelection(Next)),
            Expect(CurrentSelectedTexts(&[""])),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentSelectedTexts(&["world"])),
        ])
    })
}

#[test]
fn empty_lines_navigation_line_full() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
foo
bar


spam
baz


bomb
bam
"
                .trim()
                .to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, LineFull)),
            Expect(CurrentSelectedTexts(&["foo\n"])),
            Editor(MoveSelection(Next)),
            Expect(CurrentSelectedTexts(&["\n"])),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["bar\n"])),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Next)),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["baz\n"])),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Previous)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["spam\n"])),
        ])
    })
}

#[test]
fn empty_lines_navigation_line_trimmed() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
foo
bar


spam

baz
"
                .trim()
                .to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Expect(CurrentSelectedTexts(&["foo"])),
            Editor(MoveSelection(Next)),
            Expect(CurrentSelectedTexts(&[""])),
            Editor(MoveSelection(Next)),
            Expect(CurrentSelectedTexts(&[""])),
            Editor(MoveSelection(Next)),
            Expect(CurrentSelectedTexts(&[""])),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&["baz"])),
            Editor(MoveSelection(Previous)),
            Expect(CurrentSelectedTexts(&[""])),
            Editor(MoveSelection(Previous)),
            Expect(CurrentSelectedTexts(&[""])),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&["spam"])),
        ])
    })
}

#[test]
fn visual_select_anchor_change_selection_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("helloWorld fooBar".trim().to_string())),
            Editor(SetSelectionModeWithPriorChange(
                IfCurrentNotFound::LookForward,
                Word,
                Some(PriorChange::EnableSelectionExtension),
            )),
            Expect(CurrentSelectedTexts(&["helloWorld"])),
            App(HandleKeyEvent(key!("l"))),
            Expect(CurrentSelectedTexts(&["helloWorld fooBar"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Expect(CurrentSelectedTexts(&["helloWorld foo"])),
        ])
    })
}

#[test]
fn background_editor_not_in_buffer_list() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::System,
                focus: false,
            }),
            Expect(OpenedFilesCount(0)),
        ])
    })
}

#[test]
fn background_editor_focused_not_in_buffer_list() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::System,
                focus: true,
            }),
            Expect(OpenedFilesCount(0)),
        ])
    })
}

#[test]
fn background_editor_forefront_on_edit() -> anyhow::Result<()> {
    execute_test(|_| {
        Box::new([
            App(HandleKeyEvents(
                keys!("space d f o o : : f o o enter").to_vec(),
            )),
            Expect(OpenedFilesCount(0)),
            WaitForAppMessage(regex!("GlobalSearchFinished")),
            Expect(CurrentComponentTitle(markup_focused_tab(
                " [ ] 🦀 main.rs ",
            ))),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("a a esc").to_vec())),
            Expect(OpenedFilesCount(1)),
        ])
    })
}

#[test]
fn background_editor_user_from_explorer() -> anyhow::Result<()> {
    execute_test(|_| {
        Box::new([
            App(HandleKeyEvents(
                keys!("space ; n d s r c enter enter n d m a i n . r s enter enter").to_vec(),
            )),
            Expect(CurrentComponentTitle(markup_focused_tab(
                " [ ] 🦀 main.rs ",
            ))),
            Expect(OpenedFilesCount(1)),
        ])
    })
}

#[test]
fn background_editor_closing_no_system_buffer() -> anyhow::Result<()> {
    execute_test(|_| {
        Box::new([
            App(OpenSearchPrompt {
                scope: Scope::Global,
                if_current_not_found: IfCurrentNotFound::LookForward,
            }),
            App(HandleKeyEvents(keys!("f o o enter").to_vec())),
            WaitForAppMessage(regex!("GlobalSearchFinished")),
            Expect(CurrentComponentTitle(markup_focused_tab(" [ ] 🦀 foo.rs "))),
            Expect(OpenedFilesCount(0)),
            App(CloseCurrentWindow),
            Expect(OpenedFilesCount(0)),
            Expect(CurrentComponentTitle("[Untitled]".to_string())),
        ])
    })
}

#[test]
fn search_current_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "foo bar test foo bary moss foo bars".to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["foo bar"])),
            Expect(SelectionExtensionEnabled(true)),
            Editor(SearchCurrentSelection(
                IfCurrentNotFound::LookForward,
                Scope::Local,
            )),
            Expect(CurrentSelectedTexts(&["foo bar"])),
            Expect(SelectionExtensionEnabled(false)),
            Expect(PromptHistory(
                PromptHistoryKey::Search,
                ["l/foo bar".to_string()].to_vec(),
            )),
        ])
    })
}

#[test]
fn search_current_selection_history_should_be_prepended_with_l() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("w / o fx".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["w / o"])),
            Editor(SearchCurrentSelection(
                IfCurrentNotFound::LookForward,
                Scope::Local,
            )),
            Expect(CurrentSelectedTexts(&["w / o"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["fx"])),
            App(OpenSearchPrompt {
                scope: Scope::Local,
                if_current_not_found: IfCurrentNotFound::LookForward,
            }),
            Expect(PromptHistory(
                PromptHistoryKey::Search,
                ["l/w \\/ o".to_string()].to_vec(),
            )),
        ])
    })
}

#[test]
fn should_search_backward_if_primary_and_secondary_cursor_swapped() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("  hello world  ".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(SwapCursor),
            App(HandleKeyEvent(key!("s"))), // Word selection mode (Qwerty)
            Expect(CurrentSelectedTexts(&["world"])),
        ])
    })
}

#[test]
fn git_hunk_should_compare_against_buffer_content_not_file_content() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("h e l l o").to_vec())),
            Editor(EnterNormalMode),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                GitHunk(DiffMode::UnstagedAgainstCurrentBranch),
            )),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["hellomod foo;"])),
        ])
    })
}

#[test]
fn should_trim_parent_line_if_not_enough_space() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 20,
                height: 3,
            })),
            Editor(SetContent(
                "
fn main() {
    fn foo() {
        bar();
    }
}
"
                .trim()
                .to_string(),
            )),
            Editor(MatchLiteral("bar".to_string())),
            Expect(CurrentSelectedTexts(&["bar"])),
            Expect(EditorGrid(
                "
[:] 🦀  main.rs
1│fn main() {
3│        █ar();
"
                .trim(),
            )),
        ])
    })
}

#[test]
fn should_prioritize_wrapped_selection_if_no_space_left() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 20,
                height: 2,
            })),
            Editor(SetContent("foofoofoo barbarbar".trim().to_string())),
            Editor(MatchLiteral("bar".to_string())),
            Expect(CurrentSelectedTexts(&["bar"])),
            Expect(EditorGrid(
                "
[:] 🦀  main.rs
↪│█arbarbar"
                    .trim(),
            )),
        ])
    })
}

#[test]
fn hidden_parent_lines_count_should_take_at_most_50_percent_of_render_area() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 20,
                height: 5,
            })),
            Editor(SetContent(
                "
fn foo() {
  fn bar() {
    fn spam() {
        xxx();
        yyy();
    }
  }
}"
                .trim()
                .to_string(),
            )),
            Editor(MatchLiteral("yyy".to_string())),
            Expect(EditorGrid(
                "[:] 🦀  main.rs
1│fn foo() {
2│  fn bar() {
5│        █yy();
6│    }"
                    .trim(),
            )),
        ])
    })
}

#[test]
fn surround_extended_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            App(HandleKeyEvents(keys!(", s m").to_vec())),
            Expect(CurrentComponentContent("(foo bar)")),
        ])
    })
}

#[test]
fn undo_redo_1() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(DeleteWithMovement(Right)),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("")),
            Editor(FineUndo),
            Expect(CurrentComponentContent("bar")),
            Expect(CurrentSelectedTexts(&["bar"])),
            Editor(FineUndo),
            Expect(CurrentComponentContent("foo bar")),
            Expect(CurrentSelectedTexts(&["foo"])),
            Editor(FineRedo),
            Expect(CurrentComponentContent("bar")),
            Expect(CurrentSelectedTexts(&["bar"])),
            Editor(FineRedo),
            Expect(CurrentComponentContent("")),
            Editor(FineUndo),
            Expect(CurrentComponentContent("bar")),
            Expect(CurrentSelectedTexts(&["bar"])),
        ])
    })
}

#[serial]
#[test]
fn undo_redo_should_clear_redo_stack_upon_new_edits() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(DeleteWithMovement(Right)),
            Editor(DeleteWithMovement(Left)),
            Expect(CurrentComponentContent("")),
            Editor(FineUndo),
            Expect(CurrentComponentContent("bar")),
            Expect(CurrentSelectedTexts(&["bar"])),
            Editor(Copy),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContent("barbar")),
            Editor(FineUndo),
            Editor(FineRedo),
            Editor(FineRedo),
            Expect(CurrentComponentContent("barbar")),
        ])
    })
}

#[test]
fn undo_redo_multicursor() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(CursorAddToAllSelections),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvents(keys!("x").to_vec())),
            Expect(CurrentComponentContent("foox barx")),
            Editor(FineUndo),
            Editor(FineRedo),
            Editor(EnterNormalMode),
            // Exiting insert mode restores the Word selection of every cursor
            Expect(CurrentSelectedTexts(&["foox", "barx"])),
        ])
    })
}

#[test]
/// Edits that intersect with its previous edit will be ignored
fn multicursor_intersected_edits() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() { foo() }".to_string())),
            Editor(MatchLiteral("foo()".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(MoveSelectionWithPriorChange(
                Up,
                Some(PriorChange::EnterMultiCursorMode),
            )),
            Expect(CurrentSelectedTexts(&["{ foo() }", "foo()"])),
            Editor(DeleteWithMovement(Right)),
            // Expect the primary cursor is still there
            // And the Deletion of `foo()` is ignored
            Expect(AppGrid(" [:] 🦀  main.rs\n1│fn main█)".to_string())),
        ])
    })
}

#[test]
fn multicursor_insertion_at_same_range_is_not_counted_as_intersected_edits() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fooBar".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["foo", "Bar"])),
            Editor(Change),
            App(HandleKeyEvents(keys!("x y").to_vec())),
            Expect(CurrentComponentContent("xyxy")),
        ])
    })
}

#[test]
fn movement_up() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
foo bar
    spam
baz
tim
"
                .trim()
                .to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(MoveSelection(Last)),
            Expect(CurrentSelectedTexts(&["tim"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(MoveSelection(Up)),
            Expect(CurrentSelectedTexts(&["baz"])),
        ])
    })
}

#[test]
fn movement_down() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
foo bar
spam
    baz
"
                .trim()
                .to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Expect(CurrentSelectedTexts(&["foo"])),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&["spam"])),
        ])
    })
}

#[test]
fn move_line_downward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
foo bar
    spam
    baz
"
                .trim()
                .to_string(),
            )),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Line,
            )),
            Expect(CurrentSelectedTexts(&["foo bar"])),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["spam"])),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["foo bar"])),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["spam"])),
        ])
    })
}

#[test]
fn move_line_upward() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
    spam
    baz
foo bar
hello
"
                .trim()
                .to_string(),
            )),
            Editor(MatchLiteral("foo bar".to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Line,
            )),
            Expect(CurrentSelectedTexts(&["foo bar"])),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["baz"])),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["foo bar"])),
        ])
    })
}

#[test]
fn move_down_from_indented_line_to_last_dedented_line() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("    fo\nb".to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Line,
            )),
            Expect(CurrentSelectedTexts(&["fo"])),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["b"])),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["fo"])),
        ])
    })
}

#[test]
fn delete_forward_last_dedented_lines() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("    fo\nb".to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Line,
            )),
            Expect(CurrentSelectedTexts(&["fo"])),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["b"])),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentSelectedTexts(&["fo"])),
        ])
    })
}

#[test]
fn the_first_line_should_be_selected_when_a_file_is_opened() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Expect(CurrentSelectedTexts(&["mod foo;"])),
        ])
    })
}

#[test]
fn insert_multiwidth_unicode_characters() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("hello world".trim().to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Subword,
                )),
                Expect(CurrentSelectedTexts(&["hello"])),
                Editor(EnterInsertMode(Direction::End)),
                Editor(Insert("仁".to_string())),
                App(HandleKeyEvents(keys!("!").to_vec())),
                Expect(CurrentComponentContent("hello仁! world")),
            ])
        }
    })
}

#[test]
fn go_to_line_number() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo\nbar\nspam".trim().to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Line,
            )),
            App(OpenMoveToIndexPrompt(None)),
            App(HandleKeyEvents(keys!("3 enter").to_vec())),
            Expect(CurrentSelectedTexts(&["spam"])),
        ])
    })
}

#[test]
fn test_search_query_should_not_trim_surrounding_whitespace() -> Result<(), anyhow::Error> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("xfoo foobarfoo foo".trim().to_string())),
            App(OpenSearchPrompt {
                scope: Scope::Local,
                if_current_not_found: IfCurrentNotFound::LookForward,
            }),
            App(HandleKeyEvents(keys!("f o o space enter").to_vec())),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["foo ", "foo "])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Expect(CurrentSelectedTexts(&["xfoo", "foobarfoo"])),
        ])
    })
}

#[test]
fn vertical_movement_sticky_column_position_based_selection_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
spam bar
foo
java script"
                    .to_string(),
            )),
            Editor(MatchLiteral("bar".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Subword)),
            Expect(CurrentSelectedTexts(&["bar"])),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&["foo"])),
            Editor(MoveSelection(Down)),
            // Should be script, because it is the same column as `bar`
            Expect(CurrentSelectedTexts(&["script"])),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["java"])),
            Editor(MoveSelection(Up)),
            Expect(CurrentSelectedTexts(&["foo"])),
            Editor(MoveSelection(Up)),
            // The Left movement should have reset the sticky column
            Expect(CurrentSelectedTexts(&["spam"])),
        ])
    })
}

#[test]
fn vertical_movement_picks_the_same_word_in_a_gap_from_both_directions() -> anyhow::Result<()> {
    // The column is closer to the right word in the first case and tied in the second.
    const CASES: [(&str, &[&str]); 2] =
        [("left    right", &["right"]), ("left     right", &["left"])];
    CASES.into_iter().try_for_each(|(target_line, expected)| {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(format!(
                    "      top\n\n{target_line}\n      bottom"
                ))),
                Editor(MatchLiteral("top".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
                Editor(MoveSelection(Down)),
                Expect(CurrentSelectedTexts(expected)),
                Editor(MoveSelection(Down)),
                Expect(CurrentSelectedTexts(&["bottom"])),
                Editor(MoveSelection(Up)),
                Expect(CurrentSelectedTexts(expected)),
                Editor(MoveSelection(Up)),
                Expect(CurrentSelectedTexts(&["top"])),
            ])
        })
    })
}

#[test]
fn vertical_movement_sticky_column_iter_based_selection_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
spam bar
foo
java script"
                    .to_string(),
            )),
            Editor(MatchLiteral("bar".to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Find {
                    search: Search {
                        mode: LocalSearchConfigMode::Regex(RegexConfig {
                            escaped: false,
                            case_sensitive: false,
                            match_whole_word: false,
                        }),
                        search: "[a-zA-Z]+".to_string(),
                    },
                },
            )),
            Expect(CurrentSelectedTexts(&["bar"])),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&["foo"])),
            Editor(MoveSelection(Down)),
            // Should be script, because it is the same column as `bar`
            Expect(CurrentSelectedTexts(&["script"])),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["java"])),
            Editor(MoveSelection(Up)),
            Expect(CurrentSelectedTexts(&["foo"])),
            Editor(MoveSelection(Up)),
            // The Left movement should have reset the sticky column
            Expect(CurrentSelectedTexts(&["spam"])),
        ])
    })
}

#[test]
fn multicursor_maintain_selections_uses_search_config() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
foo
for
fuor
"
                .trim()
                .to_string(),
            )),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Line,
            )),
            Editor(CursorAddToAllSelections),
            Expect(CurrentSelectedTexts(&["foo", "for", "fuor"])),
            // Keep only selections matching `r/f.o`
            App(HandleKeyEvents(
                keys!("b space i release-b r / f . o enter").to_vec(),
            )),
            Expect(CurrentSelectedTexts(&["foo", "fuor"])),
        ])
    })
}

#[test]
fn line_move_right_back_to_historical_position() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
    foo();
    bar();
}
                "
                .trim()
                .to_string(),
            )),
            Editor(MatchLiteral("bar".to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Line,
            )),
            Expect(CurrentSelectedTexts(&["bar();"])),
            Editor(MoveSelection(Left)),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["fn main() {"])),
            App(MovementHistoryNavigation(
                HistoryNavigationMovement::FineBack,
            )),
            Expect(CurrentSelectedTexts(&["foo();"])),
            App(MovementHistoryNavigation(
                HistoryNavigationMovement::FineBack,
            )),
            Expect(CurrentSelectedTexts(&["bar();"])),
            App(MovementHistoryNavigation(
                HistoryNavigationMovement::FineForward,
            )),
            Expect(CurrentSelectedTexts(&["foo();"])),
            App(MovementHistoryNavigation(
                HistoryNavigationMovement::FineForward,
            )),
            Expect(CurrentSelectedTexts(&["fn main() {"])),
        ])
    })
}

#[test]
fn toggle_line_comment() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello world".to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Line,
            )),
            Editor(ToggleLineComment),
            Expect(CurrentSelectedTexts(&["// hello world"])),
            Expect(CurrentComponentContent("// hello world")),
            Editor(ToggleLineComment),
            Expect(CurrentSelectedTexts(&["hello world"])),
            Expect(CurrentComponentContent("hello world")),
        ])
    })
}

#[test]
fn toggle_line_comment_on_empty_line() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello\n\nworld".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(MoveSelection(Next)),
            Expect(CurrentSelectedTexts(&[""])),
            Editor(ToggleLineComment),
            Expect(CurrentComponentContent("hello\n// \nworld")),
            Editor(ToggleLineComment),
            Expect(CurrentComponentContent("hello\n\nworld")),
            Editor(SetContent("hello\r\n\r\nworld".to_string())),
            Editor(MoveSelection(Next)),
            Editor(ToggleLineComment),
            Expect(CurrentComponentContent("hello\r\n// \r\nworld")),
            // An empty line in the middle of a selection should not be joined with the next line
            Editor(SetContent("    hello\n\n    world".to_string())),
            Editor(SelectAll),
            Editor(ToggleLineComment),
            Expect(CurrentComponentContent("//     hello\n// \n//     world")),
        ])
    })
}

#[test]
fn toggle_line_comment_on_multiline_selections() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
    fn main() {
        bar();
    }
"
                .trim_matches('\n')
                .to_string(),
            )),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::SyntaxNode,
            )),
            Editor(ToggleLineComment),
            Expect(CurrentComponentContent(
                "
    // fn main() {
    //     bar();
    // }
"
                .trim_matches('\n'),
            )),
            Editor(ToggleLineComment),
            Expect(CurrentComponentContent(
                "
    fn main() {
        bar();
    }
"
                .trim_matches('\n'),
            )),
        ])
    })
}

#[test]
fn toggle_block_comment() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello world".to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Line,
            )),
            Editor(ToggleBlockComment),
            Expect(CurrentSelectedTexts(&["/* hello world */"])),
            Expect(CurrentComponentContent("/* hello world */")),
            Editor(ToggleBlockComment),
            Expect(CurrentSelectedTexts(&["hello world"])),
            Expect(CurrentComponentContent("hello world")),
        ])
    })
}

#[serial]
#[test]
fn still_able_to_select_when_cursor_is_beyond_last_char() -> anyhow::Result<()> {
    fn run_test(
        selection_mode: SelectionMode,
        selected_texts: &'static [&'static str],
    ) -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("hello\n".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Line,
                )),
                Editor(MoveSelection(Last)),
                Editor(MoveSelection(Next)),
                Expect(EditorCursorPosition(Position::new(1, 0))),
                Expect(CurrentSelectedTexts(&[""])),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    selection_mode.clone(),
                )),
                Expect(CurrentSelectedTexts(selected_texts)),
            ])
        })
    }
    run_test(Word, &["hello"])?;
    run_test(SyntaxNode, &["hello"])?;
    run_test(Subword, &["hello"])?;
    run_test(Character, &["\n"])?;
    Ok(())
}

#[test]
fn anchor_should_maintain_selection_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "kebab-case camelCase snake_case UPPER_SNAKE_CASE".to_string(),
            )),
            Editor(MatchLiteral("camel".to_string())),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Subword,
            )),
            Expect(CurrentSelectedTexts(&["camel"])),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["camelCase snake"])),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::Word,
            )),
            Expect(CurrentSelectedTexts(&["camelCase snake_case"])),
            Editor(SwapExtensionAnchor),
            Expect(CurrentSelectionMode(SelectionMode::Subword)),
            Editor(MoveSelection(Left)),
            Expect(CurrentSelectedTexts(&["case camelCase snake_case"])),
            Editor(SwapExtensionAnchor),
            Expect(CurrentSelectionMode(SelectionMode::Word)),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&[
                "case camelCase snake_case UPPER_SNAKE_CASE",
            ])),
        ])
    })
}

#[test]
/// When primary selection anchors overlap with hidden parent lines,
/// the primary selection anchors should not be missing.
fn primary_selection_anchor_overlap_with_hidden_parent_line() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            App(TerminalDimensionChanged(crate::app::Dimension {
                height: 6,
                // Set width longer than content so that there's no wrapping
                width: 20,
            })),
            Editor(SetContent(
                "
fn main() {
  first();
  second();
  t();
}
"
                .to_string(),
            )),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                SelectionMode::SyntaxNode,
            )),
            Editor(SwapCursor),
            Expect(AppGrid(
                " [:] 🦀  main.rs
2│fn main() {
5│  t();
6│█
7│"
                .to_string(),
            )),
            Expect(RangeStyleKey(
                "t();",
                Some(StyleKey::UiPrimarySelectionAnchors),
            )),
        ])
    })
}

#[test]
fn global_git_hunk_and_local_git_hunk_should_not_cause_multiple_info_windows_to_be_shown(
) -> anyhow::Result<()> {
    execute_test(|s| {
        let diff_mode = DiffMode::UnstagedAgainstCurrentBranch;

        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("new content".to_string())),
            Editor(Save),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                GitHunk(diff_mode),
            )),
            Expect(ExpectKind::ComponentsOrder(
                [ComponentKind::SuggestiveEditor, ComponentKind::GlobalInfo].to_vec(),
            )),
            App(GetRepoGitHunks(diff_mode)),
            Expect(ExpectKind::ComponentsOrder(
                [
                    ComponentKind::SuggestiveEditor,
                    ComponentKind::QuickfixList,
                    ComponentKind::GlobalInfo,
                ]
                .to_vec(),
            )),
        ])
    })
}

#[test]
fn escaping_quicfix_list_mode_should_not_change_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("memento mori".to_string())),
            Editor(Save),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Expect(CurrentSelectionMode(Line)),
            Expect(CurrentSelectedTexts(&["memento mori"])),
            App(OpenSearchPrompt {
                scope: Scope::Global,
                if_current_not_found: IfCurrentNotFound::LookForward,
            }),
            App(HandleKeyEvents(keys!("m o r i enter").to_vec())),
            WaitForAppMessage(regex!("GlobalSearchFinished")),
            Expect(CurrentGlobalMode(Some(GlobalMode::QuickfixListItem))),
            Expect(CurrentSelectedTexts(&["mori"])),
            App(HandleKeyEvents(keys!("esc").to_vec())),
            Expect(CurrentGlobalMode(None)),
            Expect(CurrentSelectedTexts(&["mori"])),
        ])
    })
}

#[test]
fn first_line_of_multiline_selection_that_is_taller_than_viewport_should_be_at_top_when_aligning_top(
) -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
// padding 1
// padding 2
// padding 3

fn main() {
  this_is_a_long_line_for_testing_wrapping();
  // padding x
  // padding y
  // padding z
  foo { // this line should be at top
    x: 2
    // padding x
    // padding y
    // padding z
    // padding z
    // padding z
    // padding z
    // padding z
    // padding z
    // padding z
  }
}
// padding 4
// padding 5
// padding 6"
                    .to_string(),
            )),
            App(SetGlobalTitle("[Global Title]".to_string())),
            App(TerminalDimensionChanged(Dimension {
                height: 9,
                width: 300,
            })),
            Editor(MatchLiteral("foo".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(AppGrid(
                " [:] 🦀  main.rs
 6│fn main() {
 9│  // padding y
10│  // padding z
11│  █oo { // this line should be at top
12│    x: 2
13│    // padding x
14│    // padding y
 [Global Title]"
                    .to_string(),
            )),
            Editor(AlignViewTop),
            Expect(AppGrid(
                " [:] 🦀  main.rs
 6│fn main() {
11│  █oo { // this line should be at top
12│    x: 2
13│    // padding x
14│    // padding y
15│    // padding z
16│    // padding z
 [Global Title]"
                    .to_string(),
            )),
        ])
    })
}

#[test]
fn last_line_of_multiline_selection_should_be_at_bottom_when_aligning_bottom() -> anyhow::Result<()>
{
    fn run_test(width: usize, height: usize, expected_output: &'static str) -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(
                    "
// padding 1
// padding 2
// padding 3

fn main() {
  this_is_a_long_line_for_testing_wrapping();
  foo {
    x: 2
  } // this line should be at bottom
}
// padding 4
// padding 5
// padding 6"
                        .to_string(),
                )),
                App(SetGlobalTitle("[Global Title]".to_string())),
                App(TerminalDimensionChanged(Dimension { height, width })),
                Editor(MatchLiteral("foo".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
                Editor(AlignViewBottom),
                Expect(AppGrid(expected_output.to_string())),
            ])
        })
    }

    // Case 1: Nothing is wrapped

    run_test(
        300,
        9,
        " [:] 🦀  main.rs
 4│// padding 3
 5│
 6│fn main() {
 7│  this_is_a_long_line_for_testing_wrapping();
 8│  █oo {
 9│    x: 2
10│  } // this line should be at bottom
 [Global Title]",
    )?;

    // Case 2: The long line is wrapped
    run_test(
        30,
        7,
        " [:] 🦀  main.rs
 6│fn main() {
 8│  █oo {
 9│    x: 2
10│  } // this line should be
 ↪│ at bottom
 [Global Title]",
    )?;

    Ok(())
}

#[test]
fn middle_line_of_multiline_selection_should_be_centered_when_aligning_center() -> anyhow::Result<()>
{
    fn run_test(width: usize, height: usize, expected_output: &'static str) -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(
                    "
// padding 1
// padding 2
// padding 3

fn main() {
  this_is_a_long_line_for_testing_wrapping();
  foo {
    x: 2 // this line should be at center
  }
}
// padding 4
// padding 5
// padding 6"
                        .to_string(),
                )),
                App(SetGlobalTitle("[Global Title]".to_string())),
                App(TerminalDimensionChanged(Dimension { height, width })),
                Editor(MatchLiteral("foo".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
                Editor(AlignViewCenter),
                Expect(AppGrid(expected_output.to_string())),
            ])
        })
    }

    // Case 1: Nothing is wrapped

    run_test(
        300,
        9,
        " [:] 🦀  main.rs
 6│fn main() {
 7│  this_is_a_long_line_for_testing_wrapping();
 8│  █oo {
 9│    x: 2 // this line should be at center
10│  }
11│}
12│// padding 4
 [Global Title]",
    )?;

    // Case 2: Some line is wrapped
    run_test(
        30,
        7,
        " [:] 🦀  main.rs
 6│fn main() {
 8│  █oo {
 9│    x: 2 // this line
 ↪│should be at center
10│  }
 [Global Title]",
    )?;

    // Case 3: available height <= height of `foo` node (3 lines):
    //     center the cursor instead of the middle line of the `foo` node

    run_test(
        300,
        5,
        " [:] 🦀  main.rs
 6│fn main() {
 8│  █oo {
 9│    x: 2 // this line should be at center
 [Global Title]",
    )?;

    Ok(())
}

#[test]
fn align_view_should_work_for_extended_selection() -> anyhow::Result<()> {
    fn run_test(dispatch: DispatchEditor, expected_output: &'static str) -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(
                    "
// padding 1
// padding 2
// padding 3

xxx
yyy
zzz

// padding 4
// padding 5
// padding 6"
                        .to_string(),
                )),
                App(TerminalDimensionChanged(Dimension {
                    height: 9,
                    width: 300,
                })),
                Editor(MatchLiteral("xxx".to_string())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
                Editor(EnableSelectionExtension),
                Editor(MoveSelection(Right)),
                Editor(MoveSelection(Right)),
                Expect(CurrentSelectedTexts(&["xxx\nyyy\nzzz"])),
                Editor(dispatch.clone()),
                Expect(AppGrid(expected_output.to_string())),
            ])
        })
    }
    run_test(
        AlignViewTop,
        " [:] 🦀  main.rs
 6│xxx
 7│yyy
 8│█zz
 9│
10│// padding 4
11│// padding 5
12│// padding 6",
    )?;
    run_test(
        AlignViewCenter,
        " [:] 🦀  main.rs
 5│
 6│xxx
 7│yyy
 8│█zz
 9│
10│// padding 4
11│// padding 5",
    )?;
    run_test(
        AlignViewBottom,
        " [:] 🦀  main.rs
 2│// padding 1
 3│// padding 2
 4│// padding 3
 5│
 6│xxx
 7│yyy
 8│█zz",
    )?;
    Ok(())
}

#[serial]
#[test]
fn copy_paste_special_character_in_word_selection_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("│".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Expect(CurrentSelectedTexts(&["│"])),
            Editor(Copy),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContent("││")),
        ])
    })
}

#[serial]
#[test]
fn recalculate_scroll_offset_consider_last_line_of_multiline_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("│".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Expect(CurrentSelectedTexts(&["│"])),
            Editor(Copy),
            Editor(PasteWithMovement(GetGapMovement::Right)),
            Expect(CurrentComponentContent("││")),
        ])
    })
}

#[test]
fn deleting_selection_extended_with_jump() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam chuck".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Expect(CurrentSelectedTexts(&["foo"])),
            // Jump to "spam"
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 20,
                height: 5,
            })),
            Editor(EnableSelectionExtension),
            App(HandleKeyEvents(keys!("m s").to_vec())),
            Expect(CurrentSelectedTexts(&["foo bar spam"])),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("chuck")),
        ])
    })
}

#[test]
fn git_hunk_gutter() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(EnterInsertMode(Direction::End)),
            // Insert one new line
            App(HandleKeyEvents(keys!("enter a l p h a esc").to_vec())),
            // Modify one line
            Editor(MatchLiteral("main".to_string())),
            Editor(DeleteWithMovement(Right)),
            Editor(EnterNormalMode),
            // Delete one line
            Editor(MatchLiteral("println".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(DeleteWithMovement(Left)),
            Editor(EnterNormalMode),
            App(TerminalDimensionChanged(Dimension {
                height: 9,
                width: 20,
            })),
            Expect(EditorGrid(
                r#"[:] 🦀  main.rs
1│mod foo;
2│alpha
3│
4│fn () {
5│    █oo::foo();
6│}
7│"#,
            )),
            Expect(GridCellBackground(
                2,
                1,
                GitGutterStyles::default().insertion,
            )),
            Expect(GridCellBackground(
                4,
                1,
                GitGutterStyles::default().replacement,
            )),
            Expect(GridCellBackground(
                6,
                1,
                GitGutterStyles::default().deletion,
            )),
        ])
    })
}

#[test]
fn delete_empty_line_removed_git_hunk_should_not_crash() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Expect(CurrentComponentContent(
                "mod foo;

fn main() {
    foo::foo();
    println!(\"Hello, world!\");
}
",
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&[""])),
            Editor(DeleteOne),
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                GitHunk(DiffMode::UnstagedAgainstCurrentBranch),
            )),
            Expect(CurrentSelectedTexts(&[""])),
            Editor(DeleteOne),
            Expect(ExpectKind::NoError),
        ])
    })
}

#[test]
fn move_to_hunks_consisting_of_only_a_single_empty_line_and_delete_it() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.gitignore(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            // Insert one new empty line
            Editor(BreakSelection),
            // Expect a new line is inserted at the beginning
            Expect(CurrentComponentContent("\ntarget/\n")),
            // Move to the last line of the file
            Editor(MoveSelection(Last)),
            // Move to the hunk created by the new empty line,
            Editor(SetSelectionMode(
                IfCurrentNotFound::LookForward,
                GitHunk(DiffMode::UnstagedAgainstCurrentBranch),
            )),
            Expect(CurrentSelectedTexts(&[""])),
            // Delete the empty line hunk
            Editor(DeleteOne),
            // Expect the leading new line is deleted
            Expect(CurrentComponentContent("target/\n")),
        ])
    })
}

#[test]
fn git_blame() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(GitBlame),
            Expect(EditorInfoContentMatches(regex!("Commit: [0-9a-f]{40}"))),
            Expect(EditorInfoContentMatches(regex!(r"Author: .+ <[^>]+>"))),
            Expect(EditorInfoContentMatches(regex!(
                r"Date: \d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}"
            ))),
            Expect(EditorInfoContentMatches(regex!("Message: .+"))),
            Expect(EditorInfoContentMatches(regex!("URL: .+"))),
        ])
    })
}

#[test]
fn save_conflict_resolved_by_force_reload() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(TerminalDimensionChanged(Dimension {
                height: 100,
                width: 300,
            })),
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("o u r s enter").to_vec())),
            Shell(
                "sh",
                [
                    "-c".to_string(),
                    format!("echo 'theirs' >> {}", s.main_rs().display_absolute()),
                ]
                .to_vec(),
            ),
            Editor(Save),
            Expect(CurrentComponentTitle(
                "Failed to save src/main.rs: The content of the file is newer.".to_string(),
            )),
            Expect(CompletionDropdownContent("Merge\nForce Save\nForce Reload")),
            App(HandleKeyEvents(keys!("r e l o a d").to_vec())),
            // Expect dropdown info of Force Reload shows the diff of
            // the changes to be made to the EDITOR content
            Expect(CompletionDropdownInfoContent(
                "@@ -1,7 +1,7 @@
-ours
 mod foo;
\u{0020}
 fn main() {
     foo::foo();
     println!(\"Hello, world!\");
 }
+theirs
",
            )),
            App(HandleKeyEvents(keys!("enter").to_vec())),
            Expect(CurrentComponentContentMatches(regex!("theirs"))),
            Expect(Not(Box::new(EditorIsDirty()))),
            Editor(EnterInsertMode(Direction::Start)),
            // Editing and saving again should be fine
            App(HandleKeyEvents(keys!("n e w").to_vec())),
            Editor(Save),
            Expect(CurrentComponentPath(Some(s.main_rs()))),
        ])
    })
}

#[test]
fn save_conflict_resolved_by_force_save() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(TerminalDimensionChanged(Dimension {
                height: 100,
                width: 300,
            })),
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("o u r s enter").to_vec())),
            Shell(
                "sh",
                [
                    "-c".to_string(),
                    format!("echo 'theirs' >> {}", s.main_rs().display_absolute()),
                ]
                .to_vec(),
            ),
            Editor(Save),
            Expect(CurrentComponentTitle(
                "Failed to save src/main.rs: The content of the file is newer.".to_string(),
            )),
            Expect(CompletionDropdownContent("Merge\nForce Save\nForce Reload")),
            App(HandleKeyEvents(keys!("s a v e").to_vec())),
            // Expect dropdown info of Force Save shows the diff of
            // the changes to be made to the SYSTEM content
            Expect(CompletionDropdownInfoContent(
                "@@ -1,7 +1,7 @@
+ours
 mod foo;
\u{0020}
 fn main() {
     foo::foo();
     println!(\"Hello, world!\");
 }
-theirs
",
            )),
            App(HandleKeyEvents(keys!("enter").to_vec())),
            Expect(CurrentComponentContentMatches(regex!("ours"))),
            // Editing and saving again should be fine
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("n e w").to_vec())),
            Editor(Save),
            Expect(CurrentComponentPath(Some(s.main_rs()))),
        ])
    })
}

#[test]
fn save_conflict_resolved_by_3_way_merge() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(TerminalDimensionChanged(Dimension {
                height: 100,
                width: 300,
            })),
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("o u r s enter").to_vec())),
            Shell(
                "sh",
                [
                    "-c".to_string(),
                    format!("echo 'theirs' >> {}", s.main_rs().display_absolute()),
                ]
                .to_vec(),
            ),
            Editor(Save),
            Expect(CurrentComponentTitle(
                "Failed to save src/main.rs: The content of the file is newer.".to_string(),
            )),
            Expect(CompletionDropdownContent("Merge\nForce Save\nForce Reload")),
            App(HandleKeyEvents(keys!("m e r g e enter").to_vec())),
            Expect(CurrentComponentContentMatches(regex!("(?s)ours.*theirs"))),
            // Editing and saving again should be fine
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("n e w").to_vec())),
            Editor(Save),
            Expect(CurrentComponentPath(Some(s.main_rs()))),
        ])
    })
}

#[test]
fn gracefully_reload_buffer_when_there_is_conflict() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(TerminalDimensionChanged(Dimension {
                height: 100,
                width: 300,
            })),
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(EnterInsertMode(Direction::Start)),
            App(HandleKeyEvents(keys!("o u r s enter").to_vec())),
            Shell(
                "sh",
                [
                    "-c".to_string(),
                    format!("echo 'theirs' >> {}", s.main_rs().display_absolute()),
                ]
                .to_vec(),
            ),
            Editor(ReloadFile { force: false }),
            Expect(CurrentComponentTitle(
                "Failed to save src/main.rs: The content of the file is newer.".to_string(),
            )),
        ])
    })
}

#[test]
fn search_prompt_should_show_words_within_file_as_suggestions() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(TerminalDimensionChanged(Dimension {
                height: 100,
                width: 300,
            })),
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("snake_case kebab-case camelCase".to_string())),
            App(OpenSearchPrompt {
                scope: Scope::Local,
                if_current_not_found: IfCurrentNotFound::LookForward,
            }),
            // The suggested words should include snake_case, kebab-case and camelCase
            Expect(ExpectKind::CompletionDropdownContent(
                "
camelCase
kebab-case
snake_case
"
                .trim(),
            )),
        ])
    })
}

#[test]
fn last_wrapped_line_with_trailing_newline_char() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam baz\n".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            App(TerminalDimensionChanged(Dimension {
                height: 10,
                width: 300,
            })),
            // Expect Line 2 is present due to the trailing newline char
            Expect(AppGrid(
                " [:] 🦀  main.rs
1│█oo bar spam baz
2│"
                .to_string(),
            )),
            // Decrease the rendering area to induce text wrapping
            App(TerminalDimensionChanged(Dimension {
                height: 10,
                width: 17,
            })),
            Expect(AppGrid(
                " [:] 🦀  main.rs
1│█oo bar spam
↪│baz
2│"
                .to_string(),
            )),
        ])
    })
}

#[test]
fn align_view_with_cursor_direction_end_and_selection_exceeds_viewport_height() -> anyhow::Result<()>
{
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
fn main() {
    x();
    y();
    z();
    a();
    b();
    c();
    d();
} // last line
"
                .to_string(),
            )),
            Editor(MatchLiteral("fn".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            App(TerminalDimensionChanged(Dimension {
                height: 7,
                width: 300,
            })),
            Editor(SwapCursor),
            Editor(AlignViewTop),
            // Expect the cursor is not gone
            Expect(AppGrid(
                " [:] 🦀  main.rs
 2│fn main() {
10│█ // last line
11│"
                .to_string(),
            )),
        ])
    })
}

#[test]
fn files_longer_than_65535_lines() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.gitignore(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                (0..65536).map(|i| format!("Line {}", i + 1)).join("\n"),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            App(TerminalDimensionChanged(Dimension {
                height: 7,
                width: 300,
            })),
            Editor(MoveSelection(Last)),
            Expect(AppGrid(
                " [:] 🙈  .gitignore
65535│Line 65535
65536│█ine 65536"
                    .to_string(),
            )),
        ])
    })
}

#[test]
fn delete_until_no_more_meaningful_selection_should_not_stuck() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.gitignore(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("a = hello()".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(DeleteWithMovement(Right)),
            Editor(DeleteWithMovement(Right)),
            Expect(CurrentComponentContent("()")),
            Expect(CurrentSelectedTexts(&["("])),
        ])
    })
}

#[test]
fn entering_normal_mode_from_insert_mode_in_scratch_buffer() -> anyhow::Result<()> {
    execute_test(move |_| {
        Box::new([
            Expect(CurrentComponentTitle("[Untitled]".to_string())),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvent(key!("esc"))),
            Expect(CurrentMode(Mode::Normal)),
        ])
    })
}

#[test]
fn align_selections() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.gitignore(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                "
1)
2)
10)
"
                .to_string(),
            )),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(CursorAddToAllSelections),
            Editor(AlignSelections(Direction::End)),
            Expect(CurrentComponentContent(
                "
 1)
 2)
10)
",
            )),
            Expect(CurrentSelectedTexts(&["1)", "2)", "10)"])),
            Editor(AlignSelections(Direction::Start)),
            Expect(CurrentComponentContent(
                "
 1)
 2)
 10)
",
            )),
            Expect(CurrentSelectedTexts(&["1)", "2)", "10)"])),
        ])
    })
}

#[test]
fn swap_with_intersecting_selections_should_not_elongate_selections() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.gitignore(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("1.0".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Next)),
            Editor(MoveSelection(Next)),
            Expect(CurrentComponentContent(".01")),
            Editor(MoveSelection(Previous)),
            Editor(MoveSelection(Previous)),
            Expect(CurrentComponentContent("1.0")),
        ])
    })
}

#[test]
fn swap_extended_word_selection() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.gitignore(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["foo bar"])),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["foo bar"])),
            Expect(CurrentComponentContent("spam foo bar")),
            Editor(MoveSelection(Left)),
            Expect(CurrentComponentContent("foo bar spam")),
            Expect(CurrentSelectedTexts(&["foo bar"])),
        ])
    })
}

#[test]
fn swap_extended_syntax_node_selection() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn f(x:X, y:Y, z:Z) {}".to_string())),
            Editor(MatchLiteral("x:X".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["x:X, y:Y"])),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Right)),
            Expect(CurrentComponentContent("fn f(z:Z, x:X, y:Y) {}")),
            Expect(CurrentSelectedTexts(&["x:X, y:Y"])),
            Expect(CurrentRangeAndInitialRange(
                (CharIndex(15)..CharIndex(18)).into(),
                Some((CharIndex(10)..CharIndex(13)).into()),
            )),
            Editor(MoveSelection(Left)),
            Expect(CurrentComponentContent("fn f(x:X, y:Y, z:Z) {}")),
        ])
    })
}

#[test]
fn swap_extended_syntax_node_selection_till_last_and_first() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn f(x:X, y:Y, z:Z, a:A) {}".to_string())),
            Editor(MatchLiteral("x:X".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["x:X, y:Y"])),
            Editor(EnterSwapMode),
            Editor(MoveSelection(Last)),
            Expect(CurrentComponentContent("fn f(z:Z, a:A, x:X, y:Y) {}")),
            Expect(CurrentSelectedTexts(&["x:X, y:Y"])),
            Expect(CurrentRangeAndInitialRange(
                (CharIndex(20)..CharIndex(23)).into(),
                Some((CharIndex(15)..CharIndex(18)).into()),
            )),
            Editor(MoveSelection(First)),
            Expect(CurrentComponentContent("fn f(x:X, y:Y, z:Z, a:A) {}")),
        ])
    })
}

#[test]
fn test_paste_mol() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            Editor(MatchLiteral("bar".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            App(HandleKeyEvents(keys!("c release-c v l release-v").to_vec())),
            Expect(CurrentSelectedTexts(&["bar"])),
            Expect(CurrentComponentContent("foo bar bar spam")),
        ])
    })
}

#[test]
fn release_key_events_should_not_affect_jump_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar".to_string())),
            Editor(SetRectangle(Rectangle {
                origin: Position::default(),
                width: 100,
                height: 1,
            })),
            Expect(JumpChars(&[])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(ShowJumps {
                use_current_selection_mode: false,
                prior_change: None,
                landing_action: JumpLandingAction::MoveSelection,
            }),
            Expect(JumpChars(&['f', 'b'])),
            App(HandleKeyEvent(key!("release-b"))),
            // Expect nothing happens
            Expect(JumpChars(&['f', 'b'])),
        ])
    })
}

#[test]
fn delete_one_extended_selection() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["foo bar"])),
            Editor(DeleteOne),
            Expect(CurrentComponentContent(" spam")),
        ])
    })
}

#[test]
fn cut_one_extended_selection() -> anyhow::Result<()> {
    // Regression test for https://github.com/ki-editor/ki-editor/issues/1597
    // Cut One with an extended selection should copy AND delete the entire extended selection.
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("abc\ndef".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Line)),
            Editor(EnableSelectionExtension),
            Editor(MoveSelection(Down)),
            Expect(CurrentSelectedTexts(&["abc\ndef"])),
            Editor(CutOne),
            // Both lines should be deleted, not just the last one
            Expect(CurrentComponentContent("")),
            // The clipboard should contain the full extended selection
            Editor(ReplaceWithCopiedText { cut: false }),
            Expect(CurrentComponentContent("abc\ndef")),
        ])
    })
}

#[test]
fn handle_repeated_arrow_keys_in_insert_mode() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fooz".to_string())),
            Editor(MatchLiteral("fooz".to_owned())),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvents(
                keys!("repeat-left repeat-left repeat-left").to_vec(),
            )),
            Expect(ExpectKind::EditorCursorPosition(Position::new(0, 1))),
        ])
    })
}

#[serial]
#[test]
fn paste_vertically() -> anyhow::Result<()> {
    fn run_test(direction: Direction, expected: &'static str) -> anyhow::Result<()> {
        execute_test(move |s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(
                    "
// foo
fn x() {
   let y = Z {
       a: A
   };
}
"
                    .to_string(),
                )),
                Editor(MatchLiteral("foo".to_owned())),
                Editor(Copy),
                Editor(MatchLiteral("let".to_owned())),
                Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
                Editor(PasteVertically(direction.clone())),
                Expect(CurrentComponentContent(expected)),
                Expect(CurrentSelectedTexts(&["foo"])),
            ])
        })
    }
    run_test(
        Direction::End,
        "
// foo
fn x() {
   let y = Z {
       a: A
   };
   foo
}
",
    )?;
    run_test(
        Direction::Start,
        "
// foo
fn x() {
   foo
   let y = Z {
       a: A
   };
}
",
    )
}

#[test]
fn specific_actions_should_populate_kill_ring() -> anyhow::Result<()> {
    fn test(action: DispatchEditor) -> Result<(), anyhow::Error> {
        execute_test(move |s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("foo bar spam".to_string())),
                Editor(MatchLiteral("foo".to_owned())),
                Editor(action.clone()),
                Editor(EnterNormalMode),
                Editor(ReplaceWithPreviousCopiedText),
                Expect(CurrentSelectedTexts(&["foo"])),
            ])
        })
    }
    test(DispatchEditor::DeleteOne)?;
    test(DispatchEditor::Change)?;
    test(DispatchEditor::DeleteWithMovement(Right))?;
    Ok(())
}

#[test]
fn copy_should_populate_kill_ring() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo bar spam".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Expect(CurrentSelectedTexts(&["foo"])),
            Editor(Copy),
            Editor(MoveSelection(Right)),
            Expect(CurrentSelectedTexts(&["bar"])),
            Editor(ReplaceWithPreviousCopiedText),
            Expect(CurrentComponentContent("foo foo spam")),
            Expect(CurrentSelectedTexts(&["foo"])),
        ])
    })
}

#[test]
fn add_cursor_to_all_selections_should_not_toggle_reveal_if_all_cursors_are_within_view(
) -> anyhow::Result<()> {
    fn run_test(height: usize, expected_reveal: Option<Reveal>) -> anyhow::Result<()> {
        execute_test(move |s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(
                    ["foo", "bar spam", "", "", "chan", "bar zam"].join("\n"),
                )),
                Editor(SetRectangle(Rectangle {
                    origin: Position::new(0, 0),
                    width: 20,
                    height,
                })),
                Editor(MatchLiteral("bar".to_string())),
                Editor(CursorAddToAllSelections),
                Expect(CurrentReveal(expected_reveal.clone())),
            ])
        })
    }
    run_test(5, None)?;
    run_test(4, Some(Reveal::Cursor))?;
    Ok(())
}

#[test]
fn coarse_undo_redo_with_basic_text_insertion() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello world ".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, LineFull)),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvents(keys!("a b c").to_vec())),
            Expect(CurrentComponentContent("hello world abc")),
            Editor(DispatchEditor::CoarseUndo),
            Expect(CurrentComponentContent("hello world ")),
            Editor(DispatchEditor::CoarseRedo),
            Expect(CurrentComponentContent("hello world abc")),
            Editor(DispatchEditor::FineUndo),
            Expect(CurrentComponentContent("hello world ab")),
            Editor(DispatchEditor::FineRedo),
            Expect(CurrentComponentContent("hello world abc")),
        ])
    })
}

#[test]
/// Only typing should be treated as Fine actions
fn coarse_undo_redo_with_insert_mode_actions() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello world ".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, LineFull)),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvents(keys!("a b c").to_vec())),
            Expect(CurrentComponentContent("hello world abc")),
            Editor(DeleteWordBackward { short: false }),
            Expect(CurrentComponentContent("hello world")),
            Editor(CoarseUndo),
            Expect(CurrentComponentContent("hello world abc")),
        ])
    })
}

#[test]
fn each_coarse_undo_or_redo_should_only_reparse_the_syntax_tree_once() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("hello world ".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, LineFull)),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvents(keys!("a b c").to_vec())),
            Expect(CurrentComponentContent("hello world abc")),
            Expect(ExpectKind::CurrentTreeReparsedCount(0)),
            Editor(CoarseUndo),
            Expect(CurrentComponentContent("hello world ")),
            // Expect the reparsed count is only incremented by one
            Expect(ExpectKind::CurrentTreeReparsedCount(1)),
            Editor(CoarseRedo),
            Expect(CurrentComponentContent("hello world abc")),
            // Expect the reparsed count is only incremented by one
            Expect(ExpectKind::CurrentTreeReparsedCount(2)),
        ])
    })
}

#[test]
fn syntax_tree_should_be_reparsed_after_coarse_undo_or_redo() -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fn main() {}\nhello world".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Editor(Indent),
            Expect(CurrentComponentContent("    fn main() {}\nhello world")),
            Editor(CoarseUndo),
            Expect(CurrentComponentContent("fn main() {}\nhello world")),
            Expect(CurrentSelectedTexts(&["fn main() {}"])),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["fn main() {}"])),
            Editor(CoarseRedo),
            Expect(CurrentComponentContent("    fn main() {}\nhello world")),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, SyntaxNode)),
            Expect(CurrentSelectedTexts(&["fn main() {}"])),
        ])
    })
}

#[test]
fn coarse_undo_redo_should_not_group_insertions_iniated_in_different_insert_session(
) -> anyhow::Result<()> {
    execute_test(move |s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("foo ".to_string())),
            Editor(EnterInsertMode(Direction::End)),
            // Insert Session one
            App(HandleKeyEvents(keys!("a b c esc").to_vec())),
            Editor(EnterInsertMode(Direction::End)),
            // Insert Session two
            App(HandleKeyEvents(keys!("space d e f esc").to_vec())),
            Expect(CurrentComponentContent("foo abc def")),
            Editor(CoarseUndo),
            Expect(CurrentComponentContent("foo abc")),
            Editor(CoarseRedo),
            Expect(CurrentComponentContent("foo abc def")),
        ])
    })
}

fn editor_rectangle(width: usize, height: usize) -> Rectangle {
    Rectangle {
        origin: Position::default(),
        width,
        height,
    }
}

/// Puts the cursor on the last visible line of a 15-line-tall editor, then
/// shrinks the editor (like opening a keymap legend does), which re-centres
/// the view on the cursor. `steps` run while the editor is shrunk.
fn run_shrink_then_restore_test(
    steps: fn() -> Vec<Step>,
    expected_scroll_offset_after_restore: ExpectKind,
) -> anyhow::Result<()> {
    execute_test(move |s| {
        [
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent(
                (1..=40).map(|line| format!("l{line}\n")).collect(),
            )),
            Editor(SetRectangle(editor_rectangle(40, 15))),
            Editor(SelectLineAt(13)),
            Expect(CurrentScrollOffset(0)),
            Editor(SetRectangle(editor_rectangle(40, 5))),
            Expect(CurrentScrollOffset(12)),
        ]
        .into_iter()
        .chain(steps())
        .chain([
            Editor(SetRectangle(editor_rectangle(40, 15))),
            Expect(expected_scroll_offset_after_restore.clone()),
        ])
        .collect_vec()
        .into_boxed_slice()
    })
}

#[test]
fn scroll_offset_is_restored_when_shrunk_rectangle_returns_to_original() -> anyhow::Result<()> {
    run_shrink_then_restore_test(Vec::new, CurrentScrollOffset(0))
}

#[test]
fn scroll_offset_is_restored_when_cursor_moves_but_stays_visible_in_original_view(
) -> anyhow::Result<()> {
    run_shrink_then_restore_test(
        || vec![Editor(SelectLineAt(12)), Expect(CurrentScrollOffset(12))],
        CurrentScrollOffset(0),
    )
}

#[test]
fn scroll_offset_is_not_restored_if_doing_so_would_hide_the_cursor() -> anyhow::Result<()> {
    // Line 14 is visible in the shrunk view (scroll offset unchanged),
    // but would be hidden at the original scroll offset of 0.
    run_shrink_then_restore_test(
        || vec![Editor(SelectLineAt(14)), Expect(CurrentScrollOffset(12))],
        CurrentScrollOffset(12),
    )
}

#[test]
fn scroll_offset_is_not_restored_after_cursor_jumps_out_of_view() -> anyhow::Result<()> {
    run_shrink_then_restore_test(
        || {
            vec![
                Editor(SelectLineAt(30)),
                Expect(Not(Box::new(CurrentScrollOffset(12)))),
            ]
        },
        Not(Box::new(CurrentScrollOffset(0))),
    )
}

#[test]
fn scroll_offset_is_not_restored_after_user_scrolls() -> anyhow::Result<()> {
    run_shrink_then_restore_test(
        || vec![Editor(SetScrollOffset(10))],
        CurrentScrollOffset(10),
    )
}

#[test]
fn scroll_offset_is_not_restored_after_user_switches_view_alignment() -> anyhow::Result<()> {
    run_shrink_then_restore_test(
        || vec![Editor(SwitchViewAlignment), Expect(CurrentScrollOffset(13))],
        CurrentScrollOffset(13),
    )
}

#[test]
fn scroll_offset_is_restored_after_stacked_shrinks() -> anyhow::Result<()> {
    run_shrink_then_restore_test(
        || {
            vec![
                Editor(SetRectangle(editor_rectangle(40, 3))),
                Editor(SetRectangle(editor_rectangle(40, 5))),
            ]
        },
        CurrentScrollOffset(0),
    )
}

#[test]
fn remembered_scroll_offset_is_forgotten_after_unrelated_resize() -> anyhow::Result<()> {
    // A width change (e.g. a terminal resize) means the original rectangle is gone,
    // so returning to it later must not restore a stale scroll offset.
    run_shrink_then_restore_test(
        || {
            vec![
                Editor(SetRectangle(editor_rectangle(50, 15))),
                Expect(CurrentScrollOffset(12)),
            ]
        },
        CurrentScrollOffset(12),
    )
}

#[test]
fn enter_normal_mode_restores_selection_unit() -> anyhow::Result<()> {
    let run_test = |selection_mode: SelectionMode,
                    expected_content: &'static str,
                    expected_selection: &'static [&'static str]| {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("  fooBar spam\nhello world".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    selection_mode.clone(),
                )),
                Editor(EnterInsertMode(Direction::End)),
                App(HandleKeyEvents(keys!("x").to_vec())),
                Editor(EnterNormalMode),
                Expect(CurrentComponentContent(expected_content)),
                Expect(CurrentSelectedTexts(expected_selection)),
            ])
        })
    };
    run_test(Subword, "  fooxBar spam\nhello world", &["foox"])?;
    run_test(Word, "  fooBarx spam\nhello world", &["fooBarx"])?;
    // BigWord initially selects the leading whitespace, so `x` is inserted before `fooBar`
    run_test(BigWord, "  xfooBar spam\nhello world", &["xfooBar"])?;
    run_test(Line, "  fooBar spamx\nhello world", &["fooBar spamx"])?;
    run_test(LineFull, "  fooBar spam\nxhello world", &["xhello world"])?;

    // Other selection modes select only the character before the cursor
    run_test(Character, " x fooBar spam\nhello world", &["x"])?;
    run_test(
        SelectionMode::Find {
            search: Search {
                mode: LocalSearchConfigMode::default(),
                search: "foob".to_string(),
            },
        },
        "  fooBxar spam\nhello world",
        &["x"],
    )?;
    Ok(())
}

#[test]
fn enter_normal_mode_does_not_restore_selection_unit_away_from_cursor() -> anyhow::Result<()> {
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("fooBar".to_string())),
            Editor(SetSelectionMode(IfCurrentNotFound::LookForward, Word)),
            Editor(EnterInsertMode(Direction::End)),
            App(HandleKeyEvents(keys!("enter space space").to_vec())),
            Editor(EnterNormalMode),
            Expect(CurrentComponentContent("fooBar\n  ")),
            Expect(CurrentSelectedTexts(&[" "])),
        ])
    })
}

#[test]
fn go_to_line_places_cursor_at_first_non_whitespace_character() -> anyhow::Result<()> {
    let expected_position = Position::new(1, 2);
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("first\n  second\nthird".to_string())),
            Editor(GoToLine(expected_position.line)),
            Expect(EditorCursorPosition(expected_position)),
        ])
    })
}

#[test]
fn go_to_line_beyond_last_line_clamps_to_last_line() -> anyhow::Result<()> {
    let expected_position = Position::new(2, 0);
    execute_test(|s| {
        Box::new([
            App(OpenFile {
                path: s.main_rs(),
                owner: BufferOwner::User,
                focus: true,
            }),
            Editor(SetContent("first\nsecond\nthird".to_string())),
            Editor(GoToLine(100)),
            Expect(EditorCursorPosition(expected_position)),
        ])
    })
}
