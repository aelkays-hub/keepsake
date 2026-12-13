//! RFC 4180 CSV for flight matching: written for another program to read,
//! so values are written as they are (no `'` before a leading `-`, unlike
//! the reports' CSV: a longitude `-79.6` or an offset `-05:00` must stay
//! as they are), and read with quoted fields that hold commas, quotes and
//! line breaks (`candidates_json`, `notes`).

/// One field, quoted when it needs to be (a comma, a quote, a line break,
/// or a space at either end).
pub fn field(s: &str) -> String {
    let needs = s.contains([',', '"', '\n', '\r'])
        || s.starts_with(char::is_whitespace)
        || s.ends_with(char::is_whitespace);
    if needs {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_owned()
    }
}

/// Append one record and its CRLF line end.
pub fn push_record<S: AsRef<str>>(out: &mut String, fields: &[S]) {
    let line: Vec<String> = fields.iter().map(|f| field(f.as_ref())).collect();
    out.push_str(&line.join(","));
    out.push_str("\r\n");
}

/// One record read, and the line it starts on (1-based).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub line: usize,
    pub fields: Vec<String>,
}

/// Why a file could not be read as CSV.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("line {line}: {message}")]
pub struct CsvError {
    pub line: usize,
    pub message: String,
}

/// Read CSV text: a UTF-8 byte order mark is skipped; records end at CRLF,
/// LF or CR outside quotes; blank lines are skipped. A quote inside an
/// unquoted field is kept as it is; a quoted field must be closed.
pub fn parse(text: &str) -> Result<Vec<Record>, CsvError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut line = 1usize;
    let mut start = 1usize;
    let mut quoted = false;
    // The current field began with a quote (so `"a"b` keeps `b`).
    let mut was_quoted = false;
    let mut chars = text.chars().peekable();

    // A line with nothing on it is skipped; one holding `""` is a record.
    let mut end_record = |fields: &mut Vec<String>, cur: &mut String, start: usize, q: bool| {
        fields.push(std::mem::take(cur));
        let blank = !q && fields.len() == 1 && fields[0].is_empty();
        let record = std::mem::take(fields);
        if !blank {
            out.push(Record {
                line: start,
                fields: record,
            });
        }
    };

    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    cur.push('"');
                }
                '"' => quoted = false,
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                        cur.push('\r');
                    }
                    cur.push('\n');
                    line += 1;
                }
                '\n' => {
                    cur.push('\n');
                    line += 1;
                }
                _ => cur.push(c),
            }
            continue;
        }
        match c {
            '"' if cur.is_empty() && !was_quoted => {
                quoted = true;
                was_quoted = true;
            }
            ',' => {
                fields.push(std::mem::take(&mut cur));
                was_quoted = false;
            }
            '\r' | '\n' => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                end_record(&mut fields, &mut cur, start, was_quoted);
                was_quoted = false;
                line += 1;
                start = line;
            }
            _ => cur.push(c),
        }
    }
    if quoted {
        return Err(CsvError {
            line: start,
            message: "a quoted field is not closed".into(),
        });
    }
    if !cur.is_empty() || !fields.is_empty() || was_quoted {
        end_record(&mut fields, &mut cur, start, was_quoted);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_quoted_only_when_needed() {
        assert_eq!(field("ILCE-7M3"), "ILCE-7M3");
        assert_eq!(field("-79.6"), "-79.6");
        assert_eq!(field("-05:00"), "-05:00");
        assert_eq!(field("a,b"), "\"a,b\"");
        assert_eq!(field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(field("two\nlines"), "\"two\nlines\"");
        assert_eq!(field(" lead"), "\" lead\"");
        assert_eq!(field(""), "");
    }

    #[test]
    fn records_round_trip() {
        let rows = vec![
            vec!["photo_id", "notes"],
            vec!["1", "plain"],
            vec!["2", "comma, \"quote\"\nand a line"],
            vec!["3", ""],
            vec!["4", "Zürich → Montréal"],
        ];
        let mut text = String::new();
        for r in &rows {
            push_record(&mut text, r);
        }
        let back = parse(&text).unwrap();
        let got: Vec<Vec<&str>> = back
            .iter()
            .map(|r| r.fields.iter().map(String::as_str).collect())
            .collect();
        assert_eq!(got, rows);
        assert_eq!(back[3].line, 5, "the record after a two-line field");
    }

    #[test]
    fn reads_bom_lf_and_blank_lines() {
        let back = parse("\u{feff}a,b\n\n1,2\n").unwrap();
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].fields, ["a", "b"]);
        assert_eq!(back[1].line, 3);
        let back = parse("a,b\r1,2").unwrap();
        assert_eq!(back[1].fields, ["1", "2"]);
    }

    #[test]
    fn empty_quoted_and_trailing_fields() {
        let back = parse("\"\",x,\n").unwrap();
        assert_eq!(back[0].fields, ["", "x", ""]);
        let back = parse("\"\"").unwrap();
        assert_eq!(back[0].fields, [""]);
    }

    #[test]
    fn json_in_a_field() {
        let json = r#"[{"registration":"C-GKKN","flight_number":"AC856"}]"#;
        let mut text = String::new();
        push_record(&mut text, &["x", json]);
        assert_eq!(parse(&text).unwrap()[0].fields[1], json);
    }

    #[test]
    fn an_open_quote_is_an_error() {
        let e = parse("a,b\n1,\"oops\n").unwrap_err();
        assert_eq!(e.line, 2);
    }
}
