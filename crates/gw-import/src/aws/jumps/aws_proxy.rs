//! An `aws_proxy` (Lambda proxy) integration. Without a function URL it
//! is a signed call to Lambda's Invoke API (`lambda_invoke.rs`). With a
//! function URL, given in the import's `lambdaFunctionUrls` file: the
//! reader has made that URL the route's target, and the request goes to
//! it as it came, path and query included. Nothing builds a Lambda event:
//! a function URL takes the HTTP request itself and gives the function a
//! payload format 2.0 event, so a 1.0 integration's function sees another
//! shape. The differences are reported.

use crate::prelude::*;

const URL_AUTH: &str = "the function URL must use auth type NONE (the call to it is not signed)";

const V2: &str = "the function URL gives the function a payload format 2.0 event built from \
                  the request the gateway forwards: `routeKey` is `$default`, `rawPath` is the \
                  path below the stage, and there are no `pathParameters`, `stageVariables` or \
                  `requestContext.authorizer` claims, which API Gateway's own 2.0 event has";

const V1: &str = "the function receives a payload format 2.0 event (`requestContext.http.method`, \
                  `rawPath`, `rawQueryString`, `cookies`), not the 1.0 event this integration \
                  sends on AWS (`httpMethod`, `path`, `resource`, `multiValueHeaders`, \
                  `multiValueQueryStringParameters`, `pathParameters`, `requestContext.stage`): a \
                  function URL builds the event itself and cannot be sent a 1.0 one, so a \
                  handler that reads 1.0 fields must change; its answer's `multiValueHeaders` \
                  are not read, and an answer without `statusCode` becomes a 200 JSON body where \
                  AWS answers 502";

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let ignored = ["httpMethod", "passthroughBehavior", "responses", "credentials"];
    cfg.covered(&ignored);
    cfg.covered(&["cacheNamespace", "contentHandling", "connectionType"]);
    cfg.defaults(&[("timeoutInMillis", "29000"), ("timeoutInMillis", "30000")]);
    cfg.defaults(&[("cacheKeyParameters", "[]")]);
    if let Some(invoke) = cfg.value(crate::aws::lambda::KEY) {
        return super::lambda_invoke::jump(cfg, out, invoke);
    }
    let version = cfg.value("payloadFormatVersion");
    let version = version.map(|v| v.as_str().map_or(v.to_string(), str::to_string));
    out.approximated(match version.as_deref() {
        Some("2.0") => V2,
        _ => V1,
    });
    out.approximated(URL_AUTH);
    Ok(())
}
