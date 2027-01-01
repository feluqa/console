//! Grapheme-safe single-line editing state.

use ::std::default::Default;
use ::std::iter::{DoubleEndedIterator, Iterator};
use ::std::string::{String, ToString};
use ::unicode_segmentation::UnicodeSegmentation;

#[derive(Default)]
pub(super) struct Editor {
    value: String,
    cursor: usize,
}

impl Editor {
    pub(super) fn is_empty(&self) -> bool {
        self.value
            .is_empty()
    }

    pub(super) fn value(&self) -> String {
        self.value
            .to_string()
    }

    pub(super) fn position(&self) -> usize {
        self.cursor
    }

    pub(super) fn extend(&mut self, text: &str) {
        self.value
            .insert_str(self.cursor, text);
        self.cursor += text.len();
    }

    pub(super) fn insert(&mut self, ch: char) {
        self.value
            .insert(self.cursor, ch);
        self.cursor += ch.len_utf8();
    }

    pub(super) fn move_left(&mut self) {
        self.cursor = self.value[..self.cursor]
            .grapheme_indices(true)
            .next_back()
            .map(|(index, _)| index)
            .unwrap_or(0);
    }

    pub(super) fn move_right(&mut self) {
        if let ::std::option::Option::Some(grapheme) =
            self.value[self.cursor..]
                .graphemes(true)
                .next()
        {
            self.cursor += grapheme.len();
        }
    }

    pub(super) fn move_home(&mut self) {
        self.cursor = 0;
    }

    pub(super) fn move_end(&mut self) {
        self.cursor = self
            .value
            .len();
    }

    pub(super) fn delete_left(&mut self) {
        let end = self.cursor;
        self.move_left();
        self.value
            .drain(self.cursor..end);
    }

    pub(super) fn delete_right(&mut self) {
        let start = self.cursor;
        self.move_right();
        self.value
            .drain(start..self.cursor);
        self.cursor = start;
    }

    pub(super) fn move_left_by_word(&mut self) {
        let before = &self.value[..self.cursor];
        let trimmed = before.trim_end();
        self.cursor = trimmed
            .rfind(char::is_whitespace)
            .map(|index| {
                index
                    + trimmed[index..]
                        .chars()
                        .next()
                        .map(char::len_utf8)
                        .unwrap_or(0)
            })
            .unwrap_or(0);
    }

    pub(super) fn move_right_by_word(&mut self) {
        let after = &self.value[self.cursor..];
        let trimmed = after.trim_start();
        self.cursor += after.len() - trimmed.len()
            + trimmed
                .find(char::is_whitespace)
                .unwrap_or(trimmed.len());
    }

    pub(super) fn delete_word_to_the_left(&mut self) {
        let end = self.cursor;
        self.move_left_by_word();
        self.value
            .drain(self.cursor..end);
    }
}

#[cfg(test)]
mod tests {
    use super::Editor;
    use ::std::assert_eq;
    use ::std::default::Default;

    #[test]
    fn editing_preserves_grapheme_boundaries() {
        let mut editor = Editor::default();
        editor.extend("ae\u{301}界");
        editor.move_left();
        editor.delete_left();
        editor.insert('b');
        assert_eq!(editor.value(), "ab界");
    }
}
