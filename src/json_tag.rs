//! Minimal JSON-to-NBT (`mod_api::Tag`) parser for embedding `noise_settings` JSON.

use mod_api::{Compound, Tag};
use std::collections::BTreeMap;

pub fn parse_json_compound(src: &str) -> Result<Compound, String> {
    let mut p = Parser {
        bytes: src.as_bytes(),
        pos: 0,
    };
    p.skip_ws();
    match p.parse_value()? {
        Tag::Compound(c) => Ok(c),
        _ => Err("expected JSON object".into()),
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn expect(&mut self, ch: u8) -> Result<(), String> {
        self.skip_ws();
        match self.next() {
            Some(b) if b == ch => Ok(()),
            other => Err(format!("expected {:?}, got {:?}", ch as char, other)),
        }
    }

    fn parse_value(&mut self) -> Result<Tag, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(|s| Tag::String(s.as_str().into())),
            Some(b't') => {
                self.pos += 4;
                Ok(Tag::Byte(1))
            }
            Some(b'f') => {
                self.pos += 5;
                Ok(Tag::Byte(0))
            }
            Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
            other => Err(format!("unexpected byte {:?}", other)),
        }
    }

    fn parse_object(&mut self) -> Result<Tag, String> {
        self.expect(b'{')?;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Tag::Compound(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.expect(b':')?;
            let val = self.parse_value()?;
            map.insert(key.as_str().into(), val);
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b'}') => break,
                other => return Err(format!("expected , or }}, got {:?}", other)),
            }
        }
        Ok(Tag::Compound(map))
    }

    fn parse_array(&mut self) -> Result<Tag, String> {
        self.expect(b'[')?;
        let mut list = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Tag::List(list));
        }
        loop {
            list.push(self.parse_value()?);
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b']') => break,
                other => return Err(format!("expected , or ], got {:?}", other)),
            }
        }
        Ok(Tag::List(list))
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        while let Some(b) = self.next() {
            match b {
                b'"' => return Ok(out),
                b'\\' => match self.next() {
                    Some(b'"') => out.push('"'),
                    Some(b'\\') => out.push('\\'),
                    Some(b'/') => out.push('/'),
                    Some(b'n') => out.push('\n'),
                    Some(b'r') => out.push('\r'),
                    Some(b't') => out.push('\t'),
                    Some(b'u') => {
                        let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                            .map_err(|_| "bad unicode escape")?;
                        let code = u32::from_str_radix(hex, 16).map_err(|_| "bad hex")?;
                        if let Some(c) = char::from_u32(code) {
                            out.push(c);
                        }
                        self.pos += 4;
                    }
                    other => return Err(format!("unknown escape {:?}", other)),
                },
                _ => out.push(b as char),
            }
        }
        Err("unterminated string".into())
    }

    fn parse_number(&mut self) -> Result<Tag, String> {
        let start = self.pos;
        let mut is_float = false;
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || b == b'-' || b == b'+' {
                self.pos += 1;
            } else if b == b'.' || b == b'e' || b == b'E' {
                is_float = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "bad num")?;
        if is_float {
            let f: f64 = s.parse().map_err(|_| format!("bad float: {s}"))?;
            Ok(Tag::Double(f.to_bits()))
        } else {
            let i: i64 = s.parse().map_err(|_| format!("bad int: {s}"))?;
            if let Ok(i32_val) = i32::try_from(i) {
                Ok(Tag::Int(i32_val))
            } else {
                Ok(Tag::Long(i))
            }
        }
    }
}
