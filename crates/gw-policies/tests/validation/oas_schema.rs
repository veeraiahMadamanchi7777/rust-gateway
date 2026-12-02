//! The schema keywords and formats Apigee's page lists as supported
//! ("Supported OpenAPI Specifications features", Schema object and data
//! type formats), one body at a time.

use super::{json_request, oas};
use crate::common::World;

const SPEC: &str = r#"
openapi: 3.0.0
info: {title: Things, version: '1'}
paths:
  /things:
    post:
      requestBody:
        content:
          application/json:
            schema:
              type: object
              minProperties: 1
              maxProperties: 3
              properties:
                when: {type: string, format: date-time}
                v4: {type: string, format: ipv4}
                v6: {type: string, format: ipv6}
                small: {type: integer, format: int32}
                digest: {type: string, format: md5}
                link: {type: string, format: uri}
                tpl: {type: string, format: uri-template}
                step: {type: number, multipleOf: 0.5}
                either:
                  anyOf:
                    - {type: string}
                    - {type: integer}
                exactly:
                  oneOf:
                    - {type: integer}
                    - {type: number}
                list: {type: array, minItems: 2, items: {type: integer}}
      responses:
        '200': {description: ok}
"#;

const POLICY: &str = r#"<OASValidation name="OAS-1">
  <OASResource>oas://things.yaml</OASResource>
  <Options><ValidateMessageBody>true</ValidateMessageBody></Options>
</OASValidation>"#;

async fn passes(body: &str) -> bool {
    let policy = oas(POLICY, &[("oas/things.yaml", SPEC)]).unwrap();
    let world = World::new();
    let mut ctx = json_request(&world, "POST", "/things", body);
    policy.execute(&mut ctx).await.is_ok()
}

#[tokio::test]
async fn each_keyword_accepts_a_conforming_value() {
    let good = [
        r#"{"when": "2024-02-29T10:30:00Z"}"#,
        r#"{"when": "2024-02-29T10:30:00.25+02:00"}"#,
        r#"{"v4": "192.168.0.1", "v6": "::1"}"#,
        r#"{"small": 2147483647}"#,
        r#"{"digest": "d41d8cd98f00b204e9800998ecf8427e"}"#,
        r#"{"link": "https://example.com/a", "tpl": "/pets/{id}"}"#,
        r#"{"step": 2.5}"#,
        r#"{"either": "x"}"#,
        r#"{"either": 3}"#,
        r#"{"exactly": 1.5}"#,
        r#"{"list": [1, 2]}"#,
    ];
    for body in good {
        assert!(passes(body).await, "{body} should pass");
    }
}

#[tokio::test]
async fn each_keyword_rejects_a_value_outside_it() {
    let bad = [
        r#"{}"#,
        r#"{"v4": "1.1.1.1", "v6": "::1", "small": 1, "step": 1}"#,
        r#"{"when": "2024-02-29 10:30:00"}"#,
        r#"{"when": "2024-02-30T10:30:00Z"}"#,
        r#"{"v4": "256.1.1.1"}"#,
        r#"{"v6": "not:an:address:"}"#,
        r#"{"small": 2147483648}"#,
        r#"{"digest": "xyz"}"#,
        r#"{"link": "no scheme here"}"#,
        r#"{"tpl": "/pets/{id"}"#,
        r#"{"step": 0.3}"#,
        r#"{"either": true}"#,
        r#"{"exactly": 1}"#,
        r#"{"list": [1]}"#,
        r#"{"list": [1, "two"]}"#,
    ];
    for body in bad {
        assert!(!passes(body).await, "{body} should fail");
    }
}
