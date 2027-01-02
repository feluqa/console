//! Text, selection and confirmation state machines.

use super::editor::Editor;
use super::options::{
    Confirm, MultiSelect, Select, TextInput,
};
use super::{Action, Field};
use crate::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers,
};
use crate::terminal::screen::FieldView;
use ::std::clone::Clone;
use ::std::default::Default;
use ::std::iter::Iterator;
use ::std::option::Option::{self, Some};
use ::std::string::{String, ToString};
use ::std::vec::Vec;

/// A line of text and its original input configuration.
pub(super) struct TextField<'a> {
    pub(super) config: TextInput<'a>,
    cursor: Editor,
}

impl<'a> TextField<'a> {
    pub(super) fn new(config: TextInput<'a>) -> Self {
        Self {
            config,
            cursor: Editor::default(),
        }
    }
}

impl Field for TextField<'_> {
    type Answer = String;

    fn snapshot(
        &self,
        label: &str,
        hint: Option<&str>,
    ) -> FieldView {
        let mut view = FieldView::new(
            label,
            hint,
            self.cursor
                .value(),
        );
        if self
            .cursor
            .is_empty()
        {
            view.value = self
                .config
                .placeholder
                .or(self
                    .config
                    .default)
                .unwrap_or("")
                .to_string();
        }
        view.cursor = Some(
            self.cursor
                .position(),
        );
        view
    }

    fn key(&mut self, key: KeyEvent) -> Action<String> {
        let control = key
            .modifiers
            .contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter => {
                if self
                    .cursor
                    .is_empty()
                    && let Some(value) = self
                        .config
                        .default
                {
                    self.cursor
                        .extend(value);
                }
                if self
                    .config
                    .required
                    && self
                        .cursor
                        .is_empty()
                {
                    return Action::Invalid(
                        "Input required".to_string(),
                    );
                }
                return Action::Submit(
                    self.cursor
                        .value(),
                );
            }
            KeyCode::Char('a') if control => self
                .cursor
                .move_home(),
            KeyCode::Char('e') if control => self
                .cursor
                .move_end(),
            KeyCode::Char(value) if !control => self
                .cursor
                .insert(value),
            KeyCode::Backspace if control => self
                .cursor
                .delete_word_to_the_left(),
            KeyCode::Backspace => self
                .cursor
                .delete_left(),
            KeyCode::Delete => self
                .cursor
                .delete_right(),
            KeyCode::Left if control => self
                .cursor
                .move_left_by_word(),
            KeyCode::Right if control => self
                .cursor
                .move_right_by_word(),
            KeyCode::Left => self
                .cursor
                .move_left(),
            KeyCode::Right => self
                .cursor
                .move_right(),
            KeyCode::Home => self
                .cursor
                .move_home(),
            KeyCode::End => self
                .cursor
                .move_end(),
            _ => {}
        }
        Action::Edit
    }
}

/// One choice, with wrapping arrow navigation.
pub(super) struct SelectField<'a> {
    pub(super) config: Select<'a>,
    current: usize,
}

impl<'a> SelectField<'a> {
    pub(super) fn new(config: Select<'a>) -> Self {
        let current = config.default;
        Self { config, current }
    }
}

fn navigate(
    index: usize,
    total: usize,
    key: KeyCode,
) -> usize {
    match key {
        KeyCode::Up
        | KeyCode::Left
        | KeyCode::Char('k') => {
            (index + total - 1) % total
        }
        KeyCode::Down
        | KeyCode::Right
        | KeyCode::Char('j') => (index + 1) % total,
        _ => index,
    }
}

impl Field for SelectField<'_> {
    type Answer = usize;

    fn snapshot(
        &self,
        label: &str,
        hint: Option<&str>,
    ) -> FieldView {
        let mut view = FieldView::new(
            label,
            hint,
            self.config
                .options[self.current]
                .to_string(),
        );
        for (i, value) in self
            .config
            .options
            .iter()
            .enumerate()
        {
            view.choice(
                value,
                i == self.current,
                i == self.current,
                false,
            );
        }
        for value in self
            .config
            .disabled
        {
            view.choice(value, false, false, true);
        }
        view
    }

    fn key(&mut self, key: KeyEvent) -> Action<usize> {
        if key.code == KeyCode::Enter {
            return Action::Submit(self.current);
        }
        self.current = navigate(
            self.current,
            self.config
                .options
                .len(),
            key.code,
        );
        Action::Edit
    }
}

/// A yes/no question with a typed boolean answer.
pub(in crate::terminal) struct ConfirmField {
    selected: bool,
}
impl ConfirmField {
    pub(in crate::terminal) fn new(
        config: Confirm<'_>,
    ) -> Self {
        Self {
            selected: config.default,
        }
    }
}
impl Field for ConfirmField {
    type Answer = bool;
    fn snapshot(
        &self,
        label: &str,
        hint: Option<&str>,
    ) -> FieldView {
        let mut view = FieldView::new(
            label,
            hint,
            if self.selected { "Yes" } else { "No" }
                .to_string(),
        );
        view.choice(
            "Yes",
            self.selected,
            self.selected,
            false,
        );
        view.choice(
            "No",
            !self.selected,
            !self.selected,
            false,
        );
        view
    }

    fn key(&mut self, key: KeyEvent) -> Action<bool> {
        match key.code {
            KeyCode::Char('y' | 'Y') => {
                self.selected = true
            }
            KeyCode::Char('n' | 'N') => {
                self.selected = false
            }
            KeyCode::Left
            | KeyCode::Right
            | KeyCode::Up
            | KeyCode::Down => {
                self.selected = !self.selected;
                return Action::Edit;
            }
            KeyCode::Enter => {}
            _ => return Action::Edit,
        }
        Action::Submit(self.selected)
    }
}

/// Multiple independent selections.
pub(super) struct MultiField<'a> {
    pub(super) config: MultiSelect<'a>,
    current: usize,
    selected: Vec<usize>,
}
impl<'a> MultiField<'a> {
    pub(super) fn new(config: MultiSelect<'a>) -> Self {
        let selected = config
            .defaults
            .to_vec();
        Self {
            config,
            current: 0,
            selected,
        }
    }
}
impl Field for MultiField<'_> {
    type Answer = Vec<usize>;
    fn snapshot(
        &self,
        label: &str,
        hint: Option<&str>,
    ) -> FieldView {
        let answer = self
            .selected
            .iter()
            .map(|index| {
                self.config
                    .options[*index]
            })
            .collect::<Vec<_>>()
            .join(", ");
        let mut view =
            FieldView::new(label, hint, answer);
        view.multiple = true;
        for (i, value) in self
            .config
            .options
            .iter()
            .enumerate()
        {
            view.choice(
                value,
                i == self.current,
                self.selected
                    .contains(&i),
                false,
            );
        }
        view
    }

    fn key(
        &mut self,
        key: KeyEvent,
    ) -> Action<Vec<usize>> {
        match key.code {
            KeyCode::Enter => {
                self.selected
                    .sort_unstable();
                return Action::Submit(
                    self.selected
                        .clone(),
                );
            }
            KeyCode::Char(' ') => {
                if let Some(index) = self
                    .selected
                    .iter()
                    .position(|index| {
                        *index == self.current
                    })
                {
                    self.selected
                        .remove(index);
                } else {
                    self.selected
                        .push(self.current);
                }
            }
            _ => {
                self.current = navigate(
                    self.current,
                    self.config
                        .options
                        .len(),
                    key.code,
                )
            }
        }
        Action::Edit
    }
}
