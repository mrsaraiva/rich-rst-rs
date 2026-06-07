mod definitions;
mod inlines;
mod lists;
mod ser;
mod table;

pub use definitions::{parse_definition_entries, parse_field_entries};
pub use inlines::{count_unmatched_emphasis, parse_inlines};
pub use lists::{ListKind, list_kind, try_parse_list};
pub use table::{try_parse_grid_table, try_parse_simple_table};

/// Inline-level nodes produced by the parser.
///
/// These are rendered directly to HTML via [`std::fmt::Display`] and are reused by both the HTML and Markdown pipelines.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Inline {
    Text(String),
    Em(Vec<Inline>),
    Strong(Vec<Inline>),
    Code(String),
    Link { text: Vec<Inline>, url: String },
    Reference { name: String },
    /// Inline internal target: `_`name``.
    ///
    /// Docutils represents this as a `target` node embedded in the text flow.
    InlineTarget { name: String },
    Role { name: String, text: Vec<Inline> },
    SubstitutionRef { name: String },
    FootnoteRef { label: String },
    Subscript(Vec<Inline>),
    Superscript(Vec<Inline>),
}

impl std::fmt::Display for Inline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Inline::Text(t) => write!(f, "{t}"),
            Inline::Em(children) => write!(f, "<em>{}</em>", join_inlines(children)),
            Inline::Strong(children) => write!(f, "<strong>{}</strong>", join_inlines(children)),
            Inline::Code(t) => write!(f, "<code>{}</code>", html_escape(t)),
            Inline::Link { text, url } => write!(f, "<a href=\"{url}\">{}</a>", join_inlines(text)),
            Inline::Reference { name } => write!(f, "<a href=\"#{name}\">{name}</a>"),
            Inline::InlineTarget { name } => write!(f, "{name}"),
            Inline::Role { name, text } => {
                write!(f, "<span class=\"role {name}\">{}</span>", join_inlines(text))
            }
            Inline::SubstitutionRef { name } => write!(f, "{name}"),
            Inline::FootnoteRef { label } => write!(f, "[{label}]"),
            Inline::Subscript(children) => write!(f, "<sub>{}</sub>", join_inlines(children)),
            Inline::Superscript(children) => write!(f, "<sup>{}</sup>", join_inlines(children)),
        }
    }
}

pub fn join_inlines(v: &[Inline]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("")
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// A single field within a field list.
///
/// Fields consist of a name (e.g., "param"), an optional argument (e.g., "x"),
/// and a body containing nested block content.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Field {
    pub name: String,
    pub argument: String,
    pub body: Vec<Block>,
}

/// Definition list entry.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DefinitionItem {
    pub term: Vec<Inline>,
    pub classifier: Option<Vec<Inline>>,
    pub body: Vec<Block>,
}

/// Option list entry.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OptionItem {
    pub options: Vec<String>,
    pub body: Vec<Block>,
}

/// Block-level nodes in the parsed document tree.
///
/// Blocks embed [`Inline`] nodes where appropriate and carry the semantic shape
/// required for downstream renderers.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Block {
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    List {
        kind: ListKind,
        items: Vec<Vec<Block>>,
        indent: usize,
    },
    CodeBlock(String),
    DoctestBlock(String),
    Quote(Vec<Block>),
    LiteralBlock(String),
    Directive {
        name: String,
        argument: String,
        content: Vec<Block>,
    },
    Table {
        headers: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    LineBlock(Vec<Vec<Inline>>),
    DefinitionList {
        items: Vec<DefinitionItem>,
    },
    OptionList {
        items: Vec<OptionItem>,
    },
    Footnote {
        label: String,
        body: Vec<Block>,
        raw: String,
    },
    Citation {
        label: String,
        body: Vec<Block>,
        raw: String,
    },
    Target {
        name: String,
        uri: Option<String>,
    },
    SubstitutionDef {
        name: String,
        value: Vec<Inline>,
    },
    Transition,
    DocInfo {
        fields: Vec<Field>,
    },
    /// Comment blocks that are parsed but excluded from rendered output
    Comment(Vec<Block>),
    /// Field list containing structured field entries
    FieldList {
        fields: Vec<Field>,
    },
}

impl std::fmt::Display for Block {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Block::Heading { level, inlines } => {
                let tag = match level {
                    1 => "h1",
                    2 => "h2",
                    _ => "h2",
                };
                write!(f, "<{}>{}</{}>", tag, join_inlines(inlines), tag)
            }
            Block::Paragraph(inl) => write!(f, "<p>{}</p>", join_inlines(inl)),
            Block::List { kind, items, .. } => {
                let tag = match kind {
                    ListKind::Unordered => "ul",
                    ListKind::Ordered => "ol",
                };
                write!(f, "<{tag}>")?;
                for it in items {
                    write!(f, "<li>")?;
                    for block in it {
                        write!(f, "{block}")?;
                    }
                    write!(f, "</li>")?;
                }
                write!(f, "</{tag}>")
            }
            Block::CodeBlock(code) => write!(f, "<pre><code>{}</code></pre>", html_escape(code)),
            Block::DoctestBlock(code) => write!(f, "<pre><code>{}</code></pre>", html_escape(code)),
            Block::Quote(children) => {
                write!(f, "<blockquote>")?;
                for b in children {
                    write!(f, "{b}")?;
                }
                write!(f, "</blockquote>")
            }
            Block::LiteralBlock(code) => {
                write!(f, "<pre><code>{}</code></pre>", html_escape(code))
            }
            Block::Directive { name, argument, content } => render_directive(f, name, argument, content),
            Block::Table { headers, rows } => {
                write!(f, "<table>")?;
                if !headers.is_empty() {
                    write!(f, "<thead><tr>")?;
                    for header_cell in headers {
                        write!(f, "<th>{}</th>", join_inlines(header_cell))?;
                    }
                    write!(f, "</tr></thead>")?;
                }
                if !rows.is_empty() {
                    write!(f, "<tbody>")?;
                    for row in rows {
                        write!(f, "<tr>")?;
                        for cell in row {
                            write!(f, "<td>{}</td>", join_inlines(cell))?;
                        }
                        write!(f, "</tr>")?;
                    }
                    write!(f, "</tbody>")?;
                }
                write!(f, "</table>")
            }
            Block::LineBlock(lines) => {
                write!(f, "<pre>")?;
                for line in lines {
                    write!(f, "{}\n", join_inlines(line))?;
                }
                write!(f, "</pre>")
            }
            Block::DefinitionList { items } => {
                write!(f, "<dl class=\"definition-list\">")?;
                for item in items {
                    write!(f, "<dt>{}</dt>", join_inlines(&item.term))?;
                    write!(f, "<dd>")?;
                    for block in &item.body {
                        write!(f, "{block}")?;
                    }
                    write!(f, "</dd>")?;
                }
                write!(f, "</dl>")
            }
            Block::OptionList { items } => {
                write!(f, "<dl class=\"option-list\">")?;
                for item in items {
                    write!(f, "<dt>{}</dt>", html_escape(&item.options.join(", ")))?;
                    write!(f, "<dd>")?;
                    for block in &item.body {
                        write!(f, "{block}")?;
                    }
                    write!(f, "</dd>")?;
                }
                write!(f, "</dl>")
            }
            Block::Footnote { label, body, raw: _ } => {
                write!(f, "<div class=\"footnote\" id=\"{label}\">")?;
                for block in body {
                    write!(f, "{block}")?;
                }
                write!(f, "</div>")
            }
            Block::Citation { label, body, raw: _ } => {
                write!(f, "<div class=\"citation\" id=\"{label}\">")?;
                for block in body {
                    write!(f, "{block}")?;
                }
                write!(f, "</div>")
            }
            Block::Target { .. } => Ok(()),
            Block::SubstitutionDef { .. } => Ok(()),
            Block::Transition => write!(f, "<hr />"),
            Block::DocInfo { fields } => {
                write!(f, "<dl class=\"docinfo\">")?;
                for field in fields {
                    let term = if field.argument.is_empty() {
                        field.name.clone()
                    } else {
                        format!("{} {}", field.name, field.argument)
                    };
                    write!(f, "<dt>{}</dt>", html_escape(&term))?;
                    write!(f, "<dd>")?;
                    for block in &field.body {
                        write!(f, "{block}")?;
                    }
                    write!(f, "</dd>")?;
                }
                write!(f, "</dl>")
            }
            Block::Comment(_) => Ok(()),
            Block::FieldList { fields } => {
                write!(f, "<dl>")?;
                for field in fields {
                    let term = if field.argument.is_empty() {
                        field.name.clone()
                    } else {
                        format!("{} {}", field.name, field.argument)
                    };
                    write!(f, "<dt>{}</dt>", html_escape(&term))?;
                    write!(f, "<dd>")?;
                    for block in &field.body {
                        write!(f, "{block}")?;
                    }
                    write!(f, "</dd>")?;
                }
                write!(f, "</dl>")
            }
        }
    }
}

/// Render directive to HTML based on directive type
fn render_directive(
    f: &mut std::fmt::Formatter<'_>, name: &str, argument: &str, content: &[Block],
) -> std::fmt::Result {
    match name {
        "note" | "warning" | "tip" | "caution" | "danger" | "attention" | "important" => {
            let class = name;
            write!(f, "<div class=\"admonition {class}\">")?;
            write!(f, "<p class=\"admonition-title\">{}</p>", capitalize(name))?;
            for block in content {
                write!(f, "{block}")?;
            }
            write!(f, "</div>")
        }
        "code-block" | "code" => {
            let lang = if argument.is_empty() { "" } else { argument };
            let lang_attr = if lang.is_empty() { String::new() } else { format!(" class=\"language-{lang}\"") };
            write!(f, "<pre><code{lang_attr}>")?;
            for block in content {
                if let Block::LiteralBlock(code) = block {
                    write!(f, "{}", html_escape(code))?;
                } else if let Block::Paragraph(inlines) = block {
                    write!(f, "{}", join_inlines(inlines))?;
                }
            }
            write!(f, "</code></pre>")
        }
        "image" => {
            let alt = if content.is_empty() { String::new() } else { "image".to_string() };
            write!(f, "<img src=\"{argument}\" alt=\"{alt}\" />")
        }
        _ => {
            write!(f, "<div class=\"directive directive-{name}\">")?;
            if !argument.is_empty() {
                write!(f, "<p><code>{}</code></p>", html_escape(argument))?;
            }
            for block in content {
                write!(f, "{block}")?;
            }
            write!(f, "</div>")
        }
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
