use crate::ElementReader;

/// Which named values a `<Copy>` or `<Remove>` group covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// The group element is absent.
    None,
    /// The group element is empty: every value.
    All,
    Named(Vec<String>),
}

impl Selection {
    /// Read a group such as `<Headers><Header name="h1"/></Headers>`. An
    /// entry whose text is `false` is left out.
    pub fn parse(reader: ElementReader<'_>, group: &str, item: &str) -> Self {
        let Some(group) = reader.child(group) else {
            return Selection::None;
        };
        let entries: Vec<_> = group.element().children_named(item).collect();
        if entries.is_empty() {
            return Selection::All;
        }
        let names = entries
            .iter()
            .filter(|e| !e.text.eq_ignore_ascii_case("false"))
            .filter_map(|e| e.attr("name"))
            .map(str::to_string)
            .collect();
        Selection::Named(names)
    }

    pub fn includes(&self, name: &str, ignore_case: bool) -> bool {
        match self {
            Selection::None => false,
            Selection::All => true,
            Selection::Named(names) => names
                .iter()
                .any(|n| n == name || (ignore_case && n.eq_ignore_ascii_case(name))),
        }
    }
}

/// A flag element such as `<Payload>true</Payload>`: present and not
/// `false` means yes.
pub fn flag(reader: ElementReader<'_>, name: &str) -> bool {
    reader
        .child(name)
        .is_some_and(|c| !c.element().text.eq_ignore_ascii_case("false"))
}
