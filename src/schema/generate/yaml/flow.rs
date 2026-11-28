//! The flow collection states of the event parser (`parserc.go`).

use super::events::{Event, EventType, State, empty_scalar};
use super::parser::Parser;
use super::scanner::Res;
use super::token::TokenType;

impl Parser {
    pub(super) fn parse_flow_sequence_entry(&mut self, first: bool) -> Res<Event> {
        let mut token = self.start_collection(first)?;

        if token.typ != TokenType::FlowSequenceEnd {
            if !first {
                if token.typ == TokenType::FlowEntry {
                    self.skip_token();
                    token = self.peek_token()?;
                } else {
                    return Err(self.fail_collection("flow sequence", &token));
                }
            }

            if token.typ == TokenType::Key {
                self.state = State::FlowSequenceEntryMappingKey;
                self.skip_token();

                let mut event = Event::new(EventType::MappingStart, token.start_mark);

                event.flow = true;

                return Ok(event);
            }

            if token.typ != TokenType::FlowSequenceEnd {
                self.states.push(State::FlowSequenceEntry);

                return self.parse_node(false, false);
            }
        }

        self.pop_state();
        self.marks.pop();

        let mut event = Event::new(EventType::SequenceEnd, token.start_mark);

        self.set_event_comments(&mut event);
        self.skip_token();

        Ok(event)
    }

    pub(super) fn parse_flow_sequence_entry_mapping_key(&mut self) -> Res<Event> {
        let token = self.peek_token()?;

        if !matches!(
            token.typ,
            TokenType::Value | TokenType::FlowEntry | TokenType::FlowSequenceEnd
        ) {
            self.states.push(State::FlowSequenceEntryMappingValue);

            return self.parse_node(false, false);
        }

        let mark = token.end_mark;

        self.skip_token();
        self.state = State::FlowSequenceEntryMappingValue;

        Ok(empty_scalar(mark))
    }

    pub(super) fn parse_flow_sequence_entry_mapping_value(&mut self) -> Res<Event> {
        let mut token = self.peek_token()?;

        if token.typ == TokenType::Value {
            self.skip_token();
            token = self.peek_token()?;

            if token.typ != TokenType::FlowEntry && token.typ != TokenType::FlowSequenceEnd {
                self.states.push(State::FlowSequenceEntryMappingEnd);

                return self.parse_node(false, false);
            }
        }

        self.state = State::FlowSequenceEntryMappingEnd;

        Ok(empty_scalar(token.start_mark))
    }

    pub(super) fn parse_flow_sequence_entry_mapping_end(&mut self) -> Res<Event> {
        let token = self.peek_token()?;

        self.state = State::FlowSequenceEntry;

        Ok(Event::new(EventType::MappingEnd, token.start_mark))
    }

    pub(super) fn parse_flow_mapping_key(&mut self, first: bool) -> Res<Event> {
        let mut token = self.start_collection(first)?;

        if token.typ != TokenType::FlowMappingEnd {
            if !first {
                if token.typ == TokenType::FlowEntry {
                    self.skip_token();
                    token = self.peek_token()?;
                } else {
                    return Err(self.fail_collection("flow mapping", &token));
                }
            }

            if token.typ == TokenType::Key {
                self.skip_token();
                token = self.peek_token()?;

                if !matches!(
                    token.typ,
                    TokenType::Value | TokenType::FlowEntry | TokenType::FlowMappingEnd
                ) {
                    self.states.push(State::FlowMappingValue);

                    return self.parse_node(false, false);
                }

                self.state = State::FlowMappingValue;

                return Ok(empty_scalar(token.start_mark));
            }

            if token.typ != TokenType::FlowMappingEnd {
                self.states.push(State::FlowMappingEmptyValue);

                return self.parse_node(false, false);
            }
        }

        self.pop_state();
        self.marks.pop();

        let mut event = Event::new(EventType::MappingEnd, token.start_mark);

        self.set_event_comments(&mut event);
        self.skip_token();

        Ok(event)
    }

    pub(super) fn parse_flow_mapping_value(&mut self, empty: bool) -> Res<Event> {
        let mut token = self.peek_token()?;

        if empty {
            self.state = State::FlowMappingKey;

            return Ok(empty_scalar(token.start_mark));
        }

        if token.typ == TokenType::Value {
            self.skip_token();
            token = self.peek_token()?;

            if token.typ != TokenType::FlowEntry && token.typ != TokenType::FlowMappingEnd {
                self.states.push(State::FlowMappingKey);

                return self.parse_node(false, false);
            }
        }

        self.state = State::FlowMappingKey;

        Ok(empty_scalar(token.start_mark))
    }
}
