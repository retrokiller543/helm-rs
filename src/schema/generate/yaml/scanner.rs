//! The token scanner (`scannerc.go`): the queue, simple keys, indentation, and the `fetch_*`
//! functions that turn input into tokens.

use super::parser::Parser;
use super::token::TokenType;
use super::{Mark, YamlError};

pub(super) const MAX_INDENTS: usize = 10_000;
pub(super) const MAX_FLOW_LEVEL: usize = 10_000;

pub(super) type Res<T> = Result<T, YamlError>;

impl Parser {
    /// The byte `offset` bytes ahead of the cursor, 0 past the end.
    pub(super) fn c(&self, offset: usize) -> u8 {
        self.buf.get(self.pos + offset).copied().unwrap_or(0)
    }

    pub(super) fn is_blank(&self, offset: usize) -> bool {
        matches!(self.c(offset), b' ' | b'\t')
    }

    pub(super) fn is_break(&self, offset: usize) -> bool {
        match self.c(offset) {
            b'\r' | b'\n' => true,
            0xC2 => self.c(offset + 1) == 0x85,
            0xE2 => self.c(offset + 1) == 0x80 && matches!(self.c(offset + 2), 0xA8 | 0xA9),
            _ => false,
        }
    }

    pub(super) fn is_z(&self, offset: usize) -> bool {
        self.c(offset) == 0
    }

    pub(super) fn is_breakz(&self, offset: usize) -> bool {
        self.is_break(offset) || self.is_z(offset)
    }

    pub(super) fn is_blankz(&self, offset: usize) -> bool {
        self.is_blank(offset) || self.is_breakz(offset)
    }

    /// Whether the cursor is on `---` (or `...`) followed by a blank or the end.
    pub(super) fn document_indicator(&self, byte: u8) -> bool {
        self.c(0) == byte && self.c(1) == byte && self.c(2) == byte && self.is_blankz(3)
    }

    pub(super) fn is_alpha(&self, offset: usize) -> bool {
        let b = self.c(offset);

        b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
    }

    /// The width in bytes of the character starting with `b`.
    pub(super) fn width(b: u8) -> usize {
        match b {
            b if b & 0x80 == 0 => 1,
            b if b & 0xE0 == 0xC0 => 2,
            b if b & 0xF0 == 0xE0 => 3,
            b if b & 0xF8 == 0xF0 => 4,
            _ => 1,
        }
    }

    pub(super) fn skip(&mut self) {
        if !self.is_blank(0) {
            self.newlines = 0;
        }

        self.mark.index += 1;
        self.mark.column += 1;
        self.pos += Self::width(self.c(0));
    }

    pub(super) fn skip_line(&mut self) {
        if self.c(0) == b'\r' && self.c(1) == b'\n' {
            self.mark.index += 2;
            self.mark.column = 0;
            self.mark.line += 1;
            self.pos += 2;
            self.newlines += 1;
        } else if self.is_break(0) {
            self.mark.index += 1;
            self.mark.column = 0;
            self.mark.line += 1;
            self.pos += Self::width(self.c(0));
            self.newlines += 1;
        }
    }

    pub(super) fn read(&mut self, s: &mut Vec<u8>) {
        if !self.is_blank(0) {
            self.newlines = 0;
        }

        let w = Self::width(self.c(0));

        for i in 0..w {
            s.push(self.c(i));
        }

        self.pos += w;
        self.mark.index += 1;
        self.mark.column += 1;
    }

    pub(super) fn read_line(&mut self, s: &mut Vec<u8>) {
        match (self.c(0), self.c(1), self.c(2)) {
            (b'\r', b'\n', _) => {
                s.push(b'\n');
                self.pos += 2;
                self.mark.index += 1;
            }
            (b'\r' | b'\n', _, _) => {
                s.push(b'\n');
                self.pos += 1;
            }
            (0xC2, 0x85, _) => {
                s.push(b'\n');
                self.pos += 2;
            }
            (0xE2, 0x80, 0xA8 | 0xA9) => {
                s.extend_from_slice(&[0xE2, 0x80, self.c(2)]);
                self.pos += 3;
            }
            _ => return,
        }

        self.mark.index += 1;
        self.mark.column = 0;
        self.mark.line += 1;
        self.newlines += 1;
    }

    pub(super) fn scanner_error(&self, context_mark: Mark, problem: &str) -> YamlError {
        YamlError::scanner(context_mark, self.mark, problem)
    }

    /// Ensures the queue holds a token the parser may take (`yaml_parser_fetch_more_tokens`).
    pub(super) fn fetch_more_tokens(&mut self) -> Res<()> {
        loop {
            let queued = self.tokens.len().saturating_sub(self.tokens_head);

            if queued > 2 {
                match self.simple_keys_by_tok.get(&self.tokens_parsed).copied() {
                    None => break,
                    Some(index) => {
                        if !self.simple_key_is_valid(index)? {
                            break;
                        }
                    }
                }
            }

            self.fetch_next_token()?;
        }

        self.token_available = true;

        Ok(())
    }

    pub(super) fn fetch_next_token(&mut self) -> Res<()> {
        if !self.stream_start_produced {
            self.fetch_stream_start();

            return Ok(());
        }

        let scan_mark = self.mark;

        self.scan_to_next_token()?;
        self.unroll_indent(self.mark.column.cast_signed(), scan_mark);

        if self.is_z(0) {
            return self.fetch_stream_end();
        }

        if self.mark.column == 0 && self.c(0) == b'%' {
            return self.fetch_directive();
        }

        if self.mark.column == 0 && self.document_indicator(b'-') {
            return self.fetch_document_indicator(TokenType::DocumentStart);
        }

        if self.mark.column == 0 && self.document_indicator(b'.') {
            return self.fetch_document_indicator(TokenType::DocumentEnd);
        }

        let first = self.c(0);
        let mut comment_mark = self.mark;

        if let Some(last) = self.tokens.last()
            && (self.flow_level == 0 && first == b':' || self.flow_level > 0 && first == b',')
        {
            comment_mark = last.start_mark;
        }

        self.fetch_dispatch()?;

        if self
            .tokens
            .last()
            .is_some_and(|t| t.typ == TokenType::BlockEntry)
        {
            return Ok(());
        }

        self.scan_line_comment(comment_mark);

        Ok(())
    }

    pub(super) fn fetch_dispatch(&mut self) -> Res<()> {
        let c = self.c(0);
        let flow = self.flow_level > 0;

        match c {
            b'[' => self.fetch_flow_collection_start(TokenType::FlowSequenceStart),
            b'{' => self.fetch_flow_collection_start(TokenType::FlowMappingStart),
            b']' => self.fetch_flow_collection_end(TokenType::FlowSequenceEnd),
            b'}' => self.fetch_flow_collection_end(TokenType::FlowMappingEnd),
            b',' => self.fetch_flow_entry(),
            b'-' if self.is_blankz(1) => self.fetch_block_entry(),
            b'?' if flow || self.is_blankz(1) => self.fetch_key(),
            b':' if flow || self.is_blankz(1) => self.fetch_value(),
            b'*' => self.fetch_anchor(TokenType::Alias),
            b'&' => self.fetch_anchor(TokenType::Anchor),
            b'!' => self.fetch_tag(),
            b'|' if !flow => self.fetch_block_scalar(true),
            b'>' if !flow => self.fetch_block_scalar(false),
            b'\'' => self.fetch_flow_scalar(true),
            b'"' => self.fetch_flow_scalar(false),
            _ => {
                let indicator = self.is_blankz(0)
                    || matches!(
                        c,
                        b'-' | b'?'
                            | b':'
                            | b','
                            | b'['
                            | b']'
                            | b'{'
                            | b'}'
                            | b'#'
                            | b'&'
                            | b'*'
                            | b'!'
                            | b'|'
                            | b'>'
                            | b'\''
                            | b'"'
                            | b'%'
                            | b'@'
                            | b'`'
                    );

                if !indicator
                    || (c == b'-' && !self.is_blank(1))
                    || (!flow && matches!(c, b'?' | b':') && !self.is_blankz(1))
                {
                    return self.fetch_plain_scalar();
                }

                Err(self.scanner_error(self.mark, "found character that cannot start any token"))
            }
        }
    }
}
