use super::{arg, TemplateFn};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha384, Sha512};

fn digest<D: Digest>(args: &[String]) -> Vec<u8> {
    D::digest(arg(args, 0).as_bytes()).to_vec()
}

fn hex_of<D: Digest>(args: &[String]) -> String {
    hex::encode(digest::<D>(args))
}

fn base64_of<D: Digest>(args: &[String]) -> String {
    STANDARD.encode(digest::<D>(args))
}

pub const FUNCTIONS: &[(&str, TemplateFn)] = &[
    ("md5Hex", hex_of::<Md5>),
    ("sha1Hex", hex_of::<Sha1>),
    ("sha256Hex", hex_of::<Sha256>),
    ("sha384Hex", hex_of::<Sha384>),
    ("sha512Hex", hex_of::<Sha512>),
    ("md5Base64", base64_of::<Md5>),
    ("sha1Base64", base64_of::<Sha1>),
    ("sha256Base64", base64_of::<Sha256>),
    ("sha384Base64", base64_of::<Sha384>),
    ("sha512Base64", base64_of::<Sha512>),
];
