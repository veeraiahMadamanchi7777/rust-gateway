//! Splits an XPath expression into tokens.

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Slash,
    DoubleSlash,
    LBracket,
    RBracket,
    LParen,
    RParen,
    At,
    Comma,
    Dot,
    DotDot,
    Pipe,
    Plus,
    Minus,
    Star,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Axis,
    Dollar,
    Literal(String),
    Number(f64),
    /// A name, possibly `prefix:local` or `prefix:*`.
    Name(String),
}

const TWO: [(&str, Token); 6] = [
    ("//", Token::DoubleSlash),
    ("..", Token::DotDot),
    ("::", Token::Axis),
    ("!=", Token::Ne),
    ("<=", Token::Le),
    (">=", Token::Ge),
];

const ONE: [(char, Token); 15] = [
    ('/', Token::Slash),
    ('[', Token::LBracket),
    (']', Token::RBracket),
    ('(', Token::LParen),
    (')', Token::RParen),
    ('@', Token::At),
    (',', Token::Comma),
    ('.', Token::Dot),
    ('|', Token::Pipe),
    ('+', Token::Plus),
    ('-', Token::Minus),
    ('*', Token::Star),
    ('=', Token::Eq),
    ('<', Token::Lt),
    ('>', Token::Gt),
];

pub fn tokens(source: &str) -> Result<Vec<Token>, String> {
    let mut out = Vec::new();
    let mut rest = source.trim_start();
    while let Some(first) = rest.chars().next() {
        let (token, used) = next(rest, first)?;
        out.push(token);
        rest = rest[used..].trim_start();
    }
    Ok(out)
}

/// The token at the start of `rest` and its length in bytes.
fn next(rest: &str, first: char) -> Result<(Token, usize), String> {
    let second = rest.chars().nth(1);
    if first.is_ascii_digit() || (first == '.' && second.is_some_and(|c| c.is_ascii_digit())) {
        return number(rest);
    }
    if first == '"' || first == '\'' {
        return literal(rest, first);
    }
    if first.is_alphabetic() || first == '_' {
        return Ok(name(rest));
    }
    if first == '$' {
        return Ok((Token::Dollar, 1));
    }
    if let Some((text, token)) = TWO.iter().find(|(text, _)| rest.starts_with(text)) {
        return Ok((token.clone(), text.len()));
    }
    match ONE.iter().find(|(c, _)| *c == first) {
        Some((_, token)) => Ok((token.clone(), 1)),
        None => Err(format!("unexpected character `{first}`")),
    }
}

fn number(rest: &str) -> Result<(Token, usize), String> {
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(rest.len());
    let value = rest[..end]
        .parse()
        .map_err(|_| format!("`{}` is not a number", &rest[..end]))?;
    Ok((Token::Number(value), end))
}

fn literal(rest: &str, quote: char) -> Result<(Token, usize), String> {
    match rest[1..].find(quote) {
        Some(end) => Ok((Token::Literal(rest[1..=end].to_string()), end + 2)),
        None => Err("a string literal is not closed".to_string()),
    }
}

fn name_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.')
}

/// An NCName, then `:` and another NCName or `*` unless the colon starts
/// an axis separator (`::`).
fn name(rest: &str) -> (Token, usize) {
    let ncname = |text: &str| text.find(|c| !name_char(c)).unwrap_or(text.len());
    let mut end = ncname(rest);
    let after = &rest[end..];
    if after.starts_with(':') && !after.starts_with("::") {
        let local = &after[1..];
        if local.starts_with('*') {
            end += 2;
        } else if local.starts_with(|c: char| c.is_alphabetic() || c == '_') {
            end += 1 + ncname(local);
        }
    }
    (Token::Name(rest[..end].to_string()), end)
}
