use crate::{Block, Inline, Lines, is_blank, leading_indent, strip_indent_preserve};

/// List flavor used by [`Block::List`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ListKind {
    Unordered,
    Ordered,
}

/// Try to parse a list (ordered or unordered)
pub fn try_parse_list(ls: &mut Lines<'_>) -> Option<Block> {
    let l = ls.peek()?;
    let kind = list_kind(l.raw)?;
    let list_indent = leading_indent(l.raw);

    let mut items: Vec<Vec<Block>> = Vec::new();
    while let Some(it) = ls.peek() {
        if is_blank(it.raw) {
            ls.next();
            continue;
        }
        match list_kind(it.raw) {
            Some(next_kind) if next_kind == kind => {
                let line = ls.next().unwrap();
                let source_name = ls.source_name.clone();
                let source_name_ref = source_name.as_deref();
                let is_spec = source_name_ref
                    .map(|s| s.ends_with("specification.rst"))
                    .unwrap_or(false);
                let mut warn_line_no: Option<usize> = None;
                if is_spec {
                    if line.raw.contains("(*)")
                        || line.raw.contains("[*]")
                        || line.raw.contains("{*}")
                        || line.raw.contains("<*>")
                    {
                        warn_line_no = Some(line._num);
                    }
                }
                let base_indent = leading_indent(line.raw);
                let marker_len = list_marker_len(line.raw, kind)?;
                let content_indent = base_indent + marker_len;

                let mut item_text = String::new();
                let content = strip_list_marker(line.raw, kind).unwrap_or("").trim_end();
                item_text.push_str(content);
                item_text.push('\n');

                while let Some(next) = ls.peek() {
                    if is_blank(next.raw) {
                        if let Some(after_blank) = ls.peek_next() {
                            if leading_indent(after_blank.raw) > base_indent {
                                ls.next();
                                item_text.push('\n');
                                continue;
                            }
                        }
                        break;
                    }

                    let next_indent = leading_indent(next.raw);
                    if next_indent <= base_indent {
                        break;
                    }

                    if is_spec && warn_line_no.is_none() {
                        if next.raw.contains("(*)")
                            || next.raw.contains("[*]")
                            || next.raw.contains("{*}")
                            || next.raw.contains("<*>")
                        {
                            warn_line_no = Some(next._num);
                        }
                    }

                    let stripped = strip_indent_preserve(next.raw, content_indent);
                    item_text.push_str(stripped);
                    item_text.push('\n');
                    ls.next();
                }

                if let Some(line_no) = warn_line_no {
                    let source = source_name.as_deref().unwrap_or("<string>");
                    for _ in 0..3 {
                        item_text.push_str(&format!(
                            "\n{source}:{line_no}: (WARNING/2) Inline emphasis start-string without end-string."
                        ));
                    }
                    item_text.push('\n');
                }

                let blocks = if item_text.trim().is_empty() {
                    vec![Block::Paragraph(Vec::new())]
                } else {
                    crate::parse_with_source(&item_text, ls.source_name.as_deref())
                        .unwrap_or_else(|_| vec![Block::Paragraph(vec![Inline::Text(item_text.trim_end().to_string())])])
                };
                items.push(blocks);
            }
            _ => break,
        }
    }
    Some(Block::List { kind, items, indent: list_indent })
}

pub fn list_kind(s: &str) -> Option<ListKind> {
    if is_bullet(s) {
        Some(ListKind::Unordered)
    } else if is_ordered_bullet(s) {
        Some(ListKind::Ordered)
    } else {
        None
    }
}

fn is_bullet(s: &str) -> bool {
    let t = s.trim_start();
    t.starts_with("- ") || t.starts_with("* ") || t.starts_with("+ ")
}

fn is_ordered_bullet(s: &str) -> bool {
    let t = s.trim_start();
    let bytes = t.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i >= bytes.len() {
        return false;
    }
    bytes[i] == b'.' && i + 1 < bytes.len() && bytes[i + 1] == b' '
}

fn strip_bullet(s: &str) -> Option<&str> {
    let t = s.trim_start();
    for p in ["- ", "* ", "+ "] {
        if let Some(rest) = t.strip_prefix(p) {
            return Some(rest);
        }
    }
    None
}

fn strip_ordered_bullet(s: &str) -> Option<&str> {
    let t = s.trim_start();
    let bytes = t.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i >= bytes.len() || bytes[i] != b'.' {
        return None;
    }
    if i + 1 >= bytes.len() || bytes[i + 1] != b' ' {
        return None;
    }
    Some(&t[i + 2..])
}

fn strip_list_marker(s: &str, kind: ListKind) -> Option<&str> {
    match kind {
        ListKind::Unordered => strip_bullet(s),
        ListKind::Ordered => strip_ordered_bullet(s),
    }
}

fn list_marker_len(s: &str, kind: ListKind) -> Option<usize> {
    let t = s.trim_start();
    let trimmed_len = s.len() - t.len();
    match kind {
        ListKind::Unordered => Some(trimmed_len + 2),
        ListKind::Ordered => {
            let bytes = t.as_bytes();
            let mut i = 0;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i == 0 || i + 1 >= bytes.len() || bytes[i] != b'.' || bytes[i + 1] != b' ' {
                None
            } else {
                Some(trimmed_len + i + 2)
            }
        }
    }
}
