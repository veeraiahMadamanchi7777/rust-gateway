//! `REPORT.md` and the exit code. Every object of the export ends in one
//! of three lists, by the rule `migrate-check` uses for bundles:
//! translated (it does what the source did), approximated (it deploys and
//! the difference is stated), not translated (named, with the reason).
//! Secrets are counted, never printed.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fidelity {
    Translated,
    Approximated,
    NotTranslated,
}

impl fmt::Display for Fidelity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Fidelity::Translated => "translated",
            Fidelity::Approximated => "approximated",
            Fidelity::NotTranslated => "not translated",
        })
    }
}

/// One object of the export and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Such as ``service `orders` `` or ``plugin `cors` (global)``.
    pub object: String,
    pub fidelity: Fidelity,
    /// The differences, or why it was not translated.
    pub notes: Vec<String>,
}

impl Entry {
    /// Translated when `notes` is empty, approximated otherwise.
    pub fn with_notes(object: impl Into<String>, notes: Vec<String>) -> Entry {
        let fidelity = match notes.is_empty() {
            true => Fidelity::Translated,
            false => Fidelity::Approximated,
        };
        let object = object.into();
        Entry {
            object,
            fidelity,
            notes,
        }
    }

    /// Translated, with a remark that is not a difference (such as
    /// "disabled in Kong; nothing was written").
    pub fn translated_with(object: impl Into<String>, remark: impl Into<String>) -> Entry {
        Entry {
            object: object.into(),
            fidelity: Fidelity::Translated,
            notes: vec![remark.into()],
        }
    }

    pub fn not_translated(object: impl Into<String>, reason: impl Into<String>) -> Entry {
        Entry {
            object: object.into(),
            fidelity: Fidelity::NotTranslated,
            notes: vec![reason.into()],
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    /// Such as ``Kong export `kong.yaml` ``.
    pub source: String,
    pub entries: Vec<Entry>,
    /// How many credentials went to the config files.
    pub secrets: usize,
}

impl Report {
    pub fn add(&mut self, entry: Entry) {
        self.entries.push(entry);
    }

    pub fn count(&self, fidelity: Fidelity) -> usize {
        self.entries
            .iter()
            .filter(|e| e.fidelity == fidelity)
            .count()
    }

    /// The entry for an object, by its name as the report writes it
    /// without backquotes: `plugin cors (global)`.
    pub fn find(&self, object: &str) -> Option<&Entry> {
        self.entries
            .iter()
            .find(|e| e.object == object || e.object.replace('`', "") == object)
    }

    /// 1 when anything is not translated, 0 otherwise.
    pub fn exit_code(&self) -> u8 {
        u8::from(self.count(Fidelity::NotTranslated) > 0)
    }

    fn list(&self, f: &mut fmt::Formatter<'_>, fidelity: Fidelity, title: &str) -> fmt::Result {
        let found: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| e.fidelity == fidelity)
            .collect();
        writeln!(f, "\n## {title} ({})\n", found.len())?;
        if found.is_empty() {
            return writeln!(f, "Nothing.");
        }
        for entry in found {
            writeln!(f, "- {}", entry.object)?;
            for note in &entry.notes {
                writeln!(f, "  - {}", note.replace('\n', "\n    "))?;
            }
        }
        Ok(())
    }

    /// The closing paragraph: secrets and what to do next.
    fn closing(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "\n## Secrets\n")?;
        match self.secrets {
            0 => writeln!(f, "The export holds no credentials.")?,
            n => writeln!(
                f,
                "{n} credential(s) were written to `config/org/importKeys.json` and appear \
                 nowhere else."
            )?,
        }
        writeln!(f, "\n## Next\n")?;
        writeln!(
            f,
            "Run `rust-gateway migrate-check` on each bundle, then `apply` the `config` directory \
             and `deploy` the shared flows before the proxies."
        )?;
        match self.exit_code() {
            0 => writeln!(f, "\nEverything was translated or approximated."),
            _ => writeln!(f, "\nSomething was not translated: see the list above."),
        }
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "# Import report\n\nSource: {}", self.source)?;
        let count = |fidelity| self.count(fidelity);
        writeln!(
            f,
            "\nSummary: {} translated, {} approximated, {} not translated",
            count(Fidelity::Translated),
            count(Fidelity::Approximated),
            count(Fidelity::NotTranslated)
        )?;
        self.list(f, Fidelity::Translated, "Translated")?;
        self.list(f, Fidelity::Approximated, "Approximated")?;
        self.list(f, Fidelity::NotTranslated, "Not translated")?;
        self.closing(f)
    }
}
