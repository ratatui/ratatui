//! Internal module for reflowing text to fit into a certain width.
use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;
use core::mem;
use core::ops::{ControlFlow, Range};

use ratatui_core::buffer::CellWidth;
use ratatui_core::layout::Alignment;
use ratatui_core::text::{Line, StyledGrapheme};
use unicode_segmentation::UnicodeSegmentation;

/// A state machine to pack styled symbols into lines.
/// Cannot implement it as Iterator since it yields slices of the internal buffer (need streaming
/// iterators for that).
#[cfg(test)]
pub trait LineComposer<'a> {
    fn next_line<'lend>(&'lend mut self) -> Option<WrappedLine<'lend, 'a>>;
}

/// A line that has been wrapped to a certain width.
pub struct WrappedLine<'lend, 'text> {
    /// One line reflowed to the correct width
    pub graphemes: &'lend [StyledGrapheme<'text>],
    /// The width of the line
    pub width: u16,
    /// Whether the line was aligned left or right
    pub alignment: Alignment,
}

/// Reusable scratch buffers for wrapping styled grapheme streams on word boundaries.
#[derive(Debug, Default, Clone)]
pub(crate) struct WordWrapperBuf<'a> {
    max_line_width: u16,
    wrapped_lines: VecDeque<(Vec<StyledGrapheme<'a>>, u16)>,
    current_alignment: Alignment,
    current_line: Vec<StyledGrapheme<'a>>,
    /// Removes the leading whitespace from lines
    trim: bool,

    // These are cached allocations that hold no state across next_line invocations
    pending_word: Vec<StyledGrapheme<'a>>,
    pending_whitespace: VecDeque<(StyledGrapheme<'a>, u16)>,
    pending_line_pool: Vec<Vec<StyledGrapheme<'a>>>,
}

impl<'a> WordWrapperBuf<'a> {
    pub(crate) const fn new(max_line_width: u16, trim: bool) -> Self {
        Self {
            max_line_width,
            wrapped_lines: VecDeque::new(),
            current_alignment: Alignment::Left,
            current_line: vec![],
            trim,
            pending_word: Vec::new(),
            pending_whitespace: VecDeque::new(),
            pending_line_pool: Vec::new(),
        }
    }

    /// Split an input line (`line_symbols`) into wrapped lines and queue them for emission.
    pub(crate) fn process_input(
        &mut self,
        line_symbols: impl IntoIterator<Item = StyledGrapheme<'a>>,
        alignment: Alignment,
    ) {
        self.current_alignment = alignment;
        let mut pending_line = self.take_line_buf();
        let mut line_width = 0;
        let mut word_width = 0;
        let mut whitespace_width = 0;
        let mut non_whitespace_previous = false;

        self.pending_word.clear();
        self.pending_whitespace.clear();

        for grapheme in line_symbols {
            let is_whitespace = grapheme.is_whitespace();
            let symbol_width = grapheme.symbol.cell_width();

            // ignore symbols wider than line limit
            if symbol_width > self.max_line_width {
                continue;
            }

            let word_found = non_whitespace_previous && is_whitespace;
            let line_has_no_width = line_width == 0;
            // current word would overflow after removing whitespace
            let trimmed_overflow = line_has_no_width
                && self.trim
                && width_overflow(self.max_line_width, &[word_width, symbol_width]);
            // separated whitespace would overflow on its own
            let whitespace_overflow = line_has_no_width
                && self.trim
                && width_overflow(self.max_line_width, &[whitespace_width, symbol_width]);
            // current full word (including whitespace) would overflow
            let untrimmed_overflow = line_has_no_width
                && !self.trim
                && width_overflow(
                    self.max_line_width,
                    &[word_width, whitespace_width, symbol_width],
                );

            // append finished segment to current line
            if word_found || trimmed_overflow || whitespace_overflow || untrimmed_overflow {
                if !line_has_no_width || !self.trim {
                    pending_line.extend(self.pending_whitespace.drain(..).map(|(g, _)| g));
                    line_width += whitespace_width;
                }

                pending_line.append(&mut self.pending_word);
                line_width += word_width;

                self.pending_whitespace.clear();
                whitespace_width = 0;
                word_width = 0;
            }

            // pending line fills up limit
            let line_full = line_width >= self.max_line_width;
            // pending content and current symbol would overflow line limit
            let pending_content_overflow = symbol_width > 0
                && width_overflow(
                    self.max_line_width,
                    &[line_width, whitespace_width, word_width, symbol_width],
                );

            // add finished wrapped line to remaining lines
            if line_full || pending_content_overflow {
                let mut remaining_width = u16::saturating_sub(self.max_line_width, line_width);

                let finished = mem::replace(&mut pending_line, self.take_line_buf());
                self.wrapped_lines.push_back((finished, line_width));
                line_width = 0;

                // remove whitespace up to the end of line
                while let Some(&(_, width)) = self.pending_whitespace.front() {
                    if width > remaining_width {
                        break;
                    }

                    whitespace_width -= width;
                    remaining_width -= width;
                    self.pending_whitespace.pop_front();
                }

                // don't count first whitespace toward next word
                if is_whitespace && self.pending_whitespace.is_empty() {
                    continue;
                }

                // The pending word no longer fits next to the current symbol, so it has to end
                // the line here. Keeping it pending would append the symbol to it and emit both
                // on the next line, which can be wider than the line limit.
                if word_width > 0
                    && width_overflow(self.max_line_width, &[word_width, symbol_width])
                {
                    let next_word = self.take_line_buf();
                    let finished_word = mem::replace(&mut self.pending_word, next_word);
                    self.wrapped_lines.push_back((finished_word, word_width));
                    word_width = 0;
                }
            }

            // append symbol to a pending buffer
            if is_whitespace {
                whitespace_width += symbol_width;
                self.pending_whitespace.push_back((grapheme, symbol_width));
            } else {
                word_width += symbol_width;
                self.pending_word.push(grapheme);
            }

            non_whitespace_previous = !is_whitespace;
        }

        self.flush_remaining(pending_line, line_width, whitespace_width, word_width);
    }

    fn take_line_buf(&mut self) -> Vec<StyledGrapheme<'a>> {
        let mut buf = self.pending_line_pool.pop().unwrap_or_default();
        buf.clear();
        buf
    }

    fn flush_remaining(
        &mut self,
        mut pending_line: Vec<StyledGrapheme<'a>>,
        mut line_width: u16,
        whitespace_width: u16,
        word_width: u16,
    ) {
        if pending_line.is_empty()
            && self.pending_word.is_empty()
            && !self.pending_whitespace.is_empty()
            && self.trim
        {
            self.wrapped_lines.push_back((vec![], 0));
        }
        if !pending_line.is_empty() || !self.trim {
            pending_line.extend(self.pending_whitespace.drain(..).map(|(g, _)| g));
            line_width += whitespace_width;
        }
        pending_line.append(&mut self.pending_word);
        line_width += word_width;

        #[expect(clippy::else_if_without_else)]
        if !pending_line.is_empty() {
            self.wrapped_lines.push_back((pending_line, line_width));
        } else if pending_line.capacity() > 0 {
            self.pending_line_pool.push(pending_line);
        }
        if self.wrapped_lines.is_empty() {
            self.wrapped_lines.push_back((vec![], 0));
        }
    }

    pub(crate) fn pop_line<'lend>(&'lend mut self) -> Option<WrappedLine<'lend, 'a>> {
        let (line, line_width) = self.wrapped_lines.pop_front()?;
        self.replace_current_line(line);
        Some(WrappedLine {
            graphemes: &self.current_line,
            width: line_width,
            alignment: self.current_alignment,
        })
    }

    pub(crate) fn skip_queued(&mut self, max_skip: usize) -> usize {
        let to_skip = max_skip.min(self.wrapped_lines.len());
        for _ in 0..to_skip {
            if let Some((line, _)) = self.wrapped_lines.pop_front()
                && line.capacity() > 0
            {
                self.pending_line_pool.push(line);
            }
        }
        to_skip
    }

    pub(crate) fn drain_queued_count(&mut self) -> usize {
        let count = self.wrapped_lines.len();
        while let Some((line, _)) = self.wrapped_lines.pop_front() {
            if line.capacity() > 0 {
                self.pending_line_pool.push(line);
            }
        }
        count
    }

    fn replace_current_line(&mut self, line: Vec<StyledGrapheme<'a>>) {
        let cache = mem::replace(&mut self.current_line, line);
        if cache.capacity() > 0 {
            self.pending_line_pool.push(cache);
        }
    }
}

/// A state machine that wraps lines on word boundaries.
#[cfg(test)]
#[derive(Debug, Default, Clone)]
pub struct WordWrapper<'a, O, I>
where
    // Outer iterator providing the individual lines
    O: Iterator<Item = (I, Alignment)>,
    // Inner iterator providing the styled symbols of a line Each line consists of an alignment and
    // a series of symbols
    I: Iterator<Item = StyledGrapheme<'a>>,
{
    /// The given, unprocessed lines
    input_lines: O,
    buf: WordWrapperBuf<'a>,
}

fn width_overflow(max_width: u16, widths: &[u16]) -> bool {
    let mut remaining_width = max_width;
    for &width in widths {
        if width > remaining_width {
            return true;
        }
        remaining_width = remaining_width.saturating_sub(width);
    }
    false
}

#[cfg(test)]
impl<'a, O, I> WordWrapper<'a, O, I>
where
    O: Iterator<Item = (I, Alignment)>,
    I: Iterator<Item = StyledGrapheme<'a>>,
{
    /// Create a new `WordWrapper` with the given lines and maximum line width.
    pub const fn new(lines: O, max_line_width: u16, trim: bool) -> Self {
        Self {
            input_lines: lines,
            buf: WordWrapperBuf::new(max_line_width, trim),
        }
    }
}

#[cfg(test)]
impl<'a, O, I> LineComposer<'a> for WordWrapper<'a, O, I>
where
    O: Iterator<Item = (I, Alignment)>,
    I: Iterator<Item = StyledGrapheme<'a>>,
{
    fn next_line<'lend>(&'lend mut self) -> Option<WrappedLine<'lend, 'a>> {
        if self.buf.max_line_width == 0 {
            return None;
        }

        while self.buf.wrapped_lines.is_empty() {
            let (line_symbols, line_alignment) = self.input_lines.next()?;
            self.buf.process_input(line_symbols, line_alignment);
        }
        self.buf.pop_line()
    }
}

/// Wraps a printable-ASCII [`Line`] into contiguous byte ranges in `0..total_bytes`, invoking
/// `emit` for each wrapped line.
///
/// Precondition: every byte in every span of `line` is in `b' '..=b'~'` (cell width 1, no control
/// characters, and whitespace iff `byte == b' '`), and `max_line_width > 0`.
pub(crate) fn wrap_ascii_line(
    line: &Line<'_>,
    max_line_width: u16,
    trim: bool,
    mut emit: impl FnMut(Range<usize>) -> ControlFlow<()>,
) -> ControlFlow<()> {
    if let [span] = line.spans.as_slice() {
        return wrap_ascii_bytes(
            span.content.as_bytes(),
            usize::from(max_line_width),
            trim,
            emit,
        );
    }
    wrap_ascii_spans(line, usize::from(max_line_width), trim, &mut emit)
}

/// Fast jump-ahead word wrapper for a single printable-ASCII byte slice.
///
/// Jumps directly to `pos + max_width` and scans backwards to the last space instead of stepping
/// one byte at a time, falling back to `wrap_ascii_slice` only for untrimmed leading whitespace.
fn wrap_ascii_bytes(
    bytes: &[u8],
    max_width: usize,
    trim: bool,
    mut emit: impl FnMut(Range<usize>) -> ControlFlow<()>,
) -> ControlFlow<()> {
    if bytes.is_empty() {
        return emit(0..0);
    }

    let mut pos = 0;
    let mut emitted_any = false;
    while pos < bytes.len() {
        if bytes[pos] == b' ' {
            return wrap_ascii_slice(bytes, pos, max_width, trim, emitted_any, &mut emit);
        }

        let remaining = bytes.len() - pos;
        if remaining <= max_width {
            return emit(pos..bytes.len());
        }

        let end = pos + max_width;
        if bytes[end] == b' ' {
            let mut split = end;
            while split > pos && bytes[split - 1] == b' ' {
                split -= 1;
            }
            emitted_any = true;
            emit(pos..split)?;
            pos = end + 1;
        } else if let Some(rel_sp) = bytes[pos..end].iter().rposition(|&b| b == b' ') {
            let last_sp = pos + rel_sp;
            let mut split = last_sp;
            while split > pos && bytes[split - 1] == b' ' {
                split -= 1;
            }
            emitted_any = true;
            emit(pos..split)?;
            pos = last_sp + 1;
        } else {
            emitted_any = true;
            emit(pos..end)?;
            pos = end;
        }
    }

    ControlFlow::Continue(())
}

fn wrap_ascii_slice(
    bytes: &[u8],
    start_pos: usize,
    max_width: usize,
    trim: bool,
    emitted_any: bool,
    emit: &mut impl FnMut(Range<usize>) -> ControlFlow<()>,
) -> ControlFlow<()> {
    let mut state = AsciiWrapState::new(max_width, trim, start_pos, emitted_any);
    state.push_bytes(&bytes[start_pos..], emit)?;
    state.finish(emit)
}

fn wrap_ascii_spans(
    line: &Line<'_>,
    max_width: usize,
    trim: bool,
    emit: &mut impl FnMut(Range<usize>) -> ControlFlow<()>,
) -> ControlFlow<()> {
    let mut state = AsciiWrapState::new(max_width, trim, 0, false);
    for span in &line.spans {
        state.push_bytes(span.content.as_bytes(), emit)?;
    }
    state.finish(emit)
}

struct AsciiWrapState {
    max_width: usize,
    trim: bool,
    line_start: usize,
    line_width: usize,
    ws_start: usize,
    ws_width: usize,
    word_start: usize,
    word_width: usize,
    non_whitespace_previous: bool,
    emitted_any: bool,
    pos: usize,
}

impl AsciiWrapState {
    const fn new(max_width: usize, trim: bool, start_pos: usize, emitted_any: bool) -> Self {
        Self {
            max_width,
            trim,
            line_start: start_pos,
            line_width: 0,
            ws_start: start_pos,
            ws_width: 0,
            word_start: start_pos,
            word_width: 0,
            non_whitespace_previous: false,
            emitted_any,
            pos: start_pos,
        }
    }

    fn push_bytes(
        &mut self,
        bytes: &[u8],
        emit: &mut impl FnMut(Range<usize>) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        for &byte in bytes {
            let is_whitespace = byte == b' ';
            let line_has_no_width = self.line_width == 0;
            let word_found = self.non_whitespace_previous && is_whitespace;
            let trimmed_overflow =
                line_has_no_width && self.trim && self.word_width >= self.max_width;
            let whitespace_overflow =
                line_has_no_width && self.trim && self.ws_width >= self.max_width;
            let untrimmed_overflow = line_has_no_width
                && !self.trim
                && self.word_width + self.ws_width >= self.max_width;

            if word_found || trimmed_overflow || whitespace_overflow || untrimmed_overflow {
                if !line_has_no_width || !self.trim {
                    if self.line_width == 0 {
                        self.line_start = if self.ws_width > 0 {
                            self.ws_start
                        } else {
                            self.word_start
                        };
                    }
                    self.line_width += self.ws_width;
                } else {
                    self.line_start = self.word_start;
                }

                self.line_width += self.word_width;
                self.ws_width = 0;
                self.word_width = 0;
            }

            let line_full = self.line_width >= self.max_width;
            let pending_content_overflow =
                self.line_width + self.ws_width + self.word_width >= self.max_width;

            if line_full || pending_content_overflow {
                let remaining_width = self.max_width.saturating_sub(self.line_width);

                self.emitted_any = true;
                emit(self.line_start..self.line_start + self.line_width)?;
                self.line_width = 0;

                let drop_ws = self.ws_width.min(remaining_width);
                self.ws_start += drop_ws;
                self.ws_width -= drop_ws;

                if is_whitespace && self.ws_width == 0 {
                    self.pos += 1;
                    continue;
                }

                if self.word_width >= self.max_width {
                    self.emitted_any = true;
                    emit(self.word_start..self.word_start + self.word_width)?;
                    self.word_width = 0;
                }
            }

            if is_whitespace {
                if self.ws_width == 0 {
                    self.ws_start = self.pos;
                }
                self.ws_width += 1;
            } else {
                if self.word_width == 0 {
                    self.word_start = self.pos;
                }
                self.word_width += 1;
            }

            self.non_whitespace_previous = !is_whitespace;
            self.pos += 1;
        }
        ControlFlow::Continue(())
    }

    fn finish(
        &mut self,
        emit: &mut impl FnMut(Range<usize>) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        if self.line_width == 0 && self.word_width == 0 && self.ws_width > 0 && self.trim {
            self.emitted_any = true;
            emit(0..0)?;
        }
        if self.line_width > 0 || !self.trim {
            if self.line_width == 0 && self.ws_width > 0 {
                self.line_start = self.ws_start;
            }
            self.line_width += self.ws_width;
        }
        if self.word_width > 0 {
            if self.line_width == 0 {
                self.line_start = self.word_start;
            }
            self.line_width += self.word_width;
        }
        if self.line_width > 0 {
            self.emitted_any = true;
            emit(self.line_start..self.line_start + self.line_width)?;
        }
        if !self.emitted_any {
            emit(0..0)?;
        }
        ControlFlow::Continue(())
    }
}

/// Truncates one line of styled graphemes into `out`, returning the resulting display width.
pub(crate) fn truncate_line<'a>(
    line_symbols: impl IntoIterator<Item = StyledGrapheme<'a>>,
    alignment: Alignment,
    max_line_width: u16,
    mut horizontal_offset: usize,
    out: &mut Vec<StyledGrapheme<'a>>,
) -> u16 {
    out.clear();
    let mut current_line_width = 0;

    for StyledGrapheme { symbol, style } in line_symbols {
        let symbol_width = symbol.cell_width();
        // Ignore characters wider than the total max width.
        if symbol_width > max_line_width {
            continue;
        }

        if width_overflow(max_line_width, &[current_line_width, symbol_width]) {
            // Truncate line
            break;
        }

        if horizontal_offset == 0 || alignment != Alignment::Left {
            current_line_width += symbol_width;
            out.push(StyledGrapheme { symbol, style });
        } else {
            let w = usize::from(symbol_width);
            if w > horizontal_offset {
                let trimmed = trim_offset(symbol, horizontal_offset);
                horizontal_offset = 0;
                current_line_width += trimmed.cell_width();
                out.push(StyledGrapheme {
                    symbol: trimmed,
                    style,
                });
            } else {
                horizontal_offset -= w;
            }
        }
    }

    current_line_width
}

/// A state machine that truncates overhanging lines.
#[cfg(test)]
#[derive(Debug, Default, Clone)]
pub struct LineTruncator<'a, O, I>
where
    // Outer iterator providing the individual lines
    O: Iterator<Item = (I, Alignment)>,
    // Inner iterator providing the styled symbols of a line Each line consists of an alignment and
    // a series of symbols
    I: Iterator<Item = StyledGrapheme<'a>>,
{
    /// The given, unprocessed lines
    input_lines: O,
    max_line_width: u16,
    current_line: Vec<StyledGrapheme<'a>>,
    /// Record the offset to skip render
    horizontal_offset: usize,
}

#[cfg(test)]
impl<'a, O, I> LineTruncator<'a, O, I>
where
    O: Iterator<Item = (I, Alignment)>,
    I: Iterator<Item = StyledGrapheme<'a>>,
{
    /// Create a new `LineTruncator` with the given lines and maximum line width.
    pub const fn new(lines: O, max_line_width: u16) -> Self {
        Self {
            input_lines: lines,
            max_line_width,
            horizontal_offset: 0,
            current_line: vec![],
        }
    }

    /// Set the horizontal offset to skip render.
    pub const fn set_horizontal_offset(&mut self, horizontal_offset: usize) {
        self.horizontal_offset = horizontal_offset;
    }
}

#[cfg(test)]
impl<'a, O, I> LineComposer<'a> for LineTruncator<'a, O, I>
where
    O: Iterator<Item = (I, Alignment)>,
    I: Iterator<Item = StyledGrapheme<'a>>,
{
    fn next_line<'lend>(&'lend mut self) -> Option<WrappedLine<'lend, 'a>> {
        if self.max_line_width == 0 {
            return None;
        }

        let (current_line, alignment) = self.input_lines.next()?;
        let current_line_width = truncate_line(
            current_line,
            alignment,
            self.max_line_width,
            self.horizontal_offset,
            &mut self.current_line,
        );

        Some(WrappedLine {
            graphemes: &self.current_line,
            width: current_line_width,
            alignment,
        })
    }
}

/// This function will return a str slice which start at specified offset.
/// As src is a unicode str, start offset has to be calculated with each character.
pub(crate) fn trim_offset(src: &str, mut offset: usize) -> &str {
    let mut start = 0;
    for c in UnicodeSegmentation::graphemes(src, true) {
        let w = usize::from(c.cell_width());
        if w <= offset {
            offset -= w;
            start += c.len();
        } else {
            break;
        }
    }
    #[expect(clippy::string_slice)] // Is safe as it comes from UnicodeSegmentation
    &src[start..]
}

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;
    use alloc::string::String;

    use ratatui_core::style::Style;
    use ratatui_core::text::{Line, Text};

    use super::*;

    #[derive(Clone, Copy)]
    enum Composer {
        WordWrapper { trim: bool },
        LineTruncator,
    }

    fn run_composer<'a>(
        which: Composer,
        text: impl Into<Text<'a>>,
        text_area_width: u16,
    ) -> (Vec<String>, Vec<u16>, Vec<Alignment>) {
        let text = text.into();
        let styled_lines = text.iter().map(|line| {
            (
                line.iter()
                    .flat_map(|span| span.styled_graphemes(Style::default())),
                line.alignment.unwrap_or(Alignment::Left),
            )
        });

        let mut composer: Box<dyn LineComposer> = match which {
            Composer::WordWrapper { trim } => {
                Box::new(WordWrapper::new(styled_lines, text_area_width, trim))
            }
            Composer::LineTruncator => Box::new(LineTruncator::new(styled_lines, text_area_width)),
        };
        let mut lines = vec![];
        let mut widths = vec![];
        let mut alignments = vec![];
        while let Some(WrappedLine {
            graphemes,
            width,
            alignment,
        }) = composer.next_line()
        {
            let line = graphemes
                .iter()
                .map(|StyledGrapheme { symbol, .. }| *symbol)
                .collect::<String>();
            assert!(width <= text_area_width);
            lines.push(line);
            widths.push(width);
            alignments.push(alignment);
        }
        (lines, widths, alignments)
    }

    #[test]
    fn line_composer_one_line() {
        let width = 40;
        for i in 1..width {
            let text = "a".repeat(i);
            let (word_wrapper, _, _) =
                run_composer(Composer::WordWrapper { trim: true }, &*text, width as u16);
            let (line_truncator, _, _) =
                run_composer(Composer::LineTruncator, &*text, width as u16);
            let expected = vec![text];
            assert_eq!(word_wrapper, expected);
            assert_eq!(line_truncator, expected);
        }
    }

    #[test]
    fn line_composer_short_lines() {
        let width = 20;
        let text =
            "abcdefg\nhijklmno\npabcdefg\nhijklmn\nopabcdefghijk\nlmnopabcd\n\n\nefghijklmno";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, text, width);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width);

        let wrapped: Vec<&str> = text.split('\n').collect();
        assert_eq!(word_wrapper, wrapped);
        assert_eq!(line_truncator, wrapped);
    }

    #[test]
    fn line_composer_long_word() {
        let width = 20;
        let text = "abcdefghijklmnopabcdefghijklmnopabcdefghijklmnopabcdefghijklmno";
        let (word_wrapper, _, _) =
            run_composer(Composer::WordWrapper { trim: true }, text, width as u16);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width as u16);

        let wrapped = vec![
            text.get(..width).unwrap(),
            text.get(width..width * 2).unwrap(),
            text.get(width * 2..width * 3).unwrap(),
            text.get(width * 3..).unwrap(),
        ];
        assert_eq!(
            word_wrapper, wrapped,
            "WordWrapper should detect the line cannot be broken on word boundary and \
             break it at line width limit."
        );
        assert_eq!(line_truncator, [text.get(..width).unwrap()]);
    }

    #[test]
    fn line_composer_long_sentence() {
        let width = 20;
        let text =
            "abcd efghij klmnopabcd efgh ijklmnopabcdefg hijkl mnopab c d e f g h i j k l m n o";
        let text_multi_space = "abcd efghij    klmnopabcd efgh     ijklmnopabcdefg hijkl mnopab c d e f g h i j k l \
             m n o";
        let (word_wrapper_single_space, _, _) =
            run_composer(Composer::WordWrapper { trim: true }, text, width as u16);
        let (word_wrapper_multi_space, _, _) = run_composer(
            Composer::WordWrapper { trim: true },
            text_multi_space,
            width as u16,
        );
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width as u16);

        let word_wrapped = vec![
            "abcd efghij",
            "klmnopabcd efgh",
            "ijklmnopabcdefg",
            "hijkl mnopab c d e f",
            "g h i j k l m n o",
        ];
        assert_eq!(word_wrapper_single_space, word_wrapped);
        assert_eq!(word_wrapper_multi_space, word_wrapped);

        assert_eq!(line_truncator, [text.get(..width).unwrap()]);
    }

    #[test]
    fn line_composer_zero_width() {
        let width = 0;
        let text = "abcd efghij klmnopabcd efgh ijklmnopabcdefg hijkl mnopab ";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, text, width);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width);

        let expected: Vec<&str> = Vec::new();
        assert_eq!(word_wrapper, expected);
        assert_eq!(line_truncator, expected);
    }

    #[test]
    fn line_composer_max_line_width_of_1() {
        let width = 1;
        let text = "abcd efghij klmnopabcd efgh ijklmnopabcdefg hijkl mnopab ";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, text, width);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width);

        let expected: Vec<&str> = UnicodeSegmentation::graphemes(text, true)
            .filter(|g| g.chars().any(|c| !c.is_whitespace()))
            .collect();
        assert_eq!(word_wrapper, expected);
        assert_eq!(line_truncator, ["a"]);
    }

    #[test]
    fn line_composer_max_line_width_of_1_double_width_characters() {
        let width = 1;
        let text = "コンピュータ上で文字を扱う場合、典型的には文字\naaa\naによる通信を行う場合にその\
                    両端点では、";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, text, width);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width);
        assert_eq!(word_wrapper, ["", "a", "a", "a", "a"]);
        assert_eq!(line_truncator, ["", "a", "a"]);
    }

    /// Tests `WordWrapper` with words some of which exceed line length and some not.
    #[test]
    fn line_composer_word_wrapper_mixed_length() {
        let width = 20;
        let text = "abcd efghij klmnopabcdefghijklmnopabcdefghijkl mnopab cdefghi j klmno";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, text, width);
        assert_eq!(
            word_wrapper,
            vec![
                "abcd efghij",
                "klmnopabcdefghijklmn",
                "opabcdefghijkl",
                "mnopab cdefghi j",
                "klmno",
            ]
        );
    }

    #[test]
    fn line_composer_double_width_chars() {
        let width = 20;
        let text = "コンピュータ上で文字を扱う場合、典型的には文字による通信を行う場合にその両端点\
                    では、";
        let (word_wrapper, word_wrapper_width, _) =
            run_composer(Composer::WordWrapper { trim: true }, text, width);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width);
        assert_eq!(line_truncator, ["コンピュータ上で文字"]);
        let wrapped = [
            "コンピュータ上で文字",
            "を扱う場合、典型的に",
            "は文字による通信を行",
            "う場合にその両端点で",
            "は、",
        ];
        assert_eq!(word_wrapper, wrapped);
        assert_eq!(word_wrapper_width, [width, width, width, width, 4]);
    }

    #[test]
    fn line_composer_mixed_width_word() {
        for trim in [false, true] {
            let (word_wrapper, word_wrapper_width, _) =
                run_composer(Composer::WordWrapper { trim }, "a🌞b", 2);
            assert_eq!(word_wrapper, ["a", "🌞", "b"]);
            assert_eq!(word_wrapper_width, [1, 2, 1]);
        }
    }

    #[test]
    fn line_composer_leading_combining_mark() {
        let text = "\u{0301} 🌞日日日🌞🌞a";
        let (untrimmed, untrimmed_widths, _) =
            run_composer(Composer::WordWrapper { trim: false }, text, 8);
        assert_eq!(untrimmed, ["\u{0301} 🌞日日", "日🌞🌞a"]);
        assert_eq!(untrimmed_widths, [7, 7]);

        let (trimmed, trimmed_widths, _) =
            run_composer(Composer::WordWrapper { trim: true }, text, 8);
        assert_eq!(trimmed, ["\u{0301}", "🌞日日日", "🌞🌞a"]);
        assert_eq!(trimmed_widths, [0, 8, 5]);
    }

    #[test]
    fn line_composer_max_width_untrimmed_does_not_overflow() {
        let width = u16::MAX;
        let mut text = "a".repeat(usize::from(width) - 1);
        text.push_str(" b");

        let (_, widths, _) = run_composer(Composer::WordWrapper { trim: false }, text, width);
        assert_eq!(widths, [width - 1, 1]);
    }

    #[test]
    fn line_composer_max_width_trimmed_does_not_overflow() {
        let width = u16::MAX;
        let mut text = "a".repeat(usize::from(width) - 1);
        text.push_str(" b");

        let (_, widths, _) = run_composer(Composer::WordWrapper { trim: true }, text, width);
        assert_eq!(widths, [width - 1, 1]);
    }

    #[test]
    fn line_truncator_max_width_does_not_overflow() {
        let width = u16::MAX;
        let text = "a".repeat(usize::from(width) + 1);

        let (_, widths, _) = run_composer(Composer::LineTruncator, text, width);
        assert_eq!(widths, [width]);
    }

    #[test]
    fn line_composer_leading_whitespace_removal() {
        let width = 20;
        let text = "AAAAAAAAAAAAAAAAAAAA    AAA";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, text, width);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width);
        assert_eq!(word_wrapper, ["AAAAAAAAAAAAAAAAAAAA", "AAA"]);
        assert_eq!(line_truncator, ["AAAAAAAAAAAAAAAAAAAA"]);
    }

    /// Tests truncation of leading whitespace.
    #[test]
    fn line_composer_lots_of_spaces() {
        let width = 20;
        let text = "                                                                     ";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, text, width);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width);
        assert_eq!(word_wrapper, [""]);
        assert_eq!(line_truncator, ["                    "]);
    }

    /// Tests an input starting with a letter, followed by spaces - some of the behaviour is
    /// incidental.
    #[test]
    fn line_composer_char_plus_lots_of_spaces() {
        let width = 20;
        let text = "a                                                                     ";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, text, width);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, text, width);
        // What's happening below is: the first line gets consumed, trailing spaces discarded,
        // after 20 of which a word break occurs (probably shouldn't). The second line break
        // discards all whitespace. The result should probably be vec!["a"] but it doesn't matter
        // that much.
        assert_eq!(word_wrapper, ["a", ""]);
        assert_eq!(line_truncator, ["a                   "]);
    }

    #[test]
    fn line_composer_word_wrapper_double_width_chars_mixed_with_spaces() {
        let width = 20;
        // Japanese seems not to use spaces but we should break on spaces anyway... We're using it
        // to test double-width chars.
        // You are more than welcome to add word boundary detection based of alterations of
        // hiragana and katakana...
        // This happens to also be a test case for mixed width because regular spaces are single
        // width.
        let text = "コンピュ ータ上で文字を扱う場合、 典型的には文 字による 通信を行 う場合にその両端点では、";
        let (word_wrapper, word_wrapper_width, _) =
            run_composer(Composer::WordWrapper { trim: true }, text, width);
        assert_eq!(
            word_wrapper,
            vec![
                "コンピュ",
                "ータ上で文字を扱う場",
                "合、 典型的には文",
                "字による 通信を行",
                "う場合にその両端点で",
                "は、",
            ]
        );
        // Odd-sized lines have a space in them.
        assert_eq!(word_wrapper_width, [8, 20, 17, 17, 20, 4]);
    }

    /// Ensure words separated by nbsp are wrapped as if they were a single one.
    #[test]
    fn line_composer_word_wrapper_nbsp() {
        let width = 20;
        let text = "AAAAAAAAAAAAAAA AAAA\u{00a0}AAA";
        let (word_wrapper, word_wrapper_widths, _) =
            run_composer(Composer::WordWrapper { trim: true }, text, width);
        assert_eq!(word_wrapper, ["AAAAAAAAAAAAAAA", "AAAA\u{00a0}AAA"]);
        assert_eq!(word_wrapper_widths, [15, 8]);

        // Ensure that if the character was a regular space, it would be wrapped differently.
        let text_space = text.replace('\u{00a0}', " ");
        let (word_wrapper_space, word_wrapper_widths, _) =
            run_composer(Composer::WordWrapper { trim: true }, text_space, width);
        assert_eq!(word_wrapper_space, ["AAAAAAAAAAAAAAA AAAA", "AAA"]);
        assert_eq!(word_wrapper_widths, [20, 3]);
    }

    #[test]
    fn line_composer_word_wrapper_preserve_indentation() {
        let width = 20;
        let text = "AAAAAAAAAAAAAAAAAAAA    AAA";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: false }, text, width);
        assert_eq!(word_wrapper, ["AAAAAAAAAAAAAAAAAAAA", "   AAA"]);
    }

    #[test]
    fn line_composer_word_wrapper_preserve_indentation_with_wrap() {
        let width = 10;
        let text = "AAA AAA AAAAA AA AAAAAA\n B\n  C\n   D";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: false }, text, width);
        assert_eq!(
            word_wrapper,
            vec!["AAA AAA", "AAAAA AA", "AAAAAA", " B", "  C", "   D"]
        );
    }

    #[test]
    fn line_composer_word_wrapper_preserve_indentation_lots_of_whitespace() {
        let width = 10;
        let text = "               4 Indent\n                 must wrap!";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: false }, text, width);
        assert_eq!(
            word_wrapper,
            vec![
                "          ",
                "    4",
                "Indent",
                "          ",
                "      must",
                "wrap!"
            ]
        );
    }

    #[test]
    fn line_composer_zero_width_at_end() {
        let width = 3;
        let line = "foo\u{200B}";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, line, width);
        let (line_truncator, _, _) = run_composer(Composer::LineTruncator, line, width);
        assert_eq!(word_wrapper, ["foo"]);
        assert_eq!(line_truncator, ["foo\u{200B}"]);
    }

    #[test]
    fn line_composer_preserves_line_alignment() {
        let width = 20;
        let lines = vec![
            Line::from("Something that is left aligned.").alignment(Alignment::Left),
            Line::from("This is right aligned and half short.").alignment(Alignment::Right),
            Line::from("This should sit in the center.").alignment(Alignment::Center),
        ];
        let (_, _, wrapped_alignments) =
            run_composer(Composer::WordWrapper { trim: true }, lines.clone(), width);
        let (_, _, truncated_alignments) = run_composer(Composer::LineTruncator, lines, width);
        assert_eq!(
            wrapped_alignments,
            vec![
                Alignment::Left,
                Alignment::Left,
                Alignment::Right,
                Alignment::Right,
                Alignment::Right,
                Alignment::Center,
                Alignment::Center
            ]
        );
        assert_eq!(
            truncated_alignments,
            vec![Alignment::Left, Alignment::Right, Alignment::Center]
        );
    }

    #[test]
    fn line_composer_zero_width_white_space() {
        let width = 3;
        let line = "foo\u{200b}bar";
        let (word_wrapper, _, _) = run_composer(Composer::WordWrapper { trim: true }, line, width);
        assert_eq!(word_wrapper, ["foo", "bar"]);
    }

    /// Regression: after a line was flushed, the pending word could be joined with the next
    /// wide symbol and emitted on a line wider than the limit.
    #[test]
    fn line_composer_wide_word_after_flush_does_not_overflow() {
        let (word_wrapper, widths, _) =
            run_composer(Composer::WordWrapper { trim: true }, "  a界界", 3);
        assert_eq!(word_wrapper, ["a", "界", "界"]);
        assert_eq!(widths, [1, 2, 2]);
    }

    fn collect_ascii_wrap(line: &Line<'_>, width: u16, trim: bool) -> (Vec<String>, Vec<u16>) {
        let full: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
        let mut out = Vec::new();
        let mut widths = Vec::new();
        let _ = wrap_ascii_line(line, width, trim, |range| {
            let slice = full.get(range.clone()).expect("valid ASCII range");
            out.push(String::from(slice));
            widths.push(slice.len() as u16);
            ControlFlow::Continue(())
        });
        (out, widths)
    }

    fn next_rand(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    #[test]
    fn wrap_ascii_line_matches_word_wrapper_on_adversarial_inputs() {
        use ratatui_core::text::Span;

        let adversarial = [
            "",
            " ",
            "   ",
            "    ",
            "     ",
            "a",
            "a ",
            " a",
            " a ",
            "abcd ",
            "abcd  ",
            "abcd   ",
            "abcd    efgh",
            "     abcdef",
            "               4 Indent",
            "                 must wrap!",
            "a                                                                     ",
            "                                                                     ",
            "a                    ",
            "a                     ",
            "a   b   c   d   e",
            "superultramegagigalongword",
            "  superultramegagigalongword   tail  ",
        ];

        for text in adversarial {
            for width in [1u16, 2, 3, 4, 5, 10, 20, 80, u16::MAX] {
                for trim in [false, true] {
                    let single = Line::from(text);
                    let (expected_lines, expected_widths, _) =
                        run_composer(Composer::WordWrapper { trim }, single.clone(), width);
                    let (actual_lines, actual_widths) = collect_ascii_wrap(&single, width, trim);
                    assert_eq!(
                        actual_lines, expected_lines,
                        "single-span mismatch for {text:?} width={width} trim={trim}"
                    );
                    assert_eq!(
                        actual_widths, expected_widths,
                        "single-span width mismatch for {text:?} width={width} trim={trim}"
                    );

                    let mut spans = vec![Span::raw("")];
                    let bytes = text.as_bytes();
                    let mut i = 0;
                    let mut step = 1;
                    while i < bytes.len() {
                        let end = (i + step).min(bytes.len());
                        spans.push(Span::raw(text.get(i..end).unwrap()));
                        spans.push(Span::raw(""));
                        i = end;
                        step = (step % 3) + 1;
                    }
                    let multi = Line::from(spans);
                    let (multi_lines, multi_widths) = collect_ascii_wrap(&multi, width, trim);
                    assert_eq!(
                        multi_lines, expected_lines,
                        "multi-span mismatch for {text:?} width={width} trim={trim}"
                    );
                    assert_eq!(
                        multi_widths, expected_widths,
                        "multi-span width mismatch for {text:?} width={width} trim={trim}"
                    );
                }
            }
        }

        let line = Line::from("one two three four five six seven eight nine ten");
        let mut seen = 0usize;
        let flow = wrap_ascii_line(&line, 8, true, |_| {
            seen += 1;
            if seen == 2 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        assert!(flow.is_break());
        assert_eq!(seen, 2);
    }

    #[test]
    fn wrap_ascii_line_matches_word_wrapper_on_randomized_inputs() {
        use ratatui_core::text::Span;

        let mut rng = 0x1234_5678_9abc_def0u64;
        let widths = [1u16, 2, 3, 4, 5, 7, 10, 16, 25];
        for case in 0..800 {
            let len = (next_rand(&mut rng) % 90) as usize;
            let mut s = String::with_capacity(len);
            let space_pct = (next_rand(&mut rng) % 85) + 5;
            for _ in 0..len {
                if (next_rand(&mut rng) % 100) < space_pct {
                    s.push(' ');
                } else {
                    let ch = b'a' + (next_rand(&mut rng) % 26) as u8;
                    s.push(char::from(ch));
                }
            }
            let width = widths[(next_rand(&mut rng) as usize) % widths.len()];
            let trim = (case & 1) == 1;

            let single = Line::from(s.as_str());
            let (expected_lines, expected_widths, _) =
                run_composer(Composer::WordWrapper { trim }, single.clone(), width);
            let (actual_lines, actual_widths) = collect_ascii_wrap(&single, width, trim);
            assert_eq!(
                actual_lines, expected_lines,
                "fuzz single-span case={case} s={s:?} width={width} trim={trim}"
            );
            assert_eq!(actual_widths, expected_widths);

            let mut spans = Vec::new();
            let mut pos = 0;
            while pos < s.len() {
                let chunk = ((next_rand(&mut rng) % 9) as usize).min(s.len() - pos);
                spans.push(Span::raw(s.get(pos..pos + chunk).unwrap()));
                pos += chunk;
            }
            let multi = Line::from(spans);
            let (multi_lines, multi_widths) = collect_ascii_wrap(&multi, width, trim);
            assert_eq!(
                multi_lines, expected_lines,
                "fuzz multi-span case={case} s={s:?} width={width} trim={trim}"
            );
            assert_eq!(multi_widths, expected_widths);
        }
    }

    #[test]
    fn line_truncator_horizontal_offset_omits_skipped_placeholder_graphemes() {
        let text = Text::from(vec![
            Line::from("abcdefghij").alignment(Alignment::Left),
            Line::from("界界abc").alignment(Alignment::Left),
            Line::from("abcdefghij").alignment(Alignment::Center),
            Line::from("abcdefghij").alignment(Alignment::Right),
        ]);
        let styled_lines = text.iter().map(|line| {
            (
                line.iter()
                    .flat_map(|span| span.styled_graphemes(Style::default())),
                line.alignment.unwrap_or(Alignment::Left),
            )
        });
        let mut truncator = LineTruncator::new(styled_lines, 6);
        truncator.set_horizontal_offset(3);

        let mut outputs = Vec::new();
        while let Some(WrappedLine {
            graphemes,
            width,
            alignment,
        }) = truncator.next_line()
        {
            assert!(
                graphemes.iter().all(|g| !g.symbol.is_empty()),
                "skipped graphemes must not leave empty placeholder entries"
            );
            let rendered: String = graphemes.iter().map(|g| g.symbol).collect();
            outputs.push((rendered, width, alignment));
        }

        assert_eq!(
            outputs,
            vec![
                (String::from("defghi"), 6, Alignment::Left),
                (String::from("界abc"), 5, Alignment::Left),
                (String::from("abcdef"), 6, Alignment::Center),
                (String::from("abcdef"), 6, Alignment::Right),
            ]
        );
    }
}
