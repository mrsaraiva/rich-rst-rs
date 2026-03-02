use rich_rs::{Console, ConsoleOptions, Renderable, Segment, Segments, Style, Text};

/// A small compatibility wrapper around `rich_rs::Text` that mimics Rich Python's `Text.end`
/// behavior (a suffix emitted at render time, *after* any future appends to the Text).
#[derive(Debug, Clone)]
pub struct PyText {
    pub text: Text,
    pub end: String,
}

impl PyText {
    pub fn new(text: Text) -> Self {
        Self {
            text,
            end: String::new(),
        }
    }

    pub fn plain(text: impl Into<String>) -> Self {
        Self::new(Text::plain(text))
    }

    pub fn with_end(mut self, end: impl Into<String>) -> Self {
        self.end = end.into();
        self
    }

    #[allow(dead_code)]
    pub fn with_style(mut self, style: Style) -> Self {
        let len = self.text.len();
        if len > 0 {
            self.text.stylize(0, len, style);
        }
        self
    }

    pub fn append_str(&mut self, s: &str, style: Option<Style>) {
        self.text.append(s, style);
    }

    pub fn append_text(&mut self, other: &Text) {
        self.text.append_text(other);
    }

    pub fn rstrip_in_place(&mut self) {
        self.text = self.text.rstrip();
    }
}

impl Renderable for PyText {
    fn render(&self, console: &Console, options: &ConsoleOptions) -> Segments {
        let mut segs = self.text.render(console, options);
        if !self.end.is_empty() {
            segs.push(Segment::new(self.end.clone()));
        }
        segs
    }
}

/// A renderable newline marker (Rich Python's `NewLine`).
#[derive(Debug, Clone, Copy)]
pub struct NewLine;

impl Renderable for NewLine {
    fn render(&self, _console: &Console, _options: &ConsoleOptions) -> Segments {
        let mut segs = Segments::new();
        segs.push(Segment::line());
        segs
    }
}
