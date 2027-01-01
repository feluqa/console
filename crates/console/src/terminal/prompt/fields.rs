//! Text, selection and confirmation state machines.

use super::options::{
    Confirm, MultiSelect, Select, TextInput,
};
use super::session::{Action, Field};
use super::theme::PromptTheme;
use crate::cliclack::{
    StringCursor, Theme, ThemeState,
};
use crate::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers,
};
use ::std::clone::Clone;
use ::std::default::Default;
use ::std::iter::Iterator;
use ::std::matches;
use ::std::option::Option::Some;
use ::std::string::{String, ToString};
use ::std::vec::Vec;

/// A line of text and its original input configuration.
pub(super) struct TextField<'a> {
    pub(super) config: TextInput<'a>,
    cursor: StringCursor,
}

impl<'a> TextField<'a> {
    pub(super) fn new(config: TextInput<'a>) -> Self {
        Self {
            config,
            cursor: StringCursor::default(),
        }
    }
}

impl Field for TextField<'_> {
    type Answer = String;

    fn body(
        &self,
        theme: &PromptTheme,
        state: &ThemeState,
    ) -> String {
        if self
            .cursor
            .is_empty()
            && matches!(
                state,
                ThemeState::Active
                    | ThemeState::Error(_)
            )
            && let Some(value) = self
                .config
                .placeholder
                .or(self
                    .config
                    .default)
        {
            let mut placeholder =
                StringCursor::default();
            placeholder.extend(value);
            return theme.format_placeholder(
                state,
                &placeholder,
            );
        }
        theme.format_input(state, &self.cursor)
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
                        .to_string(),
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

    fn body(
        &self,
        theme: &PromptTheme,
        state: &ThemeState,
    ) -> String {
        self.config
            .options
            .iter()
            .enumerate()
            .map(|(index, label)| {
                theme.format_select_item(
                    state,
                    index == self.current,
                    label,
                    "",
                )
            })
            .collect()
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
pub(super) struct ConfirmField {
    selected: bool,
}
impl ConfirmField {
    pub(super) fn new(config: Confirm<'_>) -> Self {
        Self {
            selected: config.default,
        }
    }
}
impl Field for ConfirmField {
    type Answer = bool;
    fn body(
        &self,
        theme: &PromptTheme,
        state: &ThemeState,
    ) -> String {
        theme.format_confirm(state, self.selected)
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
    fn body(
        &self,
        theme: &PromptTheme,
        state: &ThemeState,
    ) -> String {
        self.config
            .options
            .iter()
            .enumerate()
            .map(|(index, label)| {
                theme.format_multiselect_item(
                    state,
                    self.selected
                        .contains(&index),
                    index == self.current,
                    label,
                    "",
                )
            })
            .collect()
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
