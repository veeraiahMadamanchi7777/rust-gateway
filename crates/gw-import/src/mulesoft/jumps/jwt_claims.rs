//! The claim checks of MuleSoft's `jwt-validation`, as far as VerifyJWT
//! has them: one audience, the issuer, the subject and other claims of a
//! literal value. Checks written as DataWeave are not translated.

use super::nested;
use crate::prelude::*;

#[derive(Default)]
pub struct Checks {
    pub audience: Option<String>,
    pub issuer: Option<String>,
    pub subject: Option<String>,
    pub claims: Vec<(String, String)>,
}

/// `value`, `#['value']` or `#["value"]`: the literal value.
fn literal(key: &str, value: &str) -> Result<String, Skip> {
    let Some(inner) = value
        .trim()
        .strip_prefix("#[")
        .and_then(|v| v.strip_suffix(']'))
    else {
        return Ok(value.to_string());
    };
    let quoted = |q: char| inner.strip_prefix(q).and_then(|v| v.strip_suffix(q));
    let found = quoted('\'')
        .or_else(|| quoted('"'))
        .filter(|v| !v.contains(['\'', '"']));
    let reason = format!("the check of the claim `{key}` is the DataWeave expression `{value}`");
    found.map(str::to_string).ok_or(Skip::because(reason))
}

fn audience(cfg: &mut Fields, out: &mut Out) -> Result<Option<String>, Skip> {
    if !cfg.bool("validateAudClaim").unwrap_or(false) {
        cfg.covered(&["supportedAudiences", "mandatoryAudClaim"]);
        return Ok(None);
    }
    let listed = cfg.string("supportedAudiences").unwrap_or_default();
    let all: Vec<&str> = listed
        .split(',')
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .collect();
    let first = all
        .first()
        .ok_or(Skip::because("`validateAudClaim` lists no audience"))?;
    if all.len() > 1 {
        out.approximated(format!(
            "only `{first}` is accepted: VerifyJWT checks one audience, MuleSoft any of `{listed}`"
        ));
    }
    if !cfg.bool("mandatoryAudClaim").unwrap_or(false) {
        out.approximated(
            "a token without `aud` is refused; MuleSoft accepts it (`mandatoryAudClaim` false)",
        );
    }
    Ok(Some(first.to_string()))
}

fn add(checks: &mut Checks, key: String, value: String) {
    match key.as_str() {
        "iss" => checks.issuer = Some(value),
        "sub" => checks.subject = Some(value),
        _ => checks.claims.push((key, value)),
    }
}

fn custom(cfg: &mut Fields, out: &mut Out, checks: &mut Checks) -> Result<(), Skip> {
    if !cfg.bool("validateCustomClaim").unwrap_or(false) {
        cfg.covered(&["mandatoryCustomClaims", "nonMandatoryCustomClaims"]);
        return Ok(());
    }
    for list in ["mandatoryCustomClaims", "nonMandatoryCustomClaims"] {
        for mut claim in nested::objects(cfg, list)? {
            let key = claim
                .string("key")
                .ok_or(Skip::because(format!("a claim of `{list}` has no key")))?;
            let value = literal(&key, &claim.string("value").unwrap_or_default())?;
            nested::done(out, list, &claim)?;
            if list.starts_with("non") {
                out.approximated(format!(
                    "the claim `{key}` is required; MuleSoft checks it only when present"
                ));
            }
            add(checks, key, value);
        }
    }
    Ok(())
}

/// Every claim check of the configuration.
pub fn read(cfg: &mut Fields, out: &mut Out) -> Result<Checks, Skip> {
    let mut checks = Checks {
        audience: audience(cfg, out)?,
        ..Checks::default()
    };
    custom(cfg, out, &mut checks)?;
    for (field, claim) in [("mandatoryExpClaim", "exp"), ("mandatoryNbfClaim", "nbf")] {
        if cfg.bool(field).unwrap_or(false) {
            out.approximated(format!(
                "a token without `{claim}` is accepted: VerifyJWT checks it only when present (`{field}`)"
            ));
        }
    }
    Ok(checks)
}

/// The checks as VerifyJWT elements.
pub fn write(checks: &Checks, p: &mut Node) {
    let pairs = [
        ("Issuer", &checks.issuer),
        ("Subject", &checks.subject),
        ("Audience", &checks.audience),
    ];
    for (element, value) in pairs {
        if let Some(value) = value {
            p.child(element).text(value);
        }
    }
    for (name, value) in &checks.claims {
        p.path("AdditionalClaims/Claim")
            .attr("name", name)
            .attr("type", "string")
            .text(value);
    }
}
