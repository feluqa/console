//! A single terminal owner for the interactive page.

mod layout;
mod model;
pub(in crate::terminal) use model::FieldView;

use self::layout::{
    Page, Palette, draw_content, draw_footer, padded,
    regions,
};
use self::model::Content;
use crate::terminal::prompt::options::Confirm;
use crate::terminal::prompt::{
    Action, ConfirmField, Field,
};
use crate::{Error, Welcome};
use ::crossterm::cursor::{MoveTo, Show};
use ::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture,
    Event, KeyCode, KeyEvent, KeyEventKind,
    KeyModifiers, MouseEventKind,
};
use ::crossterm::terminal::{
    self as tty, Clear, ClearType,
    EnterAlternateScreen, LeaveAlternateScreen,
};
use ::ratatui::Terminal;
use ::ratatui::backend::CrosstermBackend;
use ::std::cell::RefCell;
#[cfg(feature = "graphics")]
use ::std::convert::From;
use ::std::io::{self, IsTerminal, Stderr};
use ::std::iter::Iterator;
use ::std::ops::Drop;
use ::std::option::Option::{self, None, Some};
use ::std::result::Result::{self, Err, Ok};
use ::std::string::{String, ToString};
use ::std::time::Duration;
use ::std::vec::Vec;

#[cfg(feature = "graphics")]
use super::graphics::{
    geometry::CellSize, render::Raster,
};

struct Screen {
    terminal: Terminal<CrosstermBackend<Stderr>>,
    welcome: Option<Welcome>,
    content: Vec<Content>,
    field: Option<FieldView>,
    menu: bool,
    can_go_back: bool,
    confirming: bool,
    scroll: usize,
    page_rows: usize,
    color: bool,
    #[cfg(feature = "graphics")]
    logo: Option<::image::DynamicImage>,
    #[cfg(feature = "graphics")]
    raster: Option<(u16, f64, Raster)>,
}

/// Guard ensures the TTY returns to its original mode.
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = tty::disable_raw_mode();
        let _ = ::crossterm::execute!(
            self.terminal
                .backend_mut(),
            DisableMouseCapture,
            LeaveAlternateScreen,
            Show
        );
    }
}

fn io_error(error: io::Error) -> Error {
    Error::failure(error.to_string())
}

impl Screen {
    fn new(
        welcome: Option<Welcome>,
    ) -> Result<Self, Error> {
        #[cfg(feature = "graphics")]
        let logo = welcome
            .and_then(|welcome| welcome.image)
            .map(::image::load_from_memory)
            .transpose()
            .map_err(|error| {
                Error::failure(error.to_string())
            })?;
        let color =
            super::colors(io::stderr().is_terminal());
        let backend =
            CrosstermBackend::new(io::stderr());
        let terminal =
            Terminal::new(backend).map_err(io_error)?;
        let mut screen = Self {
            terminal,
            welcome,
            content: Vec::new(),
            field: None,
            menu: true,
            can_go_back: false,
            confirming: false,
            scroll: 0,
            page_rows: 1,
            color,
            #[cfg(feature = "graphics")]
            logo,
            #[cfg(feature = "graphics")]
            raster: None,
        };
        tty::enable_raw_mode().map_err(io_error)?;
        ::crossterm::execute!(
            screen
                .terminal
                .backend_mut(),
            EnterAlternateScreen,
            EnableMouseCapture,
            Clear(ClearType::All),
            MoveTo(0, 0)
        )
        .map_err(io_error)?;
        Ok(screen)
    }

    fn draw(&mut self) -> Result<(), Error> {
        let palette = Palette::new(self.color);
        #[cfg(feature = "graphics")]
        let aspect = self
            .logo
            .as_ref()
            .map(|logo| {
                logo.height() as f64
                    / logo.width() as f64
            })
            .unwrap_or(1.0);
        #[cfg(not(feature = "graphics"))]
        let aspect = 1.0;
        #[cfg(feature = "graphics")]
        let ratio = CellSize::reported();
        #[cfg(not(feature = "graphics"))]
        let ratio = 2.0;
        #[cfg(feature = "graphics")]
        let mut image_error: Option<Error> = None;
        self.terminal
            .draw(|frame| {
                let area = frame.area();
                frame
                    .buffer_mut()
                    .set_style(
                        area,
                        palette.background,
                    );
                #[cfg(feature = "graphics")]
                let has_image = self.color
                    && self
                        .logo
                        .is_some();
                #[cfg(not(feature = "graphics"))]
                let has_image = false;
                let content = draw_footer(
                    frame,
                    padded(area),
                    self.field
                        .as_ref(),
                    self.menu,
                    self.can_go_back,
                    self.confirming,
                    palette,
                );
                let (image, body) = regions(
                    content, has_image, aspect, ratio,
                );
                #[cfg(feature = "graphics")]
                if let (Some(area), Some(logo)) =
                    (image, &self.logo)
                {
                    if self
                        .raster
                        .as_ref()
                        .is_none_or(
                            |(width, previous, _)| {
                                *width != area.width
                                    || *previous
                                        != ratio
                            },
                        )
                    {
                        match Raster::from_decoded(
                            logo,
                            usize::from(area.width),
                            ratio,
                        ) {
                            Ok(raster) => {
                                self.raster = Some((
                                    area.width, ratio,
                                    raster,
                                ))
                            }
                            Err(error) => {
                                image_error =
                                    Some(error)
                            }
                        }
                    }
                    if let Some((_, _, raster)) =
                        &self.raster
                    {
                        raster.draw(
                            frame.buffer_mut(),
                            area.x,
                            area.y,
                        );
                    }
                }
                #[cfg(not(feature = "graphics"))]
                let _ = image;
                let viewport = draw_content(
                    frame,
                    body,
                    Page {
                        welcome: self
                            .welcome
                            .as_ref(),
                        content: &self.content,
                        active: self
                            .field
                            .as_ref(),
                        menu: self.menu,
                        scroll: self.scroll,
                    },
                    palette,
                );
                self.scroll = viewport.offset;
                self.page_rows = if viewport.rows == 0 {
                    1
                } else {
                    viewport.rows
                };
            })
            .map_err(io_error)?;
        #[cfg(feature = "graphics")]
        if let Some(error) = image_error {
            return Err(error);
        }
        Ok(())
    }

    // The shared confirmation field leaves the original
    // field and its editing state untouched.
    fn confirm_exit(&mut self) -> Result<bool, Error> {
        let previous = self
            .field
            .take();
        let menu = self.menu;
        self.menu = false;
        self.confirming = true;
        let config = Confirm {
            label: "Do you want to exit?",
            default: false,
            hint: None,
        };
        let mut field = ConfirmField::new(config);
        let answer = loop {
            self.field = Some(field.snapshot(
                "Do you want to exit?",
                None,
            ));
            let key = match self.key() {
                Ok(key) => key,
                Err(error) => break Err(error),
            };
            if cancel(key) {
                continue;
            }
            if key.code == KeyCode::Esc {
                break Ok(false);
            }
            if let Action::Submit(answer) =
                field.key(key)
            {
                break Ok(answer);
            }
        };
        self.field = previous;
        self.menu = menu;
        self.confirming = false;
        answer
    }

    fn interaction_key(
        &mut self,
    ) -> Result<KeyEvent, Error> {
        loop {
            let key = self.key()?;
            if !cancel(key) {
                return Ok(key);
            }
            if self.confirm_exit()? {
                return Err(Error::cancelled(
                    "Cancelled",
                ));
            }
        }
    }

    fn key(&mut self) -> Result<KeyEvent, Error> {
        self.draw()?;
        loop {
            if !event::poll(Duration::from_millis(100))
                .map_err(io_error)?
            {
                // Do not repaint a settled screen.
                continue;
            }
            match event::read().map_err(io_error)? {
                Event::Resize(_, _) => self.draw()?,
                Event::Mouse(mouse) => {
                    let direction = match mouse.kind {
                        MouseEventKind::ScrollDown => {
                            KeyCode::Down
                        }
                        MouseEventKind::ScrollUp => {
                            KeyCode::Up
                        }
                        _ => continue,
                    };
                    if let Some(field) = &self.field {
                        if !field
                            .choices
                            .is_empty()
                        {
                            return Ok(KeyEvent::new(
                                direction,
                                KeyModifiers::NONE,
                            ));
                        }
                    } else {
                        self.scroll = if direction
                            == KeyCode::Down
                        {
                            self.scroll
                                .saturating_add(3)
                        } else {
                            self.scroll
                                .saturating_sub(3)
                        };
                        self.draw()?;
                    }
                }
                Event::Key(key)
                    if key.kind
                        != KeyEventKind::Release =>
                {
                    return Ok(key);
                }
                _ => {}
            }
        }
    }
}

::std::thread_local! {
    static SCREEN: RefCell<Option<Screen>> =
        const { RefCell::new(None) };
}

/// True only while the current thread owns its page.
pub(crate) fn active() -> bool {
    SCREEN.with(|slot| {
        slot.try_borrow()
            .is_ok_and(|slot| slot.is_some())
    })
}

/// One scope covers menu, command and completed page.
pub(crate) struct Scope;
impl Drop for Scope {
    fn drop(&mut self) {
        SCREEN.with(|slot| {
            let _screen = slot
                .borrow_mut()
                .take();
        });
    }
}

pub(crate) fn open(
    welcome: &Welcome,
) -> Result<Scope, Error> {
    let screen = Screen::new(Some(*welcome))?;
    SCREEN.with(|slot| {
        *slot.borrow_mut() = Some(screen);
    });
    Ok(Scope)
}

fn with<T>(
    action: impl ::std::ops::FnOnce(
        &mut Screen,
    ) -> Result<T, Error>,
) -> Result<T, Error> {
    SCREEN.with(|slot| {
        let mut slot = slot.borrow_mut();
        let screen = slot
            .as_mut()
            .ok_or_else(|| {
                Error::failure("No active screen")
            })?;
        action(screen)
    })
}

fn cancel(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c')
        && key
            .modifiers
            .contains(KeyModifiers::CONTROL)
}

/// Switch the current action while preserving identity.
pub(crate) fn choose(
    labels: &[&str],
) -> Result<usize, Error> {
    with(|screen| {
        screen
            .content
            .clear();
        screen.menu = true;
        screen.can_go_back = true;
        screen.scroll = 0;
        let mut index = 0;
        loop {
            let mut field = FieldView::new(
                "Get started",
                None,
                String::new(),
            );
            for (i, label) in labels
                .iter()
                .enumerate()
            {
                field.choice(
                    label,
                    i == index,
                    false,
                    false,
                );
            }
            screen.field = Some(field);
            let key = screen.interaction_key()?;
            match key.code {
                KeyCode::Enter => {
                    screen.field = None;
                    screen.menu = false;
                    screen.draw()?;
                    return Ok(index);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    index = (index + labels.len() - 1)
                        % labels.len();
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    index = (index + 1) % labels.len();
                }
                _ => {}
            }
        }
    })
}

/// Retain a completed command until the user dismisses it.
pub(crate) fn complete() -> Result<bool, Error> {
    with(|screen| {
        screen.field = None;
        screen.scroll = 0;
        loop {
            let key = screen.interaction_key()?;
            match key.code {
                KeyCode::Esc if screen.can_go_back => {
                    return Ok(true);
                }
                KeyCode::Char('q') | KeyCode::Enter => {
                    if screen.confirm_exit()? {
                        return Ok(false);
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    screen.scroll = screen
                        .scroll
                        .saturating_add(1);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    screen.scroll = screen
                        .scroll
                        .saturating_sub(1);
                }
                KeyCode::PageDown => {
                    screen.scroll = screen
                        .scroll
                        .saturating_add(
                            screen.page_rows,
                        );
                }
                KeyCode::PageUp => {
                    screen.scroll = screen
                        .scroll
                        .saturating_sub(
                            screen.page_rows,
                        );
                }
                KeyCode::Home => screen.scroll = 0,
                KeyCode::End => {
                    screen.scroll = usize::MAX
                }
                _ => {}
            }
        }
    })
}

/// Retain generated help for responsive semantic layout.
pub(crate) fn help(
    document: crate::command::HelpDocument,
) -> Result<(), Error> {
    with(|screen| {
        screen
            .content
            .push(Content::Help(document));
        screen.draw()
    })
}

/// Append semantic text, not terminal escape sequences.
pub(crate) fn append(text: &str) -> Result<(), Error> {
    with(|screen| {
        screen
            .content
            .push(Content::Text(text.to_string()));
        screen.draw()
    })
}

/// Retain diagnostics separately from command data.
pub(crate) fn status(
    text: &str,
    style: super::OutputStyle,
) -> Result<(), Error> {
    with(|screen| {
        screen
            .content
            .push(Content::Status(
                text.to_string(),
                style,
            ));
        screen.draw()
    })
}

/// Drive the same field state machine inside the page.
pub(in crate::terminal) fn field<F: Field>(
    label: &str,
    hint: Option<&str>,
    field: F,
) -> Result<F::Answer, Error> {
    if !active() {
        let standalone =
            !DIRECT.with(|direct| direct.get());
        let mut screen = Screen::new(None)?;
        screen.menu = false;
        SCREEN.with(|slot| {
            *slot.borrow_mut() = Some(screen);
        });
        if standalone {
            let _scope = Scope;
            return field_in_screen(label, hint, field);
        }
    }
    field_in_screen(label, hint, field)
}

fn field_in_screen<F: Field>(
    label: &str,
    hint: Option<&str>,
    mut field: F,
) -> Result<F::Answer, Error> {
    with(|screen| {
        let mut error = None;
        loop {
            let mut view = field.snapshot(label, hint);
            view.error = error.take();
            screen.field = Some(view);
            let key = screen.interaction_key()?;
            if key.code == KeyCode::Esc
                && screen.can_go_back
            {
                return Err(Error::back_to_menu());
            }
            match field.key(key) {
                Action::Edit => {}
                Action::Invalid(message) => {
                    error = Some(message)
                }
                Action::Submit(answer) => {
                    let view = field
                        .snapshot(label, hint)
                        .complete();
                    screen
                        .content
                        .push(Content::Field(view));
                    screen.field = None;
                    screen.draw()?;
                    return Ok(answer);
                }
            }
        }
    })
}

/// Temporarily return control to a native subprocess.
pub(crate) fn handoff<T>(
    action: impl ::std::ops::FnOnce() -> Result<T, Error>,
) -> Result<T, Error> {
    let screen = SCREEN.with(|slot| {
        slot.borrow_mut()
            .take()
    });
    let Some(mut screen) = screen else {
        return action();
    };
    tty::disable_raw_mode().map_err(io_error)?;
    ::crossterm::execute!(
        screen
            .terminal
            .backend_mut(),
        DisableMouseCapture,
        LeaveAlternateScreen,
        Show
    )
    .map_err(io_error)?;
    let result = action();
    tty::enable_raw_mode().map_err(io_error)?;
    ::crossterm::execute!(
        screen
            .terminal
            .backend_mut(),
        EnterAlternateScreen,
        EnableMouseCapture,
        Clear(ClearType::All),
        MoveTo(0, 0)
    )
    .map_err(io_error)?;
    screen.terminal = Terminal::new(
        CrosstermBackend::new(io::stderr()),
    )
    .map_err(io_error)?;
    screen.draw()?;
    SCREEN.with(|slot| {
        *slot.borrow_mut() = Some(screen);
    });
    result
}

/// Begin a direct interactive action in the same page
/// engine used by welcome navigation.
pub(crate) fn page<T>(
    welcome: &Welcome,
    operation: impl ::std::ops::FnOnce() -> Result<T, Error>,
) -> Result<T, Error> {
    if active() {
        return operation();
    }
    let _scope = open(welcome)?;
    with(|screen| {
        screen.menu = false;
        Ok(())
    })?;
    let answer = operation()?;
    let _return_to_menu = complete()?;
    Ok(answer)
}

::std::thread_local! {
    static DIRECT: ::std::cell::Cell<bool> =
        const { ::std::cell::Cell::new(false) };
}

/// A direct command opens its page only when it asks
/// its first interactive question.
pub(crate) fn command<T>(
    run: impl ::std::ops::FnOnce() -> Result<T, Error>,
) -> Result<T, Error> {
    if active() {
        return run();
    }
    DIRECT.with(|direct| direct.set(true));
    struct Direct;
    impl Drop for Direct {
        fn drop(&mut self) {
            DIRECT.with(|direct| direct.set(false));
            SCREEN.with(|slot| {
                let _screen = slot
                    .borrow_mut()
                    .take();
            });
        }
    }
    let _direct = Direct;
    let result = run();
    let screen = SCREEN.with(|slot| {
        slot.borrow_mut()
            .take()
    });
    if let Some(mut screen) = screen {
        let content =
            ::std::mem::take(&mut screen.content);
        ::std::mem::drop(screen);
        // Preserve command output in the normal scrollback.
        for item in content {
            match item {
                Content::Text(text) => {
                    super::output(&text)?
                }
                Content::Help(document) => document
                    .write(
                        &mut io::stdout().lock(),
                        super::columns(),
                    )
                    .map_err(io_error)?,
                Content::Status(text, style) => {
                    super::echo(&text, style)
                }
                Content::Field(_) => {}
            }
        }
    }
    result
}
