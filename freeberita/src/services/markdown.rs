use std::fmt::Write;

/// Render plain text / lightweight Markdown safely into sanitized HTML (XSS-free).
pub fn render_safe_article_html(input: &str) -> String {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::new();
    let mut in_list = false;
    let mut paragraph_lines: Vec<&str> = Vec::new();

    let flush_paragraph = |lines: &mut Vec<&str>, target: &mut String| {
        if lines.is_empty() {
            return;
        }
        let joined = lines.join(" ");
        let trimmed = joined.trim();
        if !trimmed.is_empty() {
            let _ = write!(target, "<p>{}</p>", format_inline(trimmed));
        }
        lines.clear();
    };

    for raw_line in normalized.lines() {
        let line = raw_line.trim();

        if line.is_empty() {
            flush_paragraph(&mut paragraph_lines, &mut out);
            if in_list {
                out.push_str("</ul>");
                in_list = false;
            }
            continue;
        }

        if let Some(rest) = line.strip_prefix("### ") {
            flush_paragraph(&mut paragraph_lines, &mut out);
            if in_list {
                out.push_str("</ul>");
                in_list = false;
            }
            let _ = write!(out, "<h3>{}</h3>", format_inline(rest.trim()));
        } else if let Some(rest) = line.strip_prefix("## ") {
            flush_paragraph(&mut paragraph_lines, &mut out);
            if in_list {
                out.push_str("</ul>");
                in_list = false;
            }
            let _ = write!(out, "<h2>{}</h2>", format_inline(rest.trim()));
        } else if let Some(rest) = line.strip_prefix("> ") {
            flush_paragraph(&mut paragraph_lines, &mut out);
            if in_list {
                out.push_str("</ul>");
                in_list = false;
            }
            let _ = write!(
                out,
                "<blockquote class=\"vb-pullquote\">{}</blockquote>",
                format_inline(rest.trim())
            );
        } else if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            flush_paragraph(&mut paragraph_lines, &mut out);
            if !in_list {
                out.push_str("<ul>");
                in_list = true;
            }
            let _ = write!(out, "<li>{}</li>", format_inline(rest.trim()));
        } else {
            if in_list {
                out.push_str("</ul>");
                in_list = false;
            }
            paragraph_lines.push(line);
        }
    }

    flush_paragraph(&mut paragraph_lines, &mut out);
    if in_list {
        out.push_str("</ul>");
    }

    out
}

fn format_inline(raw: &str) -> String {
    let escaped = escape_html(raw);
    let with_bold = replace_delimited(&escaped, "**", "<strong>", "</strong>");
    replace_delimited(&with_bold, "*", "<em>", "</em>")
}

fn replace_delimited(text: &str, marker: &str, open_tag: &str, close_tag: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = rest.find(marker) {
        result.push_str(&rest[..start]);
        let after_start = &rest[start + marker.len()..];
        if let Some(end) = after_start.find(marker) {
            let inner = &after_start[..end];
            if inner.is_empty() {
                result.push_str(marker);
                result.push_str(marker);
            } else {
                result.push_str(open_tag);
                result.push_str(inner);
                result.push_str(close_tag);
            }
            rest = &after_start[end + marker.len()..];
        } else {
            result.push_str(marker);
            rest = after_start;
            break;
        }
    }

    result.push_str(rest);
    result
}

fn escape_html(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}
