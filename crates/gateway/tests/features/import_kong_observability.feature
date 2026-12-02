# Kong's metrics and tracing plugins. Metrics (`prometheus`, `datadog`)
# are replaced by the gateway's own `/metrics` page (Prometheus format, on
# the management listener): approximated, since the metric names differ.
# Tracing (`zipkin`, `opentelemetry`) has no counterpart: the gateway
# exports no spans, so it is not translated. Sources: Kong's documentation
# source, app/_kong_plugins/<plugin>/index.md (Kong/developer.konghq.com).
Feature: import kong replaces the metrics plugins and names the tracing ones

  # Kong: app/_kong_plugins/prometheus/index.md ("Expose metrics ... in Prometheus exposition format ... at the `/metrics` endpoint")
  # Kong: app/_kong_plugins/datadog/index.md ("log metrics for a Gateway Service or Route to a local Datadog agent")
  @jump-kong-prometheus @jump-kong-datadog
  Scenario: Metrics plugins are replaced by the gateway's own metrics page
    Given this Kong export:
      """
      _format_version: "3.0"
      plugins:
      - name: prometheus
        config: {per_consumer: true, status_code_metrics: true, latency_metrics: true, bandwidth_metrics: true}
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: datadog
          config: {host: localhost, port: 8125, prefix: kong}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin prometheus (global)" as "approximated"
    And the import report lists "plugin datadog (service orders)" as "approximated"
    And the import report mentions "/metrics"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 200
    When I read the metrics
    Then the metrics content type is "text/plain; version=0.0.4"

  # Kong: app/_kong_plugins/zipkin/index.md ("traces requests in a way that's compatible with zipkin")
  # Kong: app/_kong_plugins/opentelemetry/index.md ("provides metrics, traces, and logs in the OpenTelemetry format")
  @jump-kong-zipkin @jump-kong-opentelemetry
  Scenario: Tracing plugins are not translated, with what remains
    Given this Kong export:
      """
      _format_version: "3.0"
      plugins:
      - name: zipkin
        config: {http_endpoint: "http://zipkin.internal:9411/api/v2/spans", sample_ratio: 1}
      - name: opentelemetry
        config: {traces_endpoint: "http://otel.internal:4318/v1/traces"}
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "plugin zipkin (global)" as "not translated"
    And the import report lists "plugin opentelemetry (global)" as "not translated"
    And the import report mentions "exports no traces"
    And every imported bundle passes migrate-check
