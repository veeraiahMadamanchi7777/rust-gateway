//! The migration report: one finding per policy, endpoint and stray
//! file, and the exit code they add up to.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Everything in the file is acted on.
    Supported,
    /// It deploys, but the named elements or attributes are not acted on.
    Partial,
    /// It cannot be deployed.
    Unsupported,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Status::Supported => "supported",
            Status::Partial => "partially supported",
            Status::Unsupported => "unsupported",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Policies,
    Endpoints,
    Files,
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub section: Section,
    /// The policy's name, or the file's path under the bundle root.
    pub name: String,
    /// What it is, such as ``Quota `Quota-1` ``.
    pub label: String,
    pub file: String,
    pub status: Status,
    /// What is not acted on, or why it cannot be deployed.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Report {
    /// Such as ``API proxy `weatherapi` revision 1``.
    pub bundle: String,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn count(&self, status: Status) -> usize {
        self.findings.iter().filter(|f| f.status == status).count()
    }

    /// 0 when the bundle works unchanged, 1 when anything in it is
    /// unsupported or only partially supported.
    pub fn exit_code(&self) -> u8 {
        u8::from(self.count(Status::Supported) != self.findings.len())
    }

    fn section(&self, f: &mut fmt::Formatter<'_>, section: Section, title: &str) -> fmt::Result {
        let mut found = self.findings.iter().filter(|x| x.section == section);
        let Some(first) = found.next() else {
            return Ok(());
        };
        writeln!(f, "\n{title}")?;
        for finding in std::iter::once(first).chain(found) {
            let Finding {
                status,
                label,
                file,
                ..
            } = finding;
            writeln!(f, "  {status:<20} {label}  ({file})")?;
            for note in &finding.notes {
                writeln!(f, "      {note}")?;
            }
        }
        Ok(())
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Migration report for {}", self.bundle)?;
        self.section(f, Section::Policies, "Policies")?;
        self.section(f, Section::Endpoints, "Endpoints and flows")?;
        self.section(f, Section::Files, "Other files")?;
        let count = |status| self.count(status);
        writeln!(
            f,
            "\nSummary: {} supported, {} partially supported, {} unsupported",
            count(Status::Supported),
            count(Status::Partial),
            count(Status::Unsupported)
        )?;
        match self.exit_code() {
            0 => writeln!(f, "This bundle works unchanged."),
            _ => writeln!(f, "This bundle would not behave as it does on Apigee."),
        }
    }
}
