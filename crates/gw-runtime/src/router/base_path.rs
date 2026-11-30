/// A proxy endpoint's base path. A `*` segment matches exactly one path
/// segment, as in `/team/*/members`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasePath {
    /// `None` is a wildcard segment.
    segments: Vec<Option<String>>,
}

impl BasePath {
    pub fn parse(base_path: &str) -> BasePath {
        let parts = base_path.split('/').filter(|s| !s.is_empty());
        let segments = parts.map(|s| (s != "*").then(|| s.to_string())).collect();
        BasePath { segments }
    }

    /// When the path lies under this base path, the rest of the path (the
    /// path suffix): empty, or starting with `/`.
    pub fn suffix<'a>(&self, path: &'a str) -> Option<&'a str> {
        let mut rest = path;
        for segment in &self.segments {
            let after_slash = rest.strip_prefix('/')?;
            let end = after_slash.find('/').unwrap_or(after_slash.len());
            let (found, tail) = after_slash.split_at(end);
            let matches = match segment {
                Some(literal) => literal == found,
                None => !found.is_empty(),
            };
            if !matches {
                return None;
            }
            rest = tail;
        }
        if self.segments.is_empty() && rest == "/" {
            return Some("");
        }
        (rest.is_empty() || rest.starts_with('/')).then_some(rest)
    }

    /// Orders matches: more segments win, then more literal segments.
    pub fn rank(&self) -> (usize, usize) {
        let literals = self.segments.iter().filter(|s| s.is_some()).count();
        (self.segments.len(), literals)
    }
}
