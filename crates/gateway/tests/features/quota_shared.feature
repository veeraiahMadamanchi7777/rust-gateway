Feature: Quota with shared counters and API product settings

  # Apigee: reference/policies/quota-policy#shared-counters
  # Apigee: reference/policies/quota-policy#sharedcounters
  # Apigee: reference/policies/quota-policy#enforceonly
  # Apigee: reference/policies/quota-policy#countonly
  Scenario: The request flow enforces and the response flow counts what the response cost
    Given this policy XML:
      """
      <Quota name="Quota-Enforce-Only" type="rollingwindow">
        <SharedName>common-counter</SharedName>
        <EnforceOnly>true</EnforceOnly>
        <Allow count="5"/>
        <Interval>30</Interval>
        <TimeUnit>minute</TimeUnit>
        <Distributed>true</Distributed>
      </Quota>
      """
    And this policy XML:
      """
      <Quota name="Quota-Count-Only" type="rollingwindow">
        <SharedName>common-counter</SharedName>
        <CountOnly>true</CountOnly>
        <Allow count="5"/>
        <Interval>30</Interval>
        <TimeUnit>minute</TimeUnit>
        <Distributed>true</Distributed>
        <MessageWeight ref="response.header.x-token-count"/>
      </Quota>
      """
    And a proxy "llm" with base path "/llm" that runs "Quota-Enforce-Only" on the request and "Quota-Count-Only" on the response
    And the inline bundle is deployed to "test"
    And the backend responds with the header "x-token-count" set to "3"
    When I send GET /llm 3 times
    Then the response statuses were "200, 200, 429"
    And the fault name is "QuotaViolation"
    And the backend received 2 requests

  Rule: Settings from the API product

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
              <Allow>1</Allow>
              <Interval>1</Interval>
              <TimeUnit>week</TimeUnit>
            </DefaultConfig>
          </UseQuotaConfigInAPIProduct>
        </Quota>
        """
      And a proxy "plans" with base path "/plans" that runs "verify-api-key, Q-Product" on the request
      And the inline bundle is deployed to "test"
      And a developer "ada@example.com"

    # Apigee: reference/policies/quota-policy#defaultconfig
    # Apigee: reference/policies/quota-policy#how-quotas-are-counted
    Scenario: DefaultConfig applies when the API product has no quota settings
      Given an API product "free" for the proxy "plans"
      And an app "free-app" of developer "ada@example.com" with the API product "free"
      When I send GET /plans?apikey=${key} 2 times
      Then the response statuses were "200, 429"

    # Apigee: reference/policies/quota-policy#usequotaconfiginapiproduct
    # Apigee: reference/policies/quota-policy#defaultconfig
    Scenario: The API product's settings take precedence over DefaultConfig
      Given an API product "paid" for the proxy "plans" with a quota of 3 per 1 hour
      And an app "paid-app" of developer "ada@example.com" with the API product "paid"
      When I send GET /plans?apikey=${key} 4 times
      Then the response statuses were "200, 200, 200, 429"
