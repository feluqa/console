//! Layout and drawing of a complete logical page.

use super::model::{Content, FieldView};
use crate::Welcome;
use ::ratatui::Frame;
use ::ratatui::layout::Rect;
use ::ratatui::style::{Color, Modifier, Style};
use ::ratatui::text::{Line, Span};
use ::ratatui::widgets::Paragraph;
use ::std::cmp::Ord;
use ::std::convert::From;
use ::std::default::Default;
use ::std::format;
use ::std::iter::{IntoIterator, Iterator};
use ::std::option::Option::{self, None, Some};
use ::std::string::{String, ToString};
use ::std::vec::Vec;
use ::unicode_segmentation::UnicodeSegmentation;
use ::unicode_width::UnicodeWidthStr;

/// Allocate bounded image and text regions, considering
/// both physical terminal dimensions.
pub(super) fn regions(
    area: Rect,
    image: bool,
    aspect: f64,
    ratio: f64,
) -> (Option<Rect>, Rect) {
    let w = area.width;
    let h = area.height;
    let side = w >= 64 && h >= 12;
    let max_width = if side {
        (w / 2).min(56)
    } else {
        w.saturating_sub(2)
            .min(36)
    };
    let max_rows = if side {
        h.saturating_sub(2)
    } else {
        h.saturating_sub(13)
            .min(h / 3)
    };
    let width = max_width.min(
        ((f64::from(max_rows) * ratio / aspect).floor())
            as u16,
    );
    if !image || width < 8 {
        return (None, area);
    }
    let height = ((f64::from(width) * aspect / ratio)
        .round() as u16)
        .max(1);
    if side {
        let left =
            Rect::new(area.x, area.y, width, height);
        let gap = width + 4;
        return (
            Some(left),
            Rect::new(
                area.x + gap,
                area.y,
                w.saturating_sub(gap),
                h,
            ),
        );
    }
    let left = Rect::new(
        area.x + (w - width) / 2,
        area.y,
        width,
        height,
    );
    let top = height + 1;
    (
        Some(left),
        Rect::new(
            area.x,
            area.y + top,
            w,
            h.saturating_sub(top),
        ),
    )
}

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub(super) background: Style,
    accent: Style,
    heading: Style,
    muted: Style,
    green: Style,
    warning: Style,
    error: Style,
    plain: Style,
}

impl Palette {
    pub(super) fn new(color: bool) -> Self {
        let tone = |rgb| {
            if color {
                Style::default().fg(rgb)
            } else {
                Style::default()
            }
        };
        Self {
            background: if color {
                Style::default()
                    .bg(Color::Rgb(13, 17, 23))
            } else {
                Style::default()
            },
            accent: tone(Color::Rgb(40, 200, 184)),
            heading: tone(Color::Rgb(80, 175, 222)),
            muted: tone(Color::Rgb(165, 170, 178)),
            green: tone(Color::Rgb(75, 205, 130)),
            warning: tone(Color::Rgb(245, 190, 76)),
            error: tone(Color::Rgb(241, 111, 111)),
            plain: tone(Color::Rgb(230, 237, 243)),
        }
    }
}

/// Split by visible terminal cells, including long words.
fn wrap(text: &str, width: usize) -> Vec<String> {
    use ::unicode_width::UnicodeWidthChar;
    let mut rows = Vec::new();
    for line in text.split('\n') {
        let mut row = String::new();
        let mut used = 0;
        for ch in line.chars() {
            if ch.is_control() {
                continue;
            }
            let cells = ch
                .width()
                .unwrap_or(0);
            if cells > width {
                continue;
            }
            if used + cells > width {
                rows.push(row);
                row = String::new();
                used = 0;
            }
            row.push(ch);
            used += cells;
        }
        rows.push(row);
    }
    rows
}

fn styled(
    text: &str,
    width: usize,
    style: Style,
    rows: &mut Vec<Line<'static>>,
) {
    for part in wrap(text, width) {
        rows.push(Line::styled(part, style));
    }
}

/// Draw the identity and reserve space for the action.
fn identity(
    welcome: &Welcome,
    width: usize,
    height: usize,
    colors: Palette,
) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    if height < 6 {
        return rows;
    }
    styled(
        welcome.title,
        width,
        colors.accent,
        &mut rows,
    );
    if height < 11 {
        return rows;
    }
    styled(
        welcome.subtitle,
        width,
        colors.plain,
        &mut rows,
    );
    rows.push(Line::default());
    for (label, value) in welcome.details {
        if rows.len() + 6 >= height {
            break;
        }
        let text = format!("{label:<14}{value}");
        styled(&text, width, colors.muted, &mut rows);
    }
    rows.push(Line::default());
    rows
}

/// A single cursor is represented by its reversed cell.
fn edit_line(
    field: &FieldView,
    width: usize,
    colors: Palette,
) -> Line<'static> {
    let Some(cursor) = field.cursor else {
        return Line::raw(
            field
                .value
                .to_string(),
        );
    };
    let cursor = cursor.min(
        field
            .value
            .len(),
    );
    let (before, after) = field
        .value
        .split_at(cursor);
    let mut left = before;
    while left.width() >= width.max(1) {
        let ch = left
            .chars()
            .next()
            .unwrap_or(' ');
        left = &left[ch.len_utf8()..];
    }
    let head = after
        .graphemes(true)
        .next()
        .unwrap_or(" ");
    let tail = if after.is_empty() {
        ""
    } else {
        &after[head.len()..]
    };
    let mut spans = Vec::new();
    spans.push(Span::raw(left.to_string()));
    spans.push(Span::styled(
        head.to_string(),
        colors
            .plain
            .add_modifier(Modifier::REVERSED),
    ));
    let available = width.saturating_sub(
        left.width()
            + head
                .to_string()
                .width(),
    );
    spans.push(Span::raw(
        wrap(tail, available)
            .into_iter()
            .next()
            .unwrap_or_default(),
    ));
    Line::from(spans)
}

/// Add an input snapshot; return the focused row.
fn field_lines(
    field: &FieldView,
    width: usize,
    colors: Palette,
    connected: bool,
    rows: &mut Vec<Line<'static>>,
) -> usize {
    let mark = if field.accepted { "+" } else { "*" };
    let border = if ::std::env::var_os("FELUQA_ASCII")
        .is_some()
        || ::std::env::var_os("NO_COLOR").is_some()
    {
        ("|", "-", "+", "+", "+")
    } else {
        ("│", "─", "╮", "╰", "╯")
    };
    let inner = width
        .saturating_sub(4)
        .max(1);
    let title = format!("{mark}  {} ", field.label);
    let title = wrap(
        &title,
        width
            .saturating_sub(1)
            .max(1),
    )
    .into_iter()
    .next()
    .unwrap_or_default();
    let header = format!(
        "{title}{}{}",
        border
            .1
            .repeat(
                width.saturating_sub(title.width() + 1)
            ),
        border.2,
    );
    rows.push(Line::styled(
        header,
        if field.accepted {
            colors.green
        } else {
            colors.accent
        },
    ));
    let mut focus = rows.len();
    let mut body = Vec::new();
    if field.accepted {
        styled(
            &field.value,
            inner,
            colors.plain,
            &mut body,
        );
    } else if field
        .choices
        .is_empty()
    {
        body.push(edit_line(field, inner, colors));
    } else {
        for choice in &field.choices {
            if choice.focused {
                focus = rows.len() + body.len();
            }
            let marker = if choice.disabled {
                "  (-)"
            } else if choice.focused && choice.checked {
                "> (*)"
            } else if choice.focused {
                "> ( )"
            } else if choice.checked {
                "  (*)"
            } else {
                "  ( )"
            };
            let line =
                format!("{marker} {}", choice.label);
            let style = if choice.disabled {
                colors.muted
            } else if choice.focused {
                colors.accent
            } else {
                colors.plain
            };
            styled(&line, inner, style, &mut body);
        }
    }
    if let Some(hint) = &field.hint {
        styled(hint, inner, colors.muted, &mut body);
    }
    if let Some(error) = &field.error {
        styled(error, inner, colors.warning, &mut body);
    }
    for line in body {
        let content_width = line
            .width()
            .min(inner);
        let mut spans = Vec::new();
        spans
            .push(Span::styled(border.0, colors.muted));
        spans.push(Span::raw("  "));
        // Paragraph clips a long value, so never append a
        // boundary beyond the allocated cell width.
        for span in line.spans {
            spans.push(span);
        }
        spans.push(Span::raw(" ".repeat(
            inner.saturating_sub(content_width),
        )));
        spans
            .push(Span::styled(border.0, colors.muted));
        rows.push(Line::from(spans));
    }
    let corner = if connected && border.0 != "|" {
        "├"
    } else {
        border.3
    };
    rows.push(Line::styled(
        format!(
            "{corner}{}{}",
            border
                .1
                .repeat(width.saturating_sub(2)),
            border.4
        ),
        colors.muted,
    ));
    if connected {
        rows.push(Line::styled(border.0, colors.muted));
    }
    focus
}

/// Give the entire page room without clipping small terminals.
pub(super) fn padded(area: Rect) -> Rect {
    let horizontal =
        if area.width >= 16 { 2 } else { 0 };
    let vertical = if area.height >= 8 { 1 } else { 0 };
    Rect::new(
        area.x + horizontal,
        area.y + vertical,
        area.width
            .saturating_sub(horizontal * 2),
        area.height
            .saturating_sub(vertical * 2),
    )
}

/// Draw a full-width shortcut bar, reserving its rows.
pub(super) fn draw_footer(
    frame: &mut Frame<'_>,
    area: Rect,
    active: Option<&FieldView>,
    menu: bool,
    can_go_back: bool,
    confirming: bool,
    palette: Palette,
) -> Rect {
    if area.height < 3 || area.width < 8 {
        return area;
    }
    let mut hints = Vec::new();
    if confirming {
        hints.extend_from_slice(&[
            ("Up/Down", "Choose"),
            ("Enter", "Confirm"),
            ("Esc", "Stay"),
        ]);
    } else if let Some(field) = active {
        if field
            .cursor
            .is_some()
        {
            hints.push(("Left/Right", "Move"));
        } else {
            hints.push(("Up/Down", "Navigate"));
        }
        if field.multiple {
            hints.push(("Space", "Toggle"));
        }
        hints.push((
            "Enter",
            if menu { "Select" } else { "Confirm" },
        ));
        if can_go_back && !menu {
            hints.push(("Esc", "Back"));
        }
        hints.push(("Ctrl+C", "Cancel"));
    } else {
        hints.extend_from_slice(&[
            ("Up/Down", "Scroll"),
            ("Wheel", "Scroll"),
            ("PgUp/PgDn", "Page"),
            ("Home/End", "Jump"),
        ]);
        if can_go_back {
            hints.push(("Esc", "Back"));
        }
        hints.extend_from_slice(&[
            ("q/Enter", "Quit"),
            ("Ctrl+C", "Exit"),
        ]);
    }
    let width = usize::from(area.width);
    let max_rows =
        usize::from((area.height / 3).clamp(1, 4));
    let mut rows = Vec::new();
    let mut spans = Vec::new();
    let mut used = 0;
    for (key, label) in hints {
        let size = key.len() + 1 + label.len();
        if !spans.is_empty() && used + 3 + size > width
        {
            rows.push(Line::from(::std::mem::take(
                &mut spans,
            )));
            used = 0;
            if rows.len() == max_rows {
                break;
            }
        }
        if !spans.is_empty() {
            spans.push(Span::raw("   "));
            used += 3;
        }
        spans.push(Span::styled(
            key,
            palette
                .plain
                .add_modifier(Modifier::REVERSED),
        ));
        used += key.len();
        if used + 1 + label.len() <= width {
            spans.push(Span::raw(" "));
            spans.push(Span::styled(
                label,
                palette.plain,
            ));
            used += 1 + label.len();
        }
    }
    if !spans.is_empty() && rows.len() < max_rows {
        rows.push(Line::from(spans));
    }
    let height = rows.len() as u16;
    frame.render_widget(
        Paragraph::new(rows),
        Rect::new(
            area.x,
            area.bottom()
                .saturating_sub(height),
            area.width,
            height,
        ),
    );
    let gap =
        if area.height > height + 3 { 1 } else { 0 };
    Rect::new(
        area.x,
        area.y,
        area.width,
        area.height
            .saturating_sub(height + gap),
    )
}

/// Data needed to compose the active content column.
pub(super) struct Page<'a> {
    pub(super) welcome: Option<&'a Welcome>,
    pub(super) content: &'a [Content],
    pub(super) active: Option<&'a FieldView>,
    pub(super) menu: bool,
    pub(super) scroll: usize,
}

/// Measured viewport after the layout has been clamped.
pub(super) struct Viewport {
    pub(super) offset: usize,
    pub(super) rows: usize,
}

/// Render the current action inside its allocated area.
pub(super) fn draw_content(
    frame: &mut Frame<'_>,
    area: Rect,
    page: Page<'_>,
    palette: Palette,
) -> Viewport {
    let Page {
        welcome,
        content,
        active,
        menu,
        scroll,
    } = page;
    if area.width == 0 || area.height == 0 {
        return Viewport {
            offset: scroll,
            rows: 0,
        };
    }
    if area.height <= 2 || area.width < 8 {
        frame.render_widget(
            Paragraph::new("Resize terminal"),
            area,
        );
        return Viewport {
            offset: scroll,
            rows: 0,
        };
    }
    let width = usize::from(area.width);
    let height = usize::from(area.height);
    let mut rows = Vec::new();
    if let Some(welcome) = welcome {
        rows =
            identity(welcome, width, height, palette);
    }
    let mut focus = rows.len();
    if menu {
        if let Some(field) = active {
            styled(
                &field.label,
                width,
                palette.accent,
                &mut rows,
            );
            for choice in &field.choices {
                if choice.focused {
                    focus = rows.len();
                }
                let prefix = if choice.focused {
                    "> "
                } else {
                    "  "
                };
                styled(
                    &format!(
                        "{prefix}{}",
                        choice.label
                    ),
                    width,
                    if choice.focused {
                        palette.green
                    } else {
                        palette.plain
                    },
                    &mut rows,
                );
            }
        }
    } else {
        for (i, entry) in content
            .iter()
            .enumerate()
        {
            match entry {
                Content::Text(text) => styled(
                    text,
                    width,
                    palette.plain,
                    &mut rows,
                ),
                Content::Help(document) => {
                    for line in document.render(width) {
                        let spans = line.into_iter().map(|part| {
                            let style = match part.color {
                                Some(crate::terminal::Color::Accent) => palette.heading,
                                Some(crate::terminal::Color::Cyan) => palette.accent,
                                _ => palette.plain,
                            };
                            Span::styled(part.text, style)
                        }).collect::<Vec<_>>();
                        rows.push(Line::from(spans));
                    }
                }
                Content::Status(text, style) => {
                    use crate::terminal::OutputStyle;
                    let (mark, tone) = match style {
                        OutputStyle::Info => {
                            ("[i]", palette.accent)
                        }
                        OutputStyle::Success => {
                            ("[OK]", palette.green)
                        }
                        OutputStyle::Warning => {
                            ("[!]", palette.warning)
                        }
                        OutputStyle::Error => {
                            ("[X]", palette.error)
                        }
                        OutputStyle::Plain => {
                            ("", palette.plain)
                        }
                    };
                    styled(
                        &format!("{mark} {text}"),
                        width,
                        tone,
                        &mut rows,
                    );
                }
                Content::Field(field) => {
                    let connected = ::std::matches!(
                        content.get(i + 1),
                        Some(Content::Field(_))
                    ) || (i + 1
                        == content.len()
                        && active.is_some());
                    field_lines(
                        field, width, palette,
                        connected, &mut rows,
                    );
                }
            }
        }
        if let Some(field) = active {
            focus = field_lines(
                field, width, palette, false, &mut rows,
            );
        }
    }
    let visible = height;
    let max_scroll = rows
        .len()
        .saturating_sub(visible);
    let start = if active.is_some() {
        focus
            .saturating_sub(visible.saturating_sub(2))
            .min(max_scroll)
    } else {
        scroll.min(max_scroll)
    };
    let body = rows
        .into_iter()
        .skip(start)
        .take(visible)
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(body),
        Rect::new(
            area.x,
            area.y,
            area.width,
            visible as u16,
        ),
    );
    Viewport {
        offset: if active.is_some() {
            scroll
        } else {
            start
        },
        rows: visible,
    }
}

#[cfg(test)]
mod tests {
    use super::regions;
    use ::ratatui::layout::Rect;
    use ::std::assert;

    #[test]
    fn every_region_fits_terminal() {
        for width in 1..=160 {
            for height in 1..=60 {
                let area =
                    Rect::new(0, 0, width, height);
                let (logo, body) =
                    regions(area, true, 1.0, 2.0);
                assert!(body.right() <= area.right());
                assert!(body.bottom() <= area.bottom());
                if let ::std::option::Option::Some(
                    logo,
                ) = logo
                {
                    assert!(
                        logo.right() <= area.right()
                    );
                    assert!(
                        logo.bottom() <= area.bottom()
                    );
                    assert!(
                        logo.width
                            .abs_diff(logo.height * 2)
                            <= 1
                    );
                    assert!(
                        logo.right() <= body.x
                            || logo.bottom() <= body.y
                    );
                }
            }
        }
    }

    #[test]
    fn document_and_answers_remain_in_content_region() {
        use super::{Palette, draw_content};
        use crate::Welcome;
        use crate::terminal::screen::model::{
            Content, FieldView,
        };
        use ::ratatui::Terminal;
        use ::ratatui::backend::TestBackend;
        use ::std::iter::Iterator;
        use ::std::option::Option::{None, Some};
        use ::std::string::{String, ToString};

        let identity = Welcome {
            image: None,
            title: "Product",
            subtitle: "Demo",
            details: &[("Version", "1")],
            actions: &[],
        };
        let content = [
            Content::Field(
                FieldView::new(
                    "Name",
                    None,
                    "abc".to_string(),
                )
                .complete(),
            ),
            Content::Text(
                "Development guide".to_string(),
            ),
        ];
        let mut terminal =
            Terminal::new(TestBackend::new(120, 40))
                .unwrap();
        for width in [120, 40, 120] {
            terminal
                .backend_mut()
                .resize(width, 40);
            let (_, body) = regions(
                Rect::new(0, 0, width, 40),
                true,
                1.0,
                2.0,
            );
            terminal
                .draw(|frame| {
                    draw_content(
                        frame,
                        body,
                        super::Page {
                            welcome: Some(&identity),
                            content: &content,
                            active: None,
                            menu: false,
                            scroll: 0,
                        },
                        Palette::new(false),
                    );
                })
                .unwrap();
            let buffer = terminal
                .backend()
                .buffer();
            for needle in
                ["Product", "abc", "Development guide"]
            {
                let found = (0..40).any(|row| {
                    let line = (body.x..body.right())
                        .map(|col| {
                            buffer[(col, row)].symbol()
                        })
                        .collect::<String>();
                    line.contains(needle)
                });
                assert!(
                    found,
                    "{needle} missing at width {width}"
                );
            }
        }
    }
}
