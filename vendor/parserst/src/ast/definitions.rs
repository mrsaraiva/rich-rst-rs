use super::{Block, DefinitionItem, Field, list_kind};
use crate::{Lines, ParseError, is_blank, leading_indent, strip_indent_preserve};

fn find_definition_separator(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut in_literal = false;
    while i + 1 < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'`' && bytes[i + 1] == b'`' {
            in_literal = !in_literal;
            i += 2;
            continue;
        }
        if !in_literal && i + 2 < bytes.len() && bytes[i] == b' ' && bytes[i + 1] == b':' && bytes[i + 2] == b' ' {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn is_definition_entry(s: &str) -> bool {
    let indent = leading_indent(s);
    let t = s.trim_start();
    if t.starts_with(':') || t.starts_with("..") {
        return false;
    }

    if indent != 0 {
        return false;
    }

    match find_definition_separator(t) {
        Some(idx) => !t[..idx].trim().is_empty(),
        None => false,
    }
}

fn split_definition_line(input: &str) -> (String, Option<String>, String) {
    let idx = find_definition_separator(input)
        .map(|pos| pos + 1)
        .unwrap_or_else(|| input.find(':').unwrap_or(input.len()));
    let term_part = input[..idx].trim();
    let mut term = term_part.to_string();

    let after = if idx < input.len() { &input[idx + 1..] } else { "" };
    let prev_is_space = idx > 0 && input.as_bytes()[idx - 1] == b' ';
    let next_is_space = after.starts_with(' ');

    let mut classifier = None;
    if term.ends_with(')') {
        if let Some(open_idx) = term.rfind('(') {
            let inner = term[open_idx + 1..term.len() - 1].trim();
            if !inner.is_empty() {
                classifier = Some(inner.to_string());
                term = term[..open_idx].trim().to_string();
            }
        }
    }

    let after_trim = after.trim();
    let mut body_initial = String::new();

    if prev_is_space && next_is_space && !after_trim.is_empty() && classifier.is_none() {
        classifier = Some(after_trim.to_string());
    } else if !after_trim.is_empty() {
        body_initial = after_trim.to_string();
    }

    (term, classifier, body_initial)
}

pub fn parse_definition_entries(ls: &mut Lines<'_>) -> Result<Option<Block>, ParseError> {
    let Some(line) = ls.peek() else {
        return Ok(None);
    };

    if !is_definition_entry(line.raw) {
        // Try to parse a standard definition list:
        //
        // Term
        //   Definition (body elements)
        //
        // (Docutils-style; no `term : classifier` line).
        let term_line = line.raw;
        let term_trimmed = term_line.trim_end();
        let term_start = term_trimmed.trim_start();
        if leading_indent(term_line) != 0
            || term_start.is_empty()
            || term_start.starts_with(':')
            || term_start.starts_with("..")
            || list_kind(term_start).is_some()
            || term_start.ends_with(':')
            || term_start.ends_with("::")
            || term_start.ends_with('.')
        {
            return Ok(None);
        }

        let Some(next) = ls.peek_next() else {
            return Ok(None);
        };
        if is_blank(next.raw) || leading_indent(next.raw) == 0 {
            return Ok(None);
        }

        let mut items = Vec::new();
        while let Some(line) = ls.peek() {
            if is_blank(line.raw) {
                ls.next();
                continue;
            }

            let term_line = line.raw;
            let term_trimmed = term_line.trim_end();
            let term_start = term_trimmed.trim_start();
            if leading_indent(term_line) != 0
                || term_start.is_empty()
                || term_start.starts_with(':')
                || term_start.starts_with("..")
                || list_kind(term_start).is_some()
                || term_start.ends_with(':')
                || term_start.ends_with("::")
                || term_start.ends_with('.')
            {
                break;
            }

            let Some(next) = ls.peek_next() else {
                break;
            };
            if is_blank(next.raw) || leading_indent(next.raw) == 0 {
                break;
            }

            let term = term_start.to_string();
            let indent_base = leading_indent(next.raw);
            ls.next(); // consume term

            let mut raw_lines: Vec<String> = Vec::new();
            while let Some(next) = ls.peek() {
                if is_blank(next.raw) {
                    raw_lines.push(String::new());
                    ls.next();
                    // A blank line may separate definition blocks; keep consuming if the next
                    // non-blank line is still indented.
                    continue;
                }
                let indent = leading_indent(next.raw);
                if indent == 0 {
                    break;
                }
                raw_lines.push(ls.next().unwrap().raw.to_string());
            }

            let min_indent = raw_lines
                .iter()
                .filter(|s| !s.trim().is_empty())
                .map(|s| leading_indent(s))
                .min()
                .unwrap_or(indent_base);

            let mut body_text = String::new();
            for line in raw_lines {
                if line.trim().is_empty() {
                    body_text.push('\n');
                    continue;
                }
                let stripped = strip_indent_preserve(&line, min_indent).trim_end();
                body_text.push_str(stripped);
                body_text.push('\n');
            }

            let term_inlines = crate::ast::parse_inlines(&term);
            let body_blocks = if body_text.trim().is_empty() {
                Vec::new()
            } else {
                crate::parse_with_source(&body_text, ls.source_name())?
            };
            items.push(DefinitionItem { term: term_inlines, classifier: None, body: body_blocks });
        }

        if items.is_empty() {
            return Ok(None);
        }
        return Ok(Some(Block::DefinitionList { items }));
    }

    let mut items = Vec::new();

    while let Some(line) = ls.peek() {
        if is_blank(line.raw) {
            ls.next();
            continue;
        }
        if !is_definition_entry(line.raw) {
            break;
        }

        let line = ls.next().unwrap();
        let trimmed = line.raw.trim_start();
        let (term, classifier_opt, body_initial) = split_definition_line(trimmed);
        let classifier_ref = classifier_opt.as_deref();
        let indent_base = leading_indent(line.raw);
        let mut body_text = String::new();

        if !body_initial.is_empty() {
            body_text.push_str(&body_initial);
        }

        while let Some(next) = ls.peek() {
            if is_blank(next.raw) {
                if let Some(after_blank) = ls.peek_next() {
                    if leading_indent(after_blank.raw) > indent_base {
                        ls.next();
                        if !body_text.is_empty() {
                            body_text.push('\n');
                            body_text.push('\n');
                        }
                        continue;
                    }
                }
                break;
            }

            if list_kind(next.raw).is_some()
                || is_definition_entry(next.raw)
                || next.raw.trim() == "```"
                || next.raw.trim_start().starts_with('>')
            {
                break;
            }

            let indent = leading_indent(next.raw);
            if indent <= indent_base {
                break;
            }

            let cont = ls.next().unwrap();
            let stripped = strip_indent_preserve(cont.raw, indent_base + 4).trim_end();
            if !body_text.is_empty() {
                body_text.push('\n');
            }
            body_text.push_str(stripped);
        }

        let term_inlines = crate::ast::parse_inlines(&term);
        let classifier_inlines = classifier_ref.map(crate::ast::parse_inlines);
        let body_blocks = if body_text.trim().is_empty() {
            Vec::new()
        } else {
            crate::parse_with_source(&body_text, ls.source_name())?
        };
        items.push(DefinitionItem { term: term_inlines, classifier: classifier_inlines, body: body_blocks });
    }

    Ok(Some(Block::DefinitionList { items }))
}

fn is_field_line(s: &str) -> bool {
    let t = s.trim_start();
    if !t.starts_with(':') {
        return false;
    }
    let rest = &t[1..];
    if let Some(end) = rest.find(':') { !rest[..end].trim().is_empty() } else { false }
}

pub fn parse_field_entries(ls: &mut Lines<'_>) -> Result<Option<Block>, ParseError> {
    let Some(line) = ls.peek() else {
        return Ok(None);
    };
    if !is_field_line(line.raw) {
        return Ok(None);
    }

    let mut fields = Vec::new();

    while let Some(line) = ls.peek() {
        if !is_field_line(line.raw) {
            break;
        }

        let line = ls.next().unwrap();
        let indent_base = leading_indent(line.raw);
        let trimmed = line.raw.trim_start();
        let rest = &trimmed[1..];
        let colon_idx = rest.find(':').unwrap();
        let heading = rest[..colon_idx].trim();
        let mut parts = heading.splitn(2, ' ');
        let kind = parts.next().unwrap();
        let arg = parts.next().map(|s| s.trim()).filter(|s| !s.is_empty());
        let after_colon = &rest[colon_idx + 1..];
        let after_colon_trim = after_colon.trim_start();
        let spaces_after_colon = after_colon.len() - after_colon_trim.len();
        let body_start_col = indent_base + 1 + colon_idx + 1 + spaces_after_colon;
        let body_initial = after_colon_trim;
        let mut body_text = String::new();
        if !body_initial.is_empty() {
            body_text.push_str(body_initial);
        }
        while let Some(next) = ls.peek() {
            if is_blank(next.raw) {
                if let Some(after_blank) = ls.peek_next() {
                    let after_indent = leading_indent(after_blank.raw);
                    if after_indent > indent_base {
                        ls.next();
                        if !body_text.is_empty() {
                            body_text.push('\n');
                            body_text.push('\n');
                        }
                        continue;
                    }
                }
                break;
            }

            if is_field_line(next.raw) {
                let next_indent = leading_indent(next.raw);
                if next_indent <= indent_base {
                    break;
                }
            }

            let indent = leading_indent(next.raw);
            if indent <= indent_base {
                break;
            }

            let cont = ls.next().unwrap();
            let strip_amount = body_start_col;
            let stripped = strip_indent_preserve(cont.raw, strip_amount).trim_end();
            if !body_text.is_empty() {
                body_text.push('\n');
            }
            body_text.push_str(stripped);
        }

        let body = if body_text.trim().is_empty() {
            Vec::new()
        } else {
            crate::parse_with_source(&body_text, ls.source_name())?
        };

        fields.push(Field { name: kind.to_string(), argument: arg.unwrap_or("").to_string(), body });
    }

    Ok(Some(Block::FieldList { fields }))
}
