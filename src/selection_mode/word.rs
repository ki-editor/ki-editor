use ropey::Rope;

use crate::{components::editor::IfCurrentNotFound, selection::CharIndex};

use super::{ByteRange, PositionBasedSelectionMode};

pub struct Word;

fn find_word_start(rope: &Rope, current: CharIndex, is_word: impl Fn(char) -> bool) -> CharIndex {
    // Create a reverse range from current.0 down to 1 (not including 0)
    for i in (1..=current.0).rev() {
        let prev_char = rope.char(i - 1);
        if !is_word(prev_char) {
            return CharIndex(i);
        }
    }
    // If we've examined all characters to the start, return index 0
    CharIndex(0)
}

fn find_word_end(
    rope: &Rope,
    current: CharIndex,
    last_char_index: CharIndex,
    is_word: impl Fn(char) -> bool,
) -> CharIndex {
    // Create a range from current.0+1 to last_char_index.0
    for i in (current.0 + 1)..=last_char_index.0 {
        let char = rope.char(i);
        if !is_word(char) {
            return CharIndex(i - 1);
        }
    }
    // If we've examined all characters to the end, return the last index
    last_char_index
}

impl PositionBasedSelectionMode for Word {
    fn get_current_meaningful_selection_by_cursor(
        &self,
        buffer: &crate::buffer::Buffer,
        cursor_char_index: CharIndex,
        if_current_not_found: IfCurrentNotFound,
    ) -> anyhow::Result<Option<ByteRange>> {
        get_current_word_by_cursor(true, buffer, cursor_char_index, if_current_not_found)
    }

    fn get_current_selection_by_cursor(
        &self,
        buffer: &crate::buffer::Buffer,
        cursor_char_index: CharIndex,
        if_current_not_found: IfCurrentNotFound,
    ) -> anyhow::Result<Option<ByteRange>> {
        get_current_word_by_cursor(false, buffer, cursor_char_index, if_current_not_found)
    }

    /// First word of the current line (similar to Character mode),
    /// instead of the first word of the buffer.
    fn first(
        &self,
        params: &super::SelectionModeParams,
    ) -> anyhow::Result<Option<crate::selection::Selection>> {
        word_of_current_line(self, params, IfCurrentNotFound::LookForward)
    }

    /// Last word of the current line (similar to Character mode),
    /// instead of the last word of the buffer.
    fn last(
        &self,
        params: &super::SelectionModeParams,
    ) -> anyhow::Result<Option<crate::selection::Selection>> {
        word_of_current_line(self, params, IfCurrentNotFound::LookBackward)
    }

    fn process_paste_gap(
        &self,
        _: &super::SelectionModeParams,
        prev_gap: Option<String>,
        next_gap: Option<String>,
        _: &crate::components::editor::Direction,
    ) -> String {
        process_paste_gap(prev_gap, next_gap)
    }
}

/// Returns the first (`LookForward`) or last (`LookBackward`) word of the line
/// where the cursor is, or `None` if that line has no word.
fn word_of_current_line(
    word: &Word,
    params: &super::SelectionModeParams,
    if_current_not_found: IfCurrentNotFound,
) -> anyhow::Result<Option<crate::selection::Selection>> {
    let buffer = params.buffer;
    let cursor = params
        .current_selection
        .to_char_index(params.cursor_direction);
    let line_range = buffer.line_to_char_range(buffer.char_to_line(cursor)?)?;
    let search_from = match if_current_not_found {
        IfCurrentNotFound::LookForward => line_range.start,
        IfCurrentNotFound::LookBackward => line_range.end - 1,
    };
    word.get_current_meaningful_selection_by_cursor(buffer, search_from, if_current_not_found)?
        .map(|byte_range| byte_range.to_selection(buffer, params.current_selection))
        .transpose()
        .map(|selection| {
            selection.filter(|selection| {
                let range = selection.range();
                line_range.start <= range.start && range.end <= line_range.end
            })
        })
}

pub fn process_paste_gap(prev_gap: Option<String>, next_gap: Option<String>) -> String {
    match (prev_gap, next_gap) {
        (None, None) => String::default(),
        (None, Some(gap)) | (Some(gap), None) => gap,
        (Some(prev_gap), Some(next_gap)) => {
            let trim = |s: String| {
                s.trim_end_matches('\n')
                    .trim_start_matches('\n')
                    .to_string()
            };
            let prev_gap = trim(prev_gap);
            let next_gap = trim(next_gap);
            if prev_gap.chars().count() > next_gap.chars().count() {
                prev_gap
            } else {
                next_gap
            }
        }
    }
}

fn is_word(char: char) -> bool {
    char.is_alphanumeric() || char == '_' || char == '-'
}

fn is_symbol(char: char) -> bool {
    !is_word(char) && !char.is_whitespace()
}

fn get_current_word_by_cursor(
    skip_symbols: bool,
    buffer: &crate::buffer::Buffer,
    cursor_char_index: crate::selection::CharIndex,
    if_current_not_found: IfCurrentNotFound,
) -> anyhow::Result<Option<super::ByteRange>> {
    let Some(last_char_index) = buffer.last_char_index() else {
        return Ok(None);
    };

    let is_target = |char: char| {
        if skip_symbols {
            is_word(char)
        } else {
            is_word(char) || is_symbol(char)
        }
    };

    let cursor_char_index = cursor_char_index.min(last_char_index);

    let current = {
        let mut current = cursor_char_index;
        loop {
            if (CharIndex(0)..=last_char_index).contains(&current) {
                if is_target(buffer.char(current)?) {
                    break current;
                } else {
                    match if_current_not_found {
                        IfCurrentNotFound::LookForward if current < last_char_index => {
                            current = current + 1;
                        }
                        IfCurrentNotFound::LookBackward if current > CharIndex(0) => {
                            current = current - 1;
                        }
                        _ => break current,
                    }
                }
            } else {
                return Ok(None);
            }
        }
    };

    let rope = buffer.rope();
    if !is_target(rope.char(current.0)) {
        return Ok(None);
    }

    // Handle single symbol case
    if !skip_symbols && is_symbol(rope.char(current.0)) {
        let current_byte = rope.try_char_to_byte(current.0)?;
        return Ok(Some(ByteRange::new(current_byte..current_byte + 1)));
    }

    // Find word boundaries
    let start = find_word_start(rope, current, is_word);
    let end = find_word_end(rope, current, last_char_index, is_word) + 1;

    // Validate results
    debug_assert!(is_word(rope.char(current.0)));
    debug_assert!(is_word(rope.char(start.0)));
    debug_assert!(is_word(rope.char((end - 1).0)));

    Ok(Some(ByteRange::new(
        rope.try_char_to_byte(start.0)?..rope.try_char_to_byte(end.0)?,
    )))
}

#[cfg(test)]
mod test_word {
    use crate::buffer::BufferOwner;
    use crate::components::editor::Movement;

    use crate::keymap_override::jump::JumpLandingAction;
    use crate::selection::SelectionMode;
    use crate::selection_mode::GetGapMovement;
    use crate::test_app::*;

    use super::*;

    use serial_test::serial;

    #[test]
    fn first_last_stay_on_current_line() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(
                    "alpha beta\n  (gamma delta);\nepsilon".to_string(),
                )),
                Editor(MatchLiteral("delta".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                Editor(MoveSelection(Movement::First)),
                Expect(CurrentSelectedTexts(&["gamma"])),
                Editor(MoveSelection(Movement::Last)),
                Expect(CurrentSelectedTexts(&["delta"])),
            ])
        })
    }

    #[test]
    fn current_no_skip_symbols() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(".red".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                Expect(CurrentSelectedTexts(&["."])),
            ])
        })
    }

    #[test]
    fn up_down_no_skip_symbols() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent(".foo\n=bar\n+spam".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                Expect(CurrentSelectedTexts(&["."])),
                Editor(MoveSelection(Down)),
                Expect(CurrentSelectedTexts(&["="])),
                Editor(MoveSelection(Down)),
                Expect(CurrentSelectedTexts(&["+"])),
                Editor(MoveSelection(Up)),
                Expect(CurrentSelectedTexts(&["="])),
                Editor(MoveSelection(Up)),
                Expect(CurrentSelectedTexts(&["."])),
            ])
        })
    }

    #[test]
    fn jump_no_skip_symbols() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("foo ?bar:spam".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                App(TerminalDimensionChanged(crate::app::Dimension {
                    height: 3,
                    width: 50,
                })),
                Editor(ShowJumps {
                    use_current_selection_mode: true,
                    prior_change: None,
                    landing_action: JumpLandingAction::MoveSelection,
                }),
                Expect(JumpChars(&['f', '?', 'b', ':', 's'])),
            ])
        })
    }

    #[test]
    fn gapless_delete_no_skip_symbols() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("foo.bar.spam".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                Expect(CurrentSelectedTexts(&["foo"])),
                Editor(DeleteWithMovement(Next)),
                Expect(CurrentSelectedTexts(&["."])),
            ])
        })
    }

    #[test]
    fn delete_skip_symbols() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("foo.bar.spam".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                Expect(CurrentSelectedTexts(&["foo"])),
                Editor(DeleteWithMovement(Right)),
                Expect(CurrentSelectedTexts(&["bar"])),
                Expect(CurrentComponentContent("bar.spam")),
            ])
        })
    }

    #[test]
    fn empty_buffer_should_not_be_word_selectable() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("".to_string())),
                Expect(CurrentSelectionMode(SelectionMode::Line)),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                // Expect selection mode not changed because there is zero possible selection
                Expect(CurrentSelectionMode(SelectionMode::Line)),
                Expect(CurrentSelectedTexts(&[""])),
                Editor(MoveSelection(Left)),
                Expect(CurrentSelectedTexts(&[""])),
                Editor(MoveSelection(Right)),
                Expect(CurrentSelectedTexts(&[""])),
            ])
        })
    }

    #[serial]
    #[test]
    fn paste_forward_with_gap() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("fooFoo barBar\nspamSpam".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                Editor(MoveSelection(Right)),
                Expect(CurrentSelectedTexts(&["barBar"])),
                Editor(Copy),
                Editor(PasteWithMovement(GetGapMovement::Right)),
                Expect(CurrentComponentContent("fooFoo barBar barBar\nspamSpam")),
            ])
        })
    }

    #[serial]
    #[test]
    fn paste_backward_with_gap() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("fooFoo barBar\nspamSpam".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                Editor(MoveSelection(Right)),
                Expect(CurrentSelectedTexts(&["barBar"])),
                Editor(Copy),
                Editor(SwapCursor),
                Editor(PasteWithMovement(GetGapMovement::Right)),
                Expect(CurrentComponentContent("fooFoo barBar barBar\nspamSpam")),
            ])
        })
    }

    #[test]
    fn next_previous_include_symbol() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("foo$bar#baz".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                Expect(CurrentSelectedTexts(&["foo"])),
                Editor(MoveSelection(Next)),
                Expect(CurrentSelectedTexts(&["$"])),
                Editor(MoveSelection(Next)),
                Expect(CurrentSelectedTexts(&["bar"])),
                Editor(MoveSelection(Next)),
                Expect(CurrentSelectedTexts(&["#"])),
                Editor(MoveSelection(Next)),
                Expect(CurrentSelectedTexts(&["baz"])),
                Editor(MoveSelection(Previous)),
                Expect(CurrentSelectedTexts(&["#"])),
                Editor(MoveSelection(Previous)),
                Expect(CurrentSelectedTexts(&["bar"])),
                Editor(MoveSelection(Previous)),
                Expect(CurrentSelectedTexts(&["$"])),
                Editor(MoveSelection(Previous)),
                Expect(CurrentSelectedTexts(&["foo"])),
            ])
        })
    }

    #[test]
    fn should_handle_umlaut_and_diacritics() -> anyhow::Result<()> {
        execute_test(|s| {
            Box::new([
                App(OpenFile {
                    path: s.main_rs(),
                    owner: BufferOwner::User,
                    focus: true,
                }),
                Editor(SetContent("café München naïve résumé".to_string())),
                Editor(SetSelectionMode(
                    IfCurrentNotFound::LookForward,
                    SelectionMode::Word,
                )),
                Editor(CursorAddToAllSelections),
                Expect(CurrentSelectedTexts(&[
                    "café", "München", "naïve", "résumé",
                ])),
            ])
        })
    }
}
