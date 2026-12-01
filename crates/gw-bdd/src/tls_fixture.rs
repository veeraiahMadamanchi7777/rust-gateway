//! What a TLS scenario shares between its steps: the test CA (made on
//! first use), a second CA the backend does not know, the certificates
//! issued so far by common name, and the TLS backend once started.

use gw_testkit::{Issued, TestCa, TlsBackend, TlsSeen};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct TlsFixture {
    ca: Option<TestCa>,
    other: Option<TestCa>,
    issued: BTreeMap<String, Issued>,
    pub backend: Option<TlsBackend>,
}

impl TlsFixture {
    /// The CA that signs the backend's certificate and trusted clients.
    pub fn ca(&mut self) -> &TestCa {
        self.ca.get_or_insert_with(|| TestCa::new("BDD Test CA"))
    }

    /// A CA nothing in the scenario trusts unless a step says so.
    pub fn other_ca(&mut self) -> &TestCa {
        self.other
            .get_or_insert_with(|| TestCa::new("Another Test CA"))
    }

    /// The certificate for `common_name` from the test CA (or from the
    /// other CA), issued once and remembered.
    pub fn certificate(&mut self, common_name: &str, trusted: bool) -> Issued {
        if let Some(found) = self.issued.get(common_name) {
            return found.clone();
        }
        let ca = match trusted {
            true => self.ca(),
            false => self.other_ca(),
        };
        let issued = ca.issue(common_name, &[common_name]);
        self.issued.insert(common_name.to_string(), issued.clone());
        issued
    }

    /// A certificate for `localhost` that expired, from the test CA.
    pub fn expired(&mut self) -> Issued {
        let issued = self.ca().issue_expired("localhost", &["localhost"]);
        self.issued.insert("expired".into(), issued.clone());
        issued
    }

    pub fn seen(&self) -> Vec<TlsSeen> {
        let backend = self.backend.as_ref().expect("no TLS backend was started");
        backend.seen()
    }

    /// The common name of the certificate with this DER, if issued here.
    pub fn name_of(&self, der: &[u8]) -> Option<&str> {
        let found = self.issued.iter().find(|(_, i)| i.cert_der == der);
        found.map(|(name, _)| name.as_str())
    }
}
