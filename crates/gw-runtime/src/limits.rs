//! The payload size a flow may buffer: `request.payload.parse.limit` on
//! a proxy endpoint, `response.payload.parse.limit` on a target endpoint.

const MEGABYTE: usize = 1024 * 1024;
/// Apigee's default when the property is absent.
pub const DEFAULT_LIMIT: usize = 10 * MEGABYTE;

/// `10M` to `30M`, in bytes.
pub fn parse_limit(name: &str, text: Option<&str>) -> Result<usize, String> {
    let Some(text) = text else {
        return Ok(DEFAULT_LIMIT);
    };
    let digits = text.trim().trim_end_matches(['M', 'm']);
    let megabytes: usize = digits
        .parse()
        .map_err(|_| format!("{name} must be a size in megabytes such as 10M"))?;
    if !(10..=30).contains(&megabytes) {
        return Err(format!("{name} must be between 10M and 30M"));
    }
    Ok(megabytes * MEGABYTE)
}

/// A boolean property; anything but `true` is false.
pub fn flag(text: Option<&str>, default: bool) -> bool {
    text.map_or(default, |t| t.trim().eq_ignore_ascii_case("true"))
}

/// A property that holds milliseconds.
pub fn millis(name: &str, text: Option<&str>) -> Result<Option<std::time::Duration>, String> {
    let Some(text) = text else {
        return Ok(None);
    };
    let value = text.trim().parse();
    let value: u64 = value.map_err(|_| format!("{name} must be a number of milliseconds"))?;
    Ok(Some(std::time::Duration::from_millis(value)))
}
