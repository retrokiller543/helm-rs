//! The quoted flow scalar scanner and its escapes (`scannerc.go`).

use super::Mark;
use super::parser::Parser;
use super::scanner::Res;
use super::token::{ScalarStyle, Token, TokenType};

impl Parser {
    /// `yaml_parser_scan_flow_scalar`: a single or double quoted scalar.
    pub(super) fn scan_flow_scalar(&mut self, single: bool) -> Res<Token> {
        let start_mark = self.mark;
        let quote = if single { b'\'' } else { b'"' };
        let mut s = Vec::new();
        let mut leading_break = Vec::new();
        let mut trailing_breaks = Vec::new();
        let mut whitespaces = Vec::new();

        self.skip();

        loop {
            if self.mark.column == 0
                && (self.document_start_like(b'-') || self.document_start_like(b'.'))
            {
                return Err(self.scanner_error(start_mark, "found unexpected document indicator"));
            }

            if self.is_z(0) {
                return Err(self.scanner_error(start_mark, "found unexpected end of stream"));
            }

            let mut leading_blanks = false;

            while !self.is_blankz(0) {
                if single && self.c(0) == b'\'' && self.c(1) == b'\'' {
                    s.push(b'\'');
                    self.skip();
                    self.skip();
                } else if self.c(0) == quote {
                    break;
                } else if !single && self.c(0) == b'\\' && self.is_break(1) {
                    self.skip();
                    self.skip_line();
                    leading_blanks = true;

                    break;
                } else if !single && self.c(0) == b'\\' {
                    self.scan_escape(start_mark, &mut s)?;
                } else {
                    self.read(&mut s);
                }
            }

            if self.c(0) == quote {
                break;
            }

            while self.is_blank(0) || self.is_break(0) {
                if self.is_blank(0) {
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
            } else {
                s.append(&mut whitespaces);
            }
        }

        self.skip();

        let mut token = Token::new(TokenType::Scalar, start_mark, self.mark);

        token.value = s;
        token.style = if single {
            ScalarStyle::Single
        } else {
            ScalarStyle::Double
        };

        Ok(token)
    }

    pub(super) fn document_start_like(&self, byte: u8) -> bool {
        self.document_indicator(byte)
    }

    pub(super) fn scan_escape(&mut self, start_mark: Mark, s: &mut Vec<u8>) -> Res<()> {
        let mut code_length = 0;

        match self.c(1) {
            b'0' => s.push(0),
            b'a' => s.push(0x07),
            b'b' => s.push(0x08),
            b't' | b'\t' => s.push(0x09),
            b'n' => s.push(0x0A),
            b'v' => s.push(0x0B),
            b'f' => s.push(0x0C),
            b'r' => s.push(0x0D),
            b'e' => s.push(0x1B),
            b' ' => s.push(0x20),
            b'"' => s.push(b'"'),
            b'\'' => s.push(b'\''),
            b'\\' => s.push(b'\\'),
            b'N' => s.extend_from_slice(&[0xC2, 0x85]),
            b'_' => s.extend_from_slice(&[0xC2, 0xA0]),
            b'L' => s.extend_from_slice(&[0xE2, 0x80, 0xA8]),
            b'P' => s.extend_from_slice(&[0xE2, 0x80, 0xA9]),
            b'x' => code_length = 2,
            b'u' => code_length = 4,
            b'U' => code_length = 8,
            _ => return Err(self.scanner_error(start_mark, "found unknown escape character")),
        }

        self.skip();
        self.skip();

        if code_length == 0 {
            return Ok(());
        }

        let mut value = 0_u32;

        for k in 0..code_length {
            if !self.is_hex(k) {
                return Err(
                    self.scanner_error(start_mark, "did not find expected hexdecimal number")
                );
            }

            value = (value << 4) + char::from(self.c(k)).to_digit(16).unwrap_or(0);
        }

        let Some(c) = char::from_u32(value) else {
            return Err(
                self.scanner_error(start_mark, "found invalid Unicode character escape code")
            );
        };
        let mut encoded = [0; 4];

        s.extend_from_slice(c.encode_utf8(&mut encoded).as_bytes());

        for _ in 0..code_length {
            self.skip();
        }

        Ok(())
    }
}
