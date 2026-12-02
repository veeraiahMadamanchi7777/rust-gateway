//! Private keys encrypted with a password (PKCS #8, PBES2), kept as
//! `${<name>.key}` for uploads that take a `password` field.

use crate::GatewayWorld;
use cucumber::given;
use pkcs8::der::Decode;
use pkcs8::LineEnding;

/// Encrypts the kept `${<from>.key}` and keeps it, with `${<from>.cert}`,
/// under `<name>`.
#[given(expr = "the key of {string} encrypted with the password {string} is kept as {string}")]
fn encrypted_key(world: &mut GatewayWorld, from: String, password: String, name: String) {
    let key = world.vars[&format!("{from}.key")].clone();
    let (_, document) = pkcs8::Document::from_pem(&key).expect("a PKCS #8 key");
    let info = pkcs8::PrivateKeyInfoRef::from_der(document.as_bytes()).expect("a key");
    // PBKDF2 with few iterations and a fixed salt and IV: a test fixture.
    let params = pkcs8::pkcs5::pbes2::Parameters::generate_pbkdf2_sha256_aes256cbc(
        1000,
        b"fixture-salt",
        [7; 16],
    );
    let params = params.expect("PBES2 parameters");
    let encrypted = info.encrypt_with_params(params, password.as_bytes());
    let encrypted = encrypted.expect("the key encrypts");
    let pem = encrypted
        .to_pem("ENCRYPTED PRIVATE KEY", LineEnding::LF)
        .expect("PEM");
    let cert = world.vars[&format!("{from}.cert")].clone();
    world.vars.insert(format!("{name}.key"), pem.to_string());
    world.vars.insert(format!("{name}.cert"), cert);
}
