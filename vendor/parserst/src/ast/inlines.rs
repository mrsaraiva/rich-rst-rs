use crate::Inline;

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

fn is_punct_boundary(c: char) -> bool {
    if c.is_ascii_punctuation() {
        return true;
    }
    !c.is_ascii_alphanumeric() && !c.is_whitespace() && !c.is_control()
}

fn is_start_boundary(prev: Option<char>) -> bool {
    match prev {
        None => true,
        Some(c) if c.is_whitespace() => true,
        Some(c)
            if matches!(c, '-' | ':' | '/' | '\'' | '"' | '<' | '(' | '[' | '{') =>
        {
            true
        }
        Some(c) if is_punct_boundary(c) => true,
        _ => false,
    }
}

fn is_end_boundary(next: Option<char>) -> bool {
    match next {
        None => true,
        Some(c) if c.is_whitespace() => true,
        Some(c)
            if matches!(
                c,
                '-' | '.' | ',' | ':' | ';' | '!' | '?' | '\\' | '/' | '\'' | '"' | ')'
                    | ']'
                    | '}'
                    | '>'
            ) =>
        {
            true
        }
        Some(c) if is_punct_boundary(c) => true,
        _ => false,
    }
}

/// Find closing single asterisk that is not part of a double asterisk
fn find_single_asterisk_close(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    for i in 0..text.len() {
        if bytes[i] == b'*' {
            let before_is_asterisk = i > 0 && bytes[i - 1] == b'*';
            let after_is_asterisk = i + 1 < bytes.len() && bytes[i + 1] == b'*';
            if !before_is_asterisk && !after_is_asterisk {
                return Some(i);
            }
        }
    }
    None
}

/// Count unmatched emphasis start-strings (used for warning emission).
pub fn count_unmatched_emphasis(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut count = 0;
    while i < text.len() {
        if bytes[i] == b'*' {
            if i + 1 < text.len() && bytes[i + 1] == b'*' {
                let after = i + 2;
                if after < text.len() {
                    let next = text[after..].chars().next().unwrap();
                    if next.is_whitespace() {
                        i += 2;
                        continue;
                    }
                }
                if let Some(end) = text[i + 2..].find("**") {
                    i += 2 + end + 2;
                    continue;
                } else {
                    count += 1;
                    i += 2;
                    continue;
                }
            } else {
                if i + 1 < text.len() {
                    let next = text[i + 1..].chars().next().unwrap();
                    if next.is_whitespace() {
                        i += 1;
                        continue;
                    }
                }
                if let Some(end) = find_single_asterisk_close(&text[i + 1..]) {
                    i += 1 + end + 1;
                    continue;
                } else {
                    count += 1;
                    i += 1;
                    continue;
                }
            }
        }
        let ch = text[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
    count
}

/// Recursive descent parser for inline markup with nesting support.
/// Handles **strong**, *em*, `code`, roles, references, footnotes, substitutions.
pub fn parse_inlines(text: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut in_double_quote = false;

    let flush_text = |buf: &mut String, out: &mut Vec<Inline>| {
        if !buf.is_empty() {
            out.push(Inline::Text(std::mem::take(buf)));
        }
    };

    while i < text.len() {
        if bytes[i] == b'\\' {
            if i + 1 < text.len() {
                let next = text[i + 1..].chars().next().unwrap();
                // Docutils behavior: backslash-escaped whitespace is removed along with
                // the escaping backslash (used for character-level inline markup).
                if !next.is_whitespace() {
                    buf.push(next);
                }
                i += 1 + next.len_utf8();
                continue;
            }
        }
        if bytes[i] == b'"' {
            in_double_quote = !in_double_quote;
            buf.push('"');
            i += 1;
            continue;
        }
        if in_double_quote {
            let ch = text[i..].chars().next().unwrap();
            buf.push(ch);
            i += ch.len_utf8();
            continue;
        }

        if bytes[i] == b'`' && i + 1 < text.len() && bytes[i + 1] == b'`' {
            if let Some(end) = text[i + 2..].find("``") {
                let inner = &text[i + 2..i + 2 + end];
                let mut literal = inner.to_string();
                if literal.contains("\\`") {
                    literal = literal.replace("\\`", "\\");
                }
                if !inner.is_empty() {
                    let prev = text[..i].chars().last();
                    let next = text[i + 2 + end + 2..].chars().next();
                    if !is_start_boundary(prev) || !is_end_boundary(next) {
                        // treat as literal if boundaries don't match
                    } else {
                        flush_text(&mut buf, &mut out);
                        out.push(Inline::Code(literal));
                        i += 2 + end + 2;
                        continue;
                    }
                }
            }
        }

        if bytes[i] == b'*' && i + 1 < text.len() && bytes[i + 1] == b'*' {
            if let Some(end) = text[i + 2..].find("**") {
                let inner = &text[i + 2..i + 2 + end];
                if !inner.is_empty()
                    && !inner.starts_with(char::is_whitespace)
                    && !inner.ends_with(char::is_whitespace)
                {
                    let prev = text[..i].chars().last();
                    let next = text[i + 2 + end + 2..].chars().next();
                    if !is_start_boundary(prev) || !is_end_boundary(next) {
                        // treat as literal if boundaries don't match
                    } else {
                    flush_text(&mut buf, &mut out);
                    let children = parse_inlines(inner);
                    out.push(Inline::Strong(children));
                    i += 2 + end + 2;
                    continue;
                    }
                }
            }
        }

        if bytes[i] == b'*' {
            if let Some(end) = find_single_asterisk_close(&text[i + 1..]) {
                let inner = &text[i + 1..i + 1 + end];
                if !inner.is_empty()
                    && !inner.starts_with(char::is_whitespace)
                    && !inner.ends_with(char::is_whitespace)
                {
                    let prev = text[..i].chars().last();
                    let next = text[i + 1 + end + 1..].chars().next();
                    if !is_start_boundary(prev) || !is_end_boundary(next) {
                        // treat as literal if boundaries don't match
                    } else {
                    flush_text(&mut buf, &mut out);
                    let children = parse_inlines(inner);
                    out.push(Inline::Em(children));
                    i += 1 + end + 1;
                    continue;
                    }
                }
            }
        }

        if bytes[i] == b':' {
            if let Some(role_end) = text[i + 1..].find(":`") {
                let role_name = &text[i + 1..i + 1 + role_end];
                let after = i + 1 + role_end + 2;
                if after < text.len() {
                    if let Some(close_tick) = text[after..].find('`') {
                        let inner = &text[after..after + close_tick];
                        flush_text(&mut buf, &mut out);
                        let children = parse_inlines(inner);
                        let role = role_name.trim();
                        if role == "sub" || role == "subscript" {
                            out.push(Inline::Subscript(children));
                        } else if role == "sup" || role == "superscript" {
                            out.push(Inline::Superscript(children));
                        } else {
                            out.push(Inline::Role { name: role.to_string(), text: children });
                        }
                        i = after + close_tick + 1;
                        continue;
                    }
                }
            }
        }

        if bytes[i] == b'|' {
            if let Some(end) = text[i + 1..].find('|') {
                let inner = &text[i + 1..i + 1 + end];
                let trimmed = inner.trim();
                // Heuristic to avoid spanning across unrelated `|` characters (e.g. quoted
                // pipes `"|"`) while still supporting substitution names with spaces.
                if !trimmed.is_empty()
                    && trimmed.len() == inner.len()
                    && !inner.contains('\n')
                    && !inner.contains('"')
                {
                    let prev = text[..i].chars().last();
                    let next = text[i + 1 + end + 1..].chars().next();
                    if !is_start_boundary(prev) || !is_end_boundary(next) {
                        // treat as literal if boundaries don't match
                    } else {
                    flush_text(&mut buf, &mut out);
                    out.push(Inline::SubstitutionRef { name: trimmed.to_string() });
                    i += 1 + end + 1;
                    continue;
                    }
                }
            }
        }

        if bytes[i] == b'[' {
            if let Some(end) = text[i + 1..].find("]_") {
                let inner = &text[i + 1..i + 1 + end];
                if !inner.trim().is_empty() {
                    let prev = text[..i].chars().last();
                    let next = text[i + 1 + end + 2..].chars().next();
                    if matches!(prev, Some('"') | Some('\'')) && matches!(next, Some('"') | Some('\'')) {
                        buf.push_str(&text[i..i + 1 + end + 2]);
                        i += 1 + end + 2;
                        continue;
                    }
                    if !is_start_boundary(prev) || !is_end_boundary(next) {
                        // treat as literal if boundaries don't match
                    } else {
                    flush_text(&mut buf, &mut out);
                    out.push(Inline::FootnoteRef { label: inner.trim().to_string() });
                    i += 1 + end + 2;
                    continue;
                    }
                }
            }
        }

        if bytes[i] == b'`' {
            if let Some(end) = text[i + 1..].find('`') {
                let closing_tick = i + 1 + end;
                let after_tick = closing_tick + 1;
                let prev_char = text[..i].chars().last();
                let next_after = text[after_tick..].chars().next();
                if matches!(prev_char, Some('"') | Some('\'')) && matches!(next_after, Some('"') | Some('\'')) {
                    let ch = text[i..].chars().next().unwrap();
                    buf.push(ch);
                    i += ch.len_utf8();
                    continue;
                }

                if after_tick < text.len() && bytes[after_tick] == b'_' {
                    let anonymous = after_tick + 1 < text.len() && bytes[after_tick + 1] == b'_';
                    let advance = if anonymous { 2 } else { 1 };
                    let inner = &text[i + 1..closing_tick];
                    if let (Some(l), Some(r)) = (inner.find('<'), inner.rfind('>')) {
                        if r > l {
                            let label = inner[..l].trim();
                            let url = inner[l + 1..r].trim();
                            if !label.is_empty() && !url.is_empty() {
                                let prev = text[..i].chars().last();
                                let next = text[after_tick + advance..].chars().next();
                                if !is_start_boundary(prev) || !is_end_boundary(next) {
                                    // treat as literal if boundaries don't match
                                } else {
                                flush_text(&mut buf, &mut out);
                                let text_children = parse_inlines(label);
                                out.push(Inline::Link { text: text_children, url: url.to_string() });
                                i = after_tick + advance;
                                continue;
                                }
                            }
                        }
                    } else {
                        let name = inner.trim();
                        if !name.is_empty() {
                            let prev = text[..i].chars().last();
                            let next = text[after_tick + advance..].chars().next();
                            if !is_start_boundary(prev) || !is_end_boundary(next) {
                                // treat as literal if boundaries don't match
                            } else {
                            flush_text(&mut buf, &mut out);
                            out.push(Inline::Reference { name: name.to_string() });
                            i = after_tick + advance;
                            continue;
                            }
                        }
                    }
                }

                let inner = &text[i + 1..closing_tick];
                if !inner.is_empty() {
                    let prev = text[..i].chars().last();
                    let next = text[closing_tick + 1..].chars().next();
                    if !is_start_boundary(prev) || !is_end_boundary(next) {
                        // treat as literal if boundaries don't match
                    } else {
                    flush_text(&mut buf, &mut out);
                    out.push(Inline::Code(inner.to_string()));
                    i = closing_tick + 1;
                    continue;
                    }
                }
            }
        }

        if bytes[i] == b'_' {
            if i + 1 < text.len() && bytes[i + 1] == b'`' {
                if let Some(end) = text[i + 2..].find('`') {
                    let inner = &text[i + 2..i + 2 + end];
                    if !inner.trim().is_empty() {
                        let prev = text[..i].chars().last();
                        let next = text[i + 2 + end + 1..].chars().next();
                        if inner.contains('"') || inner.contains('\'') {
                            // treat as literal if the target includes quotes (likely a literal example)
                        } else if !is_start_boundary(prev) || !is_end_boundary(next) {
                            // treat as literal if boundaries don't match
                        } else {
                        flush_text(&mut buf, &mut out);
                        out.push(Inline::InlineTarget { name: inner.to_string() });
                        i += 2 + end + 1;
                        continue;
                        }
                    }
                }
            }
            let prev_char = text[..i].chars().last();
            if !prev_char.map(is_word_char).unwrap_or(false) {
                buf.push('_');
                i += 1;
                continue;
            }
            let mut advance = 1;
            if i + 1 < text.len() && bytes[i + 1] == b'_' {
                advance = 2;
            }

            // If the underscore is followed by a word char, treat it as a literal underscore
            // (part of an identifier), not a reference marker.
            if i + advance < text.len() {
                let next_char = text[i + advance..].chars().next().unwrap();
                if is_word_char(next_char) {
                    buf.push('_');
                    i += 1;
                    continue;
                }
            }

            // Simple reference names: capture the preceding contiguous word and convert it to a
            // reference. Phrase references must use backquotes (handled elsewhere).
            let mut start = buf.len();
            while start > 0 {
                let ch = buf[..start].chars().last().unwrap();
                if is_word_char(ch) {
                    start -= ch.len_utf8();
                } else {
                    break;
                }
            }
            let name = buf[start..].to_string();
            if name.trim_matches('_').is_empty() {
                buf.push('_');
                i += 1;
                continue;
            }

            buf.truncate(start);
            flush_text(&mut buf, &mut out);
            out.push(Inline::Reference { name });
            i += advance;
            continue;
        }

        let ch = text[i..].chars().next().unwrap();
        buf.push(ch);
        i += ch.len_utf8();
    }

    flush_text(&mut buf, &mut out);
    out
}
