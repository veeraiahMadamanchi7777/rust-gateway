use crate::ElementReader;
use gw_core::ConfigError;

/// A named value a `<Copy>` or `<Remove>` picks: `h3` is every value of
/// `h3`, `h3.2` its second value only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    pub name: String,
    /// 1-based; `None` is every value.
    pub index: Option<usize>,
}

/// Which named values a `<Copy>` or `<Remove>` group covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// The group element is absent.
    None,
    /// The group element is empty: every value.
    All,
    Named(Vec<Pick>),
}

impl Selection {
    /// Read a group such as `<Headers><Header name="h1"/></Headers>`, and
    /// items written directly under the action (`<Remove><QueryParam
    /// name="q"/></Remove>`, as the page's examples do). An entry whose
    /// text is `false` is left out.
    pub fn parse(reader: ElementReader<'_>, group: &str, item: &str) -> Result<Self, ConfigError> {
        let grouped = reader.child(group);
        let direct: Vec<_> = reader.element().children_named(item).collect();
        if grouped.is_none() && direct.is_empty() {
            return Ok(Selection::None);
        }
        let inner = grouped.map(|g| g.element().children_named(item).collect::<Vec<_>>());
        let entries: Vec<_> = inner
            .unwrap_or_default()
            .into_iter()
            .chain(direct)
            .collect();
        if entries.is_empty() {
            return Ok(Selection::All);
        }
        let named = entries
            .iter()
            .filter(|e| !e.text.eq_ignore_ascii_case("false"))
            .filter_map(|e| e.attr("name"))
            .map(|name| pick(reader, item, name))
            .collect::<Result<_, _>>()?;
        Ok(Selection::Named(named))
    }

    /// Whether every value of `name` is covered.
    pub fn includes(&self, name: &str, ignore_case: bool) -> bool {
        match self {
            Selection::None => false,
            Selection::All => true,
            Selection::Named(picks) => picks
                .iter()
                .any(|p| p.index.is_none() && same(&p.name, name, ignore_case)),
        }
    }

    /// The picks that name one value by its index.
    pub fn indexed(&self) -> Vec<&Pick> {
        match self {
            Selection::Named(picks) => picks.iter().filter(|p| p.index.is_some()).collect(),
            _ => Vec::new(),
        }
    }
}

pub fn same(a: &str, b: &str, ignore_case: bool) -> bool {
    a == b || (ignore_case && a.eq_ignore_ascii_case(b))
}

/// `name.N` names the N-th value; an index of 0 or below is InvalidIndex.
fn pick(reader: ElementReader<'_>, item: &str, name: &str) -> Result<Pick, ConfigError> {
    let whole = || Pick {
        name: name.to_string(),
        index: None,
    };
    let Some((base, suffix)) = name.rsplit_once('.') else {
        return Ok(whole());
    };
    match suffix.parse::<i64>() {
        Ok(index) if index > 0 => Ok(Pick {
            name: base.to_string(),
            index: Some(index as usize),
        }),
        Ok(_) => Err(reader.error(
            item,
            &format!("InvalidIndex: `{name}`, an index starts at 1"),
        )),
        Err(_) => Ok(whole()),
    }
}

/// A flag element such as `<Payload>true</Payload>`: present and not
/// `false` means yes.
pub fn flag(reader: ElementReader<'_>, name: &str) -> bool {
    reader
        .child(name)
        .is_some_and(|c| !c.element().text.eq_ignore_ascii_case("false"))
}
