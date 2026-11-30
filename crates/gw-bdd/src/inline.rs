//! A bundle written inside a scenario: Apigee XML given in docstrings,
//! collected here and written to a directory when it is deployed or
//! checked. The scenario's XML is used exactly as written.

use gw_bundle::{ElementSource, XmlSource};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone)]
pub struct InlineBundle {
    /// Files by path under the bundle root, such as `policies/Quota-1.xml`.
    pub files: BTreeMap<String, String>,
    pub name: Option<String>,
}

const PREFIX: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

fn steps(policies: &str) -> String {
    let names = policies.split(',').map(str::trim).filter(|n| !n.is_empty());
    names
        .map(|name| format!("<Step><Name>{name}</Name></Step>"))
        .collect()
}

impl InlineBundle {
    /// File a document by its root element: an `APIProxy` or
    /// `SharedFlowBundle` descriptor, a `ProxyEndpoint`, a `TargetEndpoint`,
    /// a `SharedFlow`, or else a policy.
    pub fn add_xml(&mut self, xml: &str) {
        let root = XmlSource.parse(xml).expect("the XML is well formed");
        let name = root.attr("name").expect("the root element has a name");
        let path = match root.name.as_str() {
            "APIProxy" | "SharedFlowBundle" => {
                self.name = Some(name.to_string());
                format!("{name}.xml")
            }
            "ProxyEndpoint" => format!("proxies/{name}.xml"),
            "TargetEndpoint" => format!("targets/{name}.xml"),
            "SharedFlow" => format!("sharedflows/{name}.xml"),
            _ => format!("policies/{name}.xml"),
        };
        self.files.insert(path, xml.to_string());
    }

    /// A pass-through proxy that runs the named policies (comma separated)
    /// in the PreFlow and forwards to the mock backend.
    pub fn pass_through(&mut self, name: &str, base_path: &str, request: &str, response: &str) {
        self.name = Some(name.to_string());
        let (request, response) = (steps(request), steps(response));
        let proxy = format!(
            "{PREFIX}<ProxyEndpoint name=\"default\">\n  <PreFlow name=\"PreFlow\">\
             <Request>{request}</Request><Response>{response}</Response></PreFlow>\n  \
             <HTTPProxyConnection><BasePath>{base_path}</BasePath></HTTPProxyConnection>\n  \
             <RouteRule name=\"default\"><TargetEndpoint>default</TargetEndpoint></RouteRule>\n\
             </ProxyEndpoint>\n"
        );
        let target = format!(
            "{PREFIX}<TargetEndpoint name=\"default\">\n  <HTTPTargetConnection>\
             <URL>http://backend.example.com</URL></HTTPTargetConnection>\n</TargetEndpoint>\n"
        );
        self.files.insert("proxies/default.xml".into(), proxy);
        self.files.insert("targets/default.xml".into(), target);
    }

    fn is_shared_flow(&self) -> bool {
        self.files
            .keys()
            .any(|path| path.starts_with("sharedflows/"))
    }

    fn descriptor(&self, name: &str) -> String {
        match self.is_shared_flow() {
            true => format!("{PREFIX}<SharedFlowBundle name=\"{name}\" revision=\"1\"/>\n"),
            false => format!("{PREFIX}<APIProxy name=\"{name}\" revision=\"1\"/>\n"),
        }
    }

    /// Write the bundle under `dir` and return the bundle directory.
    pub fn write(&self, dir: &Path) -> PathBuf {
        let name = self.name.clone().unwrap_or_else(|| "inline".into());
        let kind = match self.is_shared_flow() {
            true => "sharedflowbundle",
            false => "apiproxy",
        };
        let root = dir.join(format!("inline-{name}")).join(kind);
        let _ = std::fs::remove_dir_all(&root);
        let mut files = self.files.clone();
        files
            .entry(format!("{name}.xml"))
            .or_insert_with(|| self.descriptor(&name));
        for (path, text) in &files {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().expect("a parent")).expect("a directory");
            std::fs::write(file, text).expect("the file is written");
        }
        root.parent().expect("the bundle directory").to_path_buf()
    }
}
