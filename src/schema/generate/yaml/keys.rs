//! Simple keys, flow levels and indentation of the token scanner (`scannerc.go`).

use super::Mark;
use super::parser::Parser;
use super::scanner::{MAX_FLOW_LEVEL, MAX_INDENTS, Res};
use super::token::{SimpleKey, Token, TokenType};

impl Parser {
    pub(super) fn simple_key_is_valid(&mut self, index: usize) -> Res<bool> {
        let key = self.simple_keys[index];

        if !key.possible {
            return Ok(false);
        }

        if key.mark.line < self.mark.line || key.mark.index + 1024 < self.mark.index {
            if key.required {
                return Err(self.scanner_error(key.mark, "could not find expected ':'"));
            }

            self.simple_keys[index].possible = false;

            return Ok(false);
        }

        Ok(true)
    }

    pub(super) fn save_simple_key(&mut self) -> Res<()> {
        let required = self.flow_level == 0 && self.indent == self.mark.column.cast_signed();

        if self.simple_key_allowed {
            let key = SimpleKey {
                possible: true,
                required,
                token_number: self.tokens_parsed + (self.tokens.len() - self.tokens_head),
                mark: self.mark,
            };

            self.remove_simple_key()?;

            let last = self.simple_keys.len() - 1;

            self.simple_keys[last] = key;
            self.simple_keys_by_tok.insert(key.token_number, last);
        }

        Ok(())
    }

    pub(super) fn remove_simple_key(&mut self) -> Res<()> {
        let last = self.simple_keys.len() - 1;
        let key = self.simple_keys[last];

        if key.possible {
            if key.required {
                return Err(self.scanner_error(key.mark, "could not find expected ':'"));
            }

            self.simple_keys[last].possible = false;
            self.simple_keys_by_tok.remove(&key.token_number);
        }

        Ok(())
    }

    pub(super) fn increase_flow_level(&mut self) -> Res<()> {
        self.simple_keys.push(SimpleKey {
            possible: false,
            required: false,
            token_number: self.tokens_parsed + (self.tokens.len() - self.tokens_head),
            mark: self.mark,
        });
        self.flow_level += 1;

        if self.flow_level > MAX_FLOW_LEVEL {
            let mark = self.simple_keys[self.simple_keys.len() - 1].mark;

            return Err(self.scanner_error(mark, "exceeded max depth of 10000"));
        }

        Ok(())
    }

    pub(super) fn decrease_flow_level(&mut self) {
        if self.flow_level > 0 {
            self.flow_level -= 1;

            if let Some(key) = self.simple_keys.pop() {
                self.simple_keys_by_tok.remove(&key.token_number);
            }
        }
    }

    /// Inserts a token: at the end for `None`, else `at` tokens after the queue head.
    pub(super) fn insert_token(&mut self, at: Option<usize>, token: Token) {
        match at {
            None => self.tokens.push(token),
            Some(offset) => self.tokens.insert(self.tokens_head + offset, token),
        }
    }

    pub(super) fn roll_indent(
        &mut self,
        column: usize,
        number: Option<usize>,
        typ: TokenType,
        mark: Mark,
    ) -> Res<()> {
        if self.flow_level > 0 {
            return Ok(());
        }

        if self.indent < column.cast_signed() {
            self.indents.push(self.indent);
            self.indent = column.cast_signed();

            if self.indents.len() > MAX_INDENTS {
                let key_mark = self.simple_keys[self.simple_keys.len() - 1].mark;

                return Err(self.scanner_error(key_mark, "exceeded max depth of 10000"));
            }

            self.insert_token(
                number.map(|n| n - self.tokens_parsed),
                Token::new(typ, mark, mark),
            );
        }

        Ok(())
    }

    pub(super) fn unroll_indent(&mut self, column: isize, scan_mark: Mark) {
        if self.flow_level > 0 {
            return;
        }

        let mut block_mark = scan_mark;

        block_mark.index = block_mark.index.wrapping_sub(1);

        while self.indent > column {
            let mut stop_index = block_mark.index.cast_signed();

            for comment in self.comments.iter().rev() {
                if comment.end_mark.index.cast_signed() < stop_index {
                    break;
                }

                if comment.start_mark.column.cast_signed() == self.indent + 1 {
                    block_mark = comment.start_mark;
                }

                stop_index = comment.scan_mark.index.cast_signed();
            }

            self.insert_token(
                None,
                Token::new(TokenType::BlockEnd, block_mark, block_mark),
            );
            self.indent = self.indents.pop().unwrap_or(-1);
        }
    }
}
