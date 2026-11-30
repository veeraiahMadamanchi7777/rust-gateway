//! HMAC: computes a keyed hash of a message and, when a verification
//! value is given, checks it against the computed one.

mod codec;

use async_trait::async_trait;
use codec::compute;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Variables};
use gw_expr::Template;
use gw_kit::{decode_bytes, encode_bytes, normalize_name, ElementReader, FaultSpec, RefOrValue};
use std::sync::Arc;

gw_kit::fault_catalog! { "steps.hmac" =>
    UNRESOLVED_VARIABLE: UnresolvedVariable, 401, "HMAC[{0}]: unable to resolve variable {1}";
    VERIFICATION_FAILED: HmacVerificationFailed, 401, "HMAC[{0}]: the verification value does not match the calculated value";
    CALCULATION_FAILED: HmacCalculationFailed, 401, "HMAC[{0}]: unable to calculate the HMAC: {1}";
    EMPTY_SECRET_KEY: EmptySecretKey, 401, "HMAC[{0}]: the secret key variable {1} is empty";
    EMPTY_VERIFICATION_VALUE: EmptyVerificationValue, 401, "HMAC[{0}]: the verification value is empty";
}

struct Hmac {
    name: String,
    algorithm: String,
    secret: (String, String),
    message: RefOrValue<String>,
    ignore_unresolved: bool,
    output: (String, String),
    verification: Option<(RefOrValue<String>, String)>,
}

fn secret(reader: &ElementReader) -> Result<(String, String), ConfigError> {
    let missing = "is required (MissingConfigurationElement)";
    let key = reader
        .child("SecretKey")
        .ok_or_else(|| reader.error("SecretKey", missing))?;
    if !key.element().text.is_empty() {
        return Err(reader.error(
            "SecretKey",
            "must not hold the key itself (InvalidSecretInConfig)",
        ));
    }
    let reference = key
        .attr("ref")
        .ok_or_else(|| reader.error("SecretKey", missing))?;
    if !reference.starts_with("private.") {
        let problem = "must reference a private. variable (InvalidVariableName)";
        return Err(reader.error("SecretKey", problem));
    }
    Ok((
        reference.to_string(),
        normalize_name(key.attr("encoding").unwrap_or("utf8")),
    ))
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let missing = "is required (MissingConfigurationElement)";
    let algorithm = normalize_name(
        reader
            .text("Algorithm")
            .ok_or_else(|| reader.error("Algorithm", missing))?,
    );
    if compute(&algorithm, b"k", b"m").is_none() {
        return Err(reader.error(
            "Algorithm",
            "is not a supported hash (InvalidValueForElement)",
        ));
    }
    let encoding = |child: &str| {
        let given = reader.child(child).and_then(|c| c.attr("encoding"));
        normalize_name(given.unwrap_or("base64"))
    };
    let default_output = format!("hmac.{}.output", def.name);
    let verification = RefOrValue::read(&reader, "VerificationValue")?;
    Ok(Arc::new(Hmac {
        name: def.name.clone(),
        algorithm,
        secret: secret(&reader)?,
        message: RefOrValue::read(&reader, "Message")?
            .ok_or_else(|| reader.error("Message", missing))?,
        ignore_unresolved: reader.bool("IgnoreUnresolvedVariables", false)?,
        output: (
            reader.text("Output").unwrap_or(&default_output).to_string(),
            encoding("Output"),
        ),
        verification: verification.map(|value| (value, encoding("VerificationValue"))),
    }))
}

impl Hmac {
    fn fail(&self, ctx: &mut MessageContext, spec: FaultSpec, detail: &str) -> Fault {
        spec.fail(ctx, "hmac", &self.name, &[&self.name, detail])
    }

    /// The message to sign: the template, with its variables resolved.
    fn message(&self, ctx: &mut MessageContext) -> Result<String, Fault> {
        let reference = self.message.reference().unwrap_or("Message").to_string();
        let Some(source) = self.message.resolve(ctx) else {
            return Err(self.fail(ctx, UNRESOLVED_VARIABLE, &reference));
        };
        let Ok(template) = Template::parse(&source) else {
            return Ok(source);
        };
        let unset = |name: &&str| ctx.get(name).is_none_or(|v| v.is_null());
        let unresolved = template.required_variables().into_iter().find(unset);
        match unresolved
            .filter(|_| !self.ignore_unresolved)
            .map(str::to_string)
        {
            Some(variable) => Err(self.fail(ctx, UNRESOLVED_VARIABLE, &variable)),
            None => Ok(template.render(ctx)),
        }
    }

    fn key(&self, ctx: &mut MessageContext) -> Result<Vec<u8>, Fault> {
        let (reference, encoding) = &self.secret;
        let Some(value) = ctx.get(reference) else {
            return Err(self.fail(ctx, UNRESOLVED_VARIABLE, reference));
        };
        match decode_bytes(encoding, &value.to_string()) {
            Some(key) if !key.is_empty() => Ok(key),
            Some(_) => Err(self.fail(ctx, EMPTY_SECRET_KEY, reference)),
            None => Err(self.fail(ctx, CALCULATION_FAILED, "the secret key cannot be decoded")),
        }
    }

    fn verify(&self, ctx: &mut MessageContext, computed: &[u8]) -> Result<(), Fault> {
        let Some((value, encoding)) = &self.verification else {
            return Ok(());
        };
        let given = value.resolve(ctx).unwrap_or_default();
        if given.is_empty() {
            return Err(self.fail(ctx, EMPTY_VERIFICATION_VALUE, ""));
        }
        let expected = decode_bytes(encoding, given.trim()).unwrap_or_default();
        // Compare every byte, so timing does not reveal the first mismatch.
        let differences = expected
            .iter()
            .zip(computed)
            .filter(|(a, b)| a != b)
            .count();
        match expected.len() == computed.len() && differences == 0 {
            true => Ok(()),
            false => Err(self.fail(ctx, VERIFICATION_FAILED, "")),
        }
    }
}

#[async_trait]
impl Policy for Hmac {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let key = self.key(ctx)?;
        let message = self.message(ctx)?;
        ctx.set(&format!("hmac.{}.message", self.name), message.as_str());
        let Some(computed) = compute(&self.algorithm, &key, message.as_bytes()) else {
            return Err(self.fail(ctx, CALCULATION_FAILED, &self.algorithm));
        };
        let (output, encoding) = &self.output;
        ctx.set(output, encode_bytes(encoding, &computed));
        ctx.set(
            &format!("hmac.{}.outputencoding", self.name),
            encoding.as_str(),
        );
        self.verify(ctx, &computed)
    }
}
