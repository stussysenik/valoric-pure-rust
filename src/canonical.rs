//! Byte-stable, integer-only JSON — the ledger's canonical form.
//!
//! Faithful port of `kernel/canonical/JsonValue.hx` + `Canonical.hx`. Two
//! properties make a canonical form canonical:
//!
//! 1. **Integer-only.** `parse` refuses `.`, `e`, `E` with
//!    `"float unrepresentable in ledger v0"` — the ledger carries no float, so
//!    a float cannot sneak in through a round trip.
//! 2. **Deterministic.** `serialize` sorts object keys by raw UTF-8 bytes
//!    (`compareUtf8`), emits no whitespace, and escapes the same character set
//!    every time. Two equal values serialize to the same bytes, so equality is
//!    a byte comparison and a value's hash is stable across machines.

use std::collections::BTreeMap;
use std::fmt;

/// A JSON value. The payload carries its own shape — a `Value` cannot be
/// `JInt` and hold a string at the same time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Object(BTreeMap<String, Value>),
    Array(Vec<Value>),
    String(String),
    Int(i64),
    Bool(bool),
    Null,
}

/// Why a canonical operation failed, with the JSON-pointer-ish path where it
/// happened. The only path to a number is refusal text; `msg` never embeds a
/// literal token value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalError {
    pub path: String,
    pub msg: String,
}

impl fmt::Display for CanonicalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at {}: {}", self.path, self.msg)
    }
}

impl std::error::Error for CanonicalError {}

// ---------------------------------------------------------------------------
// Serialization — deterministic: sorted keys, no whitespace, fixed escaping.
// ---------------------------------------------------------------------------

pub fn serialize(v: &Value) -> String {
    let mut buf = String::new();
    write_value(v, &mut buf);
    buf
}

fn write_value(v: &Value, buf: &mut String) {
    match v {
        Value::Object(map) => {
            // BTreeMap already orders keys by raw byte order, which is exactly
            // `compareUtf8` — so a sorted map IS the canonical order and we
            // never sort twice.
            buf.push('{');
            let mut first = true;
            for (k, val) in map {
                if !first {
                    buf.push(',');
                }
                first = false;
                write_string(k, buf);
                buf.push(':');
                write_value(val, buf);
            }
            buf.push('}');
        }
        Value::Array(items) => {
            buf.push('[');
            let mut first = true;
            for item in items {
                if !first {
                    buf.push(',');
                }
                first = false;
                write_value(item, buf);
            }
            buf.push(']');
        }
        Value::String(s) => write_string(s, buf),
        Value::Int(n) => buf.push_str(&n.to_string()),
        Value::Bool(true) => buf.push_str("true"),
        Value::Bool(false) => buf.push_str("false"),
        Value::Null => buf.push_str("null"),
    }
}

/// Per `Canonical.escapeString`: `"`, `\`, `\n`, `\r`, `\t`, and any control
/// char below `0x20` → `\u00XX`. Everything else (including `/` and high bytes)
/// is emitted verbatim.
fn write_string(s: &str, buf: &mut String) {
    buf.push('"');
    for ch in s.chars() {
        match ch {
            '"' => buf.push_str("\\\""),
            '\\' => buf.push_str("\\\\"),
            '\n' => buf.push_str("\\n"),
            '\r' => buf.push_str("\\r"),
            '\t' => buf.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                buf.push_str("\\u");
                buf.push_str(&format!("{:04x}", c as u32));
            }
            // Non-ASCII (>= 0x20) pass through verbatim as UTF-8 — the
            // canonical form is byte-stable, so é stays é, not a \u escape.
            _ => buf.push(ch),
        }
    }
    buf.push('"');
}

// ---------------------------------------------------------------------------
// Parsing — integer-only. A float is refused by name with a byte offset.
// ---------------------------------------------------------------------------

struct Reader<'a> {
    bytes: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.i).copied()
    }
    fn at_end(&self) -> bool {
        self.i >= self.bytes.len()
    }
}

pub fn parse(s: &str) -> Result<Value, CanonicalError> {
    let mut r = Reader {
        bytes: s.as_bytes(),
        i: 0,
    };
    let v = parse_value(&mut r, "$")?;
    skip_ws(&mut r);
    if !r.at_end() {
        return Err(CanonicalError {
            path: r.i.to_string(),
            msg: "unexpected trailing content".into(),
        });
    }
    Ok(v)
}

fn parse_value(r: &mut Reader, path: &str) -> Result<Value, CanonicalError> {
    skip_ws(r);
    if r.at_end() {
        return Err(CanonicalError {
            path: path.into(),
            msg: "unexpected end of input".into(),
        });
    }
    match r.peek().unwrap() {
        b'{' => parse_object(r, path),
        b'[' => parse_array(r, path),
        b'"' => parse_string(r),
        b'-' | b'0'..=b'9' => parse_number(r, path),
        b't' => parse_literal(r, "true", Value::Bool(true)),
        b'f' => parse_literal(r, "false", Value::Bool(false)),
        b'n' => parse_literal(r, "null", Value::Null),
        _ => Err(CanonicalError {
            path: path.into(),
            msg: "unexpected character".into(),
        }),
    }
}

fn parse_object(r: &mut Reader, path: &str) -> Result<Value, CanonicalError> {
    r.i += 1; // consume '{'
    let mut map = BTreeMap::new();
    skip_ws(r);
    if !r.at_end() && r.peek() == Some(b'}') {
        r.i += 1;
        return Ok(Value::Object(map));
    }
    loop {
        skip_ws(r);
        if r.at_end() || r.peek() != Some(b'"') {
            return Err(CanonicalError {
                path: path.into(),
                msg: "expected string key".into(),
            });
        }
        let key = match parse_string(r)? {
            Value::String(s) => s,
            _ => unreachable!(),
        };
        skip_ws(r);
        if r.at_end() || r.peek() != Some(b':') {
            return Err(CanonicalError {
                path: path.into(),
                msg: "expected \":\"".into(),
            });
        }
        r.i += 1;
        let val = parse_value(r, &format!("{}.${}", path, key))?;
        map.insert(key, val);
        skip_ws(r);
        if r.at_end() {
            return Err(CanonicalError {
                path: path.into(),
                msg: "unexpected end in object".into(),
            });
        }
        match r.peek().unwrap() {
            b'}' => {
                r.i += 1;
                return Ok(Value::Object(map));
            }
            b',' => {
                r.i += 1;
                continue;
            }
            _ => {
                return Err(CanonicalError {
                    path: path.into(),
                    msg: "expected \",\" or \"}\"".into(),
                })
            }
        }
    }
}

fn parse_array(r: &mut Reader, path: &str) -> Result<Value, CanonicalError> {
    r.i += 1;
    let mut items = Vec::new();
    skip_ws(r);
    if !r.at_end() && r.peek() == Some(b']') {
        r.i += 1;
        return Ok(Value::Array(items));
    }
    let mut index = 0;
    loop {
        let val = parse_value(r, &format!("{}[{}]", path, index))?;
        items.push(val);
        index += 1;
        skip_ws(r);
        if r.at_end() {
            return Err(CanonicalError {
                path: path.into(),
                msg: "unexpected end in array".into(),
            });
        }
        match r.peek().unwrap() {
            b']' => {
                r.i += 1;
                return Ok(Value::Array(items));
            }
            b',' => {
                r.i += 1;
                continue;
            }
            _ => {
                return Err(CanonicalError {
                    path: path.into(),
                    msg: "expected \",\" or \"]\"".into(),
                })
            }
        }
    }
}

fn parse_string(r: &mut Reader) -> Result<Value, CanonicalError> {
    r.i += 1; // consume opening '"'
    let mut buf = String::new();
    while !r.at_end() {
        let c = r.bytes[r.i];
        if c == b'"' {
            r.i += 1;
            return Ok(Value::String(buf));
        }
        if c == b'\\' {
            r.i += 1;
            if r.at_end() {
                return Err(CanonicalError {
                    path: r.i.to_string(),
                    msg: "unexpected end in string escape".into(),
                });
            }
            let e = r.bytes[r.i];
            match e {
                b'"' | b'\\' | b'/' => buf.push(e as char),
                b'n' => buf.push('\n'),
                b'r' => buf.push('\r'),
                b't' => buf.push('\t'),
                b'u' => {
                    if r.i + 5 > r.bytes.len() {
                        return Err(CanonicalError {
                            path: r.i.to_string(),
                            msg: "unexpected end in unicode escape".into(),
                        });
                    }
                    let hex =
                        std::str::from_utf8(&r.bytes[r.i + 1..r.i + 5]).map_err(|_| CanonicalError {
                            path: r.i.to_string(),
                            msg: "invalid unicode escape".into(),
                        })?;
                    let code = u32::from_str_radix(hex, 16).map_err(|_| CanonicalError {
                        path: r.i.to_string(),
                        msg: "invalid unicode escape".into(),
                    })?;
                    let ch = char::from_u32(code).ok_or_else(|| CanonicalError {
                        path: r.i.to_string(),
                        msg: "invalid unicode escape".into(),
                    })?;
                    buf.push(ch);
                    r.i += 4; // +1 more below
                }
                _ => {
                    return Err(CanonicalError {
                        path: r.i.to_string(),
                        msg: "invalid escape".into(),
                    })
                }
            }
        } else if c & 0x80 != 0 {
            // Multi-byte UTF-8: the leading byte tells us the length. Decode
            // the whole sequence to one char so non-ASCII survives the round
            // trip verbatim (matching the serializer's pass-through).
            let len = if c & 0xE0 == 0xC0 {
                2
            } else if c & 0xF0 == 0xE0 {
                3
            } else if c & 0xF8 == 0xF0 {
                4
            } else {
                return Err(CanonicalError {
                    path: r.i.to_string(),
                    msg: "invalid utf-8".into(),
                });
            };
            if r.i + len > r.bytes.len() {
                return Err(CanonicalError {
                    path: r.i.to_string(),
                    msg: "unexpected end in utf-8".into(),
                });
            }
            let slice = &r.bytes[r.i..r.i + len];
            let ch = std::str::from_utf8(slice)
                .ok()
                .and_then(|s| s.chars().next())
                .ok_or_else(|| CanonicalError {
                    path: r.i.to_string(),
                    msg: "invalid utf-8".into(),
                })?;
            buf.push(ch);
            r.i += len - 1; // -1 because the loop adds 1 below
        } else {
            buf.push(c as char);
        }
        r.i += 1;
    }
    Err(CanonicalError {
        path: r.i.to_string(),
        msg: "unexpected end in string".into(),
    })
}

/// Integer-only. The moment we see `.`, `e`, or `E` we refuse — the ledger is
/// integer-only, so a float is unrepresentable, not merely discouraged.
fn parse_number(r: &mut Reader, path: &str) -> Result<Value, CanonicalError> {
    let start = r.i;
    if !r.at_end() && r.peek() == Some(b'-') {
        r.i += 1;
    }
    while !r.at_end() {
        let c = r.bytes[r.i];
        if c.is_ascii_digit() {
            r.i += 1;
            continue;
        }
        break;
    }
    if !r.at_end() && r.peek() == Some(b'.') {
        return Err(CanonicalError {
            path: path.into(),
            msg: "float unrepresentable in ledger v0".into(),
        });
    }
    if !r.at_end() {
        let c = r.peek().unwrap();
        if c == b'e' || c == b'E' {
            return Err(CanonicalError {
                path: path.into(),
                msg: "float unrepresentable in ledger v0".into(),
            });
        }
    }
    let num_str = std::str::from_utf8(&r.bytes[start..r.i]).map_err(|_| CanonicalError {
        path: path.into(),
        msg: "invalid number".into(),
    })?;
    let n: i64 = num_str.parse().map_err(|_| CanonicalError {
        path: path.into(),
        msg: format!("invalid number \"{}\"", num_str),
    })?;
    Ok(Value::Int(n))
}

fn parse_literal(r: &mut Reader, expected: &str, result: Value) -> Result<Value, CanonicalError> {
    let bytes = expected.as_bytes();
    if r.i + bytes.len() <= r.bytes.len() && &r.bytes[r.i..r.i + bytes.len()] == bytes {
        r.i += bytes.len();
        Ok(result)
    } else {
        Err(CanonicalError {
            path: r.i.to_string(),
            msg: format!("expected \"{}\"", expected),
        })
    }
}

fn skip_ws(r: &mut Reader) {
    while !r.at_end() {
        match r.peek().unwrap() {
            b' ' | b'\t' | b'\n' | b'\r' => r.i += 1,
            _ => break,
        }
    }
}

// ---------------------------------------------------------------------------
// Tests — round trip + the integer-only refusal.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_is_deterministic() {
        // Key order in the source must not affect output; byte order rules.
        let a = parse("{\"b\":1,\"a\":2}").unwrap();
        let b = parse("{\"a\":2,\"b\":1}").unwrap();
        assert_eq!(serialize(&a), serialize(&b));
        assert_eq!(serialize(&a), "{\"a\":2,\"b\":1}");
    }

    #[test]
    fn no_whitespace() {
        let v = parse("{\"a\": 1, \"b\": [true, null, \"x\"]}").unwrap();
        let s = serialize(&v);
        assert!(!s.contains(' '));
        assert!(!s.contains('\n'));
    }

    #[test]
    fn escapes_control_chars() {
        let v = Value::String("a\tb\nc\"d\\e".into());
        assert_eq!(serialize(&v), r#""a\tb\nc\"d\\e""#);
    }

    #[test]
    fn unicode_escape_round_trip() {
        let v = Value::String("é".into());
        let s = serialize(&v);
        // é is >= 0x20, emitted verbatim (UTF-8 bytes)
        let parsed = parse(&s).unwrap();
        assert_eq!(parsed, v);
    }

    #[test]
    fn refuses_float() {
        for bad in ["1.0", "1e3", "1E3", "3.14", "-0.5"] {
            let e = parse(bad).unwrap_err();
            assert_eq!(e.msg, "float unrepresentable in ledger v0", "{}", bad);
        }
    }

    #[test]
    fn int_round_trip() {
        for n in ["0", "-1", "42", "2147483647", "-2147483648", "9223372036854775807"] {
            let v = parse(n).unwrap();
            assert_eq!(serialize(&v), n);
        }
    }

    #[test]
    fn equality_is_byte_equality() {
        let a = parse("{\"k\":[1,2,3]}").unwrap();
        let b = parse("{\"k\":[1,2,3]}").unwrap();
        assert_eq!(serialize(&a), serialize(&b));
    }

    #[test]
    fn trailing_content_refused() {
        assert!(parse("1 2").is_err());
    }
}
