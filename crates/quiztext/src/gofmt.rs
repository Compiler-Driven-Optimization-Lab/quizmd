//! Number formatting that matches Go's `strconv` and `fmt`, which the
//! reference implementation's output depends on.

/// `strconv.FormatFloat(f, 'g', -1, 64)`, which is also how Go's `fmt`
/// prints a `float64` with `%v`: the shortest digits that round-trip, in
/// exponent form (`1e+06`) when the decimal exponent is below -4 or at
/// least 6.
pub fn float(f: f64) -> String {
    if f.is_nan() {
        return "NaN".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "+Inf".into() } else { "-Inf".into() };
    }
    let neg = f.is_sign_negative();
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if f == 0.0 {
        out.push('0');
        return out;
    }
    // Rust's {:e} gives the shortest round-trip digits, as Go does.
    let s = format!("{:e}", f.abs());
    let (mant, exp) = s.split_once('e').expect("exponent");
    let exp: i32 = exp.parse().expect("exponent digits");
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    if !(-4..6).contains(&exp) {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        out.push(if exp < 0 { '-' } else { '+' });
        out.push_str(&format!("{:02}", exp.abs()));
        return out;
    }
    if exp >= 0 {
        let int_len = (exp + 1) as usize;
        if digits.len() <= int_len {
            out.push_str(&digits);
            out.push_str(&"0".repeat(int_len - digits.len()));
        } else {
            out.push_str(&digits[..int_len]);
            out.push('.');
            out.push_str(&digits[int_len..]);
        }
    } else {
        out.push_str("0.");
        out.push_str(&"0".repeat((-exp - 1) as usize));
        out.push_str(&digits);
    }
    out
}

/// `strconv.FormatFloat(f, 'f', precision, 64)`.
pub fn fixed(f: f64, precision: usize) -> String {
    format!("{:.*}", precision, f)
}

/// The decimal exponent of `f` in scientific notation, as in
/// `strconv.FormatFloat(f, 'e', -1, 64)`.
pub fn exponent(f: f64) -> i32 {
    if f == 0.0 || !f.is_finite() {
        return 0;
    }
    let s = format!("{:e}", f.abs());
    s.split_once('e').and_then(|(_, e)| e.parse().ok()).unwrap_or(0)
}

/// Rounds `f` to `digits` significant digits, as parsing
/// `strconv.FormatFloat(f, 'g', digits, 64)` does.
pub fn round_significant(f: f64, digits: usize) -> f64 {
    if f == 0.0 || !f.is_finite() {
        return f;
    }
    format!("{:.*e}", digits.saturating_sub(1), f).parse().unwrap_or(f)
}

/// `strconv.ParseBool`.
pub fn parse_bool(s: &str) -> Option<bool> {
    match s {
        "1" | "t" | "T" | "TRUE" | "true" | "True" => Some(true),
        "0" | "f" | "F" | "FALSE" | "false" | "False" => Some(false),
        _ => None,
    }
}

/// `strconv.ParseFloat(s, 64)` for the decimal forms the quiz format uses.
pub fn parse_float(s: &str) -> Option<f64> {
    if s.is_empty() || s.contains('_') {
        return None;
    }
    let body = s.strip_prefix(['+', '-']).unwrap_or(s);
    match body.to_ascii_lowercase().as_str() {
        "inf" | "infinity" | "nan" => return s.to_ascii_lowercase().replace("infinity", "inf").parse().ok(),
        _ => {}
    }
    if !body.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return None;
    }
    s.parse().ok()
}

/// `regexp.QuoteMeta`.
pub fn quote_meta(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if r"\.+*?()|[]{}^$".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// `html.EscapeString`.
pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '\'' => out.push_str("&#39;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&#34;"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_like_go() {
        for (f, want) in [
            (1.0, "1"),
            (0.5, "0.5"),
            (11.5, "11.5"),
            (100.0, "100"),
            (123456.0, "123456"),
            (1000000.0, "1e+06"),
            (123456789.0, "1.23456789e+08"),
            (0.0001, "0.0001"),
            (0.00001, "1e-05"),
            (-2.5, "-2.5"),
            (0.028695, "0.028695"),
            (1e21, "1e+21"),
            (0.0, "0"),
        ] {
            assert_eq!(float(f), want);
        }
        assert_eq!(fixed(0.5, 2), "0.50");
        assert_eq!(exponent(0.028695), -2);
        assert_eq!(round_significant(0.028690000000000004, 12), 0.02869);
    }
}
