//! The part of JSON that the ledger needs: whole numbers only. Object keys keep
//! their order, so a value always prints the same way and can be hashed.

#[derive(Clone, PartialEq, Debug)]
pub enum Json {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    List(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl From<&str> for Json {
    fn from(s: &str) -> Json {
        Json::Str(s.into())
    }
}
impl From<String> for Json {
    fn from(s: String) -> Json {
        Json::Str(s)
    }
}
impl From<bool> for Json {
    fn from(b: bool) -> Json {
        Json::Bool(b)
    }
}
impl From<u64> for Json {
    fn from(n: u64) -> Json {
        Json::Num(i64::try_from(n).expect("number too large for the ledger"))
    }
}
impl From<i64> for Json {
    fn from(n: i64) -> Json {
        Json::Num(n)
    }
}
impl From<Vec<Json>> for Json {
    fn from(l: Vec<Json>) -> Json {
        Json::List(l)
    }
}

/// `obj([("a", 1u64.into())])`
pub fn obj<const N: usize>(fields: [(&str, Json); N]) -> Json {
    Json::Obj(fields.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

impl Json {
    pub fn with(mut self, key: &str, value: impl Into<Json>) -> Json {
        if let Json::Obj(fields) = &mut self {
            fields.push((key.into(), value.into()));
        }
        self
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(f) => f.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn str(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(Json::Str(s)) => Some(s),
            _ => None,
        }
    }
    pub fn num(&self, key: &str) -> Option<i64> {
        match self.get(key) {
            Some(Json::Num(n)) => Some(*n),
            _ => None,
        }
    }

    pub fn parse(text: &str) -> Result<Json, String> {
        let mut p = Reader { s: text.as_bytes(), text, at: 0 };
        let v = p.value(0)?;
        p.space();
        if p.at < p.s.len() { Err(p.bad("extra text")) } else { Ok(v) }
    }
}

impl std::fmt::Display for Json {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Json::Null => write!(f, "null"),
            Json::Bool(b) => write!(f, "{b}"),
            Json::Num(n) => write!(f, "{n}"),
            Json::Str(s) => quote(s, f),
            Json::List(l) => {
                write!(f, "[")?;
                for (i, v) in l.iter().enumerate() {
                    write!(f, "{}{v}", if i > 0 { "," } else { "" })?;
                }
                write!(f, "]")
            }
            Json::Obj(o) => {
                write!(f, "{{")?;
                for (i, (k, v)) in o.iter().enumerate() {
                    write!(f, "{}", if i > 0 { "," } else { "" })?;
                    quote(k, f)?;
                    write!(f, ":{v}")?;
                }
                write!(f, "}}")
            }
        }
    }
}

fn quote(s: &str, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "\"")?;
    for c in s.chars() {
        match c {
            '"' => write!(f, "\\\"")?,
            '\\' => write!(f, "\\\\")?,
            '\n' => write!(f, "\\n")?,
            '\t' => write!(f, "\\t")?,
            // Escapes control characters, so a log can't drive a terminal.
            c if c.is_control() => write!(f, "\\u{:04x}", c as u32)?,
            c => write!(f, "{c}")?,
        }
    }
    write!(f, "\"")
}

struct Reader<'a> {
    s: &'a [u8],
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn bad(&self, what: &str) -> String {
        format!("bad JSON at byte {}: {what}", self.at)
    }
    fn space(&mut self) {
        while self.s.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }
    fn eat(&mut self, c: u8) -> bool {
        self.space();
        let hit = self.s.get(self.at) == Some(&c);
        self.at += hit as usize;
        hit
    }
    fn value(&mut self, depth: u32) -> Result<Json, String> {
        if depth > 64 {
            return Err(self.bad("nested too deep"));
        }
        self.space();
        for (word, v) in
            [("null", Json::Null), ("true", Json::Bool(true)), ("false", Json::Bool(false))]
        {
            if self.s[self.at..].starts_with(word.as_bytes()) {
                self.at += word.len();
                return Ok(v);
            }
        }
        match self.s.get(self.at) {
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b'[') => {
                self.at += 1;
                let mut l = vec![];
                if self.eat(b']') {
                    return Ok(Json::List(l));
                }
                loop {
                    l.push(self.value(depth + 1)?);
                    if self.eat(b']') {
                        return Ok(Json::List(l));
                    }
                    if !self.eat(b',') {
                        return Err(self.bad("expected , or ]"));
                    }
                }
            }
            Some(b'{') => {
                self.at += 1;
                let mut o: Vec<(String, Json)> = vec![];
                if self.eat(b'}') {
                    return Ok(Json::Obj(o));
                }
                loop {
                    self.space();
                    let k = self.string()?;
                    if o.iter().any(|(x, _)| *x == k) {
                        return Err(self.bad("repeated key"));
                    }
                    if !self.eat(b':') {
                        return Err(self.bad("expected :"));
                    }
                    o.push((k, self.value(depth + 1)?));
                    if self.eat(b'}') {
                        return Ok(Json::Obj(o));
                    }
                    if !self.eat(b',') {
                        return Err(self.bad("expected , or }"));
                    }
                }
            }
            _ => {
                let start = self.at;
                while self.s.get(self.at).is_some_and(|c| c.is_ascii_digit() || *c == b'-') {
                    self.at += 1;
                }
                self.text[start..self.at].parse().map(Json::Num).map_err(|_| self.bad("no value"))
            }
        }
    }
    fn string(&mut self) -> Result<String, String> {
        if !self.eat(b'"') {
            return Err(self.bad("expected a string"));
        }
        let mut out = String::new();
        loop {
            // `at` is always on a character boundary here.
            let Some(c) = self.text[self.at..].chars().next() else {
                return Err(self.bad("string not closed"));
            };
            self.at += c.len_utf8();
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = self.s.get(self.at).copied().unwrap_or(0);
                    if !e.is_ascii() {
                        return Err(self.bad("bad escape"));
                    }
                    self.at += 1;
                    out.push(match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'"' | b'\\' => e as char,
                        b'u' => {
                            let c = self
                                .text
                                .get(self.at..self.at + 4)
                                .and_then(|h| u32::from_str_radix(h, 16).ok())
                                .and_then(char::from_u32)
                                .ok_or_else(|| self.bad("bad escape"))?;
                            self.at += 4;
                            c
                        }
                        _ => return Err(self.bad("bad escape")),
                    });
                }
                c => out.push(c),
            }
        }
    }
}
