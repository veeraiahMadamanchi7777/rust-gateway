Feature: Quota counters an API product's quotaCounterScope decides

  Background:
    Given this policy XML:
      """
      <VerifyAPIKey name="verify-api-key">
        <APIKey ref="request.queryparam.apikey"/>
      </VerifyAPIKey>
      """
    And this policy XML:
      """
      <Quota name="Q-Product">
        <UseQuotaConfigInAPIProduct stepName="verify-api-key">
          <DefaultConfig>
            <Allow>100</Allow>
            <Interval>1</Interval>
            <TimeUnit>hour</TimeUnit>
          </DefaultConfig>
        </UseQuotaConfigInAPIProduct>
      </Quota>
      """
    And a proxy "maps" with base path "/maps" that runs "verify-api-key, Q-Product" on the request
    And the inline bundle is deployed to "test"
    And this policy XML:
      """
      <VerifyAPIKey name="verify-api-key">
        <APIKey ref="request.queryparam.apikey"/>
      </VerifyAPIKey>
      """
    And this policy XML:
      """
      <Quota name="Q-Product">
        <UseQuotaConfigInAPIProduct stepName="verify-api-key">
          <DefaultConfig>
            <Allow>100</Allow>
            <Interval>1</Interval>
            <TimeUnit>hour</TimeUnit>
          </DefaultConfig>
        </UseQuotaConfigInAPIProduct>
      </Quota>
      """
    And a proxy "routes" with base path "/routes" that runs "verify-api-key, Q-Product" on the request
    And the inline bundle is deployed to "test"
    And a developer "ada@example.com"

  # PRODUCT: the product's limit is one global counter for all its operations.
  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts#QuotaCounterScope
  # Apigee: reference/policies/quota-policy#usequotaconfiginapiproduct
  Scenario: PRODUCT scope shares one counter across the operations of different proxies
    Given an API product:
      """
      {"name": "geo", "displayName": "geo", "approvalType": "auto", "environments": ["test"],
       "quota": "2", "quotaInterval": "1", "quotaTimeUnit": "hour",
       "quotaCounterScope": "PRODUCT",
       "operationGroup": {"operationConfigType": "proxy", "operationConfigs": [
         {"apiSource": "maps", "operations": [{"resource": "/**"}]},
         {"apiSource": "routes", "operations": [{"resource": "/**"}]}]}}
      """
    And an app "geo-app" of developer "ada@example.com" with the API product "geo"
    When I send GET /maps?apikey=${key} 2 times
    Then the response statuses were "200, 200"
    When I send GET /routes?apikey=${key}
    Then the response status is 429

  # OPERATION (and unspecified): each operation counts on its own.
  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts#QuotaCounterScope
  # Apigee: reference/policies/quota-policy#usequotaconfiginapiproduct
  Scenario: OPERATION scope gives each operation its own counter
    Given an API product:
      """
      {"name": "geo", "displayName": "geo", "approvalType": "auto", "environments": ["test"],
       "quota": "2", "quotaInterval": "1", "quotaTimeUnit": "hour",
       "quotaCounterScope": "OPERATION",
       "operationGroup": {"operationConfigType": "proxy", "operationConfigs": [
         {"apiSource": "maps", "operations": [{"resource": "/**"}]},
         {"apiSource": "routes", "operations": [{"resource": "/**"}]}]}}
      """
    And an app "geo-app" of developer "ada@example.com" with the API product "geo"
    When I send GET /maps?apikey=${key} 2 times
    Then the response statuses were "200, 200"
    When I send GET /routes?apikey=${key}
    Then the response status is 200

  # An operation with its own quota keeps its own counter whatever the scope.
  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts#QuotaCounterScope
  # Apigee: reference/policies/quota-policy#usequotaconfiginapiproduct
  Scenario: An operation's own quota is counted apart from the product's PRODUCT counter
    Given an API product:
      """
      {"name": "geo", "displayName": "geo", "approvalType": "auto", "environments": ["test"],
       "quota": "2", "quotaInterval": "1", "quotaTimeUnit": "hour",
       "quotaCounterScope": "PRODUCT",
       "operationGroup": {"operationConfigType": "proxy", "operationConfigs": [
         {"apiSource": "maps", "operations": [{"resource": "/**"}]},
         {"apiSource": "routes", "operations": [{"resource": "/**"}],
          "quota": {"limit": "5", "interval": "1", "timeUnit": "hour"}}]}}
      """
    And an app "geo-app" of developer "ada@example.com" with the API product "geo"
    When I send GET /maps?apikey=${key} 2 times
    Then the response statuses were "200, 200"
    When I send GET /routes?apikey=${key}
    Then the response status is 200
