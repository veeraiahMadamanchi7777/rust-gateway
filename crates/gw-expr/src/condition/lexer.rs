use super::ast::Op;
use gw_core::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    LParen,
    RParen,
    And,
    Or,
    Not,
    Op(Op),
    Str(String),
    Lit(Value),
    Var(String),
}

/// Symbol operators, longest first so `~~` wins over `~`.
const SYMBOLS: &[(&str, Tok)] = &[
    ("~~", Tok::Op(Op::JavaRegex)),
    ("~/", Tok::Op(Op::MatchesPath)),
    (":=", Tok::Op(Op::EqIgnoreCase)),
    ("=|", Tok::Op(Op::StartsWith)),
    ("==", Tok::Op(Op::Eq)),
    ("!=", Tok::Op(Op::Ne)),
    (">=", Tok::Op(Op::Ge)),
    ("<=", Tok::Op(Op::Le)),
    ("&&", Tok::And),
    ("||", Tok::Or),
    ("=", Tok::Op(Op::Eq)),
    (">", Tok::Op(Op::Gt)),
    ("<", Tok::Op(Op::Lt)),
    ("~", Tok::Op(Op::Matches)),
    ("!", Tok::Not),
    ("(", Tok::LParen),
    (")", Tok::RParen),
];

/// Characters that end a bare word.
const WORD_END: &str = "()=!<>~&|\"':";

pub fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut pos = 0;
    let mut out = Vec::new();
    while pos < chars.len() {
        let c = chars[pos];
        if c.is_whitespace() {
            pos += 1;
        } else if c == '"' || c == '\'' {
            out.push(quoted(&chars, &mut pos)?);
        } else if let Some((symbol, tok)) = symbol_at(&chars[pos..]) {
            out.push(tok);
            pos += symbol.chars().count();
        } else {
            out.push(word(&chars, &mut pos)?);
        }
    }
    Ok(out)
}

fn symbol_at(rest: &[char]) -> Option<(&'static str, Tok)> {
    SYMBOLS
        .iter()
        .find(|(symbol, _)| {
            rest.iter()
                .take(symbol.chars().count())
                .copied()
                .eq(symbol.chars())
        })
        .map(|(symbol, tok)| (*symbol, tok.clone()))
}

/// Double quotes make a string literal. Single quotes enclose a variable
/// name that contains operator characters.
fn quoted(chars: &[char], pos: &mut usize) -> Result<Tok, String> {
    let quote = chars[*pos];
    let mut text = String::new();
    *pos += 1;
    loop {
        match chars.get(*pos) {
            None => return Err("unterminated quoted string".into()),
            Some('\\') if chars.get(*pos + 1) == Some(&quote) => {
                text.push(quote);
                *pos += 2;
            }
            Some(&c) if c == quote => {
                *pos += 1;
                break;
            }
            Some(&c) => {
                text.push(c);
                *pos += 1;
            }
        }
    }
    Ok(if quote == '"' {
        Tok::Str(text)
    } else {
        Tok::Var(text)
    })
}

fn word(chars: &[char], pos: &mut usize) -> Result<Tok, String> {
    let start = *pos;
    while *pos < chars.len() && !chars[*pos].is_whitespace() && !WORD_END.contains(chars[*pos]) {
        *pos += 1;
    }
    if *pos == start {
        return Err(format!("unexpected character `{}`", chars[start]));
    }
    let text: String = chars[start..*pos].iter().collect();
    Ok(classify(&text))
}

fn classify(word: &str) -> Tok {
    match word.to_ascii_lowercase().as_str() {
        "and" => Tok::And,
        "or" => Tok::Or,
        "not" => Tok::Not,
        "null" => Tok::Lit(Value::Null),
        "true" => Tok::Lit(Value::Bool(true)),
        "false" => Tok::Lit(Value::Bool(false)),
        lower => match word_operator(lower) {
            Some(op) => Tok::Op(op),
            None => number(word)
                .map(Tok::Lit)
                .unwrap_or_else(|| Tok::Var(word.to_string())),
        },
    }
}

fn word_operator(lower: &str) -> Option<Op> {
    Some(match lower {
        "equals" | "is" => Op::Eq,
        "notequals" | "isnot" => Op::Ne,
        "equalscaseinsensitive" => Op::EqIgnoreCase,
        "greaterthan" => Op::Gt,
        "greaterthanorequals" => Op::Ge,
        "lesserthan" => Op::Lt,
        "lesserthanorequals" => Op::Le,
        "javaregex" => Op::JavaRegex,
        "matches" | "like" => Op::Matches,
        "matchespath" | "likepath" => Op::MatchesPath,
        "startswith" => Op::StartsWith,
        _ => return None,
    })
}

/// Integer unless it has a decimal point or an `f`/`d` suffix; `l` marks a long.
fn number(word: &str) -> Option<Value> {
    let first = word.chars().next()?;
    if !(first.is_ascii_digit() || first == '-' || first == '+') {
        return None;
    }
    let body = &word[..word.len() - 1];
    match word.chars().last()?.to_ascii_lowercase() {
        'f' | 'd' => body.parse().ok().map(Value::Float),
        'l' => body.parse().ok().map(Value::Int),
        _ => word
            .parse()
            .ok()
            .map(Value::Int)
            .or_else(|| word.parse().ok().map(Value::Float)),
    }
}
