# `rust-gateway import aws` with the AWS CLI's output beside the export:
# stages (`get-stages`), custom domain names (`get-domain-names`) and base
# path mappings (`get-base-path-mappings`, `apigatewayv2 get-api-mappings`).
# The AWS documentation could not be read from the build environment
# (docs.aws.amazon.com is not on its network allowlist), so every scenario
# is written from AWS's documented behaviour as known, and tagged.
@import-aws
Feature: import aws translates stages, stage variables, custom domains and base path mappings

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/stage-variables.html
  # AWS: docs.aws.amazon.com/cli/latest/reference/apigateway/get-stages.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; an integration URI's ${stageVariables.name} takes the value of the stage that is called
  Scenario: Stages become environments and stage variables a key value map of each
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: orders, version: "1"}
      servers:
      - url: "https://a1b2c3d4e5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      paths:
        /orders/{id}:
          get:
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://${stageVariables.ordersHost}/orders/{id}"
              requestParameters:
                integration.request.path.id: method.request.path.id
      """
    And the AWS file "stages-a1b2c3d4e5.json":
      """
      {
        "item": [
          {"deploymentId": "d1", "stageName": "prod", "cacheClusterEnabled": false,
           "cacheClusterStatus": "NOT_AVAILABLE", "methodSettings": {}, "tracingEnabled": false,
           "variables": {"ordersHost": "orders.internal.example.com"},
           "createdDate": "2024-05-01T10:00:00+00:00", "lastUpdatedDate": "2024-05-01T10:00:00+00:00"},
          {"deploymentId": "d2", "stageName": "beta", "cacheClusterEnabled": false,
           "methodSettings": {}, "tracingEnabled": false,
           "variables": {"ordersHost": "orders-beta.internal.example.com"}}
        ]
      }
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "stage prod (API orders)" as "translated"
    And the import report lists "stage beta (API orders)" as "translated"
    And the import report lists "method GET /orders/{id}" as "approximated"
    And the import report mentions "values of stage `prod`"
    And the imported file "config/env/beta/kvms.json" contains "orders-beta.internal.example.com"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/orders/7
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/orders/7"
    When I call the management API GET /environments/beta/keyvaluemaps/stage-variables/entries/ordersHost
    Then the management API status is 200
    And the management API JSON at "value" is "orders-beta.internal.example.com"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/how-to-custom-domains.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/rest-api-mappings.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; with a base path mapping the API is called at https://<domain>/<base path>/<resource>, without the stage
  Scenario: A base path mapping of a custom domain becomes the proxy's base path
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: orders, version: "1"}
      servers:
      - url: "https://a1b2c3d4e5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      paths:
        /{id}:
          get:
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/orders/{id}"
              requestParameters:
                integration.request.path.id: method.request.path.id
      """
    And the AWS file "domain-names.json":
      """
      {"items": [{"domainName": "api.example.com", "regionalDomainName": "d-abc.execute-api.eu-west-1.amazonaws.com",
                  "regionalCertificateArn": "arn:aws:acm:eu-west-1:123456789012:certificate/1",
                  "endpointConfiguration": {"types": ["REGIONAL"]}, "domainNameStatus": "AVAILABLE",
                  "securityPolicy": "TLS_1_2"}]}
      """
    And the AWS file "base-path-mappings.api.example.com.json":
      """
      {"items": [{"basePath": "orders", "restApiId": "a1b2c3d4e5", "stage": "prod"},
                 {"basePath": "billing", "restApiId": "zz9zz9zz9z", "stage": "prod"}]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "base path mapping api.example.com/orders" as "translated"
    And the import report lists "base path mapping api.example.com/billing" as "translated"
    And the import report lists "domain name api.example.com" as "approximated"
    And the import report mentions "add `api.example.com` to the hostnames of the environment group"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/proxies/default.xml" contains "<BasePath>/orders</BasePath>"
    When I deploy the import to "test"
    And I send GET /orders/7
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/orders/7"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-mappings.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; an HTTP API's API mapping key is its path on the custom domain
  Scenario: An HTTP API's API mapping gives the base path
    Given this AWS export:
      """
      {"openapi": "3.0.1", "info": {"title": "catalog", "version": "1"},
       "servers": [{"url": "https://k1l2m3n4o5.execute-api.eu-west-1.amazonaws.com/{basePath}",
                    "variables": {"basePath": {"default": ""}}}],
       "paths": {"/items/{itemId}": {"get": {"x-amazon-apigateway-integration": {
         "type": "http_proxy", "httpMethod": "GET", "payloadFormatVersion": "1.0",
         "uri": "https://catalog.internal.example.com/items/{itemId}"}}}}}
      """
    And the AWS file "domain-names.json":
      """
      {"Items": [{"DomainName": "shop.example.com", "DomainNameConfigurations": [{"EndpointType": "REGIONAL"}]}]}
      """
    And the AWS file "api-mappings.json":
      """
      {"Items": [{"ApiId": "k1l2m3n4o5", "ApiMappingId": "m1", "ApiMappingKey": "catalog/v1", "Stage": "$default"}]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "base path mapping shop.example.com/catalog/v1" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /catalog/v1/items/sku-9
    Then the response status is 200
    And the gateway called the URL "https://catalog.internal.example.com/items/sku-9"
