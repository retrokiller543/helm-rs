//! The token scanners (`scannerc.go`): whitespace, directives, anchors, tags and the five scalar
//! styles.

use super::Mark;
use super::parser::Parser;
use super::scanner::Res;
use super::token::{Token, TokenType};

const BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

impl Parser {
    pub(super) fn is_digit(&self, offset: usize) -> bool {
        self.c(offset).is_ascii_digit()
    }

    pub(super) fn is_hex(&self, offset: usize) -> bool {
        self.c(offset).is_ascii_hexdigit()
    }

    pub(super) fn skip_blanks(&mut self) {
        while self.is_blank(0) {
            self.skip();
        }
    }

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

    /// `yaml_parser_scan_directive`.
    pub(super) fn scan_directive(&mut self) -> Res<Token> {
        let start_mark = self.mark;

        self.skip();

        let mut name = Vec::new();

        while self.is_alpha(0) {
            self.read(&mut name);
        }

        if name.is_empty() {
            return Err(self.scanner_error(start_mark, "could not find expected directive name"));
        }

        if !self.is_blankz(0) {
            return Err(
                self.scanner_error(start_mark, "found unexpected non-alphabetical character")
            );
        }

        let token = if name == b"YAML" {
            self.skip_blanks();

            let major = self.scan_version_number(start_mark)?;

            if self.c(0) != b'.' {
                return Err(
                    self.scanner_error(start_mark, "did not find expected digit or '.' character")
                );
            }

            self.skip();

            let minor = self.scan_version_number(start_mark)?;
            let mut token = Token::new(TokenType::VersionDirective, start_mark, self.mark);

            token.major = major;
            token.minor = minor;

            token
        } else if name == b"TAG" {
            self.skip_blanks();

            let handle = self.scan_tag_handle(true, start_mark)?;

            if !self.is_blank(0) {
                return Err(self.scanner_error(start_mark, "did not find expected whitespace"));
            }

            self.skip_blanks();

            let prefix = self.scan_tag_uri(&[], start_mark)?;

            if !self.is_blankz(0) {
                return Err(self
                    .scanner_error(start_mark, "did not find expected whitespace or line break"));
            }

            let mut token = Token::new(TokenType::TagDirective, start_mark, self.mark);

            token.value = handle;
            token.prefix = prefix;

            token
        } else {
            return Err(self.scanner_error(start_mark, "found unknown directive name"));
        };

        self.skip_blanks();

        if self.c(0) == b'#' {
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

        Ok(token)
    }

    pub(super) fn scan_version_number(&mut self, start_mark: Mark) -> Res<i8> {
        let mut value: i8 = 0;
        let mut length = 0;

        while self.is_digit(0) {
            length += 1;

            if length > 2 {
                return Err(self.scanner_error(start_mark, "found extremely long version number"));
            }

            value = value * 10 + i8::try_from(self.c(0) - b'0').unwrap_or(0);
            self.skip();
        }

        if length == 0 {
            return Err(self.scanner_error(start_mark, "did not find expected version number"));
        }

        Ok(value)
    }

    /// `yaml_parser_scan_anchor`: an anchor or an alias.
    pub(super) fn scan_anchor(&mut self, typ: TokenType) -> Res<Token> {
        let start_mark = self.mark;
        let mut s = Vec::new();

        self.skip();

        while self.is_alpha(0) {
            self.read(&mut s);
        }

        let end_mark = self.mark;
        let follows = self.is_blankz(0)
            || matches!(
                self.c(0),
                b'?' | b':' | b',' | b']' | b'}' | b'%' | b'@' | b'`'
            );

        if s.is_empty() || !follows {
            return Err(self.scanner_error(
                start_mark,
                "did not find expected alphabetic or numeric character",
            ));
        }

        let mut token = Token::new(typ, start_mark, end_mark);

        token.value = s;

        Ok(token)
    }

    /// `yaml_parser_scan_tag`.
    pub(super) fn scan_tag(&mut self) -> Res<Token> {
        let start_mark = self.mark;
        let mut handle = Vec::new();
        let mut suffix;

        if self.c(1) == b'<' {
            self.skip();
            self.skip();
            suffix = self.scan_tag_uri(&[], start_mark)?;

            if self.c(0) != b'>' {
                return Err(self.scanner_error(start_mark, "did not find the expected '>'"));
            }

            self.skip();
        } else {
            handle = self.scan_tag_handle(false, start_mark)?;

            if handle[0] == b'!' && handle.len() > 1 && handle[handle.len() - 1] == b'!' {
                suffix = self.scan_tag_uri(&[], start_mark)?;
            } else {
                suffix = self.scan_tag_uri(&handle, start_mark)?;
                handle = vec![b'!'];

                if suffix.is_empty() {
                    std::mem::swap(&mut handle, &mut suffix);
                }
            }
        }

        if !self.is_blankz(0) {
            return Err(
                self.scanner_error(start_mark, "did not find expected whitespace or line break")
            );
        }

        let mut token = Token::new(TokenType::Tag, start_mark, self.mark);

        token.value = handle;
        token.suffix = suffix;

        Ok(token)
    }

    pub(super) fn scan_tag_handle(&mut self, directive: bool, start_mark: Mark) -> Res<Vec<u8>> {
        let mut s = Vec::new();

        if self.c(0) != b'!' {
            return Err(self.scanner_error(start_mark, "did not find expected '!'"));
        }

        self.read(&mut s);

        while self.is_alpha(0) {
            self.read(&mut s);
        }

        if self.c(0) == b'!' {
            self.read(&mut s);
        } else if directive && s != b"!" {
            return Err(self.scanner_error(start_mark, "did not find expected '!'"));
        }

        Ok(s)
    }

    pub(super) fn scan_tag_uri(&mut self, head: &[u8], start_mark: Mark) -> Res<Vec<u8>> {
        let mut s = Vec::new();
        let mut has_tag = !head.is_empty();

        if head.len() > 1 {
            s.extend_from_slice(&head[1..]);
        }

        while self.is_alpha(0)
            || matches!(
                self.c(0),
                b';' | b'/'
                    | b'?'
                    | b':'
                    | b'@'
                    | b'&'
                    | b'='
                    | b'+'
                    | b'$'
                    | b','
                    | b'.'
                    | b'!'
                    | b'~'
                    | b'*'
                    | b'\''
                    | b'('
                    | b')'
                    | b'['
                    | b']'
                    | b'%'
            )
        {
            if self.c(0) == b'%' {
                self.scan_uri_escapes(start_mark, &mut s)?;
            } else {
                self.read(&mut s);
            }

            has_tag = true;
        }

        if !has_tag {
            return Err(self.scanner_error(start_mark, "did not find expected tag URI"));
        }

        Ok(s)
    }

    pub(super) fn scan_uri_escapes(&mut self, start_mark: Mark, s: &mut Vec<u8>) -> Res<()> {
        let mut w = 1024;

        while w > 0 {
            if !(self.c(0) == b'%' && self.is_hex(1) && self.is_hex(2)) {
                return Err(self.scanner_error(start_mark, "did not find URI escaped octet"));
            }

            let hex = |b: u8| char::from(b).to_digit(16).unwrap_or(0);
            let octet = u8::try_from((hex(self.c(1)) << 4) + hex(self.c(2))).unwrap_or(0);

            if w == 1024 {
                w = if octet & 0x80 == 0 {
                    1
                } else if octet & 0xE0 == 0xC0 {
                    2
                } else if octet & 0xF0 == 0xE0 {
                    3
                } else if octet & 0xF8 == 0xF0 {
                    4
                } else {
                    return Err(
                        self.scanner_error(start_mark, "found an incorrect leading UTF-8 octet")
                    );
                };
            } else if octet & 0xC0 != 0x80 {
                return Err(
                    self.scanner_error(start_mark, "found an incorrect trailing UTF-8 octet")
                );
            }

            s.push(octet);
            self.skip();
            self.skip();
            self.skip();
            w -= 1;
        }

        Ok(())
    }
}
