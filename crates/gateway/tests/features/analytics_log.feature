Feature: Analytics-style access log
  With analytics_log on, the gateway writes one JSON record per request
  to its log sink, named after the dimensions and metrics Apigee analytics
  records. Times are in milliseconds.

  Background:
    Given the Apigee bundle "compat/orders-v1" is deployed to "test"
    And an API product "orders-basic" for the proxy "orders-v1" with a quota of 2 per 1 hour
    And a developer "ada@example.com"
    And an app "orders-app" of developer "ada@example.com" with the API product "orders-basic"

  # Apigee: analytics/analytics-reference#dimensions
  Scenario: A served request is recorded with its proxy, consumer and target
    When I send GET /orders/v1/orders/42?apikey=${key}
    Then the response status is 200
    And one analytics record was written
    And the analytics record has:
      | organization         | acme            |
      | environment          | test            |
      | apiproxy             | orders-v1       |
      | apiproxy_revision    | 1               |
      | api_product          | orders-basic    |
      | developer_app        | orders-app      |
      | developer_email      | ada@example.com |
      | client_id            | ${key}          |
      | target               | default         |
      | request_verb         | GET             |
      | proxy_basepath       | /orders/v1      |
      | proxy_pathsuffix     | /orders/42      |
      | response_status_code | 200             |
      | is_error             | 0               |

  # Apigee: analytics/analytics-reference#metrics
  Scenario: The record carries the total, target and processing times
    Given the backend takes 50 ms to respond
    When I send GET /orders/v1/orders/42?apikey=${key}
    Then the analytics record number "target_response_time" is at least 50
    And the analytics record number "total_response_time" is at least 50
    And the analytics record number "request_processing_latency" is at least 0
    And the analytics record number "response_processing_latency" is at least 0

  # Apigee: analytics/analytics-reference#dimensions
  Scenario: A request without a consumer has "(not set)" where Apigee shows it
    When I send GET /orders/v1/orders/42
    Then the response status is 401
    And the analytics record has:
      | apiproxy                     | orders-v1                      |
      | api_product                  | (not set)                      |
      | developer_app                | (not set)                      |
      | developer_email              | (not set)                      |
      | target                       | (not set)                      |
      | response_status_code         | 401                            |
      | is_error                     | 1                              |
      | ax_edge_execution_fault_code | oauth.v2.FailedToResolveAPIKey |

  @gateway-only
  Scenario: The record also names the fault, which Apigee analytics has no dimension for
    When I send GET /orders/v1/orders/42
    Then the analytics record has:
      | fault_name | FailedToResolveAPIKey |

  # Apigee: analytics/analytics-reference#dimensions (Target Host, Target Response Code)
  Scenario: The record names the target's host and the status the target returned
    Given the backend responds with status 404
    When I send GET /orders/v1/orders/42?apikey=${key}
    Then the analytics record has:
      | target_host          | orders.internal.example.com |
      | target_response_code | 404                         |

  # Apigee: analytics/analytics-reference#dimensions ("A value of null means the request
  # never reached the target service")
  Scenario: A request that never reached the target has no target response code
    When I send GET /orders/v1/orders/42
    Then the response status is 401
    And the analytics record has:
      | target_host          | (not set) |
      | target_response_code | null      |

  # Apigee: reference/variables-reference#client (client.received.start.timestamp)
  Scenario: The record's start time is when the client's request was received
    When I send GET /orders/v1/orders/42?apikey=${key}
    Then the analytics record number "client_received_start_timestamp" is at least 1
