//! The node tree builder (`parser` in `decode.go`): turns events into [`Node`]s with their
//! comments, resolved tags and anchors.

use super::events::{Event, EventType};
use super::node::{Kind, Node};
use super::parser::Parser;
use super::resolve::{resolve, short_tag};
use super::scanner::Res;
use super::token::ScalarStyle;
use super::{Doc, YamlError};

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

impl Parser {
    /// Parses the first document, like `yaml.Unmarshal` into a `yaml.Node`.
    pub(super) fn load(mut self) -> Res<Doc> {
        self.expect(EventType::StreamStart)?;

        match self.peek()? {
            EventType::DocumentStart => {
                let root = self.document()?;

                self.doc.root = Some(root);
            }
            EventType::StreamEnd => {}
            _ => {
                return Err(YamlError::plain(
                    "internal error: attempted to parse unknown event",
                ));
            }
        }

        Ok(self.doc)
    }

    fn peek(&mut self) -> Res<EventType> {
        if self.event.is_none() {
            self.event = Some(self.next_event()?);
        }

        Ok(self.current().typ)
    }

    fn current(&self) -> &Event {
        self.event.as_ref().expect("an event is pending after peek")
    }

    fn expect(&mut self, expected: EventType) -> Res<()> {
        let found = self.peek()?;

        if found == EventType::StreamEnd {
            return Err(YamlError::plain(
                "attempted to go past the end of stream; corrupted value?",
            ));
        }

        if found != expected {
            return Err(YamlError::plain(&format!(
                "expected {expected:?} event but got {found:?}"
            )));
        }

        self.event = None;

        Ok(())
    }

    fn add_node(&mut self, kind: Kind, default_tag: &str, tag: &str, value: &str) -> usize {
        let mut node = Node::new(kind);
        let event = self.current();

        if !tag.is_empty() && tag != "!" {
            node.tag = short_tag(tag);
            node.style.tagged = true;
        } else if !default_tag.is_empty() {
            default_tag.clone_into(&mut node.tag);
        } else if kind == Kind::Scalar {
            node.tag = resolve("", value).map(|(tag, _)| tag).unwrap_or_default();
        }

        node.value = value.to_owned();
        node.line = event.start_mark.line + 1;
        node.column = event.start_mark.column + 1;
        node.head_comment = text(&event.head_comment);
        node.line_comment = text(&event.line_comment);
        node.foot_comment = text(&event.foot_comment);

        self.doc.add(node)
    }

    fn register_anchor(&mut self, id: usize) {
        let anchor = text(&self.current().anchor);

        if anchor.is_empty() {
            return;
        }

        self.doc.nodes[id].anchor.clone_from(&anchor);
        self.anchors.insert(anchor, id);
    }

    fn parse_child(&mut self, parent: usize) -> Res<usize> {
        let child = match self.peek()? {
            EventType::Scalar => self.scalar()?,
            EventType::Alias => self.alias()?,
            EventType::MappingStart => self.mapping()?,
            EventType::SequenceStart => self.sequence()?,
            _ => {
                return Err(YamlError::plain(
                    "internal error: attempted to parse unknown event",
                ));
            }
        };

        self.doc.nodes[parent].content.push(child);

        Ok(child)
    }

    fn document(&mut self) -> Res<usize> {
        let id = self.add_node(Kind::Document, "", "", "");

        self.expect(EventType::DocumentStart)?;
        self.parse_child(id)?;

        if self.peek()? == EventType::DocumentEnd {
            self.doc.nodes[id].foot_comment = text(&self.current().foot_comment);
        }

        self.expect(EventType::DocumentEnd)?;

        Ok(id)
    }

    fn alias(&mut self) -> Res<usize> {
        let value = text(&self.current().anchor);
        let id = self.add_node(Kind::Alias, "", "", &value);

        match self.anchors.get(&value) {
            Some(&target) => self.doc.nodes[id].alias = Some(target),
            None => {
                return Err(YamlError::plain(&format!(
                    "unknown anchor '{value}' referenced"
                )));
            }
        }

        self.expect(EventType::Alias)?;

        Ok(id)
    }

    fn scalar(&mut self) -> Res<usize> {
        let event = self.current();
        let value = text(&event.value);
        let tag = text(&event.tag);
        let style = event.style;
        let default_tag = match style {
            ScalarStyle::Plain if value == "<<" => "!!merge",
            ScalarStyle::Plain => "",
            _ => "!!str",
        };
        let id = self.add_node(Kind::Scalar, default_tag, &tag, &value);
        let node_style = &mut self.doc.nodes[id].style;

        node_style.double = style == ScalarStyle::Double;
        node_style.single = style == ScalarStyle::Single;
        node_style.literal = style == ScalarStyle::Literal;
        node_style.folded = style == ScalarStyle::Folded;

        self.register_anchor(id);
        self.expect(EventType::Scalar)?;

        Ok(id)
    }

    fn sequence(&mut self) -> Res<usize> {
        let tag = text(&self.current().tag);
        let flow = self.current().flow;
        let id = self.add_node(Kind::Sequence, "!!seq", &tag, "");

        self.doc.nodes[id].style.flow = flow;
        self.register_anchor(id);
        self.expect(EventType::SequenceStart)?;

        while self.peek()? != EventType::SequenceEnd {
            self.parse_child(id)?;
        }

        self.doc.nodes[id].line_comment = text(&self.current().line_comment);
        self.doc.nodes[id].foot_comment = text(&self.current().foot_comment);
        self.expect(EventType::SequenceEnd)?;

        Ok(id)
    }

    fn mapping(&mut self) -> Res<usize> {
        let tag = text(&self.current().tag);
        let flow = self.current().flow;
        let id = self.add_node(Kind::Mapping, "!!map", &tag, "");

        self.doc.nodes[id].style.flow = flow;
        self.register_anchor(id);
        self.expect(EventType::MappingStart)?;

        while self.peek()? != EventType::MappingEnd {
            let key = self.parse_child(id)?;
            let count = self.doc.nodes[id].content.len();

            if !flow && !self.doc.nodes[key].foot_comment.is_empty() && count > 2 {
                let previous_value = self.doc.nodes[id].content[count - 3];
                let foot = std::mem::take(&mut self.doc.nodes[key].foot_comment);

                self.doc.nodes[previous_value].foot_comment = foot;
            }

            let value = self.parse_child(id)?;

            if self.doc.nodes[key].foot_comment.is_empty()
                && !self.doc.nodes[value].foot_comment.is_empty()
            {
                let foot = std::mem::take(&mut self.doc.nodes[value].foot_comment);

                self.doc.nodes[key].foot_comment = foot;
            }
        }

        self.doc.nodes[id].line_comment = text(&self.current().line_comment);
        self.doc.nodes[id].foot_comment = text(&self.current().foot_comment);

        let count = self.doc.nodes[id].content.len();

        if !flow && !self.doc.nodes[id].foot_comment.is_empty() && count > 1 {
            let last_key = self.doc.nodes[id].content[count - 2];
            let foot = std::mem::take(&mut self.doc.nodes[id].foot_comment);

            self.doc.nodes[last_key].foot_comment = foot;
        }

        self.expect(EventType::MappingEnd)?;

        Ok(id)
    }
}
