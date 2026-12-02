//! A request validator to an OASValidation step against the API's own
//! definition in `resources/oas` (the reader writes it). The body is
//! validated when the validator says so; the policy always checks the
//! parameters and the presence of a required body, and checks parameter
//! values more closely than AWS, which only looks for required ones. A
//! failure is the policy's 400 fault, not AWS's `BAD_REQUEST_*` answer,
//! unless a gateway response for those types is set.

use crate::prelude::*;

const STATUS: &str = "a request that fails is answered 400 with the OASValidation fault \
                      (`steps.oasvalidation.Failed`) and its message; AWS answers 400 with \
                      `{\"message\": \"Invalid request body\"}` (BAD_REQUEST_BODY) or \
                      `Missing required request parameters: [...]` (BAD_REQUEST_PARAMETERS), \
                      unless a gateway response for those types changes either";

const VALUES: &str = "parameter values are checked against their schema (type, enum, pattern, \
                      ...); AWS only checks that required parameters are present and not blank";

const NO_PARAMETERS: &str = "required parameters are checked although this validator does not \
                             validate parameters on AWS";

const BODY_PRESENT: &str = "a required request body must be present although this validator \
                            does not validate the body on AWS";

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let name = cfg.string("validator").unwrap_or_default();
    if cfg.bool("defined") != Some(true) {
        return Err(Skip::because(format!(
            "the validator `{name}` is not in `x-amazon-apigateway-request-validators`"
        )));
    }
    let body = cfg.bool("validateRequestBody").unwrap_or(false);
    let parameters = cfg.bool("validateRequestParameters").unwrap_or(false);
    let resource = cfg.string("resource").ok_or(Skip::because("no definition"))?;
    let version = cfg.string("openapi").unwrap_or_default();
    if !version.starts_with("3.0.") {
        return Err(Skip::because(format!(
            "the API's definition is OpenAPI {version}; the OASValidation policy reads 3.0"
        )));
    }
    if !body && !parameters {
        return Ok(());
    }
    out.policy(Stage::Request, "OASValidation", |p| {
        p.child("OASResource").text(format!("oas://{resource}"));
        p.path("Options/ValidateMessageBody").text(body.to_string());
        p.child("Source").text("request");
    });
    out.approximated(STATUS);
    out.approximated(match parameters {
        true => VALUES,
        false => NO_PARAMETERS,
    });
    if !body {
        out.approximated(BODY_PRESENT);
    }
    Ok(())
}
