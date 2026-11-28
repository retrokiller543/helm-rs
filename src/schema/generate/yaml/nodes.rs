//! The node and collection states of the event parser (`parserc.go`).

use super::events::{Event, EventType, State, collection_start, empty_scalar};
use super::parser::Parser;
use super::scanner::Res;
use super::token::{Token, TokenType};
use super::{Mark, YamlError};

impl Parser {
    pub(super) fn parse_node(&mut self, block: bool, indentless_sequence: bool) -> Res<Event> {
        let mut token = self.peek_token()?;

        if token.typ == TokenType::Alias {
            self.pop_state();

            let mut event = Event::new(EventType::Alias, token.start_mark);

            event.anchor = token.value;
            self.set_event_comments(&mut event);
            self.skip_token();

            return Ok(event);
        }

        let mut start_mark = token.start_mark;
        let mut tag_token = false;
        let mut tag_handle = Vec::new();
        let mut tag_suffix = Vec::new();
        let mut anchor = Vec::new();
        let mut tag_mark = Mark::default();

        if token.typ == TokenType::Anchor {
            anchor = token.value.clone();
            self.skip_token();
            token = self.peek_token()?;

            if token.typ == TokenType::Tag {
                tag_token = true;
                tag_handle = token.value.clone();
                tag_suffix = token.suffix.clone();
                tag_mark = token.start_mark;
                self.skip_token();
                token = self.peek_token()?;
            }
        } else if token.typ == TokenType::Tag {
            tag_token = true;
            tag_handle = token.value.clone();
            tag_suffix = token.suffix.clone();
            start_mark = token.start_mark;
            tag_mark = token.start_mark;
            self.skip_token();
            token = self.peek_token()?;

            if token.typ == TokenType::Anchor {
                anchor = token.value.clone();
                self.skip_token();
                token = self.peek_token()?;
            }
        }

        let mut tag = Vec::new();

        if tag_token {
            if tag_handle.is_empty() {
                tag = tag_suffix;
            } else {
                for (handle, prefix) in &self.tag_directives {
                    if *handle == tag_handle {
                        tag = prefix.clone();
                        tag.extend_from_slice(&tag_suffix);

                        break;
                    }
                }

                if tag.is_empty() {
                    return Err(YamlError::parser(
                        start_mark,
                        tag_mark,
                        "found undefined tag handle",
                    ));
                }
            }
        }

        if indentless_sequence && token.typ == TokenType::BlockEntry {
            self.state = State::IndentlessSequenceEntry;

            return Ok(collection_start(
                EventType::SequenceStart,
                start_mark,
                anchor,
                tag,
                false,
            ));
        }

        if token.typ == TokenType::Scalar {
            self.pop_state();

            let mut event = Event::new(EventType::Scalar, start_mark);

            event.anchor = anchor;
            event.tag = tag;
            event.value = std::mem::take(&mut token.value);
            event.style = token.style;
            self.set_event_comments(&mut event);
            self.skip_token();

            return Ok(event);
        }

        if token.typ == TokenType::FlowSequenceStart {
            self.state = State::FlowSequenceFirstEntry;

            let mut event =
                collection_start(EventType::SequenceStart, start_mark, anchor, tag, true);

            self.set_event_comments(&mut event);

            return Ok(event);
        }

        if token.typ == TokenType::FlowMappingStart {
            self.state = State::FlowMappingFirstKey;

            let mut event =
                collection_start(EventType::MappingStart, start_mark, anchor, tag, true);

            self.set_event_comments(&mut event);

            return Ok(event);
        }

        if block && token.typ == TokenType::BlockSequenceStart {
            self.state = State::BlockSequenceFirstEntry;

            let mut event =
                collection_start(EventType::SequenceStart, start_mark, anchor, tag, false);

            if let Some(stem) = self.stem_comment.take() {
                event.head_comment = stem;
            }

            return Ok(event);
        }

        if block && token.typ == TokenType::BlockMappingStart {
            self.state = State::BlockMappingFirstKey;

            let mut event =
                collection_start(EventType::MappingStart, start_mark, anchor, tag, false);

            if let Some(stem) = self.stem_comment.take() {
                event.head_comment = stem;
            }

            return Ok(event);
        }

        if !anchor.is_empty() || !tag.is_empty() {
            self.pop_state();

            let mut event = Event::new(EventType::Scalar, start_mark);

            event.anchor = anchor;
            event.tag = tag;

            return Ok(event);
        }

        Err(YamlError::parser(
            start_mark,
            token.start_mark,
            "did not find expected node content",
        ))
    }

    pub(super) fn start_collection(&mut self, first: bool) -> Res<Token> {
        if first {
            let token = self.peek_token()?;

            self.marks.push(token.start_mark);
            self.skip_token();
        }

        self.peek_token()
    }

    pub(super) fn fail_collection(&mut self, context: &str, token: &Token) -> YamlError {
        let context_mark = self.marks.pop().unwrap_or_default();
        let message = match context {
            "block sequence" => "did not find expected '-' indicator",
            "block mapping" => "did not find expected key",
            "flow sequence" => "did not find expected ',' or ']'",
            _ => "did not find expected ',' or '}'",
        };

        YamlError::parser(context_mark, token.start_mark, message)
    }

    pub(super) fn parse_block_sequence_entry(&mut self, first: bool) -> Res<Event> {
        let mut token = self.start_collection(first)?;

        if token.typ == TokenType::BlockEntry {
            let mark = token.end_mark;
            let prior_head_len = self.head_comment.len();

            self.skip_token();
            self.split_stem_comment(prior_head_len)?;
            token = self.peek_token()?;

            if token.typ != TokenType::BlockEntry && token.typ != TokenType::BlockEnd {
                self.states.push(State::BlockSequenceEntry);

                return self.parse_node(true, false);
            }

            self.state = State::BlockSequenceEntry;

            return Ok(empty_scalar(mark));
        }

        if token.typ == TokenType::BlockEnd {
            self.pop_state();
            self.marks.pop();
            self.skip_token();

            return Ok(Event::new(EventType::SequenceEnd, token.start_mark));
        }

        Err(self.fail_collection("block sequence", &token))
    }

    pub(super) fn parse_indentless_sequence_entry(&mut self) -> Res<Event> {
        let mut token = self.peek_token()?;

        if token.typ == TokenType::BlockEntry {
            let mark = token.end_mark;
            let prior_head_len = self.head_comment.len();

            self.skip_token();
            self.split_stem_comment(prior_head_len)?;
            token = self.peek_token()?;

            if !matches!(
                token.typ,
                TokenType::BlockEntry | TokenType::Key | TokenType::Value | TokenType::BlockEnd
            ) {
                self.states.push(State::IndentlessSequenceEntry);

                return self.parse_node(true, false);
            }

            self.state = State::IndentlessSequenceEntry;

            return Ok(empty_scalar(mark));
        }

        self.pop_state();

        Ok(Event::new(EventType::SequenceEnd, token.start_mark))
    }

    pub(super) fn split_stem_comment(&mut self, stem_len: usize) -> Res<()> {
        if stem_len == 0 {
            return Ok(());
        }

        let token = self.peek_token()?;

        if token.typ != TokenType::BlockSequenceStart && token.typ != TokenType::BlockMappingStart {
            return Ok(());
        }

        self.stem_comment = Some(self.head_comment[..stem_len].to_vec());

        if self.head_comment.len() == stem_len {
            self.head_comment.clear();
        } else {
            self.head_comment = self.head_comment[stem_len + 1..].to_vec();
        }

        Ok(())
    }

    pub(super) fn parse_block_mapping_key(&mut self, first: bool) -> Res<Event> {
        let mut token = self.start_collection(first)?;

        if token.typ == TokenType::Key {
            let mark = token.end_mark;

            self.skip_token();
            token = self.peek_token()?;

            if !matches!(
                token.typ,
                TokenType::Key | TokenType::Value | TokenType::BlockEnd
            ) {
                self.states.push(State::BlockMappingValue);

                return self.parse_node(true, true);
            }

            self.state = State::BlockMappingValue;

            return Ok(empty_scalar(mark));
        }

        if token.typ == TokenType::BlockEnd {
            self.pop_state();
            self.marks.pop();

            let mut event = Event::new(EventType::MappingEnd, token.start_mark);

            self.set_event_comments(&mut event);
            self.skip_token();

            return Ok(event);
        }

        Err(self.fail_collection("block mapping", &token))
    }

    pub(super) fn parse_block_mapping_value(&mut self) -> Res<Event> {
        let mut token = self.peek_token()?;

        if token.typ == TokenType::Value {
            let mark = token.end_mark;

            self.skip_token();
            token = self.peek_token()?;

            if !matches!(
                token.typ,
                TokenType::Key | TokenType::Value | TokenType::BlockEnd
            ) {
                self.states.push(State::BlockMappingKey);

                return self.parse_node(true, true);
            }

            self.state = State::BlockMappingKey;

            return Ok(empty_scalar(mark));
        }

        self.state = State::BlockMappingKey;

        Ok(empty_scalar(token.start_mark))
    }
}
