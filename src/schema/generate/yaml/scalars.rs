//! The whitespace scanner (`scannerc.go`): blanks, comments and line breaks up to the next token.

use super::parser::Parser;
use super::scanner::Res;
use super::token::TokenType;

const BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

impl Parser {
    /// `yaml_parser_scan_to_next_token`: whitespace, comments and line breaks up to the next token.
    pub(super) fn scan_to_next_token(&mut self) -> Res<()> {
        let scan_mark = self.mark;

        loop {
            if self.mark.column == 0 && self.buf[self.pos..].starts_with(&BOM) {
                self.skip();
            }

            while self.c(0) == b' '
                || ((self.flow_level > 0 || !self.simple_key_allowed) && self.c(0) == b'\t')
            {
                self.skip();
            }

            self.header_comment_after_entry();

            if self.c(0) == b'#' {
                self.scan_comments(scan_mark);
            }

            if !self.is_break(0) {
                return Ok(());
            }

            self.skip_line();

            if self.flow_level == 0 {
                self.simple_key_allowed = true;
            }
        }
    }

    /// A line comment right after `- ` that looks like a header of the following content becomes
    /// that content's head comment.
    pub(super) fn header_comment_after_entry(&mut self) {
        let count = self.tokens.len();

        if self.comments.is_empty() || count <= 1 {
            return;
        }

        let a = self.tokens[count - 2].typ;
        let b = self.tokens[count - 1].typ;
        let at_break = self.is_break(0);
        let mark = self.mark;
        let Some(comment) = self.comments.last_mut() else {
            return;
        };

        if a == TokenType::BlockSequenceStart
            && b == TokenType::BlockEntry
            && !comment.line.is_empty()
            && !at_break
        {
            comment.head = std::mem::take(&mut comment.line);

            if comment.start_mark.line + 1 == mark.line {
                comment.token_mark = mark;
            }
        }
    }
}
