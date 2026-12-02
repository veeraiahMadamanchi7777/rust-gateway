# `compat/aws/` holds a realistic AWS API Gateway export set: a REST API
# (`get-export --export-type oas30 --parameters
# extensions=integrations,authorizers`), an HTTP API (`apigatewayv2
# export-api`), and the AWS CLI's output for stages, domain names, base
# path and API mappings, API keys, a usage plan and its keys. It is test
# input and is never edited to suit the kit. This scenario pins what the
# whole set becomes: something in each of the three lists, exit code 1,
# bundles the gateway accepts, and a working call. The AWS documentation
# could not be read from the build environment (docs.aws.amazon.com is
# not on its network allowlist), so the expectations are tagged.
@import-aws
Feature: import aws translates the compat/aws export set

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-export-api.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-export.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; the petstore REST API is called at https://api.example.com/petstore with a key of its usage plan, and its stage variable petsHost is pets.internal.example.com in prod
  Scenario: The compat/aws export set is translated, approximated and reported as pinned
    When I import the AWS export files in "compat/aws"
    Then the import exit code is 1
    And the import report lists "method GET /pets/{petId}" as "approximated"
    And the import report lists "integration http_proxy (GET /pets/{petId})" as "translated"
    And the import report lists "integration mock (GET /health)" as "translated"
    And the import report lists "API key petstore-mobile" as "translated"
    And the import report lists "API key retired-web" as "translated"
    And the import report lists "base path mapping api.example.com/petstore" as "translated"
    And the import report lists "stage prod (API petstore)" as "translated"
    And the import report lists "CORS cors (API catalog)" as "translated"
    And the import report lists "usage plan Basic" as "approximated"
    And the import report lists "integration http (POST /pets)" as "approximated"
    And the import report lists "authorization jwt (GET /items)" as "approximated"
    And the import report lists "gateway response DEFAULT_4XX (API petstore)" as "approximated"
    And the import report lists "stage beta (API petstore)" as "approximated"
    And the import report lists "Lambda function create-order" as "not translated"
    And the import report lists "Lambda function catalog-fallback" as "not translated"
    And the import report lists "gateway response WAF_FILTERED (API petstore)" as "not translated"
    And the import report lists "request validator body-only (POST /pets)" as "approximated"
    And the import report lists "request validator params-only (GET /pets)" as "approximated"
    And the imported file "petstore/apiproxy/resources/oas/petstore.json" contains "NewPet"
    And the import report mentions "Summary: 16 translated, 18 approximated, 3 not translated"
    And the import report mentions "2 credential(s)"
    And the import report does not mention "aws-compat-mobile-key-0123456789abcdef"
    And no imported bundle contains "aws-compat-mobile-key-0123456789abcdef"
    And the imported file "config/org/importKeys.json" contains "aws-compat-partner-key-0123456789abcdef"
    And the imported file "config/org/apiProducts.json" contains '"quotaTimeUnit": "month"'
    And the imported file "config/env/beta/kvms.json" contains "pets-beta.internal.example.com"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /petstore/pets/7 with headers:
      | name      | value                                  |
      | x-api-key | aws-compat-mobile-key-0123456789abcdef |
    Then the response status is 200
    And the gateway called the URL "https://pets.internal.example.com/pets/7"
    When I send GET /petstore/pets/7
    Then the response status is 401
    And the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    When I send GET /petstore/health
    Then the response status is 200
    And the response body is '{"status": "ok"}'
