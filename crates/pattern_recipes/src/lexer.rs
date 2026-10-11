//! Bounded lexer.

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Number { value: f64, mm: bool },
    Sym(char),
    Cmp(&'static str),
    Newline,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
    pub col: usize,
}

pub const MAX_IDENT: usize = 64;
pub const MAX_NUMBER_ABS: f64 = 1.0e6;

pub fn lex(src: &str, max_tokens: usize) -> Result<Vec<Token>, (usize, usize, String)> {
    let mut out = Vec::new();
    for (li, line) in src.lines().enumerate() {
        let line_no = li + 1;
        let code = line.split('#').next().unwrap_or("");
        let chars: Vec<char> = code.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            let col = i + 1;
            if c == ' ' || c == '\t' {
                i += 1;
            } else if c.is_ascii_alphabetic() || c == '_' {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                if s.len() > MAX_IDENT {
                    return Err((line_no, col, "identifier too long".into()));
                }
                out.push(Token {
                    tok: Tok::Ident(s),
                    line: line_no,
                    col,
                });
            } else if c.is_ascii_digit()
                || (c == '.' && chars.get(i + 1).is_some_and(char::is_ascii_digit))
            {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                let value: f64 = s
                    .parse()
                    .map_err(|_| (line_no, col, format!("invalid number '{s}'")))?;
                if !value.is_finite() || value.abs() > MAX_NUMBER_ABS {
                    return Err((line_no, col, "number out of range".into()));
                }
                let mm = chars.get(i) == Some(&'m') && chars.get(i + 1) == Some(&'m');
                if mm {
                    i += 2;
                }
                if i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    return Err((
                        line_no,
                        i + 1,
                        "unknown unit suffix (only 'mm' is allowed)".into(),
                    ));
                }
                out.push(Token {
                    tok: Tok::Number { value, mm },
                    line: line_no,
                    col,
                });
            } else if matches!(c, '<' | '>') {
                let eq = chars.get(i + 1) == Some(&'=');
                let op = match (c, eq) {
                    ('<', true) => "<=",
                    ('<', false) => "<",
                    ('>', true) => ">=",
                    _ => ">",
                };
                i += if eq { 2 } else { 1 };
                out.push(Token {
                    tok: Tok::Cmp(op),
                    line: line_no,
                    col,
                });
            } else if "+-*/()=:.,".contains(c) {
                out.push(Token {
                    tok: Tok::Sym(c),
                    line: line_no,
                    col,
                });
                i += 1;
            } else {
                return Err((
                    line_no,
                    col,
                    format!("unexpected character '{}'", c.escape_default()),
                ));
            }
            if out.len() > max_tokens {
                return Err((line_no, col, "token budget exceeded".into()));
            }
        }
        out.push(Token {
            tok: Tok::Newline,
            line: line_no,
            col: chars.len() + 1,
        });
    }
    Ok(out)
}
