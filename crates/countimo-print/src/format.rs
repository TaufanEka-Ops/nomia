//! Formatting helpers shared by every renderer.

use countimo_types::{Money, Quantity};

/// Indonesian Rupiah formatting (`Rp 1.234.567,89`) via the shared domain primitive.
pub fn format_rupiah(value: Money) -> String {
    value.format_idr()
}

/// Quantity formatting that strips trailing zeros (`2.500` -> `2.5`).
pub fn format_quantity(value: Quantity) -> String {
    value.as_decimal().normalize().to_string()
}

/// Parses `#RRGGBB` (or `RRGGBB`) into 8-bit RGB.
pub fn parse_hex_color(raw: &str) -> Option<(u8, u8, u8)> {
    let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if hex.len() != 6 || !hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some((r, g, b))
}

/// Escapes HTML text content and attribute values (anti-XSS).
pub fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Replaces characters outside the WinAnsi/ASCII range with `?` for PDF Type-1 fonts.
pub fn ascii_safe(raw: &str) -> String {
    raw.chars()
        .map(|ch| {
            if (' '..='~').contains(&ch) || ch == '\n' {
                ch
            } else if ch == '\t' {
                ' '
            } else {
                '?'
            }
        })
        .collect()
}

/// Splits `str` into chunks no longer than `width` characters (at least one).
pub fn wrap_text(raw: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in raw.split_whitespace() {
        let word = if word.chars().count() > width {
            word.chars().take(width).collect::<String>()
        } else {
            word.to_owned()
        };
        if current.is_empty() {
            current = word;
        } else if current.chars().count() + 1 + word.chars().count() <= width {
            current.push(' ');
            current.push_str(&word);
        } else {
            lines.push(std::mem::take(&mut current));
            current = word;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Truncates `raw` to `max_chars` characters, appending `…` when shortened.
pub fn truncate_chars(raw: &str, max_chars: usize) -> String {
    if raw.chars().count() <= max_chars {
        return raw.to_owned();
    }
    let mut out: String = raw.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}
