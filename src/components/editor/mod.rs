use super::{
    component::ComponentId,
    dropdown_sync::DropdownRender,
    editor_keymap::{shifted_char, KEYMAP_SCORE},
    editor_keymap_legend::NormalModeOverride,
    render_editor::Source,
    suggestive_editor::{Decoration, Info},
};
use crate::{
    app::{Dimension, Dispatch, Dispatches, RequestParams, Scope, ToHostApp},
    buffer::{Buffer, EditHistoryKind, InsertSession, Line},
    char_index_range::{range_intersects, CharIndexRange},
    clipboard::Texts,
    components::component::{Component, RenderTitleMode},
    context::{Context, GlobalMode, LocalSearchConfig, LocalSearchConfigMode},
    edit::{Action, ActionGroup, Edit, EditTransaction},
    git::{hunk::SimpleHunkKind, DiffMode, GitOperation as _, GitRepo},
    grid::LINE_NUMBER_VERTICAL_BORDER,
    keymap::{
        insert_mode_keymap_legend_config, normal_mode_keymap_legend_config,
        space_keymap_legend_config,
    },
    keymap_override::{
        find_one::FindOneCharKeymapOverride,
        jump::{JumpKeymapOverride, JumpLandingAction},
        EditorKeymapOverride, KeymapOverrideTrait,
    },
    list::grep::RegexConfig,
    lsp::{
        completion::{CompletionItemEdit, PositionalEdit},
        process::ResponseContext,
    },
    position::Position,
    quickfix_list::QuickfixListItem,
    rectangle::Rectangle,
    search::parse_search_config,
    selection::{CharIndex, Selection, SelectionMode, SelectionSet},
    selection_mode::{
        self, ast_grep, regex::get_regex, GetGapMovement, NamingConventionAgnostic,
        PositionBasedSelectionMode,
    },
    surround::EnclosureKind,
    transformation::{MyRegex, Transformation},
};
use crossterm::event::{MouseButton, MouseEventKind};
use event::{KeyEvent, KeyEventKind};
use itertools::{Either, Itertools};
use my_proc_macros::NamedVariant;
use nonempty::NonEmpty;
use ropey::Rope;
use shared::absolute_path::AbsolutePath;
use std::{
    cell::{Ref, RefCell, RefMut},
    fmt::Debug,
    ops::{Not, Range},
    path::PathBuf,
    rc::Rc,
};
use DispatchEditor::*;

#[derive(PartialEq, Clone, Debug, Eq)]
pub enum Mode {
    Normal,
    Insert,
    MultiCursor,
    Swap,
}

#[derive(Clone, Copy, PartialEq, Debug, Eq)]
pub enum PriorChange {
    EnterMultiCursorMode,
    EnableSelectionExtension,
}

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct Jump {
    pub character: char,
    pub selection: Selection,
}

impl Component for Editor {
    fn id(&self) -> ComponentId {
        self.id
    }

    fn editor(&self) -> &Editor {
        self
    }

    fn editor_mut(&mut self) -> &mut Editor {
        self
    }

    fn set_content(&mut self, str: &str, context: &Context) -> Result<Dispatches, anyhow::Error> {
        let dispatches = self.update_buffer(str);
        self.clamp(context)?;

        // We need to send DocumentDidChange request to trigger syntax highlight
        Ok(dispatches.chain(self.get_document_did_change_dispatch()))
    }

    fn title(
        &self,
        context: &Context,
        dimension: &Dimension,
        render_title_mode: &RenderTitleMode,
    ) -> String {
        let title = self.title.clone();
        title
            .or_else(|| self.title_impl(context, dimension, render_title_mode))
            .unwrap_or_else(|| "[No title]".to_string())
    }

    fn set_title(&mut self, title: String) {
        self.title = Some(title);
    }

    fn handle_paste_event(
        &mut self,
        content: String,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        self.insert(&content, context, EditHistoryKind::Coarse)
    }

    fn get_cursor_position(&self) -> anyhow::Result<Position> {
        self.buffer
            .borrow()
            .char_to_position(self.get_cursor_char_index())
    }

    fn set_rectangle(&mut self, rectangle: Rectangle, context: &Context) {
        // Only update and recalculate scroll offset
        // if the new rectangle is different from the current rectangle

        if self.rectangle == rectangle {
            return;
        }
        let previous_rectangle = std::mem::replace(&mut self.rectangle, rectangle);
        let previous_scroll_offset = self.scroll_offset;

        // Forget the remembered scroll offset if something other than
        // `set_rectangle` has moved the view since it was recorded
        // (e.g. the user scrolled, or the cursor moved out of view).
        let remembered = self
            .scroll_offset_before_shrink
            .take()
            .filter(|remembered| remembered.scroll_offset_after_shrink == self.scroll_offset);

        // Returning to the remembered rectangle (e.g. a keymap legend closed):
        // restore the original scroll offset, as long as the primary selection
        // remains visible with it.
        if let Some(scroll_offset) = remembered
            .as_ref()
            .filter(|remembered| remembered.rectangle == self.rectangle)
            .map(|remembered| remembered.scroll_offset)
            .filter(|scroll_offset| self.primary_selection_is_visible_at(*scroll_offset, context))
        {
            self.scroll_offset = scroll_offset;
        }

        self.recalculate_scroll_offset(context);

        self.scroll_offset_before_shrink = match remembered {
            // Shrunk further or partially restored (e.g. stacked legends):
            // keep remembering the original scroll offset.
            Some(remembered) if self.rectangle.is_shrunk_from(&remembered.rectangle) => {
                Some(ScrollOffsetBeforeShrink {
                    scroll_offset_after_shrink: self.scroll_offset,
                    ..remembered
                })
            }
            // Either restored, or the rectangle changed in an unrelated way
            // (e.g. terminal resize), so the remembered offset no longer applies.
            Some(_) => None,
            None => (self.scroll_offset != previous_scroll_offset
                && self.rectangle.is_shrunk_from(&previous_rectangle))
            .then_some(ScrollOffsetBeforeShrink {
                rectangle: previous_rectangle,
                scroll_offset: previous_scroll_offset,
                scroll_offset_after_shrink: self.scroll_offset,
            }),
        };
    }

    fn rectangle(&self) -> &Rectangle {
        &self.rectangle
    }

    fn handle_key_event(
        &mut self,
        context: &Context,
        event: event::KeyEvent,
    ) -> anyhow::Result<Dispatches> {
        self.handle_key_event(context, event)
    }

    fn handle_mouse_event(
        &mut self,
        mouse_event: crossterm::event::MouseEvent,
    ) -> anyhow::Result<Dispatches> {
        const SCROLL_HEIGHT: usize = 2;
        match mouse_event.kind {
            MouseEventKind::ScrollUp => {
                self.apply_scroll(Direction::Start, SCROLL_HEIGHT);
                Ok(Dispatches::default())
            }
            MouseEventKind::ScrollDown => {
                self.apply_scroll(Direction::End, SCROLL_HEIGHT);
                Ok(Dispatches::default())
            }
            MouseEventKind::Down(MouseButton::Left) => Ok(Dispatches::default()),
            _ => Ok(Dispatches::default()),
        }
    }

    #[cfg(test)]
    fn handle_events(&mut self, events: &[event::KeyEvent]) -> anyhow::Result<Dispatches> {
        let context = Context::default();
        Ok(events
            .iter()
            .map(|event| -> anyhow::Result<_> {
                Ok(self.handle_key_event(&context, *event)?.into_vec())
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .into())
    }

    fn handle_event(
        &mut self,
        context: &Context,
        event: event::event::Event,
    ) -> anyhow::Result<Dispatches> {
        match event {
            event::event::Event::Key(event) => self.handle_key_event(context, event),
            event::event::Event::Paste(content) => self.paste_text(
                GetGapMovement::AfterWithoutGap,
                Texts::new(NonEmpty::singleton(content)),
                context,
            ),
            event::event::Event::Mouse(event) => self.handle_mouse_event(event),
            _ => Ok(Dispatches::default()),
        }
    }

    fn handle_dispatch_editor(
        &mut self,
        context: &Context,
        dispatch: DispatchEditor,
    ) -> anyhow::Result<Dispatches> {
        log::info!(
            "Editor::handle_dispatch_editor = {}",
            dispatch.variant_name()
        );
        let last_visible_line = self.last_visible_line(context);
        // The desired column for vertical cursor movement in Insert mode should
        // only be remembered across consecutive `MoveCursorVertically` calls;
        // any other dispatch resets it, so the next vertical movement starts
        // fresh from the cursor's actual column.
        if !matches!(dispatch, MoveCursorVertically(_)) {
            self.insert_mode_sticky_column = None;
        }
        match dispatch {
            #[cfg(test)]
            AlignViewTop => self.align_selection_to_top(),
            #[cfg(test)]
            AlignViewBottom => self.align_selection_to_bottom(context),
            #[cfg(test)]
            AlignViewCenter => self.align_selection_to_center(context),
            Transform(transformation) => return self.transform_selection(transformation, context),
            SetSelectionMode(if_current_not_found, selection_mode) => {
                return self.set_selection_mode(
                    if_current_not_found,
                    selection_mode,
                    context,
                    None,
                );
            }
            SetSelectionModeWithPriorChange(if_current_not_found, selection_mode, prior_change) => {
                return self.set_selection_mode(
                    if_current_not_found,
                    selection_mode,
                    context,
                    prior_change,
                );
            }
            SetKeymapOverride(keymap_override) => {
                self.keymap_override = keymap_override;
            }
            FindOneChar(if_current_not_found) => {
                self.enter_single_character_mode(if_current_not_found);
            }
            MoveSelection(movement) => return self.handle_movement(context, movement),
            MoveSelectionWithPriorChange(movement, prior_change) => {
                return self.handle_movement_with_prior_change(context, movement, prior_change)
            }
            Copy => return Ok(self.copy()),
            ReplaceWithCopiedText { cut } => {
                return self.replace_with_historical_text(context, cut, 0, false)
            }
            SelectAll => return self.select_all(context),
            SetContent(content) => return self.set_content(&content, context),
            EnableSelectionExtension => self.enable_selection_extension(),
            DisableSelectionExtension => self.disable_selection_extension(),
            EnterInsertMode(direction) => return self.enter_insert_mode(direction, context),
            Insert(string) => return self.insert(&string, context, EditHistoryKind::Coarse),
            #[cfg(test)]
            MatchLiteral(literal) => return self.match_literal(&literal, context),
            EnterNormalMode => self.enter_normal_mode(context)?,
            CursorAddToAllSelections => return self.add_cursor_to_all_selections(context),
            CursorKeepPrimaryOnly => self.cursor_keep_primary_only(),
            EnterSwapMode => self.enter_swap_mode(),
            ReplacePattern { config } => {
                let selection_set = self.selection_set.clone();
                let (_, selection_set, dispatches, _) =
                    self.buffer_mut()
                        .replace(config, selection_set, last_visible_line)?;
                return Ok(self
                    .update_selection_set(selection_set, false, context)
                    .chain(self.get_document_did_change_dispatch())
                    .chain(dispatches));
            }
            FineUndo => return self.fine_undo(context),
            KillLine(direction) => return self.kill_line(direction, context),
            #[cfg(test)]
            Reset => self.reset(),
            DeleteWordBackward { short } => {
                return self.delete_word(short, context, Direction::Start)
            }
            DeleteWord { short, direction } => return self.delete_word(short, context, direction),
            MoveWord { short, direction } => return self.move_word(short, context, direction),
            Backspace => return self.backspace(context),
            Delete => return self.delete_character_forward(context),
            GoToLine(line_index) => return self.go_to_line(line_index, context),
            MoveToLineStart => return self.move_to_line_start(context),
            MoveToLineEnd => return self.move_to_line_end(),
            SelectLine(movement) => return self.select_line(movement, context),
            FineRedo => return self.fine_redo(context),
            DeleteOne => return self.delete_one(context, false),
            CutOne => return self.delete_one(context, true),
            Change => return self.change(context),
            ChangeCut => return self.change_cut(context),
            #[cfg(test)]
            SetRectangle(rectangle) => self.set_rectangle(rectangle, context),
            ScrollPageDown => return self.scroll_page_down(context),
            ScrollPageUp => return self.scroll_page_up(context),
            ShowJumps {
                use_current_selection_mode,
                prior_change,
                landing_action,
            } => {
                return self.show_jumps(
                    use_current_selection_mode,
                    context,
                    prior_change,
                    landing_action,
                )
            }
            SwitchViewAlignment => self.switch_view_alignment(context),
            #[cfg(test)]
            SetScrollOffset(n) => self.set_scroll_offset(n),
            #[cfg(test)]
            SetLanguage(language) => self.set_language(*language)?,
            Save => return self.do_save(false, context),
            ForceSave => {
                return self.do_save(true, context);
            }
            ReplaceCurrentSelectionWith(string) => {
                return self
                    .replace_current_selection_with(|_| Some(Rope::from_str(&string)), context)
            }
            SelectLineAt(index) => {
                return Ok(self.select_line_at(index, context)?.into_vec().into())
            }
            Surround(open, close) => return self.surround(open, close, context),
            SwapCursor => self.swap_cursor(context),
            SetDecorations(decorations) => self.buffer_mut().set_decorations(&decorations),
            MoveCharacterBack => self.selection_set.move_left(&self.cursor_direction),
            MoveCharacterForward => {
                let len_chars = self.buffer().len_chars();
                self.selection_set
                    .move_right(&self.cursor_direction, len_chars);
            }
            MoveCursorVertically(direction) => {
                return self.move_cursor_vertically(context, direction)
            }
            Open(get_gap_movement) => return self.open(context, get_gap_movement),
            OpenVertically(direction) => return self.open_vertically(context, direction),
            GoBack => self.go_back(context),
            GoForward => self.go_forward(context),
            SelectSurround { enclosure, kind } => {
                return self.select_surround(enclosure, kind, context)
            }
            DeleteSurround(enclosure) => return self.delete_surround(enclosure, context),
            ChangeSurround { from, to } => return self.change_surround(from, Some(to), context),
            ReplaceWithPattern(scope) => return self.replace_with_pattern(scope, context),
            Eat(movement) => return self.eat(&movement, context),
            ApplyPositionalEdits(edits) => {
                return self.apply_positional_edits(
                    edits
                        .into_iter()
                        .map(|edit| match edit {
                            CompletionItemEdit::PositionalEdit(positional_edit) => positional_edit,
                        })
                        .collect_vec(),
                    context,
                )
            }
            ReplaceWithPreviousCopiedText => {
                let history_offset = self.copied_text_history_offset.decrement();
                return self.replace_with_historical_text(context, false, history_offset, true);
            }
            ReplaceWithNextCopiedText => {
                let history_offset = self.copied_text_history_offset.increment();
                return self.replace_with_historical_text(context, false, history_offset, true);
            }
            MoveToLastChar => return Ok(self.move_to_last_char(context)),
            PipeToShell { command } => return self.pipe_to_shell(command, context),
            ShowCurrentTreeSitterNodeSexp => return self.show_current_tree_sitter_node_sexp(),
            Indent => return self.indent(context),
            Dedent => return self.dedent(context),
            CyclePrimarySelection(direction) => self.cycle_primary_selection(direction),
            SwapExtensionAnchor => self.selection_set.swap_anchor(),
            FilterSelectionMatchingSearch { maintain, search } => {
                return self.filter_selection_matching_search(&search, maintain, context);
            }
            EnterNewline => return self.enter_newline(context),
            DeleteCurrentCursor(direction) => self.delete_current_cursor(direction),
            BreakSelection => return self.break_selection(context),
            ShowHelp => return self.show_help(),
            HandleEsc => {
                self.disable_selection_extension();
                self.mode = Mode::Normal;
                return Ok(Dispatches::one(Dispatch::RemainOnlyCurrentComponent));
            }
            ToggleReveal(reveal) => self.toggle_reveal(reveal),
            SearchCurrentSelection(if_current_not_found, scope) => {
                return Ok(self.search_current_selection(if_current_not_found, scope))
            }
            ExecuteCompletion { replacement, edit } => {
                return self.execute_completion(replacement, edit, context)
            }
            ToggleLineComment => return self.toggle_line_comment(context),
            ToggleBlockComment => return self.toggle_block_comment(context),
            RepeatSearch(scope, if_current_not_found, prior_change) => {
                return self.repeat_search(context, scope, if_current_not_found, prior_change)
            }
            RevertHunk(diff_mode) => return self.revert_hunk(context, diff_mode),
            GitBlame => return self.git_blame(context),
            ReloadFile { force } => return self.reload(context, force),
            MergeContent {
                content_filesystem,
                content_editor,
                path,
            } => return self.merge_content(context, path, content_editor, content_filesystem),
            ClearIncrementalSearchMatches => self.clear_incremental_search_matches(),
            GoToFile => return self.go_to_file(),
            SearchClipboardContent(scope) => {
                return Ok(self.search_clipboard_content(scope, context))
            }
            PressSpace => return Ok(self.press_space(context)),
            PathRenamed {
                source,
                destination,
            } => self.handle_path_renamed(source, destination),
            CopyAbsolutePath => return self.copy_current_file_absolute_path(),
            CopyRelativePath => return self.copy_current_file_relative_path(context),
            PasteWithMovement(movement) => return self.paste_with_movement(context, movement),
            DeleteWithMovement(movement) => {
                return self.delete_with_movement(context, movement, false)
            }
            CutWithMovement(movement) => return self.delete_with_movement(context, movement, true),
            AlignSelections(direction) => return self.align_selections(direction, context),
            JoinSelection => return self.join_selection(context),
            ReplaceSelections(replacements) => {
                return self.replace_selections(context, replacements)
            }
            SwapWithMovement(movement) => return self.swap(movement, context),
            AddCursorWithMovement(movement) => {
                self.add_cursor(
                    &movement.into_movement_applicandum(self.selection_set.sticky_column_index()),
                    context,
                )?;
            }
            EnterMulticursorMode => self.mode = Mode::MultiCursor,
            PasteVertically(direction) => return self.paste_vertically(context, direction),
            DuplicateWithMovement(get_gap_movement) => {
                return self.duplicate_with_movement(context, get_gap_movement)
            }
            DuplicateVertically(direction) => return self.duplicate_vertically(context, direction),
            CoarseUndo => return self.coarse_undo(context),
            CoarseRedo => return self.coarse_redo(context),
            InsertChar(c) => return self.insert_char(context, c),
        }
        Ok(Dispatches::default())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Reveal {
    CurrentSelectionMode,
    Cursor,
    Mark,
}

#[derive(Clone)]
pub struct Editor {
    pub mode: Mode,
    pub regex_highlight_rules: Vec<RegexHighlightRule>,

    pub selection_set: SelectionSet,

    keymap_override: Option<EditorKeymapOverride>,

    pub cursor_direction: Direction,

    /// This means the number of lines to be skipped from the top during rendering.
    /// 2 means the first line to be rendered on the screen if the 3rd line of the text.
    scroll_offset: usize,
    rectangle: Rectangle,
    buffer: Rc<RefCell<Buffer>>,
    title: Option<String>,
    id: ComponentId,
    pub current_view_alignment: Option<ViewAlignment>,
    copied_text_history_offset: Counter,
    pub normal_mode_override: Option<NormalModeOverride>,
    pub reveal: Option<Reveal>,

    /// This is only used when Ki is running as an embedded component,
    /// for example, inside VS Code.
    visible_line_ranges: Option<Vec<Range<usize>>>,

    pub incremental_search_matches: Option<Vec<Range<usize>>>,

    insert_session: InsertSession,

    /// The desired column remembered across consecutive `MoveCursorVertically`
    /// dispatches (Insert mode Up/Down), so that moving through a shorter line
    /// does not permanently forget the original column. Reset to `None` by any
    /// other dispatch. See [`DispatchEditor::MoveCursorVertically`].
    insert_mode_sticky_column: Option<usize>,

    /// Remembers the scroll offset from before the editor was shrunk
    /// (e.g. by a keymap legend reserving space at the bottom of the screen),
    /// so that it can be restored once the editor regains its original rectangle.
    scroll_offset_before_shrink: Option<ScrollOffsetBeforeShrink>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ScrollOffsetBeforeShrink {
    /// The rectangle before the shrink.
    rectangle: Rectangle,
    /// The scroll offset before the shrink, to be restored.
    scroll_offset: usize,
    /// The scroll offset last set by `set_rectangle` while shrunk.
    /// If the current scroll offset differs from this, the view has been moved
    /// by something else, so the remembered scroll offset is forgotten.
    scroll_offset_after_shrink: usize,
}

#[derive(Clone, Default)]
struct Counter {
    value: isize,
}

impl Counter {
    fn decrement(&mut self) -> isize {
        self.value -= 1;
        self.value
    }

    fn increment(&mut self) -> isize {
        self.value += 1;
        self.value
    }

    #[cfg(test)]
    fn value(&self) -> isize {
        self.value
    }

    fn reset(&mut self) {
        self.value = 0;
    }
}

#[derive(Clone)]
pub struct RegexHighlightRule {
    pub regex: regex::Regex,
    pub capture_styles: Vec<RegexHighlightRuleCaptureStyle>,
}

#[derive(Debug, Clone)]
pub struct RegexHighlightRuleCaptureStyle {
    /// 0 means the entire match.
    /// Refer https://docs.rs/regex/latest/regex/struct.Regex.html#method.captures
    pub capture_name: &'static str,
    pub source: Source,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Also means Backward or Previous
    Start,
    /// Also means Forward or Next
    End,
}

impl Direction {
    pub fn reverse(&self) -> Self {
        match self {
            Direction::Start => Direction::End,
            Direction::End => Direction::Start,
        }
    }

    #[cfg(test)]
    pub fn default() -> Direction {
        Direction::Start
    }

    pub fn to_if_current_not_found(&self) -> IfCurrentNotFound {
        match self {
            Direction::Start => IfCurrentNotFound::LookBackward,
            Direction::End => IfCurrentNotFound::LookForward,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Copy)]
pub enum IfCurrentNotFound {
    LookForward,
    LookBackward,
}
impl IfCurrentNotFound {
    pub fn inverse(&self) -> IfCurrentNotFound {
        use IfCurrentNotFound::*;
        match self {
            LookForward => LookBackward,
            LookBackward => LookForward,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// This enum is to be used for binding keys
pub enum Movement {
    Right,
    Left,
    Last,
    Current(IfCurrentNotFound),
    Up,
    Down,
    First,
    /// 0-based
    Index(usize),
    Jump(CharIndexRange),
    Expand,
    Previous,
    Next,
    ParentLine,
}
impl Movement {
    pub fn into_movement_applicandum(
        self,
        sticky_column_index: &Option<usize>,
    ) -> MovementApplicandum {
        match self {
            Movement::Right => MovementApplicandum::Right,
            Movement::Left => MovementApplicandum::Left,
            Movement::Last => MovementApplicandum::Last,
            Movement::Current(if_current_not_found) => {
                MovementApplicandum::Current(if_current_not_found)
            }
            Movement::Up => MovementApplicandum::Up {
                sticky_column_index: *sticky_column_index,
            },
            Movement::Down => MovementApplicandum::Down {
                sticky_column_index: *sticky_column_index,
            },
            Movement::First => MovementApplicandum::First,
            Movement::Index(index) => MovementApplicandum::Index(index),
            Movement::Jump(chars) => MovementApplicandum::Jump(chars),
            Movement::Expand => MovementApplicandum::Expand,
            Movement::Previous => MovementApplicandum::Previous,
            Movement::Next => MovementApplicandum::Next,
            Movement::ParentLine => MovementApplicandum::ParentLine,
        }
    }

    fn reverse(&self) -> Movement {
        match self {
            Movement::Left => Movement::Right,
            Movement::Right => Movement::Left,
            Movement::Up => Movement::Down,
            Movement::Down => Movement::Up,
            Movement::First => Movement::Last,
            Movement::Last => Movement::First,
            Movement::Previous => Movement::Next,
            Movement::Next => Movement::Previous,
            _ => *self,
        }
    }

    fn to_direction(self) -> Direction {
        use Movement::*;
        match self {
            Right | Next | Last => Direction::End,
            Left | Previous | First => Direction::Start,
            _ => Direction::End,
        }
    }

    fn downgrade(&self) -> Movement {
        match self {
            Movement::Right => Movement::Next,
            Movement::Left => Movement::Previous,
            _ => *self,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// This enum is to be used internally, not exposed to keybindings
/// Applicandum = To Be Applied
pub enum MovementApplicandum {
    Right,
    Left,
    Last,
    Current(IfCurrentNotFound),
    Up {
        sticky_column_index: Option<usize>,
    },
    Down {
        sticky_column_index: Option<usize>,
    },
    First,
    /// 0-based
    Index(usize),
    Jump(CharIndexRange),
    Expand,
    Next,
    Previous,
    ParentLine,
}

impl Editor {
    /// Returns (hidden_parent_lines, visible_parent_lines)
    pub fn get_parent_lines(&self) -> anyhow::Result<(Vec<Line>, Vec<Line>)> {
        let position = self.get_cursor_position()?;

        self.get_parent_lines_given_line_index_and_scroll_offset(position.line, self.scroll_offset)
    }

    // BOTTLENECK 5: This causes hiccup when navigating 10,000 lines CSV
    pub fn get_parent_lines_given_line_index_and_scroll_offset(
        &self,
        line_index: usize,
        scroll_offset: usize,
    ) -> anyhow::Result<(Vec<Line>, Vec<Line>)> {
        let parent_lines = self.buffer().get_parent_lines(line_index)?;
        Ok(parent_lines
            .into_iter()
            .partition(|line| line.line < scroll_offset))
    }

    pub fn show_info(
        &mut self,
        info: Info,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        self.set_title(info.title());
        self.set_decorations(info.decorations());
        self.set_content(info.content(), context)
    }

    pub fn render_dropdown(
        &mut self,
        context: &Context,
        render: &DropdownRender,
    ) -> anyhow::Result<Dispatches> {
        self.apply_dispatches(
            context,
            [
                SetContent(render.content.clone()),
                SetDecorations(render.decorations.clone()),
                SelectLineAt(render.highlight_line_index),
            ]
            .to_vec(),
        )
    }

    pub fn from_text(language: Option<tree_sitter::Language>, text: &str) -> Self {
        Self {
            selection_set: SelectionSet::default(),
            mode: Mode::Normal,
            cursor_direction: Direction::Start,
            scroll_offset: 0,
            rectangle: Rectangle::default(),
            buffer: Rc::new(RefCell::new(Buffer::new(language, text))),
            title: None,
            id: ComponentId::new(),
            current_view_alignment: None,
            regex_highlight_rules: Vec::new(),
            copied_text_history_offset: Counter::default(),

            keymap_override: None,
            normal_mode_override: None,
            reveal: None,
            visible_line_ranges: None,
            incremental_search_matches: None,
            insert_session: InsertSession::next(),
            insert_mode_sticky_column: None,
            scroll_offset_before_shrink: None,
        }
    }

    pub fn from_buffer(buffer: Rc<RefCell<Buffer>>) -> Self {
        // Select the first line of the file

        let first_line_range = selection_mode::LineTrimmed
            .get_current_selection_by_cursor(
                &buffer.borrow(),
                CharIndex(0),
                IfCurrentNotFound::LookForward,
            )
            .unwrap_or_default()
            .and_then(|byte_range| {
                buffer
                    .borrow()
                    .byte_range_to_char_index_range(byte_range.range())
                    .ok()
            })
            .unwrap_or_default();

        let selection = Selection {
            range: first_line_range,
            initial_range: None,
            info: None,
        };

        let selection_set = SelectionSet::default().set_selections(NonEmpty::new(selection));

        Self {
            selection_set,
            mode: Mode::Normal,
            cursor_direction: Direction::Start,
            scroll_offset: 0,
            rectangle: Rectangle::default(),
            buffer,
            title: None,
            id: ComponentId::new(),
            current_view_alignment: None,
            regex_highlight_rules: Vec::new(),
            copied_text_history_offset: Counter::default(),
            keymap_override: None,
            normal_mode_override: None,
            reveal: None,
            visible_line_ranges: None,
            incremental_search_matches: None,
            insert_session: InsertSession::next(),
            insert_mode_sticky_column: None,
            scroll_offset_before_shrink: None,
        }
    }

    /// The returned value includes leading whitespaces but elides trailing newline character
    pub fn current_line(&self) -> anyhow::Result<String> {
        let cursor = self.get_cursor_char_index();
        Ok(self
            .buffer
            .borrow()
            .get_line_by_char_index(cursor)?
            .to_string()
            .trim_end_matches("\n")
            .to_string())
    }

    pub fn get_current_word(&self) -> anyhow::Result<String> {
        let cursor = self.get_cursor_char_index();
        self.buffer.borrow().get_word_before_char_index(cursor)
    }

    pub fn select_line(
        &mut self,
        movement: Movement,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        self.select(SelectionMode::Line, movement, context)
    }

    pub fn select_line_at(&mut self, line: usize, context: &Context) -> anyhow::Result<Dispatches> {
        let start = self.buffer.borrow().line_to_char(line)?;
        let selection_set = SelectionSet::new(NonEmpty::singleton(Selection::new(
            (start
                ..start
                    + self
                        .buffer
                        .borrow()
                        .get_line_by_char_index(start)?
                        .len_chars())
                .into(),
        )));

        Ok(self.update_selection_set(selection_set, false, context))
    }

    #[cfg(test)]
    pub fn reset(&mut self) {
        self.selection_set.escape_highlight_mode();
    }

    pub fn update_selection_set(
        &mut self,
        selection_set: SelectionSet,
        store_history: bool,
        context: &Context,
    ) -> Dispatches {
        let show_info = selection_set
            .map(|selection| selection.info())
            .into_iter()
            .flatten()
            .reduce(Info::join)
            .map(Dispatch::ShowGlobalInfo);
        self.cursor_direction = Direction::Start;
        if store_history {
            self.buffer_mut()
                .push_selection_set_history(selection_set.clone());
        }
        self.set_selection_set(selection_set, context);
        Dispatches::default().append_some(show_info)
    }

    pub fn char_index_range_to_selection_set(
        &self,
        range: CharIndexRange,
    ) -> anyhow::Result<SelectionSet> {
        let mode = self.selection_set.mode.primary().clone();
        let primary = self
            .selection_set
            .primary_selection()
            .clone()
            .set_range(range);
        Ok(SelectionSet::new(NonEmpty::new(primary)).set_mode(mode))
    }

    /// Scroll offset recalculation is always based on the position of the cursor
    fn recalculate_scroll_offset(&mut self, context: &Context) {
        // Update scroll_offset if primary selection is out of view.
        if self.primary_selection_is_out_of_viewport(self.scroll_offset, context) {
            self.align_selection_to_center(context);
            self.current_view_alignment = None;
        }
    }

    fn primary_selection_line_range(&self) -> Range<usize> {
        let primary_selection_range = self.selection_set.primary_selection().extended_range();
        self.buffer()
            .char_index_range_to_line_range(primary_selection_range)
            .unwrap_or_default()
    }

    fn primary_selection_is_out_of_viewport(
        &self,
        scroll_offset: usize,
        context: &Context,
    ) -> bool {
        let line_range = self.primary_selection_line_range();
        let render_area = self.render_area(context);
        let out_of_viewport = |row: usize| {
            row.saturating_sub(scroll_offset) > render_area.height.saturating_sub(1)
                || row < scroll_offset
        };
        out_of_viewport(line_range.start) || out_of_viewport(line_range.end.saturating_sub(1))
    }

    /// Whether the first and last lines of the primary selection would be visible
    /// with the given scroll offset, according to both `recalculate_scroll_offset`
    /// and the actually rendered grid (which accounts for wrapped lines and
    /// sticky parent lines).
    fn primary_selection_is_visible_at(&self, scroll_offset: usize, context: &Context) -> bool {
        let line_range = self.primary_selection_line_range();
        !self.primary_selection_is_out_of_viewport(scroll_offset, context)
            && [line_range.start, line_range.end.saturating_sub(1)]
                .into_iter()
                .all(|line_index| self.line_is_rendered_at(context, line_index, scroll_offset))
    }

    fn line_is_rendered_at(
        &self,
        context: &Context,
        line_index: usize,
        scroll_offset: usize,
    ) -> bool {
        let grid = self.get_grid_with_scroll_offset(
            context,
            false,
            scroll_offset,
            Default::default(),
            self.dimension(),
            &self.reveal(),
            &RenderTitleMode::Tabline,
            true,
        );
        let line_number = format!("{}{}", line_index + 1, LINE_NUMBER_VERTICAL_BORDER);
        grid.grid
            .to_string()
            .lines()
            .any(|line| line.contains(&line_number))
    }

    /// Aligns the selection to show the target line within the available viewport.
    ///
    /// This function attempts to position the target line optimally within the visible area
    /// by iteratively testing different scroll offsets. Due to the complex interaction between
    /// hidden parent lines (contextual lines) and text wrapping, there's no deterministic way
    /// to calculate the optimal scroll offset directly.
    ///
    /// The algorithm works backwards from the maximum possible offset, testing each position
    /// until it finds one where the target line is visible in the rendered grid. This finds
    /// the best alignment position for both center and bottom alignment scenarios.
    fn align_selection<F: Fn(usize) -> usize>(
        &mut self,
        context: &Context,
        line_range_to_target: impl Fn(Range<usize>) -> usize,
        available_height_multiplier: F,
    ) {
        let line_range = self.primary_selection_line_range();

        let available_height = self
            .rectangle
            .height
            .saturating_sub(self.window_title_height(context));

        let target_line_index = if available_height <= line_range.len() {
            // Use cursor row if there are not enough spaces to fit all lines of the selection
            self.cursor_row()
        } else {
            line_range_to_target(line_range.clone())
        };
        if let Some(new_scroll_offset) = (0..available_height_multiplier(available_height))
            .rev()
            .map(|i| target_line_index.saturating_sub(i))
            .find(|new_scroll_offset| {
                self.line_is_rendered_at(context, target_line_index, *new_scroll_offset)
            })
        {
            self.scroll_offset = new_scroll_offset;
        }
    }

    pub fn align_selection_to_bottom(&mut self, context: &Context) {
        self.align_selection(
            context,
            // We need to subtract line_range.end by one because it is exclusive
            |line_range| line_range.end.saturating_sub(1),
            |height| height,
        );
    }

    /// If the primary selection has multiple lines
    /// then the middle line will be used for center alignment
    fn align_selection_to_center(&mut self, context: &Context) {
        self.align_selection(
            context,
            |line_range| line_range.start + (line_range.len() as f32 / 2.0).floor() as usize,
            |height| height / 2,
        );
    }

    /// If the primary selection has multiple lines
    /// then the first line will be used for top alignment
    pub fn align_selection_to_top(&mut self) {
        let selection_first_line = self
            .buffer()
            .char_to_line({
                let range = self.selection_set.primary_selection().extended_range();
                match self.cursor_direction {
                    Direction::Start => range.start,
                    Direction::End => range.end,
                }
            })
            .unwrap_or_default();
        self.scroll_offset = selection_first_line;
    }

    fn cursor_row(&self) -> usize {
        self.buffer()
            .char_to_line(self.get_cursor_char_index())
            .unwrap_or_default()
    }

    pub fn select(
        &mut self,
        selection_mode: SelectionMode,
        movement: Movement,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        //  There are a few selection modes where Current make sense.
        if let Some(selection_set) = self.get_selection_set(&selection_mode, movement, context)? {
            Ok(self.update_selection_set(selection_set, true, context))
        } else {
            Ok(Dispatches::default())
        }
    }

    pub fn jump_characters(context: &Context) -> Vec<char> {
        let chars = context
            .keyboard_layout()
            .get_keyboard_layout()
            .iter()
            .flatten()
            .zip(KEYMAP_SCORE.iter().flatten())
            .sorted_by_key(|(_, score)| **score)
            .map(|(char, _)| *char);
        chars.clone().chain(chars.map(shifted_char)).collect()
    }

    pub fn get_selection_mode_trait_object(
        &self,
        selection: &Selection,
        use_current_selection_mode: bool,
        working_directory: &shared::absolute_path::AbsolutePath,
        quickfix_list_items: &[QuickfixListItem],
        marks: &[CharIndexRange],
    ) -> anyhow::Result<Box<dyn selection_mode::SelectionModeTrait>> {
        let mode = if use_current_selection_mode {
            self.selection_set.mode().clone()
        } else {
            SelectionMode::Subword
        };
        mode.to_selection_mode_trait_object(
            &self.buffer(),
            selection,
            &self.cursor_direction,
            working_directory,
            quickfix_list_items,
            marks,
        )
    }

    fn jump_from_selection(
        &mut self,
        selection: &Selection,
        use_current_selection_mode: bool,
        context: &Context,
        landing_action: JumpLandingAction,
    ) -> anyhow::Result<()> {
        let chars = Self::jump_characters(context);

        let object = self.get_selection_mode_trait_object(
            selection,
            use_current_selection_mode,
            context.current_working_directory(),
            context.quickfix_list_items(),
            &context.get_marks(self.path()),
        )?;

        let line_ranges = if let Some(ranges) = &self.visible_line_ranges {
            ranges.clone()
        } else {
            Some(self.visible_line_range())
                .into_iter()
                .chain(self.hidden_parent_line_ranges()?)
                .collect_vec()
        };
        let jumps = object.jumps(
            &selection_mode::SelectionModeParams {
                buffer: &self.buffer(),
                current_selection: selection,
                cursor_direction: &self.cursor_direction,
            },
            chars,
            line_ranges,
        )?;
        self.keymap_override = Some(EditorKeymapOverride::Jumps(JumpKeymapOverride {
            jumps: jumps.clone(),
            landing_action,
        }));

        Ok(())
    }

    pub fn show_jumps(
        &mut self,
        use_current_selection_mode: bool,
        context: &Context,
        prior_change: Option<PriorChange>,
        landing_action: JumpLandingAction,
    ) -> anyhow::Result<Dispatches> {
        self.handle_prior_change(prior_change);
        self.jump_from_selection(
            &self.selection_set.primary_selection().clone(),
            use_current_selection_mode,
            context,
            landing_action,
        )?;
        Ok(Dispatches::one(self.dispatch_jumps_changed()))
    }

    fn delete_with_movement(
        &mut self,
        context: &Context,
        movement: Movement,
        cut: bool,
    ) -> anyhow::Result<Dispatches> {
        // Capture texts before building the edit transaction, so that the extended
        // selection range is used for both the clipboard and the kill ring.
        let current_texts = self.get_current_texts();
        let initial_dispatches: Dispatches = if cut {
            Dispatches::one(Dispatch::SetClipboardContent {
                copied_texts: current_texts.clone(),
            })
        } else {
            Dispatches::default()
        }
        .append(Dispatch::AddKillRingEntry {
            texts: current_texts,
        });
        let edit_transaction = EditTransaction::from_action_groups({
            let buffer = self.buffer();
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let current_range = selection.extended_range();

                    // Let the current_range be at least one character long
                    // so even if the current_range is empty, the user can
                    // still delete the character which is apparently under the cursor.
                    let current_range = if current_range.is_empty() {
                        (current_range.start
                            ..(current_range.start + 1).min(CharIndex(self.buffer().len_chars())))
                            .into()
                    } else {
                        current_range
                    };

                    let default = {
                        let start = current_range.start;
                        (current_range, (start..start + 1).into())
                    };

                    let get_selection = |movement: &Movement| {
                        // The start selection is used for getting the next/previous selection
                        // It cannot be the extended selection, otherwise the next/previous selection
                        // will not be found

                        let start_selection = &selection
                            .clone()
                            .collapsed_to_anchor_range(&movement.to_direction());

                        let result_selection = Selection::get_selection_(
                            &buffer,
                            start_selection,
                            self.selection_set.mode(),
                            &movement.into_movement_applicandum(
                                self.selection_set.sticky_column_index(),
                            ),
                            &self.cursor_direction,
                            context,
                        )
                        .ok()
                        .flatten()?;

                        if result_selection.selection.range() == start_selection.range() {
                            None
                        } else {
                            Some(result_selection)
                        }
                    };
                    let (delete_range, select_range) = (|| {
                        // Perform a "delete until the other selection" instead
                        // Other selection is a selection which is before/after the current selection
                        if let Some(other_selection) = get_selection(&movement)
                            .or_else(|| get_selection(&movement.reverse()))
                            // If no selection is found using `movement`, then try downgrading it.
                            // Downgrading is only applicable for the Left/Right movement,
                            // which transform into Previous/Next.
                            // This is necessary, because in some cases, there are no longer meaningful selections,
                            // and only meaningless selections are left,
                            // so we will have to "downgrade" the movement so that we can obtain the meaningless selections.
                            .or_else(|| get_selection(&movement.downgrade()))
                            .or_else(|| get_selection(&movement.downgrade().reverse()))
                        {
                            // The other_selection is only consider valid
                            // if it does not intersect with the range to be deleted
                            if !other_selection
                                .selection
                                .range()
                                .intersects_with(&current_range)
                            {
                                let other_range = other_selection.selection.range();
                                if other_range == current_range {
                                    return default;
                                } else if other_range.start >= current_range.end {
                                    let delete_range: CharIndexRange =
                                        (current_range.start..other_range.start).into();
                                    let select_range = {
                                        other_selection
                                            .selection
                                            .extended_range()
                                            .shift_left(delete_range.len())
                                    };
                                    return (delete_range, select_range);
                                } else {
                                    let delete_range: CharIndexRange =
                                        (other_range.end..current_range.end).into();
                                    let select_range = other_selection.selection.range();
                                    return (delete_range, select_range);
                                }
                            }
                        }

                        // If the other selection not found, then only deletes the selection
                        // without moving forward or backward
                        let range = selection.extended_range();
                        (range, (range.start..range.start).into())
                    })();
                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                delete_range,
                                Rope::new(),
                            )),
                            Action::Select(
                                selection
                                    .clone()
                                    .set_range(select_range)
                                    .set_initial_range(None),
                            ),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect()
        });
        let dispatches = self.apply_edit_transaction(edit_transaction, context)?;
        Ok(initial_dispatches.chain(dispatches))
    }

    fn enter_newline(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        // Edits made while already in insert mode do not eagerly reparse the tree (see
        // `apply_edit_transaction_with_edit_history_kind`), so force a reparse here to make
        // sure any `indents.scm`-driven computation below sees the content typed so far in
        // the current insert session, not a stale tree from before it started.
        self.buffer_mut().reparse_tree()?;

        let edit_transaction = EditTransaction::from_action_groups({
            let buffer = self.buffer();
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let cursor = selection.extended_range().start;

                    // POC (issue #525): when the language supplies an `indents.scm`, let it
                    // fully decide the new line's indentation instead of falling back to the
                    // default heuristic of copying the current line's own indentation --
                    // a hand-authored `indents.scm` is assumed to know better than whatever
                    // whitespace happens to precede the cursor.
                    let indent = match crate::indent_query::compute_indent_for_new_line(
                        &buffer,
                        cursor,
                        context.indent_char(),
                        context.indent_width(),
                    )? {
                        Some(query_computed_indent) => {
                            "\n".to_string() + query_computed_indent.as_str()
                        }
                        None => {
                            let current_line_index = buffer.char_to_line(cursor)?;
                            let current_line = buffer.get_line_by_line_index(current_line_index);
                            let current_line_indent = current_line
                                .map(|line| {
                                    line.to_string()
                                        .chars()
                                        .take_while(|c| c.is_whitespace() && c != &'\n')
                                        .join("")
                                })
                                .unwrap_or_default();
                            "\n".to_string() + current_line_indent.as_str()
                        }
                    };

                    let range_start = cursor + indent.chars().count();
                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                (cursor..cursor).into(),
                                indent.into(),
                            )),
                            Action::Select(
                                selection
                                    .clone()
                                    .set_range((range_start..range_start).into())
                                    .set_initial_range(None),
                            ),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect()
        });
        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn copy(&mut self) -> Dispatches {
        Dispatches::one(Dispatch::SetClipboardContent {
            copied_texts: self.get_current_texts(),
        })
    }

    fn get_current_texts(&self) -> Texts {
        Texts::new(self.selection_set.map(|selection| {
            self.buffer()
                .slice(&selection.extended_range())
                .ok()
                .map(|s| s.to_string())
                .unwrap_or_default()
        }))
    }

    fn replace_current_selection_with<F>(
        &mut self,
        f: F,
        context: &Context,
    ) -> anyhow::Result<Dispatches>
    where
        F: Fn(Rope) -> Option<Rope>,
    {
        let edit_transactions = self.selection_set.map(|selection| {
            let content = self
                .buffer()
                .slice(&selection.extended_range())
                .ok()
                .unwrap_or_default();
            if let Some(result) = f(content) {
                let range = selection.extended_range();
                let start = range.start;
                EditTransaction::from_action_groups(
                    [ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                range,
                                result.clone(),
                            )),
                            Action::Select(Selection::new({
                                let start = start + result.len_chars();
                                (start..start).into()
                            })),
                        ]
                        .to_vec(),
                    )]
                    .to_vec(),
                )
            } else {
                EditTransaction::from_action_groups(vec![])
            }
        });
        let edit_transaction = EditTransaction::merge(edit_transactions.into());
        self.apply_edit_transaction(edit_transaction, context)
    }

    fn try_replace_current_long_word(
        &mut self,
        replacement: String,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let replacement: Rope = replacement.into();
        let buffer = self.buffer();
        let edit_transactions = self.selection_set.map(move |selection| {
            let rope = buffer.rope();
            let current_char_index = selection.range().start;
            let word_start = rope
                .chars()
                .enumerate()
                .take(current_char_index.0)
                .collect_vec()
                .iter()
                .rev()
                .take_while(|(_, c)| c.is_alphanumeric() || c == &'_' || c == &'-')
                .last()
                .map(|(char_index, _)| CharIndex(*char_index))
                .unwrap_or(current_char_index);
            let range: CharIndexRange = (word_start..selection.range().start).into();
            let start = range.start;
            EditTransaction::from_action_groups(
                [ActionGroup::new(
                    [
                        Action::edit_without_offset(Edit::new(rope, range, replacement.clone())),
                        Action::Select(Selection::new({
                            let start = start + replacement.len_chars();
                            (start..start).into()
                        })),
                    ]
                    .to_vec(),
                )]
                .to_vec(),
            )
        });
        let edit_transaction = EditTransaction::merge(edit_transactions.into());
        self.apply_edit_transaction(edit_transaction, context)
    }

    fn paste_text(
        &mut self,
        get_gap_movement: GetGapMovement,
        copied_texts: Texts,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups({
            self.get_selection_set_with_gap(&get_gap_movement, context)?
                .into_iter()
                .enumerate()
                .map(|(index, (selection, gap))| {
                    let current_range = selection.extended_range();
                    let direction = get_gap_movement.to_direction();
                    let insertion_range_start = match direction {
                        Direction::Start => current_range.start,
                        Direction::End => current_range.end,
                    };
                    let insertion_range = insertion_range_start..insertion_range_start;
                    let copied_text: Rope = copied_texts.get(index).into();
                    let copied_text_len = copied_text.len_chars();

                    let (selection_range, paste_text) = if self.mode != Mode::Insert {
                        let range: CharIndexRange =
                            (insertion_range_start..insertion_range_start + copied_text_len).into();
                        let selection_range = match direction {
                            Direction::Start => range,
                            Direction::End => range.shift_right(gap.len_chars()),
                        };
                        let paste_text: Rope = match direction {
                            Direction::Start => format!("{copied_text}{gap}"),
                            Direction::End => format!("{gap}{copied_text}"),
                        }
                        .into();
                        (selection_range, paste_text)
                    } else {
                        let start = insertion_range_start + copied_text_len;
                        let selection_range = (start..start).into();
                        let paste_text = copied_text;
                        (selection_range, paste_text)
                    };
                    ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                insertion_range.into(),
                                paste_text,
                            )),
                            Action::Select(
                                selection.set_range(selection_range).set_initial_range(None),
                            ),
                        ]
                        .to_vec(),
                    )
                })
                .collect()
        });
        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn paste_with_movement(
        &mut self,
        context: &Context,
        movement: GetGapMovement,
    ) -> anyhow::Result<Dispatches> {
        let Some((copied_texts, extra_dispatches)) = Self::pre_paste(context) else {
            return Ok(Dispatches::default());
        };
        Ok(extra_dispatches.chain(self.paste_text(movement, copied_texts, context)?))
    }

    fn paste_vertically(
        &mut self,
        context: &Context,
        direction: Direction,
    ) -> Result<Dispatches, anyhow::Error> {
        let Some((copied_texts, extra_dispatches)) = Self::pre_paste(context) else {
            return Ok(Dispatches::default());
        };
        let edit_transaction =
            self.get_paste_vertically_edit_transaction(direction, |index| copied_texts.get(index));
        Ok(extra_dispatches.chain(self.apply_edit_transaction(edit_transaction, context)?))
    }

    fn get_paste_vertically_edit_transaction(
        &self,
        direction: Direction,
        get_paste_text: impl Fn(usize) -> String,
    ) -> EditTransaction {
        EditTransaction::from_action_groups(
            self.selection_set
                .selections
                .iter()
                .enumerate()
                .flat_map(|(index, selection)| -> anyhow::Result<_> {
                    let range = selection.extended_range();
                    let line_index = self
                        .buffer()
                        .char_to_line(range.to_char_index(&direction))?;

                    let line = self
                        .buffer()
                        .get_line_by_line_index(line_index)
                        .map(|line| line.to_string())?;

                    let line_char_index = self.buffer().line_to_char(line_index)?;

                    let indentation = line.chars().take_while(|c| c.is_whitespace()).join("");

                    let insert_position = match direction {
                        Direction::Start => line_char_index,
                        Direction::End => {
                            line_char_index + line.chars().count()
                                - if line.ends_with('\n') { 1 } else { 0 }
                        }
                    };
                    let insert_range = insert_position..insert_position;
                    let paste_text = get_paste_text(index);
                    let (initial, middle, final_, start_offset, end_offset) = match direction {
                        Direction::Start => (&indentation, &paste_text, "\n".to_string(), 0, 1),
                        Direction::End => (&"\n".to_string(), &indentation, paste_text, 1, 0),
                    };

                    let insert_text = format!("{initial}{middle}{final_}");

                    let start = insert_range.start + indentation.chars().count() + start_offset;
                    let end = insert_range.start + insert_text.chars().count() - end_offset;
                    let select_range = start..end;

                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                insert_range.into(),
                                insert_text.into(),
                            )),
                            Action::Select(
                                selection
                                    .clone()
                                    .set_range(select_range.into())
                                    .set_initial_range(None),
                            ),
                        ]
                        .to_vec(),
                    ))
                })
                .collect(),
        )
    }

    fn pre_paste(context: &Context) -> Option<(Texts, Dispatches)> {
        let clipboards_differ: bool = !context.clipboards_synced();
        let texts = context.get_clipboard_content(0)?;
        // out-of-sync paste should also add the content to clipboard history
        Some(if clipboards_differ {
            (
                texts.clone(),
                Dispatches::one(Dispatch::AddKillRingEntry { texts }),
            )
        } else {
            (texts, Dispatches::default())
        })
    }

    /// If `cut` if true, the replaced text will override the clipboard.
    ///
    /// If `history_offset` is 0, it means select the latest copied text;
    ///   +n means select the nth next copied text (cycle to the first copied text if current copied text is the latest)
    ///   -n means select the nth previous copied text (cycle to the last copied text if current copied text is the first)
    pub fn replace_with_historical_text(
        &mut self,
        context: &Context,
        cut: bool,
        history_offset: isize,
        use_kill_ring: bool,
    ) -> anyhow::Result<Dispatches> {
        let dispatches = if cut {
            self.copy()
        } else {
            Dispatches::default()
        };

        let texts = if use_kill_ring {
            context.get_kill_ring_content(history_offset)
        } else {
            context.get_clipboard_content(history_offset)
        };

        let Some(texts) = texts else {
            return Ok(Dispatches::default());
        };

        Ok(self
            .transform_selection(
                Transformation::ReplaceWithCopiedText {
                    copied_texts: texts,
                },
                context,
            )?
            .chain(dispatches))
    }

    fn apply_edit_transaction_with_edit_history_kind(
        &mut self,
        edit_transaction: EditTransaction,
        context: &Context,
        kind: EditHistoryKind,
    ) -> anyhow::Result<Dispatches> {
        // Apply the transaction to the buffer
        let last_visible_line = self.last_visible_line(context);
        let (new_selection_set, dispatches, diff_edits) =
            self.buffer.borrow_mut().apply_edit_transaction(
                &edit_transaction,
                self.selection_set.clone(),
                self.mode != Mode::Insert,
                true,
                last_visible_line,
                kind,
            )?;

        // Create a BufferEditTransaction dispatch for external integrations
        let buffer_edit_dispatch = if context.is_running_as_embedded() {
            edit_transaction
                .edits()
                .is_empty()
                .not()
                .then(|| {
                    // Get the path for the buffer
                    self.buffer().path().map(|path| {
                        // Create a dispatch to send buffer edit transaction to external integrations
                        Dispatches::one(Dispatch::ToHostApp(ToHostApp::BufferEditTransaction {
                            path,
                            edits: diff_edits,
                        }))
                    })
                })
                .flatten()
                .unwrap_or_default()
        } else {
            Dispatches::default()
        };

        self.set_selection_set(new_selection_set, context);

        self.recalculate_scroll_offset(context);

        self.clamp(context)?;

        // Add the buffer edit transaction dispatch
        let dispatches = self
            .get_document_did_change_dispatch()
            .chain(buffer_edit_dispatch)
            .chain(dispatches);

        Ok(dispatches)
    }

    pub fn apply_edit_transaction(
        &mut self,
        edit_transaction: EditTransaction,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        self.apply_edit_transaction_with_edit_history_kind(
            edit_transaction,
            context,
            EditHistoryKind::Coarse,
        )
    }

    pub fn get_document_did_change_dispatch(&mut self) -> Dispatches {
        [Dispatch::DocumentDidChange {
            component_id: self.id(),
            batch_id: self.buffer().batch_id().clone(),
            path: self.buffer().path(),
            content: self.buffer().rope().to_string(),
            language: self.buffer().language(),
        }]
        .into_iter()
        .collect_vec()
        .into()
    }

    pub fn undo(
        &mut self,
        context: &Context,
        reparse_tree: bool,
    ) -> anyhow::Result<Option<(Dispatches, EditHistoryKind)>> {
        self.undo_or_redo(true, context, reparse_tree)
    }

    pub fn redo(
        &mut self,
        context: &Context,
        reparse_tree: bool,
    ) -> anyhow::Result<Option<(Dispatches, EditHistoryKind)>> {
        self.undo_or_redo(false, context, reparse_tree)
    }

    pub fn swap_cursor(&mut self, context: &Context) {
        self.cursor_direction = match self.cursor_direction {
            Direction::Start => Direction::End,
            Direction::End => Direction::Start,
        };
        self.recalculate_scroll_offset(context);
    }

    pub fn get_selection_set(
        &self,
        mode: &SelectionMode,
        movement: Movement,
        context: &Context,
    ) -> anyhow::Result<Option<SelectionSet>> {
        self.selection_set.generate(
            &self.buffer.borrow(),
            mode,
            &movement.into_movement_applicandum(self.selection_set.sticky_column_index()),
            &self.cursor_direction,
            context,
        )
    }

    pub fn get_cursor_char_index(&self) -> CharIndex {
        self.selection_set
            .primary_selection()
            .to_char_index(&self.cursor_direction)
    }

    pub fn enable_selection_extension(&mut self) {
        self.selection_set.enable_selection_extension();
    }

    pub fn disable_selection_extension(&mut self) {
        self.selection_set.unset_initial_range();
    }

    pub fn handle_key_event(
        &mut self,
        context: &Context,
        key_event: KeyEvent,
    ) -> anyhow::Result<Dispatches> {
        let combined_key_event = context.keyboard_layout().make_combined_key_event(key_event);
        match self.handle_universal_key(&combined_key_event)? {
            Some(dispatches) => Ok(dispatches),
            None => match &mut self.keymap_override {
                Some(keymap_override) => match key_event.kind {
                    KeyEventKind::Press => {
                        keymap_override.handle_press(context, combined_key_event)
                    }
                    KeyEventKind::Release => {
                        keymap_override.handle_release(context, combined_key_event)
                    }
                },
                None => {
                    if let Mode::Insert = self.mode {
                        self.handle_insert_mode(combined_key_event)
                    } else {
                        let translated_key_event =
                            context.keyboard_layout().make_combined_key_event(key_event);
                        let keymap_legend_config = self.get_current_keymap_legend_config();

                        if let Some(keybinding) =
                            keymap_legend_config.keymap().get(&translated_key_event)
                        {
                            return Ok(keybinding.get_dispatches());
                        }
                        log::info!("unhandled event: {combined_key_event:?}");
                        Ok(vec![].into())
                    }
                }
            },
        }
    }

    pub fn delete_one(&mut self, context: &Context, cut: bool) -> anyhow::Result<Dispatches> {
        // Capture texts before building the edit transaction, so that the extended
        // selection range is used for both the clipboard and the kill ring.
        // (Calling `self.copy()` has a side effect of disabling selection extension,
        // which would cause the subsequent edit transaction to use the wrong range.)
        let current_texts = self.get_current_texts();
        let initial_dispatches: Dispatches = if cut {
            Dispatches::one(Dispatch::SetClipboardContent {
                copied_texts: current_texts.clone(),
            })
        } else {
            Dispatches::default()
        }
        .append(Dispatch::AddKillRingEntry {
            texts: current_texts,
        });

        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let delete_range = selection.extended_range();

                    // Ensure the delete range is at least one character long

                    let delete_range = if selection.extended_range().is_empty()
                        && delete_range.start < CharIndex(self.buffer().len_chars())
                    {
                        (delete_range.start..delete_range.start + 1).into()
                    } else {
                        delete_range
                    };

                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                delete_range,
                                Rope::new(),
                            )),
                            Action::Select(
                                selection
                                    .clone()
                                    .set_range((delete_range.start..delete_range.start + 1).into())
                                    .set_initial_range(None),
                            ),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect(),
        );

        let _ = self.enter_normal_mode(context);

        Ok(initial_dispatches.chain(self.apply_edit_transaction(edit_transaction, context)?))
    }

    /// Similar to Change in Vim, but does not copy the current selection
    pub fn change(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let range = selection.extended_range();
                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                range,
                                Rope::new(),
                            )),
                            Action::Select(
                                selection
                                    .clone()
                                    .set_range((range.start..range.start).into())
                                    .set_initial_range(None),
                            ),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect(),
        );

        Ok(Dispatches::one(Dispatch::AddKillRingEntry {
            texts: self.get_current_texts(),
        })
        .chain(
            self.apply_edit_transaction(edit_transaction, context)?
                .chain(self.enter_insert_mode(Direction::Start, context)?),
        ))
    }

    pub fn change_cut(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        Ok(self.copy().chain(self.change(context)?))
    }

    pub fn insert(
        &mut self,
        s: &str,
        context: &Context,
        kind: EditHistoryKind,
    ) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| {
                    let range = selection.extended_range();
                    let new_char_index = range.start + s.chars().count();
                    ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                {
                                    let start = selection.to_char_index(&Direction::End);
                                    (start..start).into()
                                },
                                Rope::from_str(s),
                            )),
                            Action::Select(
                                selection
                                    .clone()
                                    .set_range((new_char_index..new_char_index).into()),
                            ),
                        ]
                        .to_vec(),
                    )
                })
                .into(),
        );

        self.apply_edit_transaction_with_edit_history_kind(edit_transaction, context, kind)
    }

    pub fn get_request_params(&self) -> Option<RequestParams> {
        let position = self.get_cursor_position().ok()?;
        let selection_end = self
            .buffer
            .borrow()
            .char_to_position(self.selection_set.primary_selection().extended_range().end)
            .unwrap_or(position);
        self.path().map(|path| RequestParams {
            path,
            position,
            selection_end,
            context: ResponseContext {
                scope: None,
                description: None,
            },
        })
    }

    pub fn set_selection_mode(
        &mut self,
        if_current_not_found: IfCurrentNotFound,
        selection_mode: SelectionMode,
        context: &Context,
        prior_change: Option<PriorChange>,
    ) -> anyhow::Result<Dispatches> {
        self.clear_incremental_search_matches();
        self.handle_prior_change(prior_change);
        if self.mode == Mode::MultiCursor {
            let selection_set = self.selection_set.clone().set_mode(selection_mode.clone());
            let selection_set = if let Some(all_selections) = selection_set.all_selections(
                &self.buffer.borrow(),
                &self.cursor_direction,
                context,
            )? {
                let selection_set = {
                    let selections = self
                        .selection_set
                        .map(|selection| {
                            let range = selection.extended_range();
                            all_selections
                                .iter()
                                .filter(|selection| {
                                    range.is_supserset_of(&selection.extended_range())
                                })
                                .collect_vec()
                        })
                        .into_iter()
                        .flatten()
                        .collect_vec();
                    if let Some((head, tail)) = selections.split_first() {
                        selection_set.set_selections(NonEmpty {
                            head: (**head).clone(),
                            tail: tail.iter().map(|selection| (**selection).clone()).collect(),
                        })
                    } else {
                        selection_set
                    }
                };
                selection_set
            } else {
                selection_set
            };
            Ok(self
                .update_selection_set(selection_set, true, context)
                .append(Dispatch::ToEditor(EnterNormalMode)))
        } else {
            if self.reveal == Some(Reveal::CurrentSelectionMode)
                && self.selection_set.mode() != &selection_mode
            {
                self.reveal = None;
            }

            self.move_selection_with_selection_mode_without_global_mode(
                Movement::Current(if_current_not_found),
                selection_mode.clone(),
                context,
            )
            .map(|dispatches| {
                Dispatches::one(Dispatch::SetGlobalMode(None))
                    .chain(dispatches)
                    .append_some(if selection_mode.is_contiguous() {
                        None
                    } else {
                        Some(Dispatch::SetLastNonContiguousSelectionMode(Either::Left(
                            selection_mode,
                        )))
                    })
            })
        }
    }

    fn move_selection_with_selection_mode(
        &mut self,
        context: &Context,
        movement: Movement,
        selection_mode: SelectionMode,
    ) -> anyhow::Result<Dispatches> {
        if let Some(global_mode) = &context.mode() {
            match global_mode {
                GlobalMode::QuickfixListItem => {
                    Ok(vec![Dispatch::GotoQuickfixListItem(movement)].into())
                }
            }
        } else {
            self.move_selection_with_selection_mode_without_global_mode(
                movement,
                selection_mode,
                context,
            )
        }
    }

    pub fn handle_movement(
        &mut self,
        context: &Context,
        movement: Movement,
    ) -> anyhow::Result<Dispatches> {
        self.copied_text_history_offset.reset();
        match self.mode {
            Mode::Normal => self.move_selection_with_selection_mode(
                context,
                movement,
                self.selection_set.mode().clone(),
            ),
            Mode::Swap => self.swap(movement, context),
            Mode::MultiCursor => self
                .add_cursor(
                    &movement.into_movement_applicandum(self.selection_set.sticky_column_index()),
                    context,
                )
                .map(|_| Dispatches::default()),
            Mode::Insert => Ok(Dispatches::default()),
        }
    }

    pub fn toggle_marks(&mut self) -> Dispatches {
        let selections = self
            .selection_set
            .map(|selection| selection.extended_range());

        self.path()
            .map(|path| {
                Dispatches::one(Dispatch::SaveMarks {
                    path,
                    marks: selections.iter().copied().collect(),
                })
            })
            .unwrap_or_default()
    }

    pub fn path(&self) -> Option<AbsolutePath> {
        self.editor().buffer().path()
    }

    pub fn enter_insert_mode(
        &mut self,
        direction: Direction,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        self.set_selection_set(
            self.selection_set
                .apply(self.selection_set.mode.clone(), |selection| {
                    let range = selection.extended_range();
                    let char_index = match direction {
                        Direction::Start => range.start,
                        Direction::End => range.end,
                    };
                    Ok(selection
                        .clone()
                        .set_range((char_index..char_index).into())
                        .set_initial_range(None))
                })?,
            context,
        );
        self.mode = Mode::Insert;
        self.cursor_direction = Direction::Start;
        self.insert_session.increment();
        Ok(Dispatches::one(Dispatch::RequestSignatureHelp))
    }

    pub fn enter_normal_mode(&mut self, context: &Context) -> anyhow::Result<()> {
        if self.mode == Mode::Insert {
            // This is necessary for cursor to not overflow after exiting insert mode
            self.set_selection_set(
                self.selection_set
                    .apply(self.selection_set.mode.clone(), |selection| {
                        let range = {
                            if let Ok(position) = self
                                .buffer()
                                .char_to_position(selection.extended_range().start)
                            {
                                let start = selection.extended_range().start
                                    - if position.column > 0 { 1 } else { 0 };
                                (start..start + 1).into()
                            } else {
                                selection.extended_range()
                            }
                        };
                        Ok(selection.clone().set_range(range))
                    })?,
                context,
            );
            self.clamp(context)?;
            self.buffer_mut().reparse_tree()?;
            self.restore_selection_unit_after_insert(context)?;
        }
        // TODO: continue from here, need to add test: upon exiting insert mode, should close all panels
        // Maybe we should call this function the exit_insert_mode?

        self.mode = Mode::Normal;
        self.selection_set.unset_initial_range();
        Ok(())
    }

    /// After leaving Insert mode, the selection is shrunk to the character before the cursor.
    /// For unit-based selection modes, expand it back to the unit under that character,
    /// so that the selection is consistent with the current selection mode.
    ///
    /// Falls back to the single character when the unit does not touch the
    /// character before the cursor (e.g. after typing a newline), so that
    /// the selection never jumps away from the edit.
    fn restore_selection_unit_after_insert(&mut self, context: &Context) -> anyhow::Result<()> {
        use SelectionMode::*;
        let mode = self.selection_set.mode().clone();
        if !matches!(mode, Subword | Word | BigWord | Line | LineFull) {
            return Ok(());
        }
        let selection_set = {
            let buffer = self.buffer.borrow();
            self.selection_set
                .apply(self.selection_set.mode.clone(), |selection| {
                    let char_range = selection.extended_range();
                    let restored = Selection::get_selection_(
                        &buffer,
                        selection,
                        &mode,
                        &MovementApplicandum::Current(IfCurrentNotFound::LookBackward),
                        &self.cursor_direction,
                        context,
                    )?
                    .map(|result| result.selection)
                    .filter(|restored| {
                        let range = restored.extended_range();
                        range.start <= char_range.start && char_range.start <= range.end
                    });
                    Ok(restored.unwrap_or_else(|| selection.clone()))
                })?
        };
        self.set_selection_set(selection_set, context);
        Ok(())
    }

    #[cfg(test)]
    pub fn jump_chars(&self) -> Vec<char> {
        self.jumps().iter().map(|jump| jump.character).collect_vec()
    }

    pub fn jumps(&self) -> &[Jump] {
        match &self.keymap_override {
            Some(EditorKeymapOverride::Jumps(jump_override)) => &jump_override.jumps,
            _ => &[],
        }
    }

    // TODO: handle mouse click
    #[allow(dead_code)]
    pub fn set_cursor_position(
        &mut self,
        row: usize,
        column: usize,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let start = (self.buffer.borrow().line_to_char(row)?) + column;
        let primary = self
            .selection_set
            .primary_selection()
            .clone()
            .set_range((start..start).into());
        Ok(self.update_selection_set(
            self.selection_set
                .clone()
                .set_selections(NonEmpty::new(primary)),
            true,
            context,
        ))
    }

    /// Get the selection that preserves the syntactic structure of the current selection.
    ///
    /// Returns a valid edit transaction if there is any, otherwise `Left(current_selection)`.
    fn get_valid_selection(
        &self,
        current_selection: &Selection,
        selection_mode: &SelectionMode,
        movement: &Movement,
        get_actual_edit_transaction: impl Fn(
            /* current */ &Selection,
            /* next */ &Selection,
        ) -> anyhow::Result<EditTransaction>,
        context: &Context,
    ) -> anyhow::Result<Either<Selection, EditTransaction>> {
        let current_selection = current_selection.clone();

        let buffer = self.buffer.borrow();

        // Loop until the edit transaction does not result in errorneous node
        let mut next_selection = Selection::get_selection_(
            &buffer,
            // Collapse selection so that "Swapping extended selection" works
            &current_selection
                .clone()
                .collapsed_to_anchor_range(&movement.to_direction()),
            selection_mode,
            &movement.into_movement_applicandum(self.selection_set.sticky_column_index()),
            &self.cursor_direction,
            context,
        )?
        .unwrap_or_else(|| current_selection.clone().into())
        .selection;

        if next_selection.eq(&current_selection) {
            return Ok(Either::Left(current_selection));
        }

        loop {
            let edit_transaction =
                get_actual_edit_transaction(&current_selection, &next_selection)?;
            let current_node = buffer.get_current_node(&current_selection, false)?;

            let new_buffer = {
                let mut new_buffer = self.buffer.borrow().clone();
                if new_buffer
                    .apply_edit_transaction(
                        &edit_transaction,
                        self.selection_set.clone(),
                        true,
                        true,
                        self.last_visible_line(context),
                        EditHistoryKind::Coarse,
                    )
                    .is_err()
                {
                    continue;
                }
                new_buffer
            };

            let text_at_next_selection: Rope = buffer.slice(&next_selection.extended_range())?;

            let next_nodes = edit_transaction
                .selections()
                .into_iter()
                .map(|selection| -> anyhow::Result<_> {
                    new_buffer.get_current_node(selection, false)
                })
                .collect::<Result<Vec<_>, _>>()?;

            // Why don't we just use `tree.root_node().has_error()` instead?
            // Because I assume we want to be able to swap even if some part of the tree
            // contains error
            if !selection_mode.is_node()
                || (!text_at_next_selection.to_string().trim().is_empty()
                    && next_nodes
                        .iter()
                        .all(|next_node| match (current_node, next_node) {
                            (Some(current_node), Some(next_node)) => {
                                current_node.byte_range().len() == next_node.byte_range().len()
                            }
                            (_, _) => true,
                        })
                    && !new_buffer.has_syntax_error_at(edit_transaction.range()))
            {
                return Ok(Either::Right(get_actual_edit_transaction(
                    &current_selection,
                    &next_selection,
                )?));
            }

            // Get the next selection
            let new_selection = Selection::get_selection_(
                &buffer,
                &next_selection,
                selection_mode,
                &movement.into_movement_applicandum(self.selection_set.sticky_column_index()),
                &self.cursor_direction,
                context,
            )?
            .unwrap_or_else(|| next_selection.clone().into())
            .selection;

            if next_selection.eq(&new_selection) {
                return Ok(Either::Left(current_selection));
            }

            next_selection = new_selection;
        }
    }

    fn make_swap_action_groups(
        rope: &Rope,
        first_selection: &Selection,
        first_selection_range: CharIndexRange,
        first_selection_text: Rope,
        second_selection_range: CharIndexRange,
        second_selection_text: Rope,
    ) -> Vec<ActionGroup> {
        let new_select_range: CharIndexRange = (second_selection_range.start
            ..(second_selection_range.start + first_selection_text.len_chars()))
            .into();

        let selection = first_selection.clone().apply_offset(
            (new_select_range.start.0 as isize) - (first_selection_range.start.0 as isize),
        );
        [
            ActionGroup::new(
                [Action::edit_without_offset(Edit::new(
                    rope,
                    first_selection_range,
                    second_selection_text.clone(),
                ))]
                .to_vec(),
            ),
            ActionGroup::new(
                [
                    Action::edit_without_offset(Edit::new(
                        rope,
                        second_selection_range,
                        first_selection_text.clone(),
                    )),
                    Action::Select(selection),
                ]
                .to_vec(),
            ),
        ]
        .to_vec()
    }

    /// Replace the next selection with the current selection without
    /// making the syntax node invalid.
    fn replace_faultlessly(
        &mut self,
        selection_mode: &SelectionMode,
        movement: Movement,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let buffer = self.buffer.borrow().clone();
        let get_edit_transaction =
            |current_selection: &Selection, next_selection: &Selection| -> anyhow::Result<_> {
                let current_selection_range = current_selection.extended_range();
                let next_selection_range = next_selection
                    .extended_range()
                    // Subtract the current selection range to prevent duplication during swap.
                    // Without this, overlapping selections would duplicate the overlapping text.
                    //
                    // Example: In "foo bar spam", if current = "foo" and next = "foo bar",
                    // swapping without subtraction would produce "foo bar foo spam" instead of "bar foo spam".
                    .subtracts(&current_selection_range);

                let text_at_current_selection: Rope = buffer.slice(&current_selection_range)?;
                let text_at_next_selection: Rope = buffer.slice(&next_selection_range)?;
                Ok(EditTransaction::from_action_groups(
                    Self::make_swap_action_groups(
                        buffer.rope(),
                        current_selection,
                        current_selection_range,
                        text_at_current_selection,
                        next_selection_range,
                        text_at_next_selection,
                    ),
                ))
            };

        let edit_transactions = self
            .selection_set
            .map(|selection| {
                self.get_valid_selection(
                    selection,
                    selection_mode,
                    &movement,
                    get_edit_transaction,
                    context,
                )
            })
            .into_iter()
            .filter_map(|transaction| transaction.ok())
            .filter_map(|transaction| transaction.map_right(Some).right_or(None))
            .collect_vec();

        self.apply_edit_transaction(EditTransaction::merge(edit_transactions), context)
    }

    pub fn swap(&mut self, movement: Movement, context: &Context) -> anyhow::Result<Dispatches> {
        match movement {
            Movement::Last => self.swap_till_last(context),
            Movement::First => self.swap_till_first(context),
            _ => self.replace_faultlessly(&self.selection_set.mode().clone(), movement, context),
        }
    }

    /// Swaps the current selection with the text range from
    /// the first occurrence until just before the current selection.
    fn swap_till_first(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let selection_mode = self.selection_set.mode().clone();
        let edit_transaction = {
            let buffer = self.buffer.borrow();
            EditTransaction::from_action_groups(
                self.selection_set
                    .map(|current_selection| {
                        // Select from the first until before current
                        let selection_mode = selection_mode
                            .to_selection_mode_trait_object(
                                &buffer,
                                current_selection,
                                &self.cursor_direction,
                                context.current_working_directory(),
                                context.quickfix_list_items(),
                                &context.get_marks(self.path()),
                            )
                            .ok()?;

                        let params = selection_mode::SelectionModeParams {
                            buffer: &buffer,
                            current_selection: &current_selection
                                .clone()
                                .collapsed_to_anchor_range(&Direction::Start),
                            cursor_direction: &self.cursor_direction,
                        };
                        let first = selection_mode.first(&params).ok()??.range();
                        // Find the before current selection
                        let before_current = selection_mode.left(&params).ok()??.range();
                        let first_range = current_selection.extended_range();
                        let second_range: CharIndexRange =
                            (first.start()..before_current.end()).into();
                        // Swap the range with the last selection
                        Some(Self::make_swap_action_groups(
                            buffer.rope(),
                            current_selection,
                            first_range,
                            buffer.slice(&first_range).ok()?,
                            second_range,
                            buffer.slice(&second_range).ok()?,
                        ))
                    })
                    .into_iter()
                    .flatten()
                    .flatten()
                    .collect(),
            )
        };
        self.apply_edit_transaction(edit_transaction, context)
    }

    /// Swaps the current selection with the text range from
    /// just after the current selection until the last occurrence.
    fn swap_till_last(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let selection_mode = self.selection_set.mode().clone();
        let edit_transaction = {
            let buffer = self.buffer.borrow();
            EditTransaction::from_action_groups(
                self.selection_set
                    .map(|current_selection| {
                        let selection_mode = selection_mode
                            .to_selection_mode_trait_object(
                                &buffer,
                                current_selection,
                                &self.cursor_direction,
                                context.current_working_directory(),
                                context.quickfix_list_items(),
                                &context.get_marks(self.path()),
                            )
                            .ok()?;
                        let params = selection_mode::SelectionModeParams {
                            buffer: &buffer,
                            current_selection: &current_selection
                                .clone()
                                .collapsed_to_anchor_range(&Direction::End),
                            cursor_direction: &self.cursor_direction,
                        };

                        // Select from the first until before current
                        let last = selection_mode.last(&params).ok()??.range();
                        // Find the before current selection
                        let after_current = selection_mode.right(&params).ok()??.range();
                        let first_range = current_selection.extended_range();
                        let second_range: CharIndexRange =
                            (after_current.start()..last.end()).into();
                        // Swap the range with the last selection
                        Some(Self::make_swap_action_groups(
                            buffer.rope(),
                            current_selection,
                            first_range,
                            buffer.slice(&first_range).ok()?,
                            second_range,
                            buffer.slice(&second_range).ok()?,
                        ))
                    })
                    .into_iter()
                    .flatten()
                    .flatten()
                    .collect(),
            )
        };
        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn add_cursor(
        &mut self,
        movement: &MovementApplicandum,
        context: &Context,
    ) -> anyhow::Result<()> {
        let mut add_selection = |movement: &MovementApplicandum| {
            self.selection_set.add_selection(
                &self.buffer.borrow(),
                movement,
                &self.cursor_direction,
                context,
            )
        };
        match movement {
            MovementApplicandum::First => {
                while let Ok(true) = add_selection(&MovementApplicandum::Left) {}
            }
            MovementApplicandum::Last => {
                while let Ok(true) = add_selection(&MovementApplicandum::Right) {}
            }
            other_movement => {
                add_selection(other_movement)?;
            }
        };
        self.recalculate_scroll_offset(context);
        Ok(())
    }

    #[cfg(test)]
    pub fn get_selected_texts(&self) -> Vec<String> {
        let buffer = self.buffer.borrow();
        let mut selections = self
            .selection_set
            .map(|selection| -> anyhow::Result<_> {
                Ok((
                    selection.extended_range(),
                    buffer.slice(&selection.extended_range())?.to_string(),
                ))
            })
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        selections.sort_by_key(|a| a.0.start.0);
        selections
            .into_iter()
            .map(|selection| selection.1)
            .collect()
    }

    #[cfg(test)]
    pub fn text(&self) -> String {
        let buffer = self.buffer.borrow().clone();
        buffer.rope().slice(0..buffer.len_chars()).to_string()
    }

    pub fn dimension(&self) -> Dimension {
        self.rectangle.dimension()
    }

    fn apply_scroll(&mut self, direction: Direction, scroll_height: usize) {
        self.scroll_offset_before_shrink = None;
        self.scroll_offset = match direction {
            Direction::Start => self.scroll_offset.saturating_sub(scroll_height),
            Direction::End => self.scroll_offset.saturating_add(scroll_height),
        };
    }

    pub fn backspace(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| {
                    let start = CharIndex(selection.extended_range().start.0.saturating_sub(1));
                    ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                (start..selection.extended_range().start).into(),
                                Rope::from(""),
                            )),
                            Action::Select(selection.clone().set_range((start..start).into())),
                        ]
                        .to_vec(),
                    )
                })
                .into(),
        );

        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn delete_character_forward(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| {
                    let end = CharIndex(
                        (selection.extended_range().end.0 + 1)
                            .min(self.buffer().rope().len_chars()),
                    );
                    ActionGroup::new(
                        [
                            Action::Edit(Edit::new(
                                self.buffer().rope(),
                                (selection.extended_range().end..end).into(),
                                Rope::from(""),
                            )),
                            Action::Select(selection.clone()),
                        ]
                        .to_vec(),
                    )
                })
                .into(),
        );

        self.apply_edit_transaction(edit_transaction, context)
    }

    /// Computes the word (or subword, if `short`) boundary range starting
    /// from `current_selection`'s cursor, in `direction`. This is the range
    /// that `delete_word` deletes: the current word plus the gap (e.g.
    /// whitespace) between it and the previous/next word, clamped to the
    /// edges of the buffer.
    fn word_boundary_range(
        &self,
        current_selection: &Selection,
        short: bool,
        direction: Direction,
        context: &Context,
    ) -> anyhow::Result<CharIndexRange> {
        let current_range = current_selection.extended_range();

        let len_chars = self.buffer().rope().len_chars();

        let cursor_char_index = {
            let index = CharIndex(current_range.start.0.min(len_chars));
            match direction {
                Direction::Start => index - 1,
                Direction::End => index,
            }
        };

        let get_word = |range: CharIndexRange, movement: Movement| {
            Selection::get_selection_(
                &self.buffer(),
                &current_selection.clone().set_range(range),
                &if short {
                    SelectionMode::Subword
                } else {
                    SelectionMode::Word
                },
                &movement.into_movement_applicandum(self.selection_set.sticky_column_index()),
                &self.cursor_direction,
                context,
            )
            .map(|option| option.map(|result| result.selection))
        };

        let Some(current_word) = get_word(
            (cursor_char_index..cursor_char_index).into(),
            Movement::Current(direction.to_if_current_not_found()),
        )?
        else {
            return Ok(current_range);
        };

        let other_word = {
            get_word(
                current_word.range(),
                match direction {
                    Direction::Start => Movement::Previous,
                    Direction::End => Movement::Next,
                },
            )?
        };

        let boundary_range = if let Some(other_word) = other_word {
            let other_word_range = other_word.extended_range();

            if other_word_range == current_word.range() {
                current_word.range()
            } else {
                CharIndexRange::from(match direction {
                    Direction::Start => {
                        let end = current_word.range().end;
                        let current_line =
                            self.buffer().char_to_line(current_word.range().start)?;
                        // If the previous word is on a different line, stop
                        // the deletion at the first non-whitespace character
                        // of the current line instead of crossing the
                        // newline, so indentation is preserved and lines are
                        // not merged (matching Vim's behaviour).
                        let start =
                            if self.buffer().char_to_line(other_word_range.end)? != current_line {
                                other_word_range.end.max(
                                    self.buffer()
                                        .first_non_whitespace_char_index(current_line)?,
                                )
                            } else {
                                other_word_range.end
                            };
                        start..end
                    }
                    Direction::End => {
                        let start = current_word.range().start;
                        let end = other_word_range.start;
                        start..end
                    }
                })
            }
        } else {
            current_word.range()
        };

        let boundary_range: CharIndexRange = match direction {
            Direction::Start => {
                if cursor_char_index == CharIndex(0) {
                    (CharIndex(0)..CharIndex(0)).into()
                } else {
                    boundary_range
                }
            }
            Direction::End => {
                let max_cursor_char_index = CharIndex(self.buffer().len_chars());
                if cursor_char_index == max_cursor_char_index {
                    (max_cursor_char_index..max_cursor_char_index).into()
                } else {
                    boundary_range
                }
            }
        };

        Ok(boundary_range)
    }

    pub fn delete_word(
        &mut self,
        short: bool,
        context: &Context,
        direction: Direction,
    ) -> Result<Dispatches, anyhow::Error> {
        let action_groups = self
            .selection_set
            .map(|current_selection| -> anyhow::Result<_> {
                let delete_range =
                    self.word_boundary_range(current_selection, short, direction.clone(), context)?;

                let start = delete_range.start;
                let end = delete_range.end;

                Ok(ActionGroup::new(
                    [
                        Action::edit_without_offset(Edit::new(
                            self.buffer().rope(),
                            (start..end).into(),
                            Rope::from(""),
                        )),
                        Action::Select(current_selection.clone().set_range((start..start).into())),
                    ]
                    .to_vec(),
                ))
            })
            .into_iter()
            .flatten()
            .collect();
        let edit_transaction = EditTransaction::from_action_groups(action_groups);
        self.apply_edit_transaction(edit_transaction, context)
    }

    /// Computes the word (or subword, if `short`) boundary that
    /// `current_selection`'s cursor is on or adjacent to, in `direction`,
    /// clamped to the edges of the buffer. Unlike `word_boundary_range`,
    /// this does not extend the range to merge in the gap (e.g. whitespace)
    /// before/after the word, so `move_word` lands the cursor right at the
    /// word's own boundary instead of skipping past it to the next word.
    fn current_word_range(
        &self,
        current_selection: &Selection,
        short: bool,
        direction: Direction,
        context: &Context,
    ) -> anyhow::Result<CharIndexRange> {
        let current_range = current_selection.extended_range();

        let len_chars = self.buffer().rope().len_chars();

        let cursor_char_index = {
            let index = CharIndex(current_range.start.0.min(len_chars));
            match direction {
                Direction::Start => index - 1,
                Direction::End => index,
            }
        };

        match direction {
            Direction::Start if cursor_char_index == CharIndex(0) => {
                return Ok((CharIndex(0)..CharIndex(0)).into())
            }
            Direction::End if cursor_char_index == CharIndex(len_chars) => {
                return Ok((cursor_char_index..cursor_char_index).into())
            }
            _ => {}
        }

        let get_word = |range: CharIndexRange, movement: Movement| {
            Selection::get_selection_(
                &self.buffer(),
                &current_selection.clone().set_range(range),
                &if short {
                    SelectionMode::Subword
                } else {
                    SelectionMode::Word
                },
                &movement.into_movement_applicandum(self.selection_set.sticky_column_index()),
                &self.cursor_direction,
                context,
            )
            .map(|option| option.map(|result| result.selection))
        };

        let Some(current_word) = get_word(
            (cursor_char_index..cursor_char_index).into(),
            Movement::Current(direction.to_if_current_not_found()),
        )?
        else {
            return Ok(current_range);
        };

        Ok(current_word.range())
    }

    /// Moves the cursor by word (or subword, if `short`) boundary, without
    /// deleting anything, in `direction`.
    pub fn move_word(
        &mut self,
        short: bool,
        context: &Context,
        direction: Direction,
    ) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let range =
                        self.current_word_range(selection, short, direction.clone(), context)?;
                    let target = match &direction {
                        Direction::Start => range.start,
                        Direction::End => range.end,
                    };
                    Ok(ActionGroup::new(
                        [Action::Select(
                            selection
                                .clone()
                                .set_range((target..target).into())
                                .set_initial_range(None),
                        )]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect(),
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    /// Replace the <movement> selection with the current selection
    pub fn eat(&mut self, movement: &Movement, context: &Context) -> anyhow::Result<Dispatches> {
        let buffer = self.buffer.borrow().clone();
        let edit_transactions = self.selection_set.map(|selection| {
            let get_edit_transaction =
                |current_selection: &Selection, other_selection: &Selection| -> anyhow::Result<_> {
                    let range = current_selection
                        .extended_range()
                        .start
                        .min(other_selection.extended_range().start)
                        ..current_selection
                            .extended_range()
                            .end
                            .max(other_selection.extended_range().end);
                    let new: Rope = buffer.slice(&current_selection.extended_range())?;

                    let new_len_chars = new.len_chars();
                    Ok(EditTransaction::from_action_groups(
                        [ActionGroup::new(
                            [
                                Action::edit_without_offset(Edit::new(
                                    self.buffer().rope(),
                                    range.clone().into(),
                                    new,
                                )),
                                Action::Select(current_selection.clone().set_range(
                                    (range.start..(range.start + new_len_chars)).into(),
                                )),
                            ]
                            .to_vec(),
                        )]
                        .to_vec(),
                    ))
                };
            self.get_valid_selection(
                selection,
                self.selection_set.mode(),
                movement,
                get_edit_transaction,
                context,
            )
        });
        let edit_transaction = EditTransaction::merge(
            edit_transactions
                .into_iter()
                .filter_map(|edit_transaction| edit_transaction.ok())
                .filter_map(|edit_transaction| edit_transaction.map_right(Some).right_or(None))
                .collect(),
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn buffer(&self) -> Ref<'_, Buffer> {
        self.buffer.borrow()
    }

    pub fn buffer_rc(&self) -> Rc<RefCell<Buffer>> {
        self.buffer.clone()
    }

    pub fn buffer_mut(&mut self) -> RefMut<'_, Buffer> {
        self.buffer.borrow_mut()
    }

    fn update_buffer(&mut self, s: &str) -> Dispatches {
        self.buffer.borrow_mut().update(s)
    }

    fn scroll(
        &mut self,
        direction: Direction,
        scroll_height: usize,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let position = self
            .selection_set
            .primary_selection()
            .extended_range()
            .start
            .to_position(&self.buffer());
        let line = if direction == Direction::End {
            position.line.saturating_add(scroll_height)
        } else {
            position.line.saturating_sub(scroll_height)
        }
        .min(self.buffer().len_lines().saturating_sub(1));
        let position = Position { line, column: 0 };
        let start = position.to_char_index(&self.buffer())?;
        let selection_mode = self.selection_set.mode().clone();
        self.selection_set = SelectionSet::new(NonEmpty::new(
            self.selection_set
                .primary_selection()
                .clone()
                .set_range((start..start).into()),
        ))
        .set_mode(selection_mode);
        let dispatches =
            self.handle_movement(context, Movement::Current(IfCurrentNotFound::LookForward))?;
        self.align_selection_to_center(context);
        Ok(dispatches)
    }

    /// This returns a vector of selections
    /// with a gap that is the maximum of previous-current gap and current-next gap.
    ///
    /// Used by `Self::paste` and `Self::open`.
    fn get_selection_set_with_gap(
        &self,
        get_gap_movement: &GetGapMovement,
        context: &Context,
    ) -> anyhow::Result<Vec<(Selection, Rope)>> {
        self.selection_set
            .map(|selection| {
                let object = self.get_selection_mode_trait_object(
                    selection,
                    true,
                    context.current_working_directory(),
                    context.quickfix_list_items(),
                    &context.get_marks(self.path()),
                )?;
                let buffer = self.buffer.borrow();
                let gap = object.get_paste_gap(
                    &selection_mode::SelectionModeParams {
                        buffer: &buffer,
                        current_selection: selection,
                        cursor_direction: &self.cursor_direction,
                    },
                    get_gap_movement,
                );
                Ok((selection.clone(), gap.into()))
            })
            .into_iter()
            .collect::<anyhow::Result<Vec<_>>>()
    }

    fn open_vertically(
        &mut self,
        context: &Context,
        direction: Direction,
    ) -> Result<Dispatches, anyhow::Error> {
        let edit_transaction =
            self.get_paste_vertically_edit_transaction(direction.clone(), |_| "".to_string());
        Ok(self
            .apply_edit_transaction(edit_transaction, context)?
            .append(Dispatch::ToEditor(EnterInsertMode(direction))))
    }

    fn open(
        &mut self,
        context: &Context,
        get_gap_movement: GetGapMovement,
    ) -> Result<Dispatches, anyhow::Error> {
        let direction = get_gap_movement.to_direction();
        let edit_transaction = EditTransaction::from_action_groups(
            self.get_selection_set_with_gap(&get_gap_movement, context)?
                .into_iter()
                .map(|(selection, gap)| {
                    let gap_len = gap.len_chars();
                    ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                {
                                    let start = match direction {
                                        Direction::Start => selection.range().start,
                                        Direction::End => selection.range().end,
                                    };
                                    (start..start).into()
                                },
                                gap,
                            )),
                            Action::Select(selection.clone().set_range({
                                let start = match direction {
                                    Direction::Start => selection.range().start,
                                    Direction::End => selection.range().end + gap_len,
                                };
                                (start..start).into()
                            })),
                        ]
                        .to_vec(),
                    )
                })
                .collect_vec(),
        );

        Ok(self
            .apply_edit_transaction(edit_transaction, context)?
            .append(Dispatch::ToEditor(EnterInsertMode(direction))))
    }

    pub fn apply_positional_edits(
        &mut self,
        edits: Vec<PositionalEdit>,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups(
            edits
                .into_iter()
                .filter_map(|edit| {
                    let range = edit.range.start.to_char_index(&self.buffer()).ok()?
                        ..edit.range.end.to_char_index(&self.buffer()).ok()?;

                    let action_edit = Action::edit_without_offset(Edit::new(
                        self.buffer().rope(),
                        range.clone().into(),
                        edit.new_text.into(),
                    ));

                    Some(ActionGroup::new(vec![action_edit]))
                })
                .chain(
                    // This is necessary to retain the current selection set
                    self.selection_set
                        .map(|selection| ActionGroup::new(vec![Action::Select(selection.clone())])),
                )
                .collect(),
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn save(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        self.do_save(false, context)
    }

    fn do_save(&mut self, force: bool, context: &Context) -> anyhow::Result<Dispatches> {
        let last_visible_line = self.last_visible_line(context);

        let (dispatches, path) = if context.is_running_as_embedded() {
            (Dispatches::default(), self.path())
        } else {
            self.buffer.borrow_mut().save(
                context,
                self.selection_set.clone(),
                force,
                last_visible_line,
            )?
        };

        let Some(path) = path else {
            return Ok(Dispatches::one(Dispatch::OpenSaveAsPrompt));
        };

        self.clamp(context)?;
        self.cursor_keep_primary_only();
        self.enter_normal_mode(context)?;
        Ok(Dispatches::one(Dispatch::RemainOnlyCurrentComponent)
            .append(Dispatch::DocumentDidSave { path })
            .chain(self.get_document_did_change_dispatch())
            .append(Dispatch::RemainOnlyCurrentComponent)
            .chain(dispatches)
            .append_some(if self.selection_set.mode().is_contiguous() {
                Some(Dispatch::ToEditor(MoveSelection(Movement::Current(
                    IfCurrentNotFound::LookForward,
                ))))
            } else {
                None
            }))
    }

    /// Clamp everything that might be out of bound after the buffer content is modified elsewhere
    fn clamp(&mut self, context: &Context) -> anyhow::Result<()> {
        let len_chars = self.buffer().len_chars();
        self.set_selection_set(self.selection_set.clamp(CharIndex(len_chars))?, context);

        let len_lines = self.buffer().len_lines();
        self.scroll_offset = self.scroll_offset.clamp(0, len_lines);

        Ok(())
    }

    pub fn surround(
        &mut self,
        open: String,
        close: String,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let old = self.buffer().slice(&selection.extended_range())?;
                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                selection.extended_range(),
                                format!("{open}{old}{close}").into(),
                            )),
                            Action::Select(
                                selection.clone().set_range(
                                    (selection.extended_range().start
                                        ..selection.extended_range().end
                                            + open.chars().count()
                                            + close.chars().count())
                                        .into(),
                                ),
                            ),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect_vec(),
        );
        Ok(self
            .apply_edit_transaction(edit_transaction, context)?
            .append(Dispatch::ToEditor(DisableSelectionExtension)))
    }

    fn transform_selection(
        &mut self,
        transformation: Transformation,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map_with_index(|index, selection| -> anyhow::Result<_> {
                    let new: Rope = transformation
                        .apply(
                            index,
                            self.buffer()
                                .slice(&selection.extended_range())?
                                .to_string(),
                        )?
                        .into();
                    let new_char_count = new.chars().count();
                    let range = selection.extended_range();
                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                range,
                                new,
                            )),
                            Action::Select(
                                selection
                                    .clone()
                                    .set_range((range.start..range.start + new_char_count).into())
                                    .set_initial_range(None),
                            ),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .try_collect()?,
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn display_mode(&self) -> String {
        match &self.keymap_override {
            Some(EditorKeymapOverride::Jumps(_)) => "JUMP".to_string(),
            Some(EditorKeymapOverride::FindOneChar(_)) => "ONE".to_string(),
            _ => match &self.mode {
                Mode::Normal => {
                    let prefix = if self.selection_set.is_extended() {
                        "+"
                    } else {
                        ""
                    };
                    format!("{prefix}NORM")
                }
                Mode::Insert => "INST".to_string(),
                Mode::MultiCursor => "MULTI".to_string(),
                Mode::Swap => "SWAP".to_string(),
            },
        }
    }

    pub fn display_selection_mode(&self) -> String {
        let selection_mode = self.selection_set.mode().display();
        let cursor_count = self.selection_set.len();
        format!("{selection_mode: <5}x{cursor_count}")
    }

    pub fn visible_line_range(&self) -> Range<usize> {
        self.visible_line_range_given_scroll_offset_and_height(
            self.scroll_offset,
            self.rectangle.height,
        )
    }

    pub fn visible_line_range_given_scroll_offset_and_height(
        &self,
        scroll_offset: usize,
        height: usize,
    ) -> Range<usize> {
        let start = scroll_offset;
        let end = (start + height).min(self.buffer().len_lines());

        start..end
    }

    pub fn add_cursor_to_all_selections(
        &mut self,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        self.selection_set
            .add_all(&self.buffer.borrow(), &self.cursor_direction, context)?;

        // Enable reveal if the first and last cursor is too far away from each other
        let get_line_index = |selection: &Selection| {
            self.buffer()
                .char_to_line(selection.extended_range().start())
        };
        let first = get_line_index(self.selection_set.selections().first())?;
        let last = get_line_index(self.selection_set.selections().last())?;
        if self.render_area(context).height < last.saturating_sub(first) {
            self.reveal = Some(Reveal::Cursor);
        }
        self.recalculate_scroll_offset(context);
        Ok(Dispatches::default())
    }

    pub fn dispatch_selection_changed(&self) -> Dispatch {
        Dispatch::ToHostApp(ToHostApp::SelectionChanged {
            component_id: self.id(),
            selections: {
                // Rearrange the selection such that selections[cursor_index] will be the first selection
                let cursor_index = self.selection_set.cursor_index;
                let (current, others): (Vec<_>, Vec<_>) = self
                    .selection_set
                    .selections()
                    .into_iter()
                    .enumerate()
                    .partition(|(i, _)| *i == cursor_index);

                current
                    .into_iter()
                    .map(|(_, sel)| sel.clone())
                    .chain(others.into_iter().map(|(_, sel)| sel.clone()))
                    .collect()
            },
        })
    }

    pub fn cursor_keep_primary_only(&mut self) {
        self.mode = Mode::Normal;
        if self.reveal == Some(Reveal::Cursor) {
            self.reveal = None;
        }
        self.selection_set.only();
    }

    fn enter_single_character_mode(&mut self, if_current_not_found: IfCurrentNotFound) {
        self.keymap_override = Some(EditorKeymapOverride::FindOneChar(
            FindOneCharKeymapOverride {
                if_current_not_found,
            },
        ));
    }

    pub fn set_decorations(&mut self, decorations: &[super::suggestive_editor::Decoration]) {
        self.buffer.borrow_mut().set_decorations(decorations);
    }

    fn half_page_height(&self) -> usize {
        let height = if let Some(visible_line_ranges) = self.visible_line_ranges.as_ref() {
            visible_line_ranges
                .iter()
                .map(|range| range.len())
                .max()
                .unwrap_or_default()
        } else {
            self.dimension().height
        };
        height / 2
    }

    #[cfg(test)]
    pub fn match_literal(&mut self, search: &str, context: &Context) -> anyhow::Result<Dispatches> {
        use crate::context::Search;

        self.set_selection_mode(
            IfCurrentNotFound::LookForward,
            SelectionMode::Find {
                search: Search {
                    mode: LocalSearchConfigMode::Regex(crate::list::grep::RegexConfig {
                        escaped: true,
                        case_sensitive: false,
                        match_whole_word: false,
                    }),
                    search: search.to_string(),
                },
            },
            context,
            None,
        )
    }

    pub fn go_to_line(
        &mut self,
        line_index: usize,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let char_index = {
            let buffer = self.buffer();
            let last_line_index = buffer.len_lines().saturating_sub(1);
            buffer.first_non_whitespace_char_index(line_index.min(last_line_index))?
        };
        self.set_char_index_range((char_index..char_index).into(), context)
    }

    pub fn move_to_line_start(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups({
            let buffer = self.buffer();
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let cursor = selection.to_char_index(&self.cursor_direction);
                    let line = buffer.char_to_line(cursor)?;
                    let char_index = buffer.line_to_char(line)?;
                    Ok(ActionGroup::new(
                        [Action::Select(
                            selection
                                .clone()
                                .set_range((char_index..char_index).into())
                                .set_initial_range(None),
                        )]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect()
        });
        self.apply_edit_transaction(edit_transaction, context)
    }

    /// Moves the cursor to the line above/below, preserving the column as
    /// closely as possible (clamping to the target line's length), and
    /// remembering the "desired" column across consecutive calls so that
    /// passing through a shorter line does not forget it (see
    /// `insert_mode_sticky_column`). Does nothing if there is no line
    /// above/below to move to.
    pub fn move_cursor_vertically(
        &mut self,
        context: &Context,
        direction: Direction,
    ) -> anyhow::Result<Dispatches> {
        let is_up = direction == Direction::Start;
        let current_sticky_column = self.insert_mode_sticky_column;
        let next_sticky_column = std::cell::Cell::new(current_sticky_column);

        let action_groups = {
            let buffer = self.buffer();
            let len_lines = buffer.len_lines();
            let line_effective_max_column = |line_index: usize| -> anyhow::Result<usize> {
                let len_chars = buffer.get_line_by_line_index(line_index)?.len_chars();
                // Ropey includes the trailing newline character as part of a
                // line's chars, except for the last line. Exclude it here so
                // that the cursor does not land past the visible content.
                Ok(if line_index + 1 < len_lines {
                    len_chars.saturating_sub(1)
                } else {
                    len_chars
                })
            };
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let cursor = selection.to_char_index(&self.cursor_direction);
                    let position = buffer.char_to_position(cursor)?;
                    let desired_column = current_sticky_column.unwrap_or(position.column);
                    next_sticky_column.set(Some(desired_column));
                    let new_line = if is_up {
                        position.line.checked_sub(1)
                    } else if position.line + 1 < len_lines {
                        Some(position.line + 1)
                    } else {
                        None
                    };
                    let Some(new_line) = new_line else {
                        return Ok(ActionGroup::new(Vec::new()));
                    };
                    let new_column = desired_column.min(line_effective_max_column(new_line)?);
                    let char_index =
                        buffer.position_to_char(Position::new(new_line, new_column))?;
                    Ok(ActionGroup::new(
                        [Action::Select(
                            selection
                                .clone()
                                .set_range((char_index..char_index).into())
                                .set_initial_range(None),
                        )]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect_vec()
        };

        self.insert_mode_sticky_column = next_sticky_column.get();

        self.apply_edit_transaction(EditTransaction::from_action_groups(action_groups), context)
    }

    pub fn move_to_line_end(&mut self) -> anyhow::Result<Dispatches> {
        Ok([
            Dispatch::ToEditor(SelectLine(Movement::Current(
                IfCurrentNotFound::LookForward,
            ))),
            Dispatch::ToEditor(EnterInsertMode(Direction::End)),
        ]
        .to_vec()
        .into())
    }

    pub fn select_all(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        self.handle_dispatch_editors(
            context,
            [
                DisableSelectionExtension,
                (MoveSelection(Movement::First)),
                EnableSelectionExtension,
                (MoveSelection(Movement::Last)),
            ]
            .to_vec(),
        )
    }

    fn move_selection_with_selection_mode_without_global_mode(
        &mut self,
        movement: Movement,
        selection_mode: SelectionMode,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        let dispatches = self.select(selection_mode, movement, context)?;
        self.current_view_alignment = None;

        Ok(dispatches)
    }

    pub fn scroll_page_down(&mut self, context: &Context) -> Result<Dispatches, anyhow::Error> {
        self.scroll(Direction::End, self.half_page_height(), context)
    }

    pub fn scroll_page_up(&mut self, context: &Context) -> Result<Dispatches, anyhow::Error> {
        self.scroll(Direction::Start, self.half_page_height(), context)
    }

    #[cfg(test)]
    pub fn current_view_alignment(&self) -> Option<ViewAlignment> {
        self.current_view_alignment
    }

    pub fn switch_view_alignment(&mut self, context: &Context) {
        self.scroll_offset_before_shrink = None;
        self.current_view_alignment = Some(match self.current_view_alignment {
            Some(ViewAlignment::Top) => {
                self.align_selection_to_center(context);
                ViewAlignment::Center
            }
            Some(ViewAlignment::Center) => {
                self.align_selection_to_bottom(context);
                ViewAlignment::Bottom
            }
            None | Some(ViewAlignment::Bottom) => {
                self.align_selection_to_top();
                ViewAlignment::Top
            }
        });
    }

    fn undo_or_redo(
        &mut self,
        undo: bool,
        context: &Context,
        reparse_tree: bool,
    ) -> Result<Option<(Dispatches, EditHistoryKind)>, anyhow::Error> {
        let last_visible_line = self.last_visible_line(context);

        // Call the appropriate buffer method to perform undo/redo
        let result = if undo {
            self.buffer_mut().undo(last_visible_line, reparse_tree)
        } else {
            self.buffer_mut().redo(last_visible_line, reparse_tree)
        }?;

        // Create dispatches for document changes and buffer edit transaction
        let (dispatches, edit_history_kind) = match result {
            Some((dispatches, selection_set, diff_edits, edits, edit_history_kind)) => {
                // Update selection set
                let update_selection_dispatches =
                    self.update_selection_set(selection_set, false, context);

                // Create a BufferEditTransaction dispatch for external integrations
                let dispatch = if let Some(path) = self.buffer().path() {
                    // Create a dispatch to send buffer edit transaction
                    Dispatches::one(Dispatch::ToHostApp(ToHostApp::BufferEditTransaction {
                        path: path.clone(),
                        edits: diff_edits,
                    }))
                    .append(Dispatch::AppliedEdits { path, edits })
                } else {
                    Dispatches::default()
                };

                let dispatches = dispatches
                    .chain(update_selection_dispatches)
                    .chain(dispatch);

                (dispatches, edit_history_kind)
            }
            Option::None => return Ok(None),
        };

        // Add document did change dispatch
        let dispatches = dispatches.chain(self.get_document_did_change_dispatch());

        // Also send a mode change notification to ensure external integrations are in sync
        let dispatches = dispatches.append(Dispatch::ToHostApp(ToHostApp::ModeChanged));

        log::trace!("undo_or_redo: Returning dispatches");

        Ok(Some((dispatches, edit_history_kind)))
    }

    #[cfg(test)]
    pub fn set_scroll_offset(&mut self, scroll_offset: usize) {
        self.scroll_offset_before_shrink = None;
        self.scroll_offset = scroll_offset;
    }

    #[cfg(test)]
    pub fn set_language(&mut self, language: shared::language::Language) -> anyhow::Result<()> {
        self.buffer_mut().set_language(language)
    }

    pub fn render_area(&self, context: &Context) -> Dimension {
        let Dimension { height, width } = self.dimension();
        Dimension {
            height: height.saturating_sub(self.window_title_height(context)),
            width,
        }
    }

    pub fn apply_dispatches(
        &mut self,
        context: &Context,
        dispatches: Vec<DispatchEditor>,
    ) -> anyhow::Result<Dispatches> {
        let mut result = Vec::new();
        for dispatch in dispatches {
            result.extend(self.handle_dispatch_editor(context, dispatch)?.into_vec());
        }
        Ok(result.into())
    }

    fn enter_swap_mode(&mut self) {
        self.mode = Mode::Swap;
    }

    fn kill_line(
        &mut self,
        direction: Direction,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let buffer = self.buffer();
                    let cursor = selection.get_anchor(&self.cursor_direction);
                    let line_range = buffer.get_line_range_by_char_index(cursor)?;
                    let (delete_range, cursor_start) = match direction {
                        Direction::Start => {
                            let start = line_range.start();
                            let range = (start..cursor).into();
                            let slice = buffer.slice(&range)?.to_string();
                            let start = if slice.is_empty() { start - 1 } else { start };
                            let range = (start..cursor).into();
                            (range, start)
                        }
                        Direction::End => {
                            let range = (cursor..line_range.end()).into();
                            let slice = buffer.slice(&range)?.to_string();
                            let range = if slice == "\n" || range.end.0 == buffer.len_chars() {
                                range
                            } else {
                                (cursor..(line_range.end() - 1)).into()
                            };
                            (range, cursor)
                        }
                    };
                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                delete_range,
                                Rope::new(),
                            )),
                            Action::Select(
                                selection
                                    .clone()
                                    .set_range((cursor_start..cursor_start).into()),
                            ),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect_vec(),
        );
        let dispatches = self
            .apply_edit_transaction(edit_transaction, context)?
            .chain(self.enter_insert_mode(Direction::Start, context)?);
        Ok(dispatches)
    }

    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    pub fn set_regex_highlight_rules(&mut self, regex_highlight_rules: Vec<RegexHighlightRule>) {
        self.regex_highlight_rules = regex_highlight_rules;
    }

    fn go_back(&mut self, context: &Context) {
        let selection_set = self.buffer_mut().previous_selection_set();
        if let Some(selection_set) = selection_set {
            self.set_selection_set(selection_set, context);
        }
    }

    fn go_forward(&mut self, context: &Context) {
        let selection_set = self.buffer_mut().next_selection_set();
        if let Some(selection_set) = selection_set {
            self.set_selection_set(selection_set, context);
        }
    }

    pub fn set_selection_set(&mut self, selection_set: SelectionSet, context: &Context) {
        self.selection_set = selection_set;
        self.recalculate_scroll_offset(context);
    }

    pub fn set_char_index_range(
        &mut self,
        range: CharIndexRange,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        let selection_set = self.char_index_range_to_selection_set(range)?;
        Ok(self.update_selection_set(selection_set, true, context))
    }

    fn select_surround(
        &mut self,
        enclosure: EnclosureKind,
        kind: SurroundKind,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        self.disable_selection_extension();
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let buffer = self.buffer();
                    let cursor_char_index = selection.get_anchor(&self.cursor_direction);
                    if let Some((open_index, close_index)) =
                        crate::surround::get_surrounding_indices(
                            &buffer.content(),
                            enclosure,
                            cursor_char_index,
                            false,
                        )
                    {
                        let offset = match kind {
                            SurroundKind::Inside => 1,
                            SurroundKind::Around => 0,
                        };
                        let range = ((open_index + offset)..(close_index + 1 - offset)).into();
                        Ok(ActionGroup::new(
                            [Action::Select(selection.clone().set_range(range))].to_vec(),
                        ))
                    } else {
                        Ok(ActionGroup::new(Vec::default()))
                    }
                })
                .into_iter()
                .flatten()
                .collect_vec(),
        );
        let _ = self.set_selection_mode(
            IfCurrentNotFound::LookForward,
            SelectionMode::Custom,
            context,
            None,
        );
        self.disable_selection_extension();
        self.apply_edit_transaction(edit_transaction, context)
    }

    fn delete_surround(
        &mut self,
        enclosure: EnclosureKind,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        self.change_surround(enclosure, None, context)
    }

    fn change_surround(
        &mut self,
        from: EnclosureKind,
        to: Option<EnclosureKind>,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        self.disable_selection_extension();
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let buffer = self.buffer();
                    let cursor_char_index = selection.get_anchor(&self.cursor_direction);
                    if let Some((open_index, close_index)) =
                        crate::surround::get_surrounding_indices(
                            &buffer.content(),
                            from,
                            cursor_char_index,
                            true,
                        )
                    {
                        let open_range = (open_index..open_index + 1).into();
                        let close_range = (close_index..close_index + 1).into();
                        let (new_open, new_close) = to
                            .as_ref()
                            .map(|to| to.open_close_symbols_str())
                            .unwrap_or(("", ""));
                        let select_range = (open_index + 1 - new_open.chars().count()
                            ..(close_index + new_close.chars().count()))
                            .into();
                        Ok([
                            ActionGroup::new(
                                [Action::edit_without_offset(Edit::new(
                                    self.buffer().rope(),
                                    open_range,
                                    new_open.into(),
                                ))]
                                .to_vec(),
                            ),
                            ActionGroup::new(
                                [Action::edit_without_offset(Edit::new(
                                    self.buffer().rope(),
                                    close_range,
                                    new_close.into(),
                                ))]
                                .to_vec(),
                            ),
                            ActionGroup::new(
                                [Action::Select(selection.clone().set_range(select_range))]
                                    .to_vec(),
                            ),
                        ]
                        .to_vec())
                    } else {
                        Ok(Vec::default())
                    }
                })
                .into_iter()
                .flatten()
                .flatten()
                .collect_vec(),
        );
        let _ = self.set_selection_mode(
            IfCurrentNotFound::LookForward,
            SelectionMode::Custom,
            context,
            None,
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    fn replace_with_pattern(
        &mut self,
        scope: Scope,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        let config = context.local_search_config(scope);
        match config.mode {
            LocalSearchConfigMode::AstGrep => {
                let edits = if let Some(language) = self.buffer().treesitter_language() {
                    selection_mode::AstGrep::replace(
                        language,
                        &self.content(),
                        &config.search(),
                        &config.replacement(),
                    )?
                } else {
                    Vec::default()
                };
                let edit_transaction = EditTransaction::from_action_groups(
                    self.selection_set
                        .map(|selection| -> anyhow::Result<_> {
                            let byte_range = self
                                .buffer()
                                .char_index_range_to_byte_range(selection.extended_range())?;
                            if let Some((range, new)) = edits.iter().find_map(|edit| {
                                let new: Rope =
                                    String::from_utf8(edit.inserted_text.clone()).ok()?.into();
                                let range = edit.position..edit.position + edit.deleted_length;
                                if byte_range == range {
                                    Some((range, new))
                                } else {
                                    None
                                }
                            }) {
                                let range = self.buffer().byte_range_to_char_index_range(&range)?;
                                let new_len_chars = new.len_chars();
                                Ok(ActionGroup::new(
                                    [
                                        Action::edit_without_offset(Edit::new(
                                            self.buffer().rope(),
                                            range,
                                            new,
                                        )),
                                        Action::Select(selection.clone().set_range(
                                            (range.start..range.start + new_len_chars).into(),
                                        )),
                                    ]
                                    .to_vec(),
                                ))
                            } else {
                                Ok(ActionGroup::new(Vec::default()))
                            }
                        })
                        .into_iter()
                        .flatten()
                        .collect_vec(),
                );
                self.apply_edit_transaction(edit_transaction, context)
            }
            LocalSearchConfigMode::Regex(regex_config) => self.transform_selection(
                Transformation::RegexReplace {
                    regex: MyRegex(regex_config.to_regex(&config.search())?),
                    replacement: config.replacement(),
                },
                context,
            ),
            LocalSearchConfigMode::NamingConventionAgnostic => self.transform_selection(
                Transformation::NamingConventionAgnosticReplace {
                    search: config.search(),
                    replacement: config.replacement(),
                },
                context,
            ),
        }
    }

    #[cfg(test)]
    pub fn copied_text_history_offset(&self) -> isize {
        self.copied_text_history_offset.value()
    }

    fn hidden_parent_line_ranges(&self) -> anyhow::Result<Vec<Range<usize>>> {
        let (hidden_parent_lines, _) = self.get_parent_lines()?;
        Ok(hidden_parent_lines
            .into_iter()
            .map(|line| line.line..line.line + 1)
            .collect_vec())
    }

    fn move_to_last_char(&mut self, context: &Context) -> Dispatches {
        let last_cursor_index = CharIndex(self.buffer().len_chars());
        self.update_selection_set(
            SelectionSet::new(NonEmpty::singleton(
                Selection::default().set_range((last_cursor_index..last_cursor_index).into()),
            )),
            false,
            context,
        )
        .append(Dispatch::ToEditor(EnterInsertMode(Direction::Start)))
    }

    fn pipe_to_shell(
        &mut self,
        command: String,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        self.transform_selection(Transformation::PipeToShell { command }, context)
    }

    fn show_current_tree_sitter_node_sexp(&self) -> Result<Dispatches, anyhow::Error> {
        let buffer = self.buffer();
        let node = buffer.get_current_node(self.selection_set.primary_selection(), false)?;
        let info = node
            .map(|node| node.to_sexp())
            .unwrap_or("[No node found]".to_string());
        Ok(Dispatches::one(Dispatch::ShowGlobalInfo(Info::new(
            "Tree-sitter node S-expression".to_string(),
            info,
        ))))
    }

    fn indent(&mut self, context: &Context) -> Result<Dispatches, anyhow::Error> {
        let indentation: Rope = std::iter::repeat_n(context.indent_char(), context.indent_width())
            .collect::<String>()
            .into();
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let original_range = selection.extended_range();
                    let line_range = self
                        .buffer()
                        .char_index_range_to_line_range(original_range)?;
                    let linewise_range = self
                        .buffer()
                        .line_range_to_full_char_index_range(line_range.clone())?;
                    let content = self.buffer().slice(&linewise_range)?;
                    let modified_lines = content
                        .lines()
                        .enumerate()
                        // Skip the empty line yielded after a trailing newline,
                        // but keep the first line, as the last line of a file can be empty
                        .filter(|(index, line)| *index == 0 || line.len_chars() > 0)
                        .map(|(_, line)| {
                            (
                                indentation.len_chars() as isize,
                                format!("{indentation}{line}"),
                            )
                        })
                        .collect_vec();
                    let length_changes = modified_lines
                        .iter()
                        .map(|(length_change, _)| *length_change)
                        .collect_vec();
                    let length_change: isize = length_changes.into_iter().sum();
                    let new: Rope = modified_lines
                        .into_iter()
                        .map(|(_, line)| line)
                        .join("")
                        .into();
                    let select_range = {
                        let offset: isize = context.indent_width() as isize;
                        let start = original_range.start.apply_offset(offset);
                        let original_len = original_range.len();
                        let end =
                            (start + original_len + length_change as usize).apply_offset(-offset);
                        start..end
                    };

                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                linewise_range,
                                new,
                            )),
                            Action::Select(selection.clone().set_range(select_range.into())),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect_vec(),
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    fn dedent(&mut self, context: &Context) -> Result<Dispatches, anyhow::Error> {
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let original_range = selection.extended_range();
                    let line_range = self
                        .buffer()
                        .char_index_range_to_line_range(original_range)?;
                    let linewise_range = self
                        .buffer()
                        .line_range_to_full_char_index_range(line_range.clone())?;
                    let content = self.buffer().slice(&linewise_range)?;
                    let get_remove_leading_char_count = |line: &str| {
                        let leading_indent_count = line
                            .chars()
                            .take_while(|c| c == &context.indent_char())
                            .count();
                        leading_indent_count.min(context.indent_width())
                    };
                    let modified_lines = content
                        .lines()
                        .filter(|line| line.len_chars() > 0)
                        .map(|line| {
                            let remove_leading_char_count =
                                get_remove_leading_char_count(&line.to_string());
                            (
                                -(remove_leading_char_count as isize),
                                line.slice(remove_leading_char_count..).to_string(),
                            )
                        })
                        .collect_vec();
                    let length_changes = modified_lines
                        .iter()
                        .map(|(length_change, _)| *length_change)
                        .collect_vec();
                    let first_length_change = length_changes.first().cloned().unwrap_or_default();
                    let length_change: isize = length_changes.into_iter().sum();
                    let new: Rope = modified_lines
                        .into_iter()
                        .map(|(_, line)| line)
                        .join("")
                        .into();
                    let select_range = {
                        let offset: isize = first_length_change;
                        let start = original_range.start.apply_offset(offset);
                        let original_len = original_range.len();

                        let end = if line_range.len() <= 1 {
                            start + original_len
                        } else {
                            (start
                                + original_len
                                    .saturating_sub(length_change.unsigned_abs())
                                    .max(1))
                            .apply_offset(-offset)
                        };
                        start..end
                    };
                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                linewise_range,
                                new,
                            )),
                            Action::Select(selection.clone().set_range(select_range.into())),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect_vec(),
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    #[cfg(test)]
    pub fn primary_selection(&self) -> anyhow::Result<String> {
        Ok(self
            .buffer()
            .slice(
                &self
                    .editor()
                    .selection_set
                    .primary_selection()
                    .extended_range(),
            )?
            .to_string())
    }

    fn cycle_primary_selection(&mut self, direction: Direction) {
        self.selection_set.cycle_primary_selection(direction);
    }

    fn handle_dispatch_editors(
        &mut self,
        context: &Context,
        dispatch_editors: Vec<DispatchEditor>,
    ) -> Result<Dispatches, anyhow::Error> {
        Ok(Dispatches::new(
            dispatch_editors
                .into_iter()
                .map(|dispatch_editor| self.handle_dispatch_editor(context, dispatch_editor))
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .flat_map(|dispatches| dispatches.into_vec())
                .collect(),
        ))
    }

    fn filter_selection_matching_search(
        &mut self,
        search: &str,
        maintain: bool,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        self.mode = Mode::Normal;

        let (_, selection_set) = self.filter_selection_matching_search_impl(search, maintain)?;
        Ok(self.update_selection_set(selection_set, true, context))
    }

    /// Returns true if no selection matches the search criteria
    pub fn filter_selection_matching_search_impl(
        &self,
        search: &str,
        maintain: bool,
    ) -> anyhow::Result<(bool, SelectionSet)> {
        let parsed = parse_search_config(search)?;
        let local_search_config = parsed.local_config();
        let selections = self.selection_set.selections();
        let filtered = selections
            .iter()
            .filter_map(|selection| -> Option<_> {
                let range = selection.extended_range();
                let haystack = self.buffer().slice(&range).unwrap_or_default().to_string();
                let search = local_search_config.search();
                let is_match = match local_search_config.mode {
                    LocalSearchConfigMode::Regex(regex_config) => get_regex(&search, regex_config)
                        .ok()?
                        .is_match(&haystack)
                        .ok()?,
                    LocalSearchConfigMode::AstGrep => false,
                    LocalSearchConfigMode::NamingConventionAgnostic => {
                        selection_mode::NamingConventionAgnostic::new(search)
                            .find_all(&haystack)
                            .is_empty()
                            .not()
                    }
                };
                if maintain && is_match || !maintain && !is_match {
                    Some(selection.clone())
                } else {
                    None
                }
            })
            .collect_vec();
        let (selections, no_matches) = match filtered.split_first() {
            Some((head, tail)) => (
                NonEmpty {
                    head: head.clone(),
                    tail: tail.to_vec(),
                },
                false,
            ),
            None => (selections.clone(), true),
        };
        Ok((
            no_matches,
            self.selection_set.clone().set_selections(selections),
        ))
    }

    fn delete_current_cursor(&mut self, direction: Direction) {
        self.selection_set.delete_current_selection(direction);
    }

    fn break_selection(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups({
            let buffer = self.buffer();
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let select_range = selection.extended_range();

                    let line_index = buffer.char_to_line(select_range.start)?;
                    let line_char_index = buffer.line_to_char(line_index)?;
                    let indentation: String = {
                        let line = buffer
                            .get_line_by_line_index(line_index)
                            .map(|slice| slice.to_string())
                            .unwrap_or_default();
                        line.chars().take_while(|c| c.is_whitespace()).collect()
                    };
                    let current = buffer
                        .slice(&select_range)
                        .map(|slice| slice.to_string())
                        .unwrap_or_default();

                    // The edit range should include the leading whitespaces of the current selection
                    // if the current selection is not befored by purely whitespaces
                    let edit_range = {
                        let line_leading_content = buffer
                            .slice(&(line_char_index..select_range.start).into())?
                            .to_string();

                        let leading_whitespaces_count = line_leading_content
                            .chars()
                            .rev()
                            .take_while(|c| c.is_whitespace())
                            .count();

                        if leading_whitespaces_count < line_leading_content.chars().count() {
                            ((select_range.start - leading_whitespaces_count)..select_range.end)
                                .into()
                        } else {
                            select_range
                        }
                    };

                    Ok([
                        ActionGroup::new(
                            [Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                edit_range,
                                format!("\n{indentation}{current}").into(),
                            ))]
                            .to_vec(),
                        ),
                        ActionGroup::new(
                            [Action::Select(
                                selection
                                    .clone()
                                    .set_range(select_range)
                                    .set_initial_range(None),
                            )]
                            .to_vec(),
                        ),
                    ])
                })
                .into_iter()
                .flatten()
                .flatten()
                .collect()
        });
        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn insert_mode_keymap(
        &self,
        include_universal_keymap: bool,
    ) -> super::keymap_legend::Keymap {
        insert_mode_keymap_legend_config(include_universal_keymap).keymap()
    }

    pub fn set_normal_mode_override(&mut self, normal_mode_override: NormalModeOverride) {
        self.normal_mode_override = Some(normal_mode_override);
    }

    fn show_help(&self) -> Result<Dispatches, anyhow::Error> {
        Ok(Dispatches::one(Dispatch::ShowMenu(
            self.get_current_keymap_legend_config(),
        )))
    }

    fn get_current_keymap_legend_config(&self) -> super::keymap_legend::KeymapLegendConfig {
        match self.mode {
            Mode::Insert => insert_mode_keymap_legend_config(true),
            _ => normal_mode_keymap_legend_config(self, None, None),
        }
    }

    fn toggle_reveal(&mut self, reveal: Reveal) {
        self.reveal = match &self.reveal {
            Some(current_reveal) if &reveal == current_reveal => None,
            _ => Some(reveal),
        }
    }

    pub fn reveal(&self) -> std::option::Option<Reveal> {
        self.reveal.clone()
    }

    #[cfg(test)]
    pub fn selection_extension_enabled(&self) -> bool {
        self.selection_set.is_extended()
    }

    pub fn current_primary_selection(&self) -> anyhow::Result<String> {
        Ok(self
            .buffer()
            .slice(&self.selection_set.primary_selection().extended_range())?
            .to_string())
    }

    fn search_current_selection(
        &mut self,
        if_current_not_found: IfCurrentNotFound,
        scope: Scope,
    ) -> Dispatches {
        self.current_primary_selection()
            .map(|search| self.search_for_content(if_current_not_found, scope, search.to_string()))
            .unwrap_or_default()
    }

    fn search_clipboard_content(&mut self, scope: Scope, context: &Context) -> Dispatches {
        context
            .get_clipboard_content(0)
            .map(|copied_texts| {
                self.search_for_content(
                    self.cursor_direction.reverse().to_if_current_not_found(),
                    scope,
                    copied_texts.get(0),
                )
            })
            .unwrap_or_default()
    }

    fn search_for_content(
        &mut self,
        if_current_not_found: IfCurrentNotFound,
        scope: Scope,
        content: String,
    ) -> Dispatches {
        let dispatches = Dispatches::one(Dispatch::UpdateLocalSearchConfig {
            scope,
            if_current_not_found,
            update: crate::app::LocalSearchConfigUpdate::Config(
                LocalSearchConfig::new(LocalSearchConfigMode::Regex(RegexConfig::literal()))
                    .set_search(content.to_string())
                    .clone(),
            ),
            run_search_after_config_updated: true,
        })
        .append(Dispatch::PushPromptHistory {
            key: super::prompt::PromptHistoryKey::Search,
            line: format!("l/{}", content.replace("/", r#"\/"#)),
        });

        self.disable_selection_extension();
        dispatches
    }

    pub fn current_selection_range(&self) -> CharIndexRange {
        self.selection_set.primary_selection().extended_range()
    }

    pub fn window_title_height(&self, context: &Context) -> usize {
        self.title(context, &self.dimension(), &RenderTitleMode::Tabline)
            .lines()
            .count()
    }

    fn execute_completion(
        &mut self,
        replacement: String,
        edit: Option<CompletionItemEdit>,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        // Only apply `edit` if there's no more than one cursor
        match edit {
            Some(edit) if self.selection_set.len() == 1 => self.apply_positional_edits(
                Some(edit)
                    .into_iter()
                    .map(|edit| match edit {
                        CompletionItemEdit::PositionalEdit(positional_edit) => positional_edit,
                    })
                    .collect_vec(),
                context,
            ),
            // Otherwise, replace word under cursor(s) with replacement
            _ => self.try_replace_current_long_word(replacement, context),
        }
    }

    fn last_visible_line(&self, context: &Context) -> usize {
        (self.render_area(context).height + self.scroll_offset).saturating_sub(1)
    }

    pub fn update_current_line(
        &mut self,
        context: &Context,
        replacement: &str,
    ) -> Result<Dispatches, anyhow::Error> {
        let current_line_index = self.buffer().char_to_line(
            self.selection_set
                .primary_selection()
                .range()
                .as_char_index(&self.cursor_direction),
        )?;
        let edit_transaction = EditTransaction::from_action_groups({
            let line_char_index = self.buffer().line_to_char(current_line_index)?;
            let line_length = self
                .buffer()
                .get_line_by_line_index(current_line_index)?
                .len_chars();

            [ActionGroup::new(
                [Action::edit_without_offset(Edit::new(
                    self.buffer().rope(),
                    (line_char_index..line_char_index + line_length).into(),
                    replacement.into(),
                ))]
                .to_vec(),
            )]
            .to_vec()
        });
        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn set_visible_line_ranges(&mut self, visible_line_ranges: Vec<Range<usize>>) {
        let max_line_index = self.buffer().len_lines().saturating_sub(1);
        self.visible_line_ranges = Some(
            visible_line_ranges
                .into_iter()
                .map(|range| {
                    // Clamp range.end to buffer bounds because the VS Code adapter may send out-of-bounds ranges.
                    // VS Code tends to under-report visible line ranges, so our adapter adds safety padding
                    // to ensure we don't miss any visible content. This padding can cause the reported ranges
                    // to extend beyond the actual buffer size. For example, if the buffer has 100 lines
                    // (indices 0-99), the adapter might report a visible range like 95..105.
                    let end = range.end.min(max_line_index);
                    range.start..(end + 1)
                })
                .collect(),
        );
    }

    fn dispatch_jumps_changed(&self) -> Dispatch {
        Dispatch::ToHostApp(ToHostApp::JumpsChanged {
            component_id: self.id(),
            jumps: self
                .jumps()
                .iter()
                .map(|jump| (jump.character, jump.selection.range.start))
                .collect_vec(),
        })
    }

    pub fn dispatch_selection_mode_changed(&self) -> Dispatch {
        Dispatch::ToHostApp(ToHostApp::SelectionModeChanged(
            self.selection_set.mode().clone(),
        ))
    }

    pub fn update_content(
        &mut self,
        new_content: &str,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        let current_selection_set = self.selection_set.clone();
        let last_visible_line = self.last_visible_line(context);
        self.buffer_mut()
            .update_content(new_content, current_selection_set, last_visible_line)
    }

    fn toggle_line_comment(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let Some(prefix) = self
            .buffer()
            .language()
            .and_then(|langugae| langugae.line_comment_prefix())
        else {
            return Ok(Dispatches::default());
        };
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let buffer = self.buffer();
                    let line_range =
                        buffer.char_index_range_to_line_range(selection.extended_range())?;
                    let lines = buffer.get_line_by_line_range(line_range.clone())?;

                    let common_indentation_count = lines
                        .iter()
                        .map(|line| {
                            line.chars()
                                .take_while(|char| {
                                    char.is_whitespace() && !matches!(char, '\r' | '\n')
                                })
                                .count()
                        })
                        .min()
                        .unwrap_or(0);

                    let common_indentation = {
                        let indent_char = lines
                            .first()
                            .and_then(|line| {
                                let c = line.chars().next()?;
                                c.is_whitespace().then_some(c.to_string())
                            })
                            .unwrap_or_else(|| "".to_string());
                        indent_char.repeat(common_indentation_count).to_string()
                    };

                    let edit_range = buffer.line_range_to_char_index_range(&line_range)?;
                    let replacement: Rope = lines
                        .into_iter()
                        .map(|line| {
                            let line = line
                                .chars()
                                .skip(common_indentation_count)
                                .collect::<String>();
                            if line.starts_with(&prefix) {
                                // Uncomment
                                let content = line
                                    .trim_start_matches(&prefix)
                                    .chars()
                                    .skip(1)
                                    .collect::<String>();
                                format!("{}{}", common_indentation, content)
                            } else {
                                // Comment
                                format!("{}{} {}", common_indentation, prefix, line)
                            }
                        })
                        .join("")
                        .into();
                    let select_range = {
                        let start = edit_range.start;
                        (start..start + replacement.len_chars()).into()
                    };
                    Ok(ActionGroup::new(
                        [
                            Action::Edit(Edit::new(self.buffer().rope(), edit_range, replacement)),
                            Action::Select(selection.clone().set_range(select_range)),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect_vec(),
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    fn toggle_block_comment(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let Some((open, close)) = self
            .buffer()
            .language()
            .and_then(|langugae| langugae.block_comment_affixes())
        else {
            return Ok(Dispatches::default());
        };
        self.transform_selection(Transformation::ToggleBlockComment { open, close }, context)
    }

    fn handle_movement_with_prior_change(
        &mut self,
        context: &Context,
        movement: Movement,
        prior_change: Option<PriorChange>,
    ) -> Result<Dispatches, anyhow::Error> {
        self.handle_prior_change(prior_change);
        self.handle_movement(context, movement)
    }

    pub fn handle_prior_change(&mut self, prior_change: Option<PriorChange>) {
        if let Some(prior_change) = prior_change {
            match prior_change {
                PriorChange::EnterMultiCursorMode => self.mode = Mode::MultiCursor,
                PriorChange::EnableSelectionExtension => self.enable_selection_extension(),
            }
        }
    }

    fn repeat_search(
        &mut self,
        context: &Context,
        scope: Scope,
        if_current_not_found: IfCurrentNotFound,
        prior_change: Option<PriorChange>,
    ) -> anyhow::Result<Dispatches> {
        let Some(search) = context.local_search_config(scope).last_search() else {
            return Ok(Dispatches::default());
        };
        self.handle_prior_change(prior_change);
        let dispatches = Dispatches::one(Dispatch::UpdateLocalSearchConfig {
            scope,
            if_current_not_found,
            update: crate::app::LocalSearchConfigUpdate::Config(
                LocalSearchConfig::new(search.mode)
                    .set_search(search.search)
                    .clone(),
            ),
            run_search_after_config_updated: true,
        });
        Ok(dispatches)
    }

    fn revert_hunk(
        &mut self,
        context: &Context,
        diff_mode: DiffMode,
    ) -> anyhow::Result<Dispatches> {
        let Some(path) = self.buffer().path() else {
            return Ok(Dispatches::default());
        };
        let hunks = path.simple_hunks(
            &self.buffer().content(),
            &diff_mode,
            context.current_working_directory(),
        )?;
        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let buffer = self.buffer();
                    let line_range = buffer.char_index_range_to_line_range(selection.range())?;
                    let Some(matching_hunk) = hunks.iter().find(|hunk| {
                        range_intersects(&hunk.new_line_range, &line_range)
                            || hunk.new_line_range.start == line_range.start
                    }) else {
                        // Do nothing if this selection does not intersect with any hunks
                        return Ok(ActionGroup::new(
                            [Action::Select(selection.clone())].to_vec(),
                        ));
                    };

                    let edit_range = {
                        let start = buffer.line_to_char(matching_hunk.new_line_range.start)?;
                        (start..start + Rope::from_str(&matching_hunk.new_content).len_chars())
                            .into()
                    };
                    let replacement: Rope = matching_hunk.old_content.clone().into();

                    // If the hunk is a removed hunk, we need to append a newline char
                    let replacement = if matching_hunk.kind == SimpleHunkKind::Delete {
                        format!("{}\n", matching_hunk.old_content).into()
                    } else {
                        replacement
                    };
                    let select_range = {
                        let start = buffer.line_to_char(matching_hunk.new_line_range.start)?;
                        (start..start + replacement.len_chars()).into()
                    };
                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                edit_range,
                                replacement,
                            )),
                            Action::Select(selection.clone().set_range(select_range)),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect_vec(),
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    fn git_blame(&self, context: &Context) -> Result<Dispatches, anyhow::Error> {
        let Some(file_path) = self.buffer().path() else {
            return Ok(Dispatches::default());
        };
        let line_numbers: Vec<usize> = self
            .selection_set
            .map(|selection| self.buffer().char_to_line(selection.range.start))
            .into_iter()
            .try_collect()?;

        let git_blame_infos: Vec<_> = line_numbers
            .into_iter()
            .map(|line_number| {
                crate::git::blame::blame_line(
                    context.current_working_directory(),
                    &file_path,
                    line_number,
                )
            })
            .try_collect()?;

        let info = git_blame_infos
            .into_iter()
            .map(|info| info.display())
            .join("\n==========\n");

        Ok(Dispatches::one(Dispatch::ShowEditorInfo(Info::new(
            "Git blame".to_string(),
            info,
        ))))
    }

    fn merge_content(
        &mut self,
        context: &Context,
        file_path: AbsolutePath,
        content_editor: String,
        content_filesystem: String,
    ) -> anyhow::Result<Dispatches> {
        let original = file_path
            .content_at_last_commit(
                &DiffMode::UnstagedAgainstCurrentBranch,
                &GitRepo::try_from(context.current_working_directory())?,
            )
            .unwrap_or_default();
        let merged = match diffy::merge(&original, &content_editor, &content_filesystem) {
            Ok(merged_without_conflicts) => merged_without_conflicts,
            Err(merged_with_conflicts) => merged_with_conflicts,
        };
        let dispatches = self.update_content(&merged, context)?;
        Ok(dispatches.chain(self.do_save(true, context)?))
    }

    fn reload(&mut self, context: &Context, force: bool) -> Result<Dispatches, anyhow::Error> {
        let dispatches = self.buffer_mut().reload(context, force)?;
        Ok(dispatches.chain(self.get_document_did_change_dispatch()))
    }

    fn clear_incremental_search_matches(&mut self) {
        self.incremental_search_matches = None;
    }

    pub fn set_incremental_search_config(&mut self, config: LocalSearchConfig) {
        let content = self.content();
        let search = config.search();
        if search.is_empty() {
            // Don't set incremental search matches if the search string is empty
            // otherwise it will cause performance issue with rendering
            // as empty string matches every character of the file.
            return;
        }
        let matches = match config.mode {
            LocalSearchConfigMode::Regex(regex_config) => regex_config
                .to_regex(&search)
                .map(|regex| {
                    regex
                        .find_iter(&content)
                        .filter_map(|m| Some(m.ok()?.range()))
                        .collect_vec()
                })
                .unwrap_or_default(),
            LocalSearchConfigMode::AstGrep => ast_grep::AstGrep::new(&self.buffer(), &search)
                .map(|result| result.find_all().map(|m| m.range()).collect_vec())
                .unwrap_or_default(),
            LocalSearchConfigMode::NamingConventionAgnostic => {
                NamingConventionAgnostic::new(search)
                    .find_all(&content)
                    .into_iter()
                    .map(|(range, _)| range.range().clone())
                    .collect_vec()
            }
        };
        self.incremental_search_matches = Some(matches);
    }

    pub fn initialize_incremental_search_matches(&mut self) {
        self.incremental_search_matches = Some(Vec::new());
    }

    fn go_to_file(&self) -> Result<Dispatches, anyhow::Error> {
        let paths: Vec<AbsolutePath> = self
            .selection_set
            .selections
            .iter()
            .map(|selection| {
                self.buffer()
                    .slice(&selection.extended_range())?
                    .to_string()
                    .try_into()
            })
            .collect::<anyhow::Result<Vec<AbsolutePath>>>()?;

        // When we have only one file to open, we do not mark it as we would most of the time want
        // a sneak-and-return usage. But, for multiple selections, since non-marked files don't
        // show up on the tab bar, it is better to mark them for visibility.
        //
        // @wongjiahau has termed this Behavioral Asymmetry.

        match paths.as_slice() {
            [] => Err(anyhow::anyhow!(
                "Can't go to file. Requires atleast one selection to be made."
            )),
            [path] => Ok(Dispatches::one(Dispatch::OpenFile {
                path: path.clone(),
                owner: crate::buffer::BufferOwner::User,
                focus: true,
            })),
            paths => {
                let paths = NonEmpty::from_vec(paths.to_vec()).unwrap();
                Ok(Dispatches::one(Dispatch::OpenAndMarkFiles(paths)))
            }
        }
    }

    fn press_space(&self, context: &Context) -> Dispatches {
        match self.mode {
            Mode::Normal => Dispatches::one(Dispatch::ShowMenu(space_keymap_legend_config(
                self, context,
            ))),
            Mode::Insert => Dispatches::default(),
            _ => Dispatches::one(Dispatch::ToEditor(EnterNormalMode)),
        }
    }

    fn handle_path_renamed(&mut self, source: PathBuf, destination: AbsolutePath) {
        let Some(path) = self.path() else { return };
        if path.to_path_buf() == &source {
            self.buffer_mut().update_path(destination);
        }
    }

    fn copy_current_file_absolute_path(&self) -> Result<Dispatches, anyhow::Error> {
        if let Some(path) = self.path() {
            Ok(Dispatches::one(Dispatch::SetClipboardContent {
                copied_texts: Texts::new(NonEmpty::new(path.display_absolute())),
            }))
        } else {
            Err(anyhow::anyhow!(
                "Failed to copy file path as the current buffer does not have a file path."
            ))
        }
    }

    fn copy_current_file_relative_path(
        &self,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        if let Some(path) = self.path() {
            Ok(Dispatches::one(Dispatch::SetClipboardContent {
                copied_texts: Texts::new(NonEmpty::new(
                    path.display_relative_to(context.current_working_directory())?,
                )),
            }))
        } else {
            Err(anyhow::anyhow!(
                "Failed to copy file path as the current buffer does not have a file path."
            ))
        }
    }

    fn align_selections(
        &mut self,
        direction: Direction,
        context: &Context,
    ) -> Result<Dispatches, anyhow::Error> {
        let max_column = self
            .selection_set
            .map(|selection| -> anyhow::Result<_> {
                let char_index = selection.to_char_index(&direction);
                let position = self.buffer().char_to_position(char_index)?;
                Ok(position.column)
            })
            .into_iter()
            .collect::<anyhow::Result<Vec<_>>>()?
            .into_iter()
            .max()
            .ok_or_else(|| anyhow::anyhow!("Unable to obtain max column"))?;

        let edit_transaction = EditTransaction::from_action_groups(
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let original_range = selection.extended_range();
                    let char_index = selection.to_char_index(&direction);
                    let position = self.buffer().char_to_position(char_index)?;
                    let extra_leading_whitespaces_count =
                        max_column.saturating_sub(position.column);
                    let content = self.buffer().slice(&original_range)?;
                    let new_content =
                        format!("{}{}", " ".repeat(extra_leading_whitespaces_count), content);
                    let select_range = original_range.shift_right(extra_leading_whitespaces_count);
                    Ok(ActionGroup::new(
                        [
                            Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                original_range,
                                new_content.into(),
                            )),
                            Action::Select(selection.clone().set_range(select_range)),
                        ]
                        .to_vec(),
                    ))
                })
                .into_iter()
                .flatten()
                .collect_vec(),
        );
        self.apply_edit_transaction(edit_transaction, context)
    }

    fn join_selection(&mut self, context: &Context) -> anyhow::Result<Dispatches> {
        let edit_transaction = EditTransaction::from_action_groups({
            let buffer = self.buffer();
            self.selection_set
                .map(|selection| -> anyhow::Result<_> {
                    let select_range = selection.extended_range();

                    let line_index = buffer.char_to_line(select_range.start)?;
                    let line = buffer.get_line_by_char_index(select_range.start)?;
                    let leading_whitespaces_count =
                        line.chars().take_while(|c| c.is_whitespace()).count();
                    let line_char_index = buffer.line_to_char(line_index)?;
                    let new_text_range: CharIndexRange = ((line_char_index
                        + leading_whitespaces_count)
                        ..line_char_index + line.chars().count())
                        .into();
                    let new_text = buffer.slice(&new_text_range)?.to_string();
                    let edit_range: CharIndexRange =
                        ((line_char_index - 1)..line_char_index + line.chars().count()).into();

                    Ok([
                        ActionGroup::new(
                            [Action::edit_without_offset(Edit::new(
                                self.buffer().rope(),
                                edit_range,
                                new_text.into(),
                            ))]
                            .to_vec(),
                        ),
                        ActionGroup::new([Action::Select(selection.clone())].to_vec()),
                    ])
                })
                .into_iter()
                .flatten()
                .flatten()
                .collect()
        });
        self.apply_edit_transaction(edit_transaction, context)
    }

    fn replace_selections(
        &mut self,
        context: &Context,
        replacements: Vec<String>,
    ) -> anyhow::Result<Dispatches> {
        let Some(replacements) = NonEmpty::from_vec(replacements) else {
            return Err(anyhow::anyhow!(
                "Replacement texts must have at least one element."
            ));
        };
        if replacements.len() != self.selection_set.len() {
            return Err(anyhow::anyhow!(
                r#"There are {} selection(s), but the input has a different length: {}. The input is {:?}"#,
                self.selection_set.len(),
                replacements.len(),
                replacements
            ));
        }
        self.transform_selection(
            Transformation::ReplaceWithCopiedText {
                copied_texts: Texts::new(replacements),
            },
            context,
        )
    }

    pub fn get_selected_lines_indices(&self) -> anyhow::Result<Vec<usize>> {
        Ok(self
            .selection_set
            .selections()
            .into_iter()
            .map(|selection| -> anyhow::Result<_> {
                let range = selection.extended_range();
                let line_start = self.buffer().char_to_line(range.start)?;

                // We need to minus 1 because range end is exclusive (not inclusive)
                let line_end = self.buffer().char_to_line(range.end - 1)?;

                Ok((line_start..=line_end).collect_vec())
            })
            .collect::<anyhow::Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect_vec())
    }

    pub(crate) fn language(&self) -> Option<String> {
        self.buffer()
            .language()
            .and_then(|language| language.tree_sitter_grammar_id())
    }

    fn duplicate_with_movement(
        &mut self,
        context: &Context,
        get_gap_movement: GetGapMovement,
    ) -> Result<Dispatches, anyhow::Error> {
        let copied_texts = Texts::new(self.selection_set.map(|selection| {
            self.buffer()
                .slice(&selection.extended_range())
                .unwrap_or_default()
                .to_string()
        }));
        self.paste_text(get_gap_movement, copied_texts, context)
    }

    fn duplicate_vertically(
        &mut self,
        context: &Context,
        direction: Direction,
    ) -> Result<Dispatches, anyhow::Error> {
        let copied_texts = Texts::new(self.selection_set.map(|selection| {
            self.buffer()
                .slice(&selection.extended_range())
                .unwrap_or_default()
                .to_string()
        }));
        let edit_transaction =
            self.get_paste_vertically_edit_transaction(direction, |index| copied_texts.get(index));
        self.apply_edit_transaction(edit_transaction, context)
    }

    pub fn current_selection_is_first_or_last_selection(&self, direction: &Direction) -> bool {
        self.selection_set
            .current_selection_is_first_or_last_selection(direction)
    }

    pub fn cycle_primary_selection_to_first(&mut self) {
        self.selection_set.cycle_primary_selection_to_first();
    }

    pub fn cycle_primary_selection_to_last(&mut self) {
        self.selection_set.cycle_primary_selection_to_last();
    }

    fn coarse_undo(&mut self, context: &Context) -> Result<Dispatches, anyhow::Error> {
        let Some((first_dispatches, edit_history_kind)) = self.undo(context, false)? else {
            return Ok(Dispatches::default());
        };

        if edit_history_kind == EditHistoryKind::Coarse {
            self.buffer_mut().reparse_tree()?;
            return Ok(first_dispatches);
        }

        // If edit_history_kind is Fine: keep undoing until the next edit history on the stack is a Coarse one
        let dispatches = std::iter::from_fn(|| {
            let last_edit_history_is_fine = self
                .buffer()
                .peek_undo_stack()
                .map(|history| history.kind == edit_history_kind)
                .unwrap_or(false);

            if last_edit_history_is_fine {
                self.undo(context, false).ok().flatten()
            } else {
                None
            }
        })
        .map(|(dispatches, _)| dispatches)
        .fold(first_dispatches, |accumulated_dispatches, dispatches| {
            accumulated_dispatches.chain(dispatches)
        });

        self.buffer_mut().reparse_tree()?;
        Ok(dispatches)
    }

    fn coarse_redo(&mut self, context: &Context) -> Result<Dispatches, anyhow::Error> {
        let Some((first_dispatches, edit_history_kind)) = self.redo(context, false)? else {
            return Ok(Dispatches::default());
        };

        if edit_history_kind == EditHistoryKind::Coarse {
            self.buffer_mut().reparse_tree()?;
            return Ok(first_dispatches);
        }

        // If edit_history_kind is Fine: keep redoing until the next edit history on the stack is a Coarse one
        let dispatches = std::iter::from_fn(|| {
            let last_edit_history_is_fine = self
                .buffer()
                .peek_redo_stack()
                .map(|history| history.kind == edit_history_kind)
                .unwrap_or(false);

            if last_edit_history_is_fine {
                self.redo(context, false).ok().flatten()
            } else {
                None
            }
        })
        .map(|(dispatches, _)| dispatches)
        .fold(first_dispatches, |accumulated_dispatches, dispatches| {
            accumulated_dispatches.chain(dispatches)
        });
        self.buffer_mut().reparse_tree()?;
        Ok(dispatches)
    }

    fn insert_char(&mut self, context: &Context, c: char) -> Result<Dispatches, anyhow::Error> {
        let dispatches = self.insert(
            &c.to_string(),
            context,
            EditHistoryKind::Fine {
                insert_session: self.insert_session.clone(),
            },
        )?;
        Ok(dispatches.chain(self.maybe_reindent_current_line_after_outdent_keystroke(context)?))
    }

    /// POC follow-up: right after `insert_char` above, check whether the keystroke just
    /// completed a token `indents.scm` captures `@outdent` -- e.g. a closing `)`/`]`/`}`, or
    /// (for Python) `elif`/`else`/`except`/`finally` -- and if so, correct the current line's
    /// indentation in place. See `indent_query::compute_reindent_for_outdent_keyword` for the
    /// actual detection/computation; this only turns its answer into an edit.
    fn maybe_reindent_current_line_after_outdent_keystroke(
        &mut self,
        context: &Context,
    ) -> anyhow::Result<Dispatches> {
        // Reparsing the tree is expensive (and, in tests, count-tracked as an observable cost),
        // so it must not happen on every keystroke -- only ever on the rare one that could
        // plausibly complete an `@outdent`-captured token. `might_complete_outdent_token` makes
        // that call cheaply, off the buffer's rope content alone, with no tree involved.
        let any_selection_might_outdent = self
            .selection_set
            .map(|selection| {
                crate::indent_query::might_complete_outdent_token(
                    &self.buffer(),
                    selection.extended_range().start,
                )
            })
            .into_iter()
            .collect::<anyhow::Result<Vec<_>>>()?
            .into_iter()
            .any(|might_outdent| might_outdent);
        if !any_selection_might_outdent {
            return Ok(Dispatches::default());
        }

        self.buffer_mut().reparse_tree()?;

        let edit_transaction = EditTransaction::from_action_groups({
            let buffer = self.buffer();
            self.selection_set
                .map(|selection| -> anyhow::Result<Option<ActionGroup>> {
                    let cursor = selection.extended_range().start;
                    let Some(new_indent) =
                        crate::indent_query::compute_reindent_for_outdent_keyword(
                            &buffer,
                            cursor,
                            context.indent_char(),
                            context.indent_width(),
                        )?
                    else {
                        return Ok(None);
                    };

                    let current_line_index = buffer.char_to_line(cursor)?;
                    let line_start = buffer.line_to_char(current_line_index)?;
                    let old_leading_whitespace_chars = buffer
                        .get_line_by_line_index(current_line_index)
                        .map(|line| {
                            line.to_string()
                                .chars()
                                .take_while(|c| c.is_whitespace() && c != &'\n')
                                .count()
                        })
                        .unwrap_or_default();
                    let old_range =
                        (line_start..(line_start + old_leading_whitespace_chars)).into();
                    let new_indent_chars = new_indent.chars().count();
                    let new_cursor = if new_indent_chars >= old_leading_whitespace_chars {
                        cursor + (new_indent_chars - old_leading_whitespace_chars)
                    } else {
                        cursor - (old_leading_whitespace_chars - new_indent_chars)
                    };

                    Ok(Some(ActionGroup::new(
                        [
                            Action::Edit(Edit::new(
                                self.buffer().rope(),
                                old_range,
                                new_indent.into(),
                            )),
                            Action::Select(
                                selection
                                    .clone()
                                    .set_range((new_cursor..new_cursor).into())
                                    .set_initial_range(None),
                            ),
                        ]
                        .to_vec(),
                    )))
                })
                .into_iter()
                .filter_map(|result| result.ok().flatten())
                .collect()
        });
        // Guard against pushing a no-op edit onto the undo stack: most keystrokes do not
        // trigger a reindent, and `apply_edit_transaction_with_edit_history_kind` always
        // records a history entry, even an empty one. Applying it unconditionally with the
        // default `EditHistoryKind::Coarse` would (a) inject a spurious Coarse boundary after
        // every keystroke, breaking `CoarseUndo`/`CoarseRedo` grouping of the surrounding fine
        // insert edits, and (b) even when non-empty, split what should be a single fine insert
        // session into two separate history entries. So: skip entirely when there is nothing to
        // do, and otherwise apply it as part of the same fine insert session as `insert_char`.
        if edit_transaction.edits().is_empty() {
            return Ok(Dispatches::default());
        }
        self.apply_edit_transaction_with_edit_history_kind(
            edit_transaction,
            context,
            EditHistoryKind::Fine {
                insert_session: self.insert_session.clone(),
            },
        )
    }

    fn fine_undo(&mut self, context: &Context) -> Result<Dispatches, anyhow::Error> {
        Ok(self
            .undo(context, true)?
            .map(|(dispatches, _)| dispatches)
            .unwrap_or_default())
    }

    fn fine_redo(&mut self, context: &Context) -> Result<Dispatches, anyhow::Error> {
        Ok(self
            .redo(context, true)?
            .map(|(dispatches, _)| dispatches)
            .unwrap_or_default())
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
pub enum ViewAlignment {
    Top,
    Center,
    Bottom,
}

#[derive(Clone, Debug, PartialEq, NamedVariant)]
pub enum DispatchEditor {
    Surround(String, String),
    #[cfg(test)]
    SetScrollOffset(usize),
    ShowJumps {
        use_current_selection_mode: bool,
        prior_change: Option<PriorChange>,
        landing_action: JumpLandingAction,
    },
    SetKeymapOverride(Option<EditorKeymapOverride>),
    ScrollPageDown,
    ScrollPageUp,
    #[cfg(test)]
    AlignViewTop,
    #[cfg(test)]
    AlignViewBottom,
    #[cfg(test)]
    AlignViewCenter,
    Transform(Transformation),
    SetSelectionMode(IfCurrentNotFound, SelectionMode),
    SetSelectionModeWithPriorChange(IfCurrentNotFound, SelectionMode, Option<PriorChange>),
    Save,
    ForceSave,
    FindOneChar(IfCurrentNotFound),
    MoveSelection(Movement),
    /// This is used for initiating modes such as Multicursor and Extend.
    MoveSelectionWithPriorChange(Movement, Option<PriorChange>),
    SwitchViewAlignment,
    Copy,
    GoBack,
    GoForward,
    SelectAll,
    SetContent(String),
    SetDecorations(Vec<Decoration>),
    #[cfg(test)]
    SetRectangle(Rectangle),
    EnableSelectionExtension,
    DisableSelectionExtension,
    DeleteOne,
    CutOne,
    Change,
    ChangeCut,
    EnterInsertMode(Direction),
    ReplaceWithCopiedText {
        cut: bool,
    },
    ReplaceWithPattern(Scope),
    SelectLine(Movement),
    Backspace,
    Delete,
    Insert(String),
    InsertChar(char),
    GoToLine(usize),
    MoveToLineStart,
    MoveToLineEnd,
    #[cfg(test)]
    MatchLiteral(String),
    SelectSurround {
        enclosure: EnclosureKind,
        kind: SurroundKind,
    },
    Open(GetGapMovement),
    OpenVertically(Direction),
    EnterNormalMode,
    EnterSwapMode,
    CursorAddToAllSelections,
    CyclePrimarySelection(Direction),
    CursorKeepPrimaryOnly,
    ReplacePattern {
        config: crate::context::LocalSearchConfig,
    },
    FineUndo,
    FineRedo,
    KillLine(Direction),
    #[cfg(test)]
    Reset,
    DeleteWordBackward {
        short: bool,
    },
    DeleteWord {
        short: bool,
        direction: Direction,
    },
    MoveWord {
        short: bool,
        direction: Direction,
    },
    #[cfg(test)]
    SetLanguage(Box<shared::language::Language>),
    ReplaceCurrentSelectionWith(String),
    SelectLineAt(usize),
    SwapCursor,
    MoveCharacterBack,
    MoveCharacterForward,
    /// Moves the cursor to the line above (`Direction::Start`) or below
    /// (`Direction::End`) while remaining in Insert mode, preserving (and
    /// remembering, across consecutive calls) the desired column.
    MoveCursorVertically(Direction),
    DeleteSurround(EnclosureKind),
    ChangeSurround {
        from: EnclosureKind,
        to: EnclosureKind,
    },
    Eat(Movement),
    ApplyPositionalEdits(Vec<CompletionItemEdit>),
    ReplaceWithPreviousCopiedText,
    ReplaceWithNextCopiedText,
    MoveToLastChar,
    PipeToShell {
        command: String,
    },
    ShowCurrentTreeSitterNodeSexp,
    Indent,
    Dedent,
    SwapExtensionAnchor,
    FilterSelectionMatchingSearch {
        search: String,
        maintain: bool,
    },
    EnterNewline,
    DeleteCurrentCursor(Direction),
    BreakSelection,
    ShowHelp,
    HandleEsc,
    ToggleReveal(Reveal),
    SearchCurrentSelection(IfCurrentNotFound, Scope),
    ExecuteCompletion {
        replacement: String,
        edit: Option<CompletionItemEdit>,
    },
    ToggleLineComment,
    ToggleBlockComment,
    RepeatSearch(Scope, IfCurrentNotFound, Option<PriorChange>),
    RevertHunk(DiffMode),
    GitBlame,
    ReloadFile {
        force: bool,
    },
    MergeContent {
        content_filesystem: String,
        content_editor: String,
        path: AbsolutePath,
    },
    ClearIncrementalSearchMatches,
    GoToFile,
    SearchClipboardContent(Scope),
    PressSpace,
    PathRenamed {
        source: PathBuf,
        destination: AbsolutePath,
    },
    CopyAbsolutePath,
    CopyRelativePath,
    PasteWithMovement(GetGapMovement),
    DeleteWithMovement(Movement),
    CutWithMovement(Movement),
    AlignSelections(Direction),
    JoinSelection,
    ReplaceSelections(Vec<String>),
    SwapWithMovement(Movement),
    AddCursorWithMovement(Movement),
    EnterMulticursorMode,
    PasteVertically(Direction),
    DuplicateWithMovement(GetGapMovement),
    DuplicateVertically(Direction),
    CoarseUndo,
    CoarseRedo,
}

#[derive(PartialEq, Eq, Debug, Clone)]
pub enum SurroundKind {
    Inside,
    Around,
}

impl std::fmt::Display for SurroundKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SurroundKind::Inside => write!(f, "Inside"),
            SurroundKind::Around => write!(f, "Outside"),
        }
    }
}
