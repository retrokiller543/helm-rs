//! The `fetch_*` functions of the token scanner (`scannerc.go`).

use super::parser::Parser;
use super::scanner::Res;
use super::token::{SimpleKey, Token, TokenType};

impl Parser {
    pub(super) fn fetch_stream_start(&mut self) {
        self.indent = -1;
        self.simple_keys.push(SimpleKey::default());
        self.simple_keys_by_tok.clear();
        self.simple_key_allowed = true;
        self.stream_start_produced = true;
        self.insert_token(
            None,
            Token::new(TokenType::StreamStart, self.mark, self.mark),
        );
    }

    pub(super) fn fetch_stream_end(&mut self) -> Res<()> {
        if self.mark.column != 0 {
            self.mark.column = 0;
            self.mark.line += 1;
        }

        self.unroll_indent(-1, self.mark);
        self.remove_simple_key()?;
        self.simple_key_allowed = false;
        self.insert_token(None, Token::new(TokenType::StreamEnd, self.mark, self.mark));

        Ok(())
    }

    pub(super) fn fetch_directive(&mut self) -> Res<()> {
        self.unroll_indent(-1, self.mark);
        self.remove_simple_key()?;
        self.simple_key_allowed = false;

        let token = self.scan_directive()?;

        self.insert_token(None, token);

        Ok(())
    }

    pub(super) fn fetch_document_indicator(&mut self, typ: TokenType) -> Res<()> {
        self.unroll_indent(-1, self.mark);
        self.remove_simple_key()?;
        self.simple_key_allowed = false;

        let start_mark = self.mark;

        self.skip();
        self.skip();
        self.skip();
        self.insert_token(None, Token::new(typ, start_mark, self.mark));

        Ok(())
    }

    pub(super) fn fetch_flow_collection_start(&mut self, typ: TokenType) -> Res<()> {
        self.save_simple_key()?;
        self.increase_flow_level()?;
        self.simple_key_allowed = true;

        let start_mark = self.mark;

        self.skip();
        self.insert_token(None, Token::new(typ, start_mark, self.mark));

        Ok(())
    }

    pub(super) fn fetch_flow_collection_end(&mut self, typ: TokenType) -> Res<()> {
        self.remove_simple_key()?;
        self.decrease_flow_level();
        self.simple_key_allowed = false;

        let start_mark = self.mark;

        self.skip();
        self.insert_token(None, Token::new(typ, start_mark, self.mark));

        Ok(())
    }

    pub(super) fn fetch_flow_entry(&mut self) -> Res<()> {
        self.remove_simple_key()?;
        self.simple_key_allowed = true;

        let start_mark = self.mark;

        self.skip();
        self.insert_token(
            None,
            Token::new(TokenType::FlowEntry, start_mark, self.mark),
        );

        Ok(())
    }

    pub(super) fn fetch_block_entry(&mut self) -> Res<()> {
        if self.flow_level == 0 {
            if !self.simple_key_allowed {
                return Err(self.scanner_error(
                    self.mark,
                    "block sequence entries are not allowed in this context",
                ));
            }

            self.roll_indent(
                self.mark.column,
                None,
                TokenType::BlockSequenceStart,
                self.mark,
            )?;
        }

        self.remove_simple_key()?;
        self.simple_key_allowed = true;

        let start_mark = self.mark;

        self.skip();
        self.insert_token(
            None,
            Token::new(TokenType::BlockEntry, start_mark, self.mark),
        );

        Ok(())
    }

    pub(super) fn fetch_key(&mut self) -> Res<()> {
        if self.flow_level == 0 {
            if !self.simple_key_allowed {
                return Err(
                    self.scanner_error(self.mark, "mapping keys are not allowed in this context")
                );
            }

            self.roll_indent(
                self.mark.column,
                None,
                TokenType::BlockMappingStart,
                self.mark,
            )?;
        }

        self.remove_simple_key()?;
        self.simple_key_allowed = self.flow_level == 0;

        let start_mark = self.mark;

        self.skip();
        self.insert_token(None, Token::new(TokenType::Key, start_mark, self.mark));

        Ok(())
    }

    pub(super) fn fetch_value(&mut self) -> Res<()> {
        let last = self.simple_keys.len() - 1;

        if self.simple_key_is_valid(last)? {
            let key = self.simple_keys[last];

            self.insert_token(
                Some(key.token_number - self.tokens_parsed),
                Token::new(TokenType::Key, key.mark, key.mark),
            );
            self.roll_indent(
                key.mark.column,
                Some(key.token_number),
                TokenType::BlockMappingStart,
                key.mark,
            )?;
            self.simple_keys[last].possible = false;
            self.simple_keys_by_tok.remove(&key.token_number);
            self.simple_key_allowed = false;
        } else {
            if self.flow_level == 0 {
                if !self.simple_key_allowed {
                    return Err(self.scanner_error(
                        self.mark,
                        "mapping values are not allowed in this context",
                    ));
                }

                self.roll_indent(
                    self.mark.column,
                    None,
                    TokenType::BlockMappingStart,
                    self.mark,
                )?;
            }

            self.simple_key_allowed = self.flow_level == 0;
        }

        let start_mark = self.mark;

        self.skip();
        self.insert_token(None, Token::new(TokenType::Value, start_mark, self.mark));

        Ok(())
    }

    pub(super) fn fetch_anchor(&mut self, typ: TokenType) -> Res<()> {
        self.save_simple_key()?;
        self.simple_key_allowed = false;

        let token = self.scan_anchor(typ)?;

        self.insert_token(None, token);

        Ok(())
    }

    pub(super) fn fetch_tag(&mut self) -> Res<()> {
        self.save_simple_key()?;
        self.simple_key_allowed = false;

        let token = self.scan_tag()?;

        self.insert_token(None, token);

        Ok(())
    }

    pub(super) fn fetch_block_scalar(&mut self, literal: bool) -> Res<()> {
        self.remove_simple_key()?;
        self.simple_key_allowed = true;

        let token = self.scan_block_scalar(literal)?;

        self.insert_token(None, token);

        Ok(())
    }

    pub(super) fn fetch_flow_scalar(&mut self, single: bool) -> Res<()> {
        self.save_simple_key()?;
        self.simple_key_allowed = false;

        let token = self.scan_flow_scalar(single)?;

        self.insert_token(None, token);

        Ok(())
    }

    pub(super) fn fetch_plain_scalar(&mut self) -> Res<()> {
        self.save_simple_key()?;
        self.simple_key_allowed = false;

        let token = self.scan_plain_scalar()?;

        self.insert_token(None, token);

        Ok(())
    }
}
