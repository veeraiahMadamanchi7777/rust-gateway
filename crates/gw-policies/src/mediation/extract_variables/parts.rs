use gw_core::{ConfigError, Message, MessageContext, Variables};
use gw_kit::{form, ElementReader, PatternExtractor, PatternStyle};

/// Where a pattern group reads its input from.
enum Part {
    UriPath,
    /// A named value and its 1-based occurrence (`w.2` is the second `w`).
    Query(String, usize),
    Header(String, usize),
    Form(String, usize),
    Variable(String),
}

/// One `<URIPath>`, `<QueryParam>`, `<Header>`, `<FormParam>` or
/// `<Variable>` element with its patterns.
pub struct Extraction {
    part: Part,
    patterns: Vec<PatternExtractor>,
}

const KINDS: [&str; 5] = ["URIPath", "QueryParam", "Header", "FormParam", "Variable"];

pub fn parse_all(reader: ElementReader<'_>) -> Result<Vec<Extraction>, ConfigError> {
    let mut out = Vec::new();
    for element in &reader.element().children {
        if KINDS.contains(&element.name.as_str()) {
            let name = element.attr("name").unwrap_or_default();
            let part = match element.name.as_str() {
                "URIPath" => Part::UriPath,
                "QueryParam" => indexed(name, Part::Query),
                "Header" => indexed(name, Part::Header),
                "FormParam" => indexed(name, Part::Form),
                _ => Part::Variable(name.to_string()),
            };
            let style = match part {
                Part::UriPath => PatternStyle::Path,
                _ => PatternStyle::Text,
            };
            let patterns = element
                .children_named("Pattern")
                .map(|p| PatternExtractor::new(&p.text, p.bool_attr("ignoreCase", false), style))
                .collect::<Result<_, _>>()
                .map_err(|e| reader.error(&element.name, &e))?;
            out.push(Extraction { part, patterns });
        }
    }
    Ok(out)
}

/// Split `w.2` into the name and its occurrence.
fn indexed(name: &str, make: fn(String, usize) -> Part) -> Part {
    match name.rsplit_once('.') {
        Some((base, index)) if index.parse::<usize>().is_ok_and(|i| i > 0) => {
            make(base.to_string(), index.parse().unwrap_or(1))
        }
        _ => make(name.to_string(), 1),
    }
}

fn nth<'a>(
    pairs: impl Iterator<Item = (&'a str, &'a str)>,
    name: &str,
    n: usize,
) -> Option<String> {
    pairs
        .filter(|(k, _)| *k == name)
        .nth(n - 1)
        .map(|(_, v)| v.to_string())
}

impl Extraction {
    pub fn reads_message(&self) -> bool {
        !matches!(self.part, Part::Variable(_))
    }

    fn input(&self, ctx: &MessageContext, message: Option<&Message>) -> Option<String> {
        let pairs = |list: &'_ [(String, String)], name: &str, n: usize| {
            nth(list.iter().map(|(k, v)| (k.as_str(), v.as_str())), name, n)
        };
        match &self.part {
            Part::Variable(name) => ctx.get(name).map(|v| v.to_string()),
            Part::UriPath => ctx
                .get("proxy.pathsuffix")
                .map(|v| v.to_string())
                .or_else(|| message.map(|m| m.path.clone())),
            Part::Query(name, n) => pairs(&message?.query, name, *n),
            Part::Form(name, n) => pairs(&form::read(message?), name, *n),
            Part::Header(name, n) => {
                let values = message?.headers.get_all(name);
                values.get(n - 1).map(|v| v.to_string())
            }
        }
    }

    /// The captures of the best matching pattern: the one with the most
    /// path segments, the first on a tie.
    pub fn extract(
        &self,
        ctx: &MessageContext,
        message: Option<&Message>,
    ) -> Vec<(String, String)> {
        let Some(input) = self.input(ctx, message) else {
            return Vec::new();
        };
        let mut best: Option<(usize, Vec<(String, String)>)> = None;
        for pattern in &self.patterns {
            let segments = pattern.source().split('/').count();
            let better = best.as_ref().is_none_or(|(most, _)| segments > *most);
            if let (true, Some(found)) = (better, pattern.extract(&input)) {
                best = Some((segments, found));
            }
        }
        best.map(|(_, found)| found).unwrap_or_default()
    }
}
