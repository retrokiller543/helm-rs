//! The plain scalar scanner (`scannerc.go`).

use super::parser::Parser;
use super::scanner::Res;
use super::token::{ScalarStyle, Token, TokenType};

impl Parser {
    /// `yaml_parser_scan_plain_scalar`.
    pub(super) fn scan_plain_scalar(&mut self) -> Res<Token> {
        let start_mark = self.mark;
        let indent = (self.indent + 1).cast_unsigned();
        let mut end_mark = self.mark;
        let mut s = Vec::new();
        let mut leading_break = Vec::new();
        let mut trailing_breaks = Vec::new();
        let mut whitespaces = Vec::new();
        let mut leading_blanks = false;

        loop {
            if self.mark.column == 0
                && (self.document_indicator(b'-') || self.document_indicator(b'.'))
            {
                break;
            }

            if self.c(0) == b'#' {
                break;
            }

            while !self.is_blankz(0) {
                let flow_indicator = self.flow_level > 0
                    && matches!(self.c(0), b',' | b'?' | b'[' | b']' | b'{' | b'}');

                if (self.c(0) == b':' && self.is_blankz(1)) || flow_indicator {
                    break;
                }

                if leading_blanks || !whitespaces.is_empty() {
                    if leading_blanks {
                        if leading_break.first() == Some(&b'\n') {
                            if trailing_breaks.is_empty() {
                                s.push(b' ');
                            } else {
                                s.append(&mut trailing_breaks);
                            }
                        } else {
                            s.append(&mut leading_break);
                            s.append(&mut trailing_breaks);
                        }

                        trailing_breaks.clear();
                        leading_break.clear();
                        leading_blanks = false;
                    } else {
                        s.append(&mut whitespaces);
                    }
                }

                self.read(&mut s);
                end_mark = self.mark;
            }

            if !(self.is_blank(0) || self.is_break(0)) {
                break;
            }

            while self.is_blank(0) || self.is_break(0) {
                if self.is_blank(0) {
                    if leading_blanks && self.mark.column < indent && self.c(0) == b'\t' {
                        return Err(self.scanner_error(
                            start_mark,
                            "found a tab character that violates indentation",
                        ));
                    }

                    if leading_blanks {
                        self.skip();
                    } else {
                        self.read(&mut whitespaces);
                    }
                } else if leading_blanks {
                    self.read_line(&mut trailing_breaks);
                } else {
                    whitespaces.clear();
                    self.read_line(&mut leading_break);
                    leading_blanks = true;
                }
            }

            if self.flow_level == 0 && self.mark.column < indent {
                break;
            }
        }

        let mut token = Token::new(TokenType::Scalar, start_mark, end_mark);

        token.value = s;
        token.style = ScalarStyle::Plain;

        if leading_blanks {
            self.simple_key_allowed = true;
        }

        Ok(token)
    }
}
