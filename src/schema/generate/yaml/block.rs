//! The block scalar scanner (`scannerc.go`).

use super::Mark;
use super::parser::Parser;
use super::scanner::Res;
use super::token::{ScalarStyle, Token, TokenType};

impl Parser {
    /// `yaml_parser_scan_block_scalar`.
    pub(super) fn scan_block_scalar(&mut self, literal: bool) -> Res<Token> {
        let start_mark = self.mark;
        let mut chomping = 0_i32;
        let mut increment = 0_usize;

        self.skip();

        for _ in 0..2 {
            match self.c(0) {
                b'+' | b'-' if chomping == 0 => {
                    chomping = if self.c(0) == b'+' { 1 } else { -1 };
                    self.skip();
                }
                b'0'..=b'9' if increment == 0 => {
                    if self.c(0) == b'0' {
                        return Err(self.scanner_error(
                            start_mark,
                            "found an indentation indicator equal to 0",
                        ));
                    }

                    increment = usize::from(self.c(0) - b'0');
                    self.skip();
                }
                _ => {}
            }
        }

        self.skip_blanks();

        if self.c(0) == b'#' {
            self.scan_line_comment(start_mark);

            while !self.is_breakz(0) {
                self.skip();
            }
        }

        if !self.is_breakz(0) {
            return Err(
                self.scanner_error(start_mark, "did not find expected comment or line break")
            );
        }

        if self.is_break(0) {
            self.skip_line();
        }

        let mut end_mark = self.mark;
        let mut indent = 0_usize;

        if increment > 0 {
            indent = if self.indent >= 0 {
                self.indent.unsigned_abs() + increment
            } else {
                increment
            };
        }

        let mut s = Vec::new();
        let mut leading_break = Vec::new();
        let mut trailing_breaks = Vec::new();
        let mut leading_blank = false;

        self.scan_block_scalar_breaks(
            &mut indent,
            &mut trailing_breaks,
            start_mark,
            &mut end_mark,
        )?;

        while self.mark.column == indent && !self.is_z(0) {
            let trailing_blank = self.is_blank(0);

            if !literal
                && !leading_blank
                && !trailing_blank
                && leading_break.first() == Some(&b'\n')
            {
                if trailing_breaks.is_empty() {
                    s.push(b' ');
                }
            } else {
                s.append(&mut leading_break);
            }

            leading_break.clear();
            s.append(&mut trailing_breaks);
            leading_blank = self.is_blank(0);

            while !self.is_breakz(0) {
                self.read(&mut s);
            }

            self.read_line(&mut leading_break);
            self.scan_block_scalar_breaks(
                &mut indent,
                &mut trailing_breaks,
                start_mark,
                &mut end_mark,
            )?;
        }

        if chomping != -1 {
            s.append(&mut leading_break);
        }

        if chomping == 1 {
            s.append(&mut trailing_breaks);
        }

        let mut token = Token::new(TokenType::Scalar, start_mark, end_mark);

        token.value = s;
        token.style = if literal {
            ScalarStyle::Literal
        } else {
            ScalarStyle::Folded
        };

        Ok(token)
    }

    pub(super) fn scan_block_scalar_breaks(
        &mut self,
        indent: &mut usize,
        breaks: &mut Vec<u8>,
        start_mark: Mark,
        end_mark: &mut Mark,
    ) -> Res<()> {
        let mut max_indent = 0;

        *end_mark = self.mark;

        loop {
            while (*indent == 0 || self.mark.column < *indent) && self.c(0) == b' ' {
                self.skip();
            }

            max_indent = max_indent.max(self.mark.column);

            if (*indent == 0 || self.mark.column < *indent) && self.c(0) == b'\t' {
                return Err(self.scanner_error(
                    start_mark,
                    "found a tab character where an indentation space is expected",
                ));
            }

            if !self.is_break(0) {
                break;
            }

            self.read_line(breaks);
            *end_mark = self.mark;
        }

        if *indent == 0 {
            let minimum = usize::try_from(self.indent + 1).unwrap_or(0).max(1);

            *indent = max_indent.max(minimum);
        }

        Ok(())
    }
}
