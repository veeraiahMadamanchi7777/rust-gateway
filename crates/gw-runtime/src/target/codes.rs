/// A set of HTTP status codes written as in Apigee's `success.codes`
/// property: `1xx,2xx,3xx,404`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeSet(Vec<(u16, u16)>);

impl CodeSet {
    pub fn parse(text: &str) -> Result<CodeSet, String> {
        let entries = text.split(',').map(str::trim).filter(|e| !e.is_empty());
        let ranges: Result<Vec<_>, _> = entries.map(range).collect();
        Ok(CodeSet(ranges?))
    }

    pub fn contains(&self, status: u16) -> bool {
        self.0
            .iter()
            .any(|(low, high)| (*low..=*high).contains(&status))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// `2xx` is 200 to 299; `404` is itself.
fn range(entry: &str) -> Result<(u16, u16), String> {
    let bound = |fill: &str| entry.to_ascii_lowercase().replace('x', fill).parse::<u16>();
    match (bound("0"), bound("9")) {
        (Ok(low), Ok(high)) => Ok((low, high)),
        _ => Err(format!(
            "`{entry}` is not a status code or a pattern like 2xx"
        )),
    }
}
