//! Comment scanning (`yaml_parser_scan_line_comment` and `yaml_parser_scan_comments`): the part of
//! `yaml.v3`'s scanner that decides whether a comment is a head, line or foot comment.

use super::Mark;
use super::parser::Parser;
use super::token::{Comment, TokenType};

impl Parser {
    /// Consumes the rest of the comment line starting at the cursor, appending its text to
    /// `text` (the `#` included). The cursor ends on the line break.
    fn consume_comment_line(&mut self, seen: usize, text: &mut Vec<u8>, start: Option<&mut Mark>) {
        let mut start = start;

        loop {
            if self.is_breakz(0) {
                if self.mark.index >= seen {
                    return;
                }

                self.skip_line();
            } else if self.mark.index >= seen {
                if text.is_empty()
                    && let Some(mark) = start.as_deref_mut()
                {
                    *mark = self.mark;
                }

                self.read(text);
            } else {
                self.skip();
            }
        }
    }

    /// `yaml_parser_scan_line_comment`.
    pub(super) fn scan_line_comment(&mut self, token_mark: Mark) {
        let mut start_mark = Mark::default();
        let mut text = Vec::new();

        if self.newlines > 0 {
            return;
        }

        for peek in 0..512 {
            if self.is_blank(peek) {
                continue;
            }

            if self.c(peek) == b'#' {
                let seen = self.mark.index + peek;

                self.consume_comment_line(seen, &mut text, Some(&mut start_mark));
            }

            break;
        }

        if !text.is_empty() {
            self.comments.push(Comment {
                token_mark,
                start_mark,
                line: text,
                ..Comment::default()
            });
        }
    }

    /// `yaml_parser_scan_comments`.
    pub(super) fn scan_comments(&mut self, scan_mark: Mark) {
        let mut scan_mark = scan_mark;
        let mut token = self.tokens[self.tokens.len() - 1].clone();

        if token.typ == TokenType::FlowEntry && self.tokens.len() > 1 {
            token = self.tokens[self.tokens.len() - 2].clone();
        }

        let mut token_mark = token.start_mark;
        let mut start_mark = Mark::default();
        let mut next_indent = self.indent.max(0).cast_unsigned();
        let mut recent_empty = false;
        let mut first_empty = self.newlines <= 1;
        let mut line = self.mark.line;
        let mut column = self.mark.column;
        let mut text: Vec<u8> = Vec::new();
        let mut foot_line: isize = -1;
        let mut peek = 0;

        if scan_mark.line > 0 {
            foot_line = (self.mark.line + 1).cast_signed() - self.newlines.cast_signed();

            if self.newlines == 0 && self.mark.column > 1 {
                foot_line += 1;
            }
        }

        while peek < 512 {
            column += 1;

            if self.is_blank(peek) {
                peek += 1;

                continue;
            }

            let c = self.c(peek);
            let close_flow = self.flow_level > 0 && (c == b']' || c == b'}');

            if close_flow || self.is_breakz(peek) {
                if close_flow || !recent_empty {
                    let start_in_foot_line = start_mark.line.cast_signed() == foot_line;
                    let dedented = start_mark.column.cast_signed() - 1 < next_indent.cast_signed();

                    if close_flow
                        || first_empty
                            && (start_in_foot_line && token.typ != TokenType::Value || dedented)
                    {
                        if !text.is_empty() {
                            if dedented {
                                token_mark = start_mark;
                            }

                            let end_mark = Mark {
                                index: self.mark.index + peek,
                                line,
                                column,
                            };

                            self.comments.push(Comment {
                                scan_mark,
                                token_mark,
                                start_mark,
                                end_mark,
                                foot: std::mem::take(&mut text),
                                ..Comment::default()
                            });
                            scan_mark = end_mark;
                            token_mark = scan_mark;
                        }
                    } else if !text.is_empty() && c != 0 {
                        text.push(b'\n');
                    }
                }

                if !self.is_break(peek) {
                    break;
                }

                first_empty = false;
                recent_empty = true;
                column = 0;
                line += 1;
                peek += 1;

                continue;
            }

            if !text.is_empty()
                && (close_flow
                    || column.cast_signed() - 1 < next_indent.cast_signed()
                        && column != start_mark.column)
            {
                let end_mark = Mark {
                    index: self.mark.index + peek,
                    line,
                    column,
                };

                self.comments.push(Comment {
                    scan_mark,
                    token_mark,
                    start_mark,
                    end_mark,
                    foot: std::mem::take(&mut text),
                    ..Comment::default()
                });
                scan_mark = end_mark;
                token_mark = scan_mark;
            }

            if c != b'#' {
                break;
            }

            if text.is_empty() {
                start_mark = Mark {
                    index: self.mark.index + peek,
                    line,
                    column,
                };
            } else {
                text.push(b'\n');
            }

            recent_empty = false;

            let seen = self.mark.index + peek;

            self.consume_comment_line(seen, &mut text, None);

            peek = 1;
            column = 0;
            line = self.mark.line;
            next_indent = self.indent.max(0).cast_unsigned();
        }

        if !text.is_empty() {
            self.comments.push(Comment {
                scan_mark,
                token_mark: start_mark,
                start_mark,
                end_mark: Mark {
                    index: (self.mark.index + peek).wrapping_sub(1),
                    line,
                    column,
                },
                head: text,
                ..Comment::default()
            });
        }
    }
}
