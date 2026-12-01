use super::deploy_error::deploy_error;
use super::faults::Failure;
use super::part_value::Part;
use super::pattern_check;
use super::source::Input;
use gw_core::{ConfigError, MessageContext};
use gw_kit::{ElementReader, PatternExtractor, PatternStyle};

/// One `<URIPath>`, `<QueryParam>`, `<Header>`, `<FormParam>` or
/// `<Variable>` element with its patterns.
pub struct Extraction {
    part: Part,
    patterns: Vec<PatternExtractor>,
}

const KINDS: [&str; 5] = ["URIPath", "QueryParam", "Header", "FormParam", "Variable"];

pub fn parse_all(reader: ElementReader<'_>, policy: &str) -> Result<Vec<Extraction>, ConfigError> {
    let mut out = Vec::new();
    for element in &reader.element().children {
        if !KINDS.contains(&element.name.as_str()) {
            continue;
        }
        let name = element.attr("name").unwrap_or_default().trim();
        if name.is_empty() && element.name != "URIPath" {
            let problem = format!("<{}> needs a `name` attribute", element.name);
            return Err(deploy_error(policy, "MissingName", &problem));
        }
        let part = Part::parse(&element.name, name);
        let style = match part {
            Part::UriPath => PatternStyle::Path,
            _ => PatternStyle::Text,
        };
        let patterns = pattern_check::compile(policy, element, style)?;
        out.push(Extraction { part, patterns });
    }
    Ok(out)
}

impl Extraction {
    pub fn reads_message(&self) -> bool {
        !matches!(self.part, Part::Variable(_))
    }

    /// The captures of the best matching pattern: the one with the most
    /// path segments, the first on a tie. Nothing when no pattern matches.
    pub fn extract(
        &self,
        ctx: &MessageContext,
        input: &Input,
        ignore_unresolved: bool,
    ) -> Result<Vec<(String, String)>, Failure> {
        let Some(value) = self.part.value(ctx, input, ignore_unresolved)? else {
            return Ok(Vec::new());
        };
        let mut best: Option<(usize, Vec<(String, String)>)> = None;
        for pattern in &self.patterns {
            let segments = pattern.source().split('/').count();
            let better = best.as_ref().is_none_or(|(most, _)| segments > *most);
            if let (true, Some(found)) = (better, pattern.extract(&value)) {
                best = Some((segments, found));
            }
        }
        Ok(best.map(|(_, found)| found).unwrap_or_default())
    }
}
