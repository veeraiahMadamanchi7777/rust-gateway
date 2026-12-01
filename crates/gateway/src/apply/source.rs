//! Where the configuration comes from: the Maven config plugin's
//! multi-file directory (`org/`, `env/<env>/`, `api/<proxy>/`) or its
//! single-file `edge.json` (`orgConfig`, `envConfig.<env>`,
//! `apiConfig.<proxy>`). Both become the same [`Config`].

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The entities of one scope, by kind (`kvms`, `targetServers`, ...).
/// A kind holds one value per file it was read from.
#[derive(Debug, Default, Clone)]
pub struct Section {
    kinds: BTreeMap<String, Vec<Value>>,
}

impl Section {
    /// Every file's content for a kind.
    pub fn files(&self, kind: &str) -> &[Value] {
        self.kinds.get(kind).map_or(&[], Vec::as_slice)
    }

    /// The items of every file of a kind that holds a JSON array.
    pub fn items(&self, kind: &str) -> Vec<Value> {
        let arrays = self.files(kind).iter().filter_map(Value::as_array);
        arrays.flatten().cloned().collect()
    }

    pub fn kinds(&self) -> impl Iterator<Item = &String> {
        self.kinds.keys()
    }
}

#[derive(Debug, Default, Clone)]
pub struct Config {
    pub org: Section,
    pub envs: BTreeMap<String, Section>,
    pub apis: BTreeMap<String, Section>,
    /// What relative file paths inside the configuration start from,
    /// when they are not found from the current directory.
    pub base: PathBuf,
}

fn read(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// `kvms.json` and `kvms-targets.json` are both of kind `kvms`.
fn kind_of(file_name: &str) -> Option<&str> {
    let stem = file_name.strip_suffix(".json")?;
    Some(stem.split_once('-').map_or(stem, |(kind, _)| kind))
}

fn sorted(dir: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut paths: Vec<PathBuf> = entries.map(|entry| entry.path()).collect();
    paths.sort();
    paths
}

fn section(dir: &Path) -> Result<Section, String> {
    let mut found = Section::default();
    for path in sorted(dir).into_iter().filter(|p| p.is_file()) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if let Some(kind) = kind_of(name) {
            let files = found.kinds.entry(kind.to_string()).or_default();
            files.push(read(&path)?);
        }
    }
    Ok(found)
}

fn sections(dir: &Path) -> Result<BTreeMap<String, Section>, String> {
    let mut found = BTreeMap::new();
    for path in sorted(dir).into_iter().filter(|p| p.is_dir()) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        found.insert(name.to_string(), section(&path)?);
    }
    Ok(found)
}

fn from_object(value: &Value) -> Section {
    let kinds = value.as_object().into_iter().flatten();
    let kinds = kinds.map(|(kind, content)| (kind.clone(), vec![content.clone()]));
    Section {
        kinds: kinds.collect(),
    }
}

fn from_objects(value: &Value) -> BTreeMap<String, Section> {
    let scopes = value.as_object().into_iter().flatten();
    scopes
        .map(|(name, scope)| (name.clone(), from_object(scope)))
        .collect()
}

fn single_file(path: &Path) -> Result<Config, String> {
    let edge = read(path)?;
    let known = ["orgConfig", "envConfig", "apiConfig"];
    if !known.iter().any(|key| edge.get(key).is_some()) {
        let shown = path.display();
        return Err(format!("{shown}: no orgConfig, envConfig or apiConfig"));
    }
    Ok(Config {
        org: from_object(&edge["orgConfig"]),
        envs: from_objects(&edge["envConfig"]),
        apis: from_objects(&edge["apiConfig"]),
        base: path.parent().unwrap_or(Path::new(".")).to_path_buf(),
    })
}

/// Load `path`: an `edge.json` file, a directory holding `org/`, `env/`
/// or `api/`, or a directory holding only an `edge.json`.
pub fn load(path: &Path) -> Result<Config, String> {
    if path.is_file() {
        return single_file(path);
    }
    let multi = ["org", "env", "api"].iter().any(|d| path.join(d).is_dir());
    if !multi && path.join("edge.json").is_file() {
        return single_file(&path.join("edge.json"));
    }
    if !multi {
        let shown = path.display();
        return Err(format!(
            "{shown}: no org/, env/ or api/ directory and no edge.json"
        ));
    }
    Ok(Config {
        org: section(&path.join("org"))?,
        envs: sections(&path.join("env"))?,
        apis: sections(&path.join("api"))?,
        base: path.to_path_buf(),
    })
}

impl Config {
    /// A file a configuration entry names: as given from the current
    /// directory (where the Maven plugin resolves it), else from the
    /// configuration's own directory.
    pub fn file(&self, named: &str) -> Result<Vec<u8>, String> {
        let direct = Path::new(named);
        let path = match direct.is_file() {
            true => direct.to_path_buf(),
            false => self.base.join(named),
        };
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }
}
