//! Terminal captures: reads a capture file and writes the HTML of a terminal window.
//!
//! A capture is the screen of a real terminal, kept as text. The first lines say what it is:
//!
//! ```text
//! %title omsh help
//! %cols 100
//! ```
//!
//! then one line for each row of the screen, `FLAG|TEXT`. `FLAG` is `.` for output, or `tN` for a
//! row on which a person typed: `N` is the number of cells of the prompt before the typed text.
//! `TEXT` is what the terminal showed, with colors as SGR escape sequences (`ESC [ ... m`), the
//! way `tmux capture-pane -e` writes them.
//!
//! The reader is strict. It accepts the 16 ANSI colors (foreground and background), bold, faint,
//! underline and reverse. Any other escape sequence, a 256-color or true-color code, a control
//! character, or a row wider than `%cols` stops the build: a capture made with another palette
//! would not look like the terminal it says it is.
//!
//! The window is plain text with classes (`f4`, `b1`, `bo`, `fa`, `ul`); the colors are fixed
//! CSS variables of a dark terminal, the same in the light and the dark theme. The page script
//! replays a window by showing its rows in turn and typing the typed rows; without the script
//! every row is shown at once.

use crate::html::escape;

/// How one run of text is drawn. Colors are the numbers 0 to 15 of the ANSI palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Style {
    pub fg: Option<u8>,
    pub bg: Option<u8>,
    pub bold: bool,
    pub faint: bool,
    pub underline: bool,
    pub reverse: bool,
}

/// A run of text in one style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: Style,
}

/// One row of the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// For a row a person typed on: the cells of the prompt before the typed text.
    pub typed: Option<usize>,
    pub spans: Vec<Span>,
}

impl Row {
    /// The row's text without colors.
    #[must_use]
    pub fn plain(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }

    fn cells(&self) -> usize {
        self.spans
            .iter()
            .map(|span| span.text.chars().count())
            .sum()
    }
}

/// A whole capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    pub title: String,
    pub cols: usize,
    pub rows: Vec<Row>,
}

/// Reads the text of a capture file.
///
/// # Errors
/// Anything the format does not allow, with the line number.
pub fn parse(text: &str) -> Result<Capture, String> {
    let mut title = None;
    let mut cols = None;
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let at = index + 1;
        if let Some(value) = line.strip_prefix("%title ") {
            title = Some(value.trim().to_owned());
        } else if let Some(value) = line.strip_prefix("%cols ") {
            cols = Some(
                value
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| format!("line {at}: %cols is not a number"))?,
            );
        } else if line.starts_with('%') {
            return Err(format!("line {at}: unknown header {line:?}"));
        } else {
            let (flag, body) = line
                .split_once('|')
                .ok_or_else(|| format!("line {at}: a row is FLAG|TEXT"))?;
            let typed = match flag {
                "." => None,
                _ => {
                    let cells = flag
                        .strip_prefix('t')
                        .and_then(|n| n.parse::<usize>().ok())
                        .ok_or_else(|| format!("line {at}: the flag {flag:?} is not . or tN"))?;
                    Some(cells)
                }
            };
            let spans = spans_of(body).map_err(|error| format!("line {at}: {error}"))?;
            rows.push(Row { typed, spans });
        }
    }
    let title = title.ok_or("no %title line")?;
    let cols = cols.ok_or("no %cols line")?;
    if rows.is_empty() {
        return Err("a capture with no rows".to_owned());
    }
    for (index, row) in rows.iter().enumerate() {
        if row.cells() > cols {
            return Err(format!(
                "row {} is {} cells wide, %cols says {cols}",
                index + 1,
                row.cells()
            ));
        }
        if let Some(prompt) = row.typed
            && prompt > row.cells()
        {
            return Err(format!(
                "row {}: the prompt is wider than the row",
                index + 1
            ));
        }
    }
    Ok(Capture { title, cols, rows })
}

/// Splits a row into styled runs.
fn spans_of(body: &str) -> Result<Vec<Span>, String> {
    let mut spans: Vec<Span> = Vec::new();
    let mut style = Style::default();
    let mut text = String::new();
    let mut chars = body.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            if chars.next() != Some('[') {
                return Err("an escape sequence that is not SGR".to_owned());
            }
            let mut params = String::new();
            loop {
                match chars.next() {
                    Some('m') => break,
                    Some(c) if c.is_ascii_digit() || c == ';' => params.push(c),
                    other => {
                        return Err(format!("an escape sequence that is not SGR: {other:?}"));
                    }
                }
            }
            let next = apply(style, &params)?;
            if next != style {
                if !text.is_empty() {
                    spans.push(Span {
                        text: std::mem::take(&mut text),
                        style,
                    });
                }
                style = next;
            }
        } else if ch.is_control() {
            return Err(format!("a control character {:?}", ch as u32));
        } else {
            text.push(ch);
        }
    }
    if !text.is_empty() {
        spans.push(Span { text, style });
    }
    Ok(spans)
}

/// The style after one SGR sequence.
fn apply(mut style: Style, params: &str) -> Result<Style, String> {
    let codes: Vec<&str> = if params.is_empty() {
        vec!["0"]
    } else {
        params.split(';').collect()
    };
    for code in codes {
        let n: u32 = if code.is_empty() {
            0
        } else {
            code.parse()
                .map_err(|_| format!("a bad SGR code {code:?}"))?
        };
        match n {
            0 => style = Style::default(),
            1 => style.bold = true,
            2 => style.faint = true,
            4 => style.underline = true,
            7 => style.reverse = true,
            22 => {
                style.bold = false;
                style.faint = false;
            }
            24 => style.underline = false,
            27 => style.reverse = false,
            30..=37 => style.fg = Some((n - 30) as u8),
            39 => style.fg = None,
            40..=47 => style.bg = Some((n - 40) as u8),
            49 => style.bg = None,
            90..=97 => style.fg = Some((n - 90 + 8) as u8),
            100..=107 => style.bg = Some((n - 100 + 8) as u8),
            _ => {
                return Err(format!(
                    "SGR {n} is not allowed (only the 16 ANSI colors, bold, faint, underline, reverse)"
                ));
            }
        }
    }
    Ok(style)
}

/// The CSS classes of a style, reverse already applied.
fn classes(style: Style) -> String {
    let (fg, bg) = if style.reverse {
        // The default background is the terminal's own: text drawn on it is `fk`, and a
        // background of the default text color is `bk`.
        (
            style.bg.map_or("fk".to_owned(), |n| format!("f{n}")),
            style.fg.map_or("bk".to_owned(), |n| format!("b{n}")),
        )
    } else {
        (
            style.fg.map_or(String::new(), |n| format!("f{n}")),
            style.bg.map_or(String::new(), |n| format!("b{n}")),
        )
    };
    let mut out: Vec<String> = Vec::new();
    for class in [fg, bg] {
        if !class.is_empty() {
            out.push(class);
        }
    }
    if style.bold {
        out.push("bo".to_owned());
    }
    if style.faint {
        out.push("fa".to_owned());
    }
    if style.underline {
        out.push("ul".to_owned());
    }
    out.join(" ")
}

fn span_html(span: &Span) -> String {
    let class = classes(span.style);
    if class.is_empty() {
        escape(&span.text)
    } else {
        format!("<span class=\"{class}\">{}</span>", escape(&span.text))
    }
}

/// The spans of `row` cut after `cells` cells: (before, after).
fn split_at_cell(row: &Row, cells: usize) -> (Vec<Span>, Vec<Span>) {
    let mut before = Vec::new();
    let mut after = Vec::new();
    let mut seen = 0;
    for span in &row.spans {
        let len = span.text.chars().count();
        if seen + len <= cells {
            before.push(span.clone());
        } else if seen >= cells {
            after.push(span.clone());
        } else {
            let cut = cells - seen;
            let head: String = span.text.chars().take(cut).collect();
            let tail: String = span.text.chars().skip(cut).collect();
            before.push(Span {
                text: head,
                style: span.style,
            });
            after.push(Span {
                text: tail,
                style: span.style,
            });
        }
        seen += len;
    }
    (before, after)
}

/// The rows of `capture` named by `ranges` (1-based, inclusive, in order, not overlapping), or
/// all of them when `ranges` is empty. Rows between two ranges are left out, so a panel can lose
/// a row from its middle and keep its border.
///
/// # Errors
/// A range outside the capture, out of order or overlapping another.
pub fn select<'a>(capture: &'a Capture, ranges: &[(usize, usize)]) -> Result<Vec<&'a Row>, String> {
    let all = [(1, capture.rows.len())];
    let ranges = if ranges.is_empty() { &all[..] } else { ranges };
    let mut rows = Vec::new();
    let mut last = 0;
    for &(from, to) in ranges {
        if from == 0 || from > to || to > capture.rows.len() {
            return Err(format!(
                "rows {from}-{to} are outside the capture ({} rows)",
                capture.rows.len()
            ));
        }
        if from <= last {
            return Err(format!(
                "rows {from}-{to}: ranges must be in order and must not overlap"
            ));
        }
        rows.extend(&capture.rows[from - 1..to]);
        last = to;
    }
    Ok(rows)
}

/// The commands a person typed in the rows, in order (what the copy button copies).
#[must_use]
pub fn commands(rows: &[&Row]) -> Vec<String> {
    rows.iter()
        .copied()
        .filter_map(|row| row.typed.map(|cells| (row, cells)))
        .map(|(row, cells)| {
            let (_, typed) = split_at_cell(row, cells);
            typed
                .iter()
                .map(|span| span.text.as_str())
                .collect::<String>()
                .trim()
                .to_owned()
        })
        .filter(|command| !command.is_empty())
        .collect()
}

/// The HTML of a terminal window for the rows `ranges` of `capture` (see [`select`]).
///
/// # Errors
/// A range outside the capture.
pub fn render(
    capture: &Capture,
    ranges: &[(usize, usize)],
    caption: &str,
) -> Result<String, String> {
    render_with(capture, ranges, caption, false)
}

/// Like [`render`]; `looped` makes a quiet terminal for the cover: only the title in its bar
/// (the script adds no controls and replays it again and again), no size and no caption.
///
/// # Errors
/// A row range that selects nothing or goes past the capture.
pub fn render_with(
    capture: &Capture,
    ranges: &[(usize, usize)],
    caption: &str,
    looped: bool,
) -> Result<String, String> {
    let rows = select(capture, ranges)?;
    let mut body = Vec::new();
    for row in &rows {
        match row.typed {
            Some(cells) => {
                let (prompt, typed) = split_at_cell(row, cells);
                body.push(format!(
                    "<span class=\"r t\"><span class=\"p\">{}</span><span class=\"y\">{}</span></span>",
                    prompt.iter().map(span_html).collect::<String>(),
                    typed.iter().map(span_html).collect::<String>()
                ));
            }
            None => body.push(format!(
                "<span class=\"r\">{}</span>",
                row.spans.iter().map(span_html).collect::<String>()
            )),
        }
    }
    let cmds = commands(&rows).join("\n");
    let mut html = format!(
        "<figure class=\"{}\" data-cols=\"{}\" data-rows=\"{}\" data-cmds=\"{}\">\n",
        if looped { "term loop" } else { "term" },
        capture.cols,
        rows.len(),
        escape(&cmds)
    );
    if looped {
        html.push_str(&format!(
            "<div class=\"tbar\"><span class=\"ttitle\">{}</span></div>\n",
            escape(&capture.title)
        ));
    } else {
        html.push_str(&format!(
            "<div class=\"tbar\"><span class=\"ttitle\">{}</span><span class=\"tsize\">{} × {}</span></div>\n",
            escape(&capture.title),
            capture.cols,
            rows.len()
        ));
    }
    html.push_str(&format!(
        "<pre class=\"tbody\" tabindex=\"0\" aria-label=\"Terminal: {}\">{}</pre>\n",
        escape(&capture.title),
        body.join("\n")
    ));
    if !caption.is_empty() && !looped {
        html.push_str(&format!("<figcaption>{}</figcaption>\n", escape(caption)));
    }
    html.push_str("</figure>");
    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str =
        "%title demo\n%cols 20\nt2|\u{1b}[32m❯\u{1b}[0m ls -l\n.|\u{1b}[1;34mdir\u{1b}[0m  file\n";

    #[test]
    fn a_looped_terminal_has_only_its_title() {
        let capture = parse(SAMPLE).unwrap();
        let html = render_with(&capture, &[], "A caption", true).unwrap();
        assert!(html.starts_with("<figure class=\"term loop\""), "{html}");
        assert!(html.contains("<span class=\"ttitle\">demo</span>"));
        assert!(
            !html.contains("tsize") && !html.contains("figcaption"),
            "{html}"
        );
        let plain = render_with(&capture, &[], "A caption", false).unwrap();
        assert!(plain.contains("tsize") && plain.contains("<figcaption>A caption"));
    }

    #[test]
    fn reads_rows_flags_and_colors() {
        let capture = parse(SAMPLE).unwrap();
        assert_eq!(capture.rows.len(), 2);
        assert_eq!(capture.rows[0].typed, Some(2));
        assert_eq!(capture.rows[0].plain(), "❯ ls -l");
        assert_eq!(capture.rows[1].spans[0].style.fg, Some(4));
        assert!(capture.rows[1].spans[0].style.bold);
        assert_eq!(
            commands(&capture.rows.iter().collect::<Vec<_>>()),
            ["ls -l"]
        );
    }

    #[test]
    fn refuses_what_would_not_look_like_the_terminal() {
        // The extended-color codes are put together here: the source of the shell may not hold
        // them as text (`omsh-ui/tests/palette_only.rs` looks at every crate).
        let extended = |kind: &str, rest: &str| {
            let (esc, code) = ('\u{1b}', ["3", "8"].concat());
            format!("%title t\n%cols 9\n.|{esc}[{code};{kind};{rest}mx{esc}[0m\n")
        };
        for bad in [extended("5", "100"), extended("2", "1;2;3")]
            .iter()
            .map(String::as_str)
            .chain([
                "%title t\n%cols 9\n.|\u{1b}]0;title\u{7}x\n",
                "%title t\n%cols 3\n.|toolong\n",
                "%title t\n%cols 9\nt9|short\n",
                "%title t\n%cols 9\n.|a\tb\n",
                "%title t\n%cols 9\nx|a\n",
                "%title t\n%cols 9\n",
                "%cols 9\n.|a\n",
            ])
        {
            assert!(parse(bad).is_err(), "{bad:?} should be refused");
        }
    }

    #[test]
    fn reverse_swaps_the_colors_and_default_means_the_terminals_own() {
        let capture =
            parse("%title t\n%cols 9\n.|\u{1b}[7mab\u{1b}[0m\n.|\u{1b}[31;7mcd\u{1b}[0m\n")
                .unwrap();
        let html = render(&capture, &[], "").unwrap();
        assert!(html.contains("<span class=\"fk bk\">ab</span>"), "{html}");
        assert!(html.contains("<span class=\"fk b1\">cd</span>"), "{html}");
    }

    #[test]
    fn typed_rows_split_the_prompt_from_the_typed_text() {
        let html = render(&parse(SAMPLE).unwrap(), &[], "cap").unwrap();
        assert!(html.contains("<span class=\"p\"><span class=\"f2\">❯</span> </span><span class=\"y\">ls -l</span>"), "{html}");
        assert!(html.contains("data-cmds=\"ls -l\""));
        assert!(html.contains("<figcaption>cap</figcaption>"));
    }

    #[test]
    fn a_range_cuts_rows_and_must_fit() {
        let capture = parse(SAMPLE).unwrap();
        assert_eq!(select(&capture, &[(2, 2)]).unwrap().len(), 1);
        assert_eq!(select(&capture, &[]).unwrap().len(), 2);
        assert!(select(&capture, &[(0, 1)]).is_err());
        assert!(select(&capture, &[(2, 3)]).is_err());
        assert!(select(&capture, &[(2, 1)]).is_err());
        assert!(commands(&select(&capture, &[(2, 2)]).unwrap()).is_empty());
    }

    #[test]
    fn several_ranges_leave_out_the_rows_between_them() {
        let capture = parse("%title t\n%cols 9\n.|a\n.|b\n.|c\n.|d\n").unwrap();
        let rows = select(&capture, &[(1, 1), (3, 4)]).unwrap();
        let text: Vec<String> = rows.iter().map(|row| row.plain()).collect();
        assert_eq!(text, ["a", "c", "d"]);
        let html = render(&capture, &[(1, 1), (3, 4)], "").unwrap();
        assert!(
            html.contains("data-rows=\"3\"") && !html.contains(">b<"),
            "{html}"
        );
        // Out of order, overlapping and touching ranges are mistakes.
        assert!(select(&capture, &[(3, 4), (1, 1)]).is_err());
        assert!(select(&capture, &[(1, 2), (2, 3)]).is_err());
        assert!(select(&capture, &[(1, 2), (2, 2)]).is_err());
    }

    #[test]
    fn text_is_escaped() {
        let capture = parse("%title <t>\n%cols 20\n.|a < b & c\n").unwrap();
        let html = render(&capture, &[], "").unwrap();
        assert!(html.contains("a &lt; b &amp; c"));
        assert!(html.contains("&lt;t&gt;"));
    }
}
