use crate::app::{Dispatch, Dispatches};
use crate::components::suggestive_editor::Info;
use crate::context::{Context, FormatterCommand};
use crate::git::hunk::SimpleHunk;
use crate::git::{DiffMode, GitOperation};
use crate::history::History;
use crate::lsp::diagnostic::Diagnostic;
use crate::selection::Selection;
use crate::selection_mode::naming_convention_agnostic::NamingConventionAgnostic;
use crate::syntax_highlight::language_from_injection_name;
use crate::syntax_highlight::SyntaxHighlightRequestBatchId;
use crate::{
    char_index_range::CharIndexRange,
    components::suggestive_editor::Decoration,
    context::{LocalSearchConfig, LocalSearchConfigMode},
    edit::{Action, ActionGroup, Edit, EditTransaction},
    position::Position,
    selection::{CharIndex, SelectionSet},
    selection_mode::{AstGrep, ByteRange},
    syntax_highlight::{HighlightedSpan, HighlightedSpans},
    utils::find_previous,
};
use anyhow::Context as _;
use itertools::Itertools;
use regex::Regex;
use ropey::Rope;
use shared::process_command::SpawnCommandError;
use shared::{absolute_path::AbsolutePath, language::Language};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;
use std::{cell::RefCell, ops::Range};
use tree_sitter::{Node, Parser, Query, QueryCursor, StreamingIterator, Tree};
#[cfg(test)]
use tree_sitter_traversal2::{traverse, Order};

/// Determines the buffer's owner. Ki distinguishes buffer ownership during switches.
/// System-owned buffers (e.g., from LSP diagnostics or quicklist functions) are
/// excluded from user-initiated buffer switching contexts to ensure only user-relevant
/// buffers are displayed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BufferOwner {
    User,
    System,
}

#[derive(Clone)]
pub struct Buffer {
    rope: Rope,
    tree: Option<Tree>,
    treesitter_language: Option<tree_sitter::Language>,
    language: Option<Language>,
    path: Option<AbsolutePath>,
    highlighted_spans: HighlightedSpans,
    diagnostics: Vec<Diagnostic>,
    decorations: Vec<Decoration>,
    selection_set_history: History<SelectionSet>,

    owner: BufferOwner,
    pub undo_stack: Vec<EditHistory>,
    redo_stack: Vec<EditHistory>,
    batch_id: SyntaxHighlightRequestBatchId,

    /// We need to cache this because its computation is expensive.
    cached_hunks: Option<CachedHunks>,
    cached_injected_syntax_trees: RefCell<Option<CachedInjectedSyntaxTrees>>,
    content_revision: usize,

    /// Timestamp of the file when we last read/wrote it
    last_synced_time: Option<SystemTime>,

    #[cfg(test)]
    pub tree_reparsed_count: usize,
}

#[derive(Debug, Clone)]
struct CachedHunks {
    hunks: Vec<SimpleHunk>,
    file_content: Rope,
}

#[derive(Clone)]
struct CachedInjectedSyntaxTrees {
    content_revision: usize,
    trees: Vec<InjectedSyntaxTree>,
}

#[derive(Clone)]
struct InjectedSyntaxTree {
    byte_range: Range<usize>,
    tree: Tree,
}

pub(crate) struct SyntaxTreeLayer {
    pub(crate) tree: Tree,
    pub(crate) is_injected: bool,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Line {
    pub origin_position: Position,
    /// 0-based
    pub line: usize,
    pub content: String,
}

impl Buffer {
    pub fn new(language: Option<tree_sitter::Language>, text: &str) -> Self {
        Self {
            rope: Rope::from_str(text),
            treesitter_language: language.clone(),
            language: None,
            tree: {
                let mut parser = Parser::new();
                language.and_then(|language| {
                    parser
                        .set_language(&language)
                        .map_err(|error| {
                            log::error!(
                                "Failed to parse using language {language:?} due to error {error:?}"
                            );
                        })
                        .ok()
                        .and_then(|_| parser.parse(text, None))
                })
            },
            path: None,
            highlighted_spans: HighlightedSpans::default(),
            decorations: Vec::new(),
            diagnostics: Vec::new(),
            selection_set_history: History::new(),

            owner: BufferOwner::System,
            undo_stack: Vec::default(),
            redo_stack: Vec::default(),
            batch_id: SyntaxHighlightRequestBatchId::default(),
            cached_hunks: None,
            cached_injected_syntax_trees: RefCell::new(None),
            content_revision: 0,
            last_synced_time: None,
            #[cfg(test)]
            tree_reparsed_count: 0,
        }
    }

    /// Refer `BufferOwner`
    pub fn set_owner(&mut self, owner: BufferOwner) {
        self.owner = owner;
    }

    /// Refer `BufferOwner`
    pub fn owner(&self) -> BufferOwner {
        self.owner
    }

    pub fn reload(&mut self, context: &Context, force: bool) -> anyhow::Result<Dispatches> {
        if let Some(path) = self.path() {
            if let Ok(Some(dispatches)) = self.check_conflict(context, force, &path) {
                return Ok(dispatches);
            }

            // Only reload if the last_modified_time is actually changed
            // this is to prevent unnecessary rereading (unless force is true)
            if !force && path.last_modified_time().ok() == self.last_synced_time {
                return Ok(Dispatches::default());
            }

            let updated_content = path.read()?;
            let dispatches = self
                .update_content(&updated_content, SelectionSet::default(), 0)?
                .append(Dispatch::SetFileDirtyStatus {
                    path: self.path.clone(),
                    dirty_status: false,
                });
            self.last_synced_time = path.last_modified_time().ok();

            Ok(dispatches)
        } else {
            Ok(Dispatches::default())
        }
    }

    pub fn content(&self) -> String {
        self.rope.to_string()
    }

    pub fn decorations(&self) -> &Vec<Decoration> {
        &self.decorations
    }

    pub fn set_decorations(&mut self, decorations: &[Decoration]) {
        decorations.clone_into(&mut self.decorations);
    }

    pub fn path(&self) -> Option<AbsolutePath> {
        self.path.clone()
    }

    #[cfg(test)]
    pub fn set_path(&mut self, path: AbsolutePath) {
        self.path = Some(path);
    }

    pub fn simple_hunks(&mut self, context: &Context) -> anyhow::Result<Vec<SimpleHunk>> {
        Ok(match &self.cached_hunks {
            Some(cached_hunks) if cached_hunks.file_content == self.rope => {
                cached_hunks.hunks.clone()
            }
            _ => {
                if let Some(path) = self.path() {
                    let hunks = path.simple_hunks(
                        &self.content(),
                        &DiffMode::UnstagedAgainstCurrentBranch,
                        context.current_working_directory(),
                    )?;
                    let cached_hunks = CachedHunks {
                        file_content: self.rope.clone(),
                        hunks: hunks.clone(),
                    };
                    self.cached_hunks = Some(cached_hunks);
                    hunks
                } else {
                    Vec::default()
                }
            }
        })
    }

    pub fn set_diagnostics(&mut self, diagnostics: Vec<lsp_types::Diagnostic>) {
        self.diagnostics = diagnostics
            .into_iter()
            .filter_map(|diagnostic| Diagnostic::try_from(self, diagnostic).ok())
            .collect();
    }

    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        self.diagnostics.clone()
    }

    pub fn words(&self) -> Vec<String> {
        let regex = lazy_regex::regex!(r"\b(\w|-)+");
        let str = self.rope.to_string();
        regex
            .find_iter(&str)
            .map(|m| m.as_str().to_string())
            .unique()
            .collect()
    }

    pub fn get_parent_lines(&self, line_index: usize) -> anyhow::Result<Vec<Line>> {
        // A blank line has no node of its own, so it takes the parent lines of
        // the next non-blank line, otherwise the parent lines would flicker
        // when moving across blank lines within the same scope.
        let line_index = self
            .rope
            .lines_at(line_index.min(self.rope.len_lines()))
            .position(|line| line.chars().any(|c| !c.is_whitespace()))
            .map(|offset| line_index + offset)
            .unwrap_or(line_index);
        let line = self.get_line_by_line_index(line_index)?;
        let indentation = line.chars().take_while(|c| c.is_whitespace()).count();
        let char_index = self.line_to_char(line_index)? + indentation;
        let node = self.get_current_node(
            &Selection::default().set_range((char_index..char_index + 1).into()),
            false,
        )?;
        // `char_index` may fall in a byte range not covered by any specific
        // leaf/statement node — e.g. a line in the middle of a multi-line
        // string. In that case `node` resolves to the nearest
        // enclosing (coarser) ancestor, whose start line is some other,
        // unrelated line (typically the block's first statement), not
        // `line_index`. Such a node does not represent `line_index`'s own
        // line, so it must not be recorded as though it were one — that
        // would surface as a spurious extra parent/sticky line. Skip it and
        // start the ancestor walk from its parent instead.
        let node = match node {
            Some(node) if self.byte_to_position(node.start_byte())?.line != line_index => {
                node.parent()
            }
            node => node,
        };
        fn get_parent_lines(
            buffer: &Buffer,
            node: Option<tree_sitter::Node>,
            lines: Vec<Line>,
        ) -> anyhow::Result<Vec<Line>> {
            // The root node represents the whole file, not a scope, so its first
            // line (e.g. a shebang) must not be recorded as a parent line.
            let Some((node, parent)) = node.and_then(|node| Some((node, node.parent()?))) else {
                return Ok(lines);
            };
            let start_position = buffer.byte_to_position(node.start_byte())?;

            let Ok(line) = buffer.get_line_by_line_index(start_position.line) else {
                return Ok(lines);
            };
            let lines = lines
                .into_iter()
                .chain([Line {
                    origin_position: start_position,
                    line: start_position.line,
                    content: line.to_string(),
                }])
                .collect_vec();
            get_parent_lines(buffer, Some(parent), lines)
        }
        let parent_lines = get_parent_lines(self, node, Vec::new())?;

        Ok(parent_lines
            .into_iter()
            // Remove lines that contains no alphabet
            .filter(|line| line.content.chars().any(|c| c.is_alphanumeric()))
            .map(|line| Line {
                origin_position: line.origin_position,
                line: line.line,
                content: line.content.trim_end().to_owned(),
            })
            .unique()
            // Unique by their indentation, this assumes parent of different hieararchies has different indentations
            .unique_by(|line| line.origin_position.column)
            .unique_by(|line| line.content.trim_end().to_string())
            .collect_vec()
            .into_iter()
            .rev()
            // Remove line that is not above `line`
            .filter(|line| line.line < line_index)
            .collect_vec())
    }

    fn get_rope_and_tree(
        language: Option<tree_sitter::Language>,
        text: &str,
    ) -> (Rope, Option<Tree>) {
        let mut parser = Parser::new();
        let tree = language
            .map(|language| parser.set_language(&language))
            .and_then(|_| parser.parse(text, None));
        let rope = Rope::from_str(text);
        // let start_char_index = edit.start;
        // let old_end_char_index = edit.end();
        // let new_end_char_index = edit.start + edit.new.len_chars();

        // let start_byte = self.char_to_byte(start_char_index);
        // let old_end_byte = self.char_to_byte(old_end_char_index);
        // let start_position = self.char_to_point(start_char_index);
        // let old_end_position = self.char_to_point(old_end_char_index);

        // self.rope.remove(edit.start.0..edit.end().0);
        // self.rope
        //     .insert(edit.start.0, edit.new.to_string().as_str());

        // let new_end_byte = self.char_to_byte(new_end_char_index);
        // let new_end_position = self.char_to_point(new_end_char_index);

        // let mut parser = tree_sitter::Parser::new();
        // parser.set_language(self.tree.language()).unwrap();
        // self.tree.edit(&InputEdit {
        //     start_byte,
        //     old_end_byte,
        //     new_end_byte,
        //     start_position,
        //     old_end_position,
        //     new_end_position,
        // });

        // self.tree = parser
        //     .parse(&self.rope.to_string(), Some(&self.tree))
        //     .unwrap();

        (rope, tree)
    }

    pub fn update_highlighted_spans(
        &mut self,
        batch_id: SyntaxHighlightRequestBatchId,
        spans: HighlightedSpans,
    ) {
        // Only apply highlighting updates from the most recent batch to prevent
        // visual flickering during concurrent edits. Updates from outdated batches
        // (where batch_id doesn't match the current self.batch_id) are discarded.
        if batch_id == self.batch_id {
            self.highlighted_spans = spans;
        }
    }

    pub fn update(&mut self, text: &str) -> Dispatches {
        (self.rope, self.tree) = Self::get_rope_and_tree(self.treesitter_language.clone(), text);
        self.content_revision = self.content_revision.wrapping_add(1);
        self.flag_as_modified()
    }

    pub fn update_path(&mut self, path: AbsolutePath) {
        self.path = Some(path);
    }

    pub fn get_line_by_char_index(&self, char_index: CharIndex) -> anyhow::Result<Rope> {
        Ok(self
            .rope
            .get_line(self.char_to_line(char_index)?)
            .map(Ok)
            .unwrap_or_else(|| {
                Err(anyhow::anyhow!(
                    "get_line: char_index {:?} is out of bound",
                    char_index
                ))
            })?
            .into())
    }

    pub fn get_line_range_by_char_index(
        &self,
        char_index: CharIndex,
    ) -> anyhow::Result<CharIndexRange> {
        let line = self.get_line_by_char_index(char_index)?.to_string();
        let line_start = self.line_to_char(self.char_to_line(char_index)?)?;
        let line_end = line_start + line.chars().count();
        Ok((line_start..line_end).into())
    }

    pub fn get_word_before_char_index(&self, char_index: CharIndex) -> anyhow::Result<String> {
        let cursor_byte = self.char_to_byte(char_index)?;
        let regex = Regex::new(r"\b\w+").unwrap();
        let string = self.rope.to_string();
        let mut iter = regex.find_iter(&string);

        Ok(find_previous(
            &mut iter,
            |_, _| true,
            |match_| match_.start() >= cursor_byte,
        )
        .map(|match_| match_.as_str().to_string())
        .unwrap_or_default())
    }

    /// Number of lines is always equals to
    /// the number of newline characters plus one.
    pub fn len_lines(&self) -> usize {
        self.rope.len_lines()
    }

    pub fn char_to_line(&self, char_index: CharIndex) -> anyhow::Result<usize> {
        Ok(self.rope.try_char_to_line(char_index.0)?)
    }

    pub fn line_to_char(&self, line_index: usize) -> anyhow::Result<CharIndex> {
        Ok(CharIndex(self.rope.try_line_to_char(line_index)?))
    }

    /// Returns the `CharIndex` of the first non-whitespace character of
    /// `line_index`, or the end of the line if it is entirely whitespace.
    pub fn first_non_whitespace_char_index(&self, line_index: usize) -> anyhow::Result<CharIndex> {
        let line = self.get_line_by_line_index(line_index)?;
        let indentation = line.chars().take_while(|c| c.is_whitespace()).count();
        Ok(self.line_to_char(line_index)? + indentation)
    }

    pub fn char_to_byte(&self, char_index: CharIndex) -> anyhow::Result<usize> {
        Ok(self.rope.try_char_to_byte(char_index.0)?)
    }

    /// Note: this method is expensive, be sure not pass in an out-of-view `char_index`
    pub fn char_to_position(&self, char_index: CharIndex) -> anyhow::Result<Position> {
        let line = self.char_to_line(char_index)?;
        Ok(Position {
            line,
            column: self
                .rope
                .try_line_to_char(line)
                .map(|line_start_char_index| char_index.0.saturating_sub(line_start_char_index))
                .unwrap_or(0),
        })
    }

    /// VS Code positions the cursor at the start of the next line (line+1, character 0).
    /// when at a newline, while Ki treats newlines as regular characters within the current line.
    /// This function converts Ki's character-based position to VS Code's line/character position.
    pub fn char_to_vscode_position(
        &self,
        char_index: CharIndex,
    ) -> anyhow::Result<ki_protocol_types::Position> {
        let line_index = self.char_to_line(char_index)?;
        let column_index = self
            .rope
            .try_line_to_char(line_index)
            .map(|line_start_char_index| char_index.0.saturating_sub(line_start_char_index))
            .unwrap_or(0);

        Ok(ki_protocol_types::Position {
            line: line_index as u32,
            character: column_index as u32,
        })
    }

    pub fn position_to_char(&self, position: Position) -> anyhow::Result<CharIndex> {
        let line = position.line.clamp(0, self.len_lines());
        let column = position.column.clamp(
            0,
            self.get_line_by_line_index(line)
                .map(|slice| slice.len_chars())
                .unwrap_or_default(),
        );
        Ok(CharIndex(
            (self.rope.try_line_to_char(line)? + column).clamp(0, self.len_chars()),
        ))
    }

    pub fn byte_to_char(&self, byte_index: usize) -> anyhow::Result<CharIndex> {
        Ok(CharIndex(self.rope.try_byte_to_char(byte_index)?))
    }

    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn slice(&self, range: &CharIndexRange) -> anyhow::Result<Rope> {
        let slice = self.rope.get_slice(range.start.0..range.end.0);
        match slice {
            Some(slice) => Ok(slice.into()),
            None => Err(anyhow::anyhow!(
                "Unable to obtain slice for range: {:#?}",
                range
            )),
        }
    }

    pub fn get_current_node<'a>(
        &'a self,
        selection: &Selection,
        get_largest_end: bool,
    ) -> anyhow::Result<Option<Node<'a>>> {
        let Some(tree) = self.tree.as_ref() else {
            return Ok(None);
        };
        self.get_current_node_in_tree(tree, selection, get_largest_end)
    }

    #[cfg(test)]
    pub fn get_next_token(&self, char_index: CharIndex, is_named: bool) -> Option<Node<'_>> {
        let byte = self.char_to_byte(char_index).ok()?;
        self.traverse(Order::Post).and_then(|mut iter| {
            iter.find(|&node| {
                node.child_count() == 0 && (!is_named || node.is_named()) && node.end_byte() > byte
            })
        })
    }

    #[cfg(test)]
    pub fn traverse(&self, order: Order) -> Option<impl Iterator<Item = Node<'_>>> {
        self.tree.as_ref().map(|tree| traverse(tree.walk(), order))
    }

    /// Returns the new selection set and the edit transaction
    pub fn apply_edit_transaction(
        &mut self,
        edit_transaction: &EditTransaction,
        current_selection_set: SelectionSet,
        reparse_tree: bool,
        update_undo_stack: bool,
        last_visible_line: usize,
        kind: EditHistoryKind,
    ) -> Result<(SelectionSet, Dispatches, Vec<ki_protocol_types::DiffEdit>), anyhow::Error> {
        let new_selection_set = edit_transaction
            .non_empty_selections()
            .map(|selections| current_selection_set.clone().set_selections(selections))
            .unwrap_or_else(|| current_selection_set.clone());
        let current_buffer_state = BufferState {
            selection_set: current_selection_set,
        };

        let inverted_edit_transaction = edit_transaction.inverse();

        // NOTE: the VS Code edits should be computed BEFORE applying the edits
        let applied_vscode_edits = edit_transaction
            .unnormalized_edits()
            .into_iter()
            .map(|edit| edit.to_vscode_diff_edit(self))
            .collect::<anyhow::Result<Vec<_>>>()?;

        let dirty_status_update_dispatches = edit_transaction.edits().into_iter().try_fold(
            Dispatches::default(),
            |dispatches, edit| -> anyhow::Result<Dispatches, anyhow::Error> {
                Ok(dispatches.chain(self.apply_edit(edit, last_visible_line)?))
            },
        )?;

        // NOTE: the inverted VS Code edits should be computed AFTER applying the edits
        let inverted_unnormalized_edits = inverted_edit_transaction.unnormalized_edits();
        let inverted_vscode_edits = inverted_unnormalized_edits
            .into_iter()
            .map(|edit| edit.to_vscode_diff_edit(self))
            .collect::<anyhow::Result<Vec<_>>>()?;

        let new_buffer_state = BufferState {
            selection_set: new_selection_set.clone(),
        };

        if update_undo_stack {
            self.undo_stack.push(EditHistory {
                edit_transaction: inverted_edit_transaction,
                unnormalized_edits: inverted_vscode_edits,
                inverted_unnormalized_edits: applied_vscode_edits.clone(),
                old_state: current_buffer_state,
                new_state: new_buffer_state,
                kind,
            });

            // Clear the redo stack when a new edit is made
            self.redo_stack.clear();
        }

        if reparse_tree {
            self.reparse_tree()?;
        }

        self.batch_id.increment();

        let edits = edit_transaction.edits().into_iter().cloned().collect_vec();

        let dispatches = self
            .path
            .clone()
            .map(|path| Dispatches::one(Dispatch::AppliedEdits { edits, path }))
            .unwrap_or_default()
            .chain(dirty_status_update_dispatches);

        // Return both the new selection set and a clone of the edit transaction
        Ok((new_selection_set, dispatches, applied_vscode_edits))
    }

    fn flag_as_modified(&mut self) -> Dispatches {
        let dispatches = Dispatches::one(Dispatch::SetFileDirtyStatus {
            path: self.path.clone(),
            dirty_status: true,
        });
        self.owner = BufferOwner::User;
        dispatches
    }

    // Add these methods for undo/redo
    fn apply_edit(
        &mut self,
        edit: &Edit,
        last_visible_line: usize,
    ) -> Result<Dispatches, anyhow::Error> {
        // We have to get the char index range of positional spans before updating the content
        if let Ok(byte_range) = self.char_index_range_to_byte_range(edit.range()) {
            let last_line_len_bytes = self
                .get_line_by_line_index(last_visible_line)
                .map(|slice| slice.len_bytes())
                .unwrap_or_default();

            let range_end =
                self.line_to_byte(last_visible_line).unwrap_or_default() + last_line_len_bytes;
            let affected_range = byte_range.start..range_end;

            self.highlighted_spans.apply_edit_mut(
                &affected_range,
                edit.new.len_bytes() as isize - byte_range.len() as isize,
            );
        }

        // Update the content
        self.rope.try_remove(edit.range.start.0..edit.end().0)?;
        self.rope
            .try_insert(edit.range.start.0, edit.new.to_string().as_str())?;
        self.content_revision = self.content_revision.wrapping_add(1);

        let dispatches = self.flag_as_modified();

        // Update all the non-positional spans
        self.diagnostics.retain_mut(|diagnostic| {
            if let Some(range) = diagnostic.range.apply_edit(edit) {
                diagnostic.range = range;
                true
            } else {
                false
            }
        });
        let max_char_index = CharIndex(self.len_chars());
        self.selection_set_history = std::mem::take(&mut self.selection_set_history)
            .apply(|selection_set| selection_set.apply_edit(edit, max_char_index));

        Ok(dispatches)
    }

    pub fn batch_id(&self) -> &SyntaxHighlightRequestBatchId {
        &self.batch_id
    }

    pub fn has_syntax_error_at(&self, range: CharIndexRange) -> bool {
        let rope = &self.rope;
        if let Some(node) = self.tree.as_ref().and_then(|tree| {
            tree.root_node().descendant_for_byte_range(
                rope.try_char_to_byte(range.start.0).unwrap_or(0),
                rope.try_char_to_byte(range.end.0).unwrap_or(0),
            )
        }) {
            node.has_error()
        } else {
            false
        }
    }

    pub fn from_path(path: &AbsolutePath, enable_tree_sitter: bool) -> anyhow::Result<Buffer> {
        // A non-existent file is opened as an empty buffer; it is only created upon saving.
        let content = if path.as_ref().exists() {
            path.read()?
        } else {
            String::new()
        };
        let language = if enable_tree_sitter {
            crate::config::from_path(path)
                .or_else(|| crate::config::from_content_directive(&content))
        } else {
            None
        };

        let mut buffer = Buffer::new(
            language
                .as_ref()
                .and_then(|language| language.tree_sitter_language()),
            &content,
        );

        buffer.path = Some(path.clone());
        buffer.language = language;

        buffer.last_synced_time = path.last_modified_time().ok();

        Ok(buffer)
    }

    pub fn reparse_tree(&mut self) -> anyhow::Result<()> {
        let mut parser = tree_sitter::Parser::new();
        if let Some(tree) = self.tree.as_ref() {
            parser.set_language(&tree.language())?;
            self.tree = parser.parse(self.rope.to_string(), None);

            #[cfg(test)]
            {
                self.tree_reparsed_count += 1;
            }
        }
        Ok(())
    }

    pub fn get_formatted_content(&self) -> Option<anyhow::Result<String>> {
        let formatter = self
            .language
            .as_ref()
            .and_then(|language| language.formatter())?;

        match formatter.format(&self.rope.to_string()) {
            Ok(content) => Some(Ok(content)),
            Err(error) => {
                log::info!("Error formatting: {error}");
                Some(Err(error))
            }
        }
    }

    pub fn save_without_formatting(
        &mut self,
        context: &Context,
        force: bool,
    ) -> anyhow::Result<(Dispatches, Option<AbsolutePath>)> {
        if !force && !self.dirty(context) {
            return Ok((Dispatches::default(), self.path()));
        }

        if let Some(path) = &self.path {
            if let Ok(Some(dispatches)) = self.check_conflict(context, force, path) {
                return Ok((dispatches, Some(path.clone())));
            }

            path.write(&self.content())?;

            self.last_synced_time = path.last_modified_time().ok();

            Ok((
                Dispatches::one(Dispatch::SetFileDirtyStatus {
                    path: self.path.clone(),
                    dirty_status: false,
                }),
                Some(path.clone()),
            ))
        } else {
            log::info!("Buffer has no path");
            Ok((Dispatches::default(), None))
        }
    }

    /// Check if the content of this file conflicts with that of the system.
    /// Return None if no conflict.
    fn check_conflict(
        &self,
        context: &Context,
        force: bool,
        path: &AbsolutePath,
    ) -> anyhow::Result<Option<Dispatches>> {
        if force || !self.dirty(context) {
            return Ok(None);
        }
        let last_modified_time_system = path.last_modified_time()?;
        let Some(last_modified_time_editor) = &self.last_synced_time else {
            return Ok(None);
        };

        Ok(if &last_modified_time_system != last_modified_time_editor {
            Some(Dispatches::one(Dispatch::ShowBufferSaveConflictPrompt {
                path: path.clone(),
                content_editor: self.content(),
                content_filesystem: path.read()?,
            }))
        } else {
            None
        })
    }

    pub fn save(
        &mut self,
        context: &Context,
        current_selection_set: SelectionSet,
        force: bool,
        last_visible_line: usize,
    ) -> anyhow::Result<(Dispatches, Option<AbsolutePath>)> {
        let extra_dispatches = if force || self.dirty(context) {
            match self.get_formatted_content() {
                Some(Ok(formatted_content)) => {
                    let dispatches = self.update_content(
                        &formatted_content,
                        current_selection_set,
                        last_visible_line,
                    )?;
                    let (other_dispatches, path) = self.save_without_formatting(context, force)?;
                    return Ok((dispatches.chain(other_dispatches), path));
                }
                Some(Err(error)) => match error.downcast_ref::<SpawnCommandError>() {
                    // Specially handle command not found error
                    Some(SpawnCommandError::CommandNotFound { command }) => Dispatches::one(
                        Dispatch::RaiseFormatterNotExist(FormatterCommand(command.clone())),
                    ),
                    None => Dispatches::one(Dispatch::ShowGlobalInfo(Info::new(
                        "Failed formatter execution".to_string(),
                        format!("{error}"),
                    ))),
                },
                None => Dispatches::empty(),
            }
        } else {
            Dispatches::empty()
        };

        self.save_without_formatting(context, force)
            .map(|(dispatches, path)| (dispatches.chain(extra_dispatches), path))
    }

    pub fn update_content(
        &mut self,
        new_content: &str,
        current_selection_set: SelectionSet,
        last_visible_line: usize,
    ) -> anyhow::Result<Dispatches> {
        let edit_transaction = self.get_edit_transaction(new_content)?;
        let (_, dispatches, _) = self.apply_edit_transaction(
            &edit_transaction,
            current_selection_set,
            true,
            true,
            last_visible_line,
            EditHistoryKind::Coarse,
        )?;
        Ok(dispatches)
    }

    /// The resulting spans must be sorted by range
    pub fn highlighted_spans(&self) -> &Vec<HighlightedSpan> {
        let spans = self.highlighted_spans.0.as_ref(); // Don't clone this thing man
        spans
    }

    pub fn language(&self) -> Option<Language> {
        self.language.clone()
    }

    pub fn set_language(&mut self, language: Language) -> anyhow::Result<()> {
        self.language = Some(language);
        self.cached_injected_syntax_trees.replace(None);
        self.reparse_tree()
    }

    pub fn treesitter_language(&self) -> Option<tree_sitter::Language> {
        self.treesitter_language.clone()
    }

    pub fn get_char_at_position(&self, position: Position) -> Option<char> {
        let char_index = position.to_char_index(self).ok()?.0;
        self.rope.get_char(char_index)
    }

    pub fn tree(&self) -> Option<&Tree> {
        self.tree.as_ref()
    }

    pub(crate) fn syntax_tree_layer_for_selection(
        &self,
        selection: &Selection,
    ) -> anyhow::Result<Option<SyntaxTreeLayer>> {
        let cursor_byte = self.char_to_byte(selection.range().start)?;
        let end_byte = self.char_to_byte(selection.range().end)?;
        if let Some(injected_tree) = self
            .injected_syntax_trees()?
            .into_iter()
            .filter(|tree| {
                tree.byte_range.contains(&cursor_byte) && end_byte <= tree.byte_range.end
            })
            .min_by_key(|tree| tree.byte_range.len())
        {
            return Ok(Some(SyntaxTreeLayer {
                tree: injected_tree.tree,
                is_injected: true,
            }));
        }

        Ok(self.tree.clone().map(|tree| SyntaxTreeLayer {
            tree,
            is_injected: false,
        }))
    }

    /// Collect ranges from the host tree and every injected tree. Host ranges
    /// that lie within an injected region are replaced by the injected tree's
    /// ranges, so movement can cross region boundaries.
    pub(crate) fn collect_ranges_across_layers(
        &self,
        collect: impl Fn(&Tree) -> Vec<Range<usize>>,
    ) -> anyhow::Result<Option<Vec<Range<usize>>>> {
        let Some(host_tree) = self.tree.as_ref() else {
            return Ok(None);
        };
        let injected_trees = self.injected_syntax_trees()?;
        let host_ranges = collect(host_tree).into_iter().filter(|range| {
            !injected_trees.iter().any(|injected| {
                injected.byte_range.start <= range.start && range.end <= injected.byte_range.end
            })
        });
        let injected_ranges = injected_trees
            .iter()
            .flat_map(|injected| collect(&injected.tree));
        Ok(Some(
            host_ranges
                .chain(injected_ranges)
                .sorted_by_key(|range| range.start)
                .collect(),
        ))
    }

    pub(crate) fn host_syntax_tree_layer(&self) -> Option<SyntaxTreeLayer> {
        self.tree.clone().map(|tree| SyntaxTreeLayer {
            tree,
            is_injected: false,
        })
    }

    pub(crate) fn get_current_node_in_tree<'a>(
        &'a self,
        tree: &'a Tree,
        selection: &Selection,
        get_largest_end: bool,
    ) -> anyhow::Result<Option<Node<'a>>> {
        let range = selection.range();
        let start = self.char_to_byte(range.start)?;
        let (start, end) = if get_largest_end {
            (start, start + 1)
        } else {
            (start, self.char_to_byte(range.end)?)
        };
        let node = tree
            .root_node()
            .descendant_for_byte_range(start, end)
            .unwrap_or_else(|| tree.root_node());

        let root_node_id = tree.root_node().id();
        // Prefer the most ancestral node with the same range, so sibling
        // movements do not get trapped in an identically sized child.
        Ok(std::iter::successors(Some(node), |node| node.parent())
            .take_while(|parent| {
                parent.id() == node.id()
                    || (parent.start_byte() == node.start_byte()
                        && root_node_id != parent.id()
                        && (get_largest_end || node.end_byte() == parent.end_byte()))
            })
            .last())
    }

    fn injected_syntax_trees(&self) -> anyhow::Result<Vec<InjectedSyntaxTree>> {
        if let Some(cache) = self.cached_injected_syntax_trees.borrow().as_ref() {
            if cache.content_revision == self.content_revision {
                return Ok(cache.trees.clone());
            }
        }

        let trees = self.compute_injected_syntax_trees()?;
        self.cached_injected_syntax_trees
            .replace(Some(CachedInjectedSyntaxTrees {
                content_revision: self.content_revision,
                trees: trees.clone(),
            }));
        Ok(trees)
    }

    fn compute_injected_syntax_trees(&self) -> anyhow::Result<Vec<InjectedSyntaxTree>> {
        let (Some(host_tree), Some(grammar), Some(query)) = (
            self.tree.as_ref(),
            self.treesitter_language.as_ref(),
            self.language.as_ref().and_then(Language::injection_query),
        ) else {
            return Ok(Vec::new());
        };
        // A malformed user-supplied injection query must not break the buffer:
        // fall back to the host tree only.
        let Ok(query) = Query::new(grammar, query) else {
            return Ok(Vec::new());
        };
        let Some(content_capture) = query.capture_index_for_name("injection.content") else {
            return Ok(Vec::new());
        };
        let language_capture = query.capture_index_for_name("injection.language");
        let source = self.rope.to_string();
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&query, host_tree.root_node(), source.as_bytes());
        let regions = std::iter::from_fn(|| {
            matches
                .next()
                .map(|m| (m.pattern_index, m.captures.to_vec()))
        })
        .flat_map(|(pattern, captures)| {
            let language = captures
                .iter()
                .find(|capture| Some(capture.index) == language_capture)
                .and_then(|capture| capture.node.utf8_text(source.as_bytes()).ok())
                .or_else(|| {
                    query
                        .property_settings(pattern)
                        .iter()
                        .find(|property| property.key.as_ref() == "injection.language")
                        .and_then(|property| property.value.as_deref())
                })
                .map(str::to_string);
            captures.into_iter().filter_map(move |capture| {
                (capture.index == content_capture && !capture.node.byte_range().is_empty())
                    .then(|| language.clone().map(|language| (capture.node, language)))
                    .flatten()
            })
        })
        // A more specific later pattern overrides an earlier default for
        // the same region, matching tree-sitter highlight query ordering.
        .fold(
            std::collections::BTreeMap::new(),
            |mut regions, (node, language)| {
                regions.insert((node.start_byte(), node.end_byte()), (node, language));
                regions
            },
        );
        regions
            .into_values()
            .map(|(node, language)| {
                self.parse_injected_tree(&language, node, &source)
                    .map(|tree| {
                        tree.map(|tree| InjectedSyntaxTree {
                            byte_range: node.byte_range(),
                            tree,
                        })
                    })
            })
            .collect::<anyhow::Result<Vec<_>>>()
            .map(|trees| trees.into_iter().flatten().collect())
    }

    fn parse_injected_tree(
        &self,
        language_name: &str,
        raw_text: Node,
        source: &str,
    ) -> anyhow::Result<Option<Tree>> {
        let Some(language) = language_from_injection_name(language_name) else {
            return Ok(None);
        };
        let Some(tree_sitter_language) = language.tree_sitter_language() else {
            return Ok(None);
        };
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_language)?;
        parser.set_included_ranges(&[raw_text.range()])?;
        Ok(parser.parse(source, None))
    }

    pub fn line_to_byte(&self, line_index: usize) -> anyhow::Result<usize> {
        Ok(self.rope.try_line_to_byte(line_index)?)
    }

    /// Returns the byte range of the given line, excluding its trailing newline (if any).
    pub fn line_to_byte_range(&self, line: usize) -> anyhow::Result<ByteRange> {
        let start = self.line_to_byte(line)?;
        let next_line_start = self.line_to_byte(line + 1)?;
        // The last line has no trailing newline, so nothing should be cut off.
        // Cutting off its last byte would split a multi-byte last character (see #1746).
        let ends_with_newline = self
            .rope
            .get_line(line)
            .and_then(|line| line.chars().last())
            .is_some_and(|char| char == '\n');
        let end = if ends_with_newline {
            next_line_start.saturating_sub(1)
        } else {
            next_line_start
        }
        .max(start);
        assert!(start <= end);
        Ok(ByteRange::new(start..end))
    }

    /// Has the buffer changed since its last save?
    pub fn dirty(&self, context: &Context) -> bool {
        *self
            .path
            .as_ref()
            .and_then(|path| context.get_file_dirty_status(path))
            .unwrap_or(&false)
    }

    pub fn byte_to_position(&self, byte_index: usize) -> anyhow::Result<Position> {
        let char_index = self.byte_to_char(byte_index)?;
        self.char_to_position(char_index)
    }

    pub fn byte_to_line(&self, byte: usize) -> anyhow::Result<usize> {
        Ok(self.rope.try_byte_to_line(byte)?)
    }

    pub fn get_line_by_line_index(
        &self,
        line_index: usize,
    ) -> anyhow::Result<ropey::RopeSlice<'_>> {
        self.rope
            .get_line(line_index)
            .ok_or_else(|| anyhow::anyhow!("Unable to get line at line index {line_index}"))
    }

    pub fn byte_range_to_char_index_range(
        &self,
        range: &Range<usize>,
    ) -> anyhow::Result<CharIndexRange> {
        Ok((self.byte_to_char(range.start)?
            ..(self.byte_to_char(range.end.saturating_sub(1))?
                + (if range.end > 0 { 1 } else { 0 }))
            .min(CharIndex(self.len_chars())))
            .into())
    }

    pub fn position_range_to_char_index_range(
        &self,
        range: &Range<Position>,
    ) -> anyhow::Result<CharIndexRange> {
        Ok((self.position_to_char(range.start)?..self.position_to_char(range.end)?).into())
    }

    pub fn char_index_range_to_position_range(
        &self,
        range: CharIndexRange,
    ) -> anyhow::Result<Range<Position>> {
        Ok(self.char_to_position(range.start)?..self.char_to_position(range.end)?)
    }

    /// Get an `EditTransaction` by getting the line diffs between the content of this buffer and the given `new` string
    fn get_edit_transaction(&self, new: &str) -> anyhow::Result<EditTransaction> {
        let old = self.rope.to_string();
        let diff = similar::TextDiff::from_lines(old.as_str(), new);
        let edits: Vec<Edit> = diff
            .ops()
            .iter()
            .map(|op| {
                Ok(match op {
                    similar::DiffOp::Delete {
                        old_index,
                        old_len,
                        new_index: _,
                    } => Some(Edit {
                        range: self
                            .line_range_to_char_index_range(&(*old_index..old_index + old_len))
                            .context(
                                "similar::TextDiff gave us an invalid line range for delete?",
                            )?,
                        new: "".into(),
                        old: diff
                            .old_slices()
                            .get(*old_index..old_index + old_len)
                            .context("similar::TextDiff gave us an invalid line range for delete?")?
                            .join("")
                            .into(),
                    }),
                    similar::DiffOp::Insert {
                        old_index,
                        new_index,
                        new_len,
                    } => Some(Edit {
                        range: self
                            .line_range_to_char_index_range(&(*old_index..*old_index))
                            .context(
                                "similar::TextDiff gave us an invalid line range for insert?",
                            )?,
                        new: diff
                            .new_slices()
                            .get(*new_index..new_index + new_len)
                            .context("similar::TextDiff gave us an invalid line range for insert?")?
                            .join("")
                            .into(),
                        old: "".into(),
                    }),
                    similar::DiffOp::Replace {
                        old_index,
                        old_len,
                        new_index,
                        new_len,
                    } => Some(Edit {
                        range: self
                            .line_range_to_char_index_range(&(*old_index..old_index + old_len))
                            .context(
                                "similar::TextDiff gave us an invalid line range for replace?",
                            )?,
                        new: diff
                            .new_slices()
                            .get(*new_index..new_index + new_len)
                            .context(
                                "similar::TextDiff gave us an invalid line range for replace?",
                            )?
                            .join("")
                            .into(),
                        old: diff
                            .old_slices()
                            .get(*old_index..old_index + old_len)
                            .context(
                                "similar::TextDiff gave us an invalid line range for replace?",
                            )?
                            .join("")
                            .into(),
                    }),
                    similar::DiffOp::Equal { .. } => None,
                })
            })
            .filter_map(Result::transpose)
            .collect::<anyhow::Result<_>>()?;

        Ok(EditTransaction::from_action_groups(
            edits
                .into_iter()
                .map(|edit| ActionGroup {
                    actions: [Action::edit_without_offset(edit)].to_vec(),
                })
                .collect_vec(),
        ))
    }

    /// The boolean returned indicates whether the replacement causes any modification
    pub fn replace(
        &mut self,
        config: LocalSearchConfig,
        current_selection_set: SelectionSet,
        last_visible_line: usize,
    ) -> anyhow::Result<(
        bool,
        SelectionSet,
        Dispatches,
        Vec<ki_protocol_types::DiffEdit>,
    )> {
        let before = self.rope.to_string();
        let edit_transaction = match config.mode {
            LocalSearchConfigMode::NamingConventionAgnostic => {
                let replaced = NamingConventionAgnostic::new(config.search())
                    .replace_all(&before, config.replacement());
                self.get_edit_transaction(&replaced)?
            }
            LocalSearchConfigMode::Regex(regex_config) => {
                let regex = regex_config.to_regex(&config.search())?;
                let replaced = regex
                    // We use `try_replacen` instead of `replace_all`
                    // because the latter panics on very large file,
                    // subsequently crashing Ki.
                    .try_replacen(&before, 0, config.replacement())?
                    .to_string();
                self.get_edit_transaction(&replaced)?
            }
            LocalSearchConfigMode::AstGrep => {
                let edits = if let Some(language) = self.treesitter_language() {
                    AstGrep::replace(language, &before, &config.search(), &config.replacement())?
                } else {
                    Vec::default()
                };
                EditTransaction::from_action_groups(
                    edits
                        .into_iter()
                        .map(|edit| -> anyhow::Result<ActionGroup> {
                            let start = self.byte_to_char(edit.position)?;
                            let end = start + edit.deleted_length;

                            Ok(ActionGroup::new(
                                [Action::edit_without_offset(Edit::new(
                                    &self.rope,
                                    (start..end).into(),
                                    String::from_utf8(edit.inserted_text)?.into(),
                                ))]
                                .to_vec(),
                            ))
                        })
                        .try_collect()?,
                )
            }
        };
        let (selection_set, dispatches, diff_edits) = self.apply_edit_transaction(
            &edit_transaction,
            current_selection_set,
            true,
            true,
            last_visible_line,
            EditHistoryKind::Coarse,
        )?;
        let after = self.content();
        let modified = before != after;
        Ok((modified, selection_set, dispatches, diff_edits))
    }

    pub fn char_index_range_to_byte_range(
        &self,
        range: CharIndexRange,
    ) -> anyhow::Result<Range<usize>> {
        Ok(self.char_to_byte(range.start)?..self.char_to_byte(range.end)?)
    }

    pub fn line_range_to_char_index_range(
        &self,
        range: &Range<usize>,
    ) -> anyhow::Result<CharIndexRange> {
        Ok((self.line_to_char(range.start)?..self.line_to_char(range.end)?).into())
    }

    pub fn line_range_to_full_char_index_range(
        &self,
        line_range: Range<usize>,
    ) -> anyhow::Result<CharIndexRange> {
        let last_line_index = line_range.end.saturating_sub(1);
        let end_line_char_start = self.line_to_char(last_line_index)?;
        let line = self.get_line_by_line_index(last_line_index)?;
        Ok((self.line_to_char(line_range.start)?..end_line_char_start + line.len_chars()).into())
    }

    pub fn char_index_range_to_line_range(
        &self,
        range: CharIndexRange,
    ) -> anyhow::Result<Range<usize>> {
        let start = self.char_to_line(range.start)?;

        // We need to minus range.end by 1 because range.end is exclusive.
        // An empty range (e.g. an empty line) still belongs to the line of range.start.
        let end = self.char_to_line(range.end - 1)?.max(start) + 1;
        Ok(start..end)
    }

    pub fn get_line_by_line_range(&self, line_range: Range<usize>) -> anyhow::Result<Vec<String>> {
        line_range
            .map(|line_index| Ok(self.get_line_by_line_index(line_index)?.to_string()))
            .collect::<anyhow::Result<Vec<_>>>()
    }

    pub fn push_selection_set_history(&mut self, selection_set: SelectionSet) {
        self.selection_set_history.push(selection_set.clone());
    }

    pub fn previous_selection_set(&mut self) -> Option<SelectionSet> {
        self.selection_set_history.undo()
    }

    pub fn next_selection_set(&mut self) -> Option<SelectionSet> {
        self.selection_set_history.redo()
    }

    pub fn line_range_to_byte_range(
        &self,
        visible_line_range: &Range<usize>,
    ) -> anyhow::Result<Range<usize>> {
        debug_assert!(visible_line_range.start <= visible_line_range.end);
        let start = self
            .line_to_byte_range(visible_line_range.start)?
            .range()
            .start;
        let end = self
            .line_to_byte_range(visible_line_range.end.saturating_sub(1))?
            .range()
            .end
            .max(start);
        debug_assert!(start <= end);
        Ok(start..end)
    }

    pub fn redo(
        &mut self,
        last_visible_line: usize,
        reparse_tree: bool,
    ) -> Result<UndoRedoReturn, anyhow::Error> {
        if let Some(history) = self.redo_stack.pop() {
            let diff_edits = history.unnormalized_edits.clone();

            // Apply the edits
            let edits = history
                .edit_transaction
                .edits()
                .into_iter()
                .cloned()
                .collect_vec();
            let dispatches = edits.clone().into_iter().try_fold(
                Dispatches::default(),
                |dispatches, edit| -> Result<Dispatches, anyhow::Error> {
                    Ok(dispatches.chain(self.apply_edit(&edit, last_visible_line)?))
                },
            )?;
            if reparse_tree {
                self.reparse_tree()?;
            }

            let selection_set = history.old_state.selection_set.clone();
            let kind = history.kind.clone();
            self.undo_stack.push(history.inverse());

            // Return both the selection set and the applied transaction
            Ok(Some((dispatches, selection_set, diff_edits, edits, kind)))
        } else {
            Ok(None)
        }
    }

    pub fn undo(
        &mut self,
        last_visible_line: usize,
        reparse_tree: bool,
    ) -> Result<UndoRedoReturn, anyhow::Error> {
        if let Some(history) = self.undo_stack.pop() {
            let diff_edits = history.unnormalized_edits.clone();

            // Apply the edits
            let edits = history
                .edit_transaction
                .edits()
                .into_iter()
                .cloned()
                .collect_vec();
            let dispatches = edits.clone().into_iter().try_fold(
                Dispatches::default(),
                |dispatches, edit| -> Result<Dispatches, anyhow::Error> {
                    Ok(dispatches.chain(self.apply_edit(&edit, last_visible_line)?))
                },
            )?;
            if reparse_tree {
                self.reparse_tree()?;
            }

            let selection_set = history.old_state.selection_set.clone();
            let kind = history.kind.clone();
            self.redo_stack.push(history.inverse());

            // Return both the selection set and the applied transaction
            Ok(Some((dispatches, selection_set, diff_edits, edits, kind)))
        } else {
            Ok(None)
        }
    }

    pub fn peek_undo_stack(&self) -> Option<&EditHistory> {
        self.undo_stack.last()
    }

    pub fn peek_redo_stack(&self) -> Option<&EditHistory> {
        self.redo_stack.last()
    }

    pub fn line_to_char_range(&self, line: usize) -> anyhow::Result<CharIndexRange> {
        let start = self.line_to_char(line)?;
        let end = self.line_to_char(line + 1)?;
        Ok((start..end).into())
    }

    pub fn char(&self, cursor_char_index: CharIndex) -> anyhow::Result<char> {
        self.rope
            .get_char(cursor_char_index.0)
            .ok_or_else(|| anyhow::anyhow!("Unable to get char at {cursor_char_index:?}"))
    }

    /// Returns `None` if the buffer content is empty
    pub fn last_char_index(&self) -> Option<CharIndex> {
        let len_chars = self.rope.len_chars();
        if len_chars == 0 {
            None
        } else {
            Some(CharIndex(len_chars - 1))
        }
    }
}

#[cfg(test)]
mod test_buffer {
    use std::{fs::File, ops::Range};

    use itertools::Itertools;
    use shared::absolute_path::AbsolutePath;
    use tempfile::tempdir;

    use crate::{
        grid::{IndexedHighlightGroup, StyleKey},
        selection::SelectionSet,
        syntax_highlight::{HighlightedSpan, HighlightedSpans},
    };

    use super::Buffer;

    #[test]
    fn line_to_byte_range_excludes_trailing_newline_only() -> anyhow::Result<()> {
        let buffer = Buffer::new(None, "ab\ncd");
        assert_eq!(buffer.line_to_byte_range(0)?.range(), &(0..2));
        assert_eq!(buffer.line_to_byte_range(1)?.range(), &(3..5));
        Ok(())
    }

    #[test]
    fn line_range_to_byte_range_keeps_multibyte_last_char() -> anyhow::Result<()> {
        // Regression test for #1746: the last line ends with a 3-byte zero-width space.
        let text = "a\u{200B}b\u{200B}";
        let buffer = Buffer::new(None, text);
        let range = buffer.line_range_to_byte_range(&(0..1))?;
        assert_eq!(range, 0..text.len());
        assert_eq!(
            buffer.rope().get_byte_slice(range).map(|s| s.to_string()),
            Some(text.to_string())
        );
        Ok(())
    }

    #[test]
    fn get_parent_lines_1() {
        let buffer = Buffer::new(
            crate::config::from_extension("yaml")
                .unwrap()
                .tree_sitter_language(),
            "
- spongebob
- who:
  - lives
  - in:
    - a
    - pineapple
  - under
",
        );
        let actual = buffer
            .get_parent_lines(6)
            .unwrap()
            .into_iter()
            .map(|line| line.content)
            .collect_vec()
            .join("\n");
        let expected = "
- who:
  - in:
"
        .trim()
        .to_string();
        pretty_assertions::assert_eq!(actual, expected);
    }

    #[test]
    fn get_parent_lines_2() {
        let buffer = Buffer::new(
            crate::config::from_extension("rs")
                .unwrap()
                .tree_sitter_language(),
            "
fn f(
  x: X
) -> Result<
  A,
  B
> {
  hello
}",
        );
        let actual = buffer
            .get_parent_lines(5)
            .unwrap()
            .into_iter()
            .map(|line| line.content)
            .collect_vec()
            .join("\n");
        let expected = "
fn f(
) -> Result<"
            .trim()
            .to_string();
        pretty_assertions::assert_eq!(actual, expected);
    }

    #[test]
    /// Reproduces https://github.com/ki-editor/ki-editor/issues/1687
    ///
    /// The parent lines of a blank line should be identical to the parent
    /// lines of the text lines immediately surrounding it, because a blank
    /// line does not introduce (or leave) any scope by itself.
    fn get_parent_lines_blank_line_should_not_introduce_extra_line() {
        let buffer = Buffer::new(
            crate::config::from_extension("py")
                .unwrap()
                .tree_sitter_language(),
            "
class ObservationSpecification(Base):
    __tablename__ = \"observation_specifications\"

    is_proposer_modified: Mapped[bool]
",
        );
        let expected = ["class ObservationSpecification(Base):".to_string()].to_vec();

        // Line 4 = `is_proposer_modified: Mapped[bool]` (a text line)
        let text_line_parent_lines = buffer
            .get_parent_lines(4)
            .unwrap()
            .into_iter()
            .map(|line| line.content)
            .collect_vec();
        pretty_assertions::assert_eq!(text_line_parent_lines, expected);

        // Line 3 = the blank line between `__tablename__` and
        // `is_proposer_modified`. Its parent lines must match the text
        // line's, not gain a spurious extra `__tablename__` entry.
        let blank_line_parent_lines = buffer
            .get_parent_lines(3)
            .unwrap()
            .into_iter()
            .map(|line| line.content)
            .collect_vec();
        pretty_assertions::assert_eq!(blank_line_parent_lines, expected);
    }

    #[test]
    /// Reproduces https://github.com/ki-editor/ki-editor/issues/1748
    ///
    /// The root node represents the whole file rather than a scope, so its
    /// first line (e.g. a shebang) should never be a parent line.
    fn get_parent_lines_should_exclude_root_node() {
        let buffer = Buffer::new(
            crate::config::from_extension("sh")
                .unwrap()
                .tree_sitter_language(),
            "#!/bin/bash

# comment

if true; then

  echo hello
fi

  # indented comment
",
        );
        let actual = (0..buffer.len_lines())
            .map(|line_index| {
                buffer
                    .get_parent_lines(line_index)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|line| line.content)
                    .collect_vec()
            })
            .collect_vec();
        let none = Vec::<String>::new;
        let inside_if = || ["if true; then".to_string()].to_vec();
        let expected = [
            none(),      // #!/bin/bash
            none(),      // (blank)
            none(),      // # comment
            none(),      // (blank)
            none(),      // if true; then
            inside_if(), // (blank)
            inside_if(), //   echo hello
            none(),      // fi
            none(),      // (blank)
            none(),      //   # indented comment
            none(),      // (end of file)
        ]
        .to_vec();
        pretty_assertions::assert_eq!(actual, expected);
    }

    mod replace {

        use crate::{
            context::{
                LocalSearchConfig,
                LocalSearchConfigMode::{AstGrep, Regex},
            },
            list::grep::RegexConfig,
        };

        use super::*;
        fn test(input: &str, config: LocalSearchConfig, expected: &str) -> anyhow::Result<()> {
            let mut buffer = Buffer::new(
                crate::config::from_extension("rs")
                    .unwrap()
                    .tree_sitter_language(),
                input,
            );
            let _ = buffer.replace(config, SelectionSet::default(), 0)?;
            assert_eq!(buffer.content(), expected);
            Ok(())
        }

        #[test]
        fn literal_1() -> anyhow::Result<()> {
            test(
                "hel. help hel.o",
                LocalSearchConfig::new(Regex(RegexConfig {
                    escaped: true,
                    case_sensitive: false,
                    match_whole_word: false,
                }))
                .set_search("hel.".to_string())
                .set_replacment("wow".to_string())
                .to_owned(),
                "wow help wowo",
            )
        }

        #[test]
        fn regex_capture_group() -> anyhow::Result<()> {
            test(
                "123x456",
                LocalSearchConfig::new(Regex(RegexConfig {
                    escaped: false,
                    case_sensitive: false,
                    match_whole_word: false,
                }))
                .set_search(r"(\d+)".to_string())
                .set_replacment(r"($1)".to_string())
                .to_owned(),
                "(123)x(456)",
            )
        }

        #[test]
        fn ast_group_1() -> anyhow::Result<()> {
            test(
                "fn main() { replace(x + 1, f(2)); replace(a,b) }",
                LocalSearchConfig::new(AstGrep)
                    .set_search(r"replace($X,$Y)".to_string())
                    .set_replacment(r"replace($Y,$X)".to_string())
                    .to_owned(),
                "fn main() { replace(f(2),x + 1); replace(b,a) }",
            )
        }
    }

    /// The TempDir is returned so that the directory is not deleted
    /// when the TempDir object is dropped
    fn run_test(f: impl Fn(AbsolutePath, Buffer)) {
        let dir = tempdir().unwrap();

        let file_path = dir.path().join("main.rs");
        File::create(&file_path).unwrap();
        let path = AbsolutePath::try_from(file_path).unwrap();
        path.write("").unwrap();

        let buffer = Buffer::from_path(&path, true).unwrap();

        f(path, buffer);
    }

    mod auto_format {

        use crate::{
            context::Context,
            selection::{CharIndex, SelectionSet},
        };

        use super::run_test;

        #[test]
        fn should_format_code() {
            run_test(|path, mut buffer| {
                // Update the buffer with unformatted code
                let _ = buffer.update(" fn main\n() {}");

                let mut context = Context::default();
                context.set_file_dirty_status(&path, true);

                // Save the buffer
                let _ = buffer
                    .save(&context, SelectionSet::default(), false, 0)
                    .unwrap();

                // Expect the output is formatted
                let saved_content = path.read().unwrap();
                let buffer_content = buffer.rope.to_string();

                assert_eq!(saved_content, "fn main() {}\n");
                assert_eq!(buffer_content, "fn main() {}\n");

                // Expect the syntax node is also updated
                assert_eq!(
                    buffer
                        .get_next_token(CharIndex::default(), false)
                        .unwrap()
                        .byte_range(),
                    0..2
                );
            });
        }

        #[test]
        /// The formatted output should be undoable,
        /// in case the formatter messed up the code.
        fn should_be_undoable() {
            run_test(|path, mut buffer| {
                let original = " fn main\n() {}";
                let _ = buffer.update(original);

                let mut context = Context::default();
                context.set_file_dirty_status(&path, true);

                let _ = buffer
                    .save(&context, SelectionSet::default(), false, 0)
                    .unwrap();

                // Expect the buffer is formatted
                assert_ne!(buffer.rope.to_string(), original);

                // Undo the buffer
                buffer.undo(0, true).unwrap();

                let content = buffer.rope.to_string();

                // Expect the content is reverted to the original
                assert_eq!(content, " fn main\n() {}");
            });
        }

        #[test]
        fn should_not_run_when_syntax_node_is_malformed() {
            run_test(|_, mut buffer| {
                // Update the buffer to be invalid Rust code
                let _ = buffer.update("fn main() {");

                // Save the buffer
                let _ = buffer
                    .save(&Context::default(), SelectionSet::default(), false, 0)
                    .unwrap();

                // Expect the buffer remain unchanged,
                // because the syntax node is invalid
                assert_eq!(buffer.rope.to_string(), "fn main() {");
            });
        }

        #[test]
        fn should_not_update_buffer_if_formatter_returns_error() {
            let code = r#"
            let x = "1";
                "#;

            run_test(|_, mut buffer| {
                // Update the buffer to be valid Rust code
                // but unformatable
                let _ = buffer.update(code);

                // The code should be deemed as valid by Tree-sitter,
                // but not to the formatter
                assert!(!buffer.tree.as_ref().unwrap().root_node().has_error());

                let _ = buffer
                    .save(&Context::default(), SelectionSet::default(), false, 0)
                    .unwrap();

                // Expect the buffer remain unchanged
                assert_eq!(buffer.rope.to_string(), code);
            });
        }
    }

    #[test]
    fn only_update_syntax_highlight_spans_of_same_batch_id() {
        run_test(|_, mut buffer| {
            let initial_batch_id = buffer.batch_id().clone();

            let initial_spans = buffer.highlighted_spans().clone();

            // Update the buffer, this should cause the batch ID to be changed
            let _ = buffer
                .update_content("testing", SelectionSet::default(), 1)
                .unwrap();

            // Update the buffer with new highlight spans using the initial batch ID
            let new_highlighted_spans = HighlightedSpans(
                [HighlightedSpan {
                    byte_range: Range::default(),
                    style_key: StyleKey::Syntax(IndexedHighlightGroup::new(0)),
                }]
                .to_vec(),
            );
            buffer.update_highlighted_spans(initial_batch_id, new_highlighted_spans.clone());

            // Expect the highlight spans remain the same, because the batch ID is changed
            assert_eq!(&initial_spans, buffer.highlighted_spans());
            assert_ne!(&new_highlighted_spans.0, buffer.highlighted_spans());
        });
    }

    mod patch_edit {
        use crate::{buffer::EditHistoryKind, edit::EditTransaction};

        use super::*;
        fn run_test(old: &str, new: &str) -> anyhow::Result<EditTransaction> {
            let mut buffer = Buffer::new(Some(tree_sitter_md::LANGUAGE.into()), old);

            let edit_transaction = buffer.get_edit_transaction(new)?;

            // Apply the edit transaction
            let _ = buffer.apply_edit_transaction(
                &edit_transaction,
                SelectionSet::default(),
                true,
                true,
                0,
                EditHistoryKind::Coarse,
            )?;

            // Expect the content to be the same as the 2nd files
            pretty_assertions::assert_eq!(buffer.content(), new);

            Ok(edit_transaction)
        }

        #[test]
        fn empty_line_removal() -> anyhow::Result<()> {
            let old = r#"
            let y = "2";
            let z = 3;

            let a = 4;
            "#
            .trim();

            let new = r#"
            let y = "2";
            let z = 3;
            let a = 4;
            "#
            .trim();

            run_test(old, new)?;
            Ok(())
        }

        #[test]
        fn all_kinds_of_edits() -> anyhow::Result<()> {
            let old = r#"
            let x = "1";
            let y = "2";
            let z = 3;
            let a = 4;
            let b = 4;
            // This line will be removed
                "#
            .trim();

            // Suppose the new content has all kinds of changes:
            // 1. Replacement (line 1)
            // 2. Insertion (line 3)
            // 3. Deletion (last line)
            let new = r#"
            let x = "this line is replaced
                     with multiline content"
            let y = "2";
            let z = 3;
            // This is a newly inserted line
            let a = 4;
            let b = 4;
                            "#
            .trim();

            let edit_transaction = run_test(old, new)?;

            // Expect there are 3 edits
            assert_eq!(edit_transaction.edits().len(), 3);

            Ok(())
        }

        #[test]
        fn empty_line_with_whitespaces() -> anyhow::Result<()> {
            // The line after `let x = x;` has multiple whitespaces in it
            let old = r#"
fn main() {
    let x = x;

let z = z;

    let y = y;
}
"#
            .trim();

            let new = r#"
fn main() {
    let x = x;

    let z = z;

    let y = y;
}
"#
            .trim();

            run_test(old, new)?;
            Ok(())
        }

        #[test]
        fn newline_insertion() -> anyhow::Result<()> {
            run_test("", "\n")?;
            Ok(())
        }

        #[test]
        fn newline_removal() -> anyhow::Result<()> {
            run_test("\n", "")?;
            Ok(())
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct BufferState {
    pub selection_set: SelectionSet,
}

impl std::fmt::Display for BufferState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // TODO: this should describe the action
        // For example, "kill", "swap", "insert"
        f.write_str("")
    }
}

#[derive(Clone)]
pub struct EditHistory {
    pub edit_transaction: EditTransaction,
    pub old_state: BufferState,
    pub new_state: BufferState,
    pub kind: EditHistoryKind,

    /// This is required by VS Code because VS Code will offset the edits on their end.
    unnormalized_edits: Vec<ki_protocol_types::DiffEdit>,

    /// Required for Undo/Redo properly on VS Code.
    /// This has to be precomputed beforehand, because we cannot obtain the inverted edit Positions
    /// without relying on the pre-edited buffer.
    inverted_unnormalized_edits: Vec<ki_protocol_types::DiffEdit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditHistoryKind {
    Coarse,
    Fine { insert_session: InsertSession },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsertSession(usize);

impl InsertSession {
    pub fn next() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        InsertSession(COUNTER.fetch_add(1, Ordering::Relaxed))
    }

    pub fn increment(&mut self) {
        self.0 += 1;
    }
}

impl EditHistory {
    fn inverse(self) -> EditHistory {
        EditHistory {
            edit_transaction: self.edit_transaction.inverse(),
            old_state: self.new_state,
            new_state: self.old_state,
            inverted_unnormalized_edits: self.unnormalized_edits,
            unnormalized_edits: self.inverted_unnormalized_edits,
            kind: self.kind,
        }
    }
}

type UndoRedoReturn = Option<(
    Dispatches,
    SelectionSet,
    Vec<ki_protocol_types::DiffEdit>,
    Vec<Edit>,
    EditHistoryKind,
)>;
