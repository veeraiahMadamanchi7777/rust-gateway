Feature: AssignMessage <Remove>
  <Remove> deletes headers, query parameters, form parameters and the payload
  from the message named by <AssignTo>. An empty group removes every value of
  its kind, and an empty <Remove/> removes everything.

  # Apigee: reference/policies/assign-message-policy#example-1_22
  Scenario: The body is removed from the response and the headers stay
    Given this policy XML:
      """
      <AssignMessage name="AM-remove-1">
        <DisplayName>remove-1</DisplayName>
        <Remove>
          <Payload>true</Payload>
        </Remove>
        <AssignTo>response</AssignTo>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "" on the request and "AM-remove-1" on the response
    And the inline bundle is deployed to "test"
    And the backend responds with the header "X-Kept" set to "yes"
    And the backend responds with the body:
      """
      from the target
      """
    When I send GET /am
    Then the response body is ""
    And the response header "X-Kept" is "yes"

  # Apigee: reference/policies/assign-message-policy#example-2_13
  Scenario: All form parameters and one query parameter are removed
    Given this policy XML:
      """
      <AssignMessage name="AM-remove-2">
        <Remove>
          <!-- Empty (<FormParams/>) removes all form parameters -->
          <FormParams/>
          <QueryParams>
            <QueryParam name="qp1"/>
          </QueryParams>
        </Remove>
        <AssignTo>request</AssignTo>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-remove-2" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/x-www-form-urlencoded"
    When I send POST /am?qp1=a&qp2=b with body:
      """
      f1=x&f2=y
      """
    Then the backend received a request without the query parameter "qp1"
    And the backend received a request with query parameter "qp2" equal to "b"
    And the backend received a request with the body:
      """
      """

  # Apigee: reference/policies/assign-message-policy#example-3_9
  # Apigee: reference/policies/assign-message-policy#remove
  Scenario: An empty Remove removes everything from the message
    Given this policy XML:
      """
      <AssignMessage name="AM-remove-3">
        <Remove/>
        <AssignTo>request</AssignTo>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-remove-3" on the request
    And the inline bundle is deployed to "test"
    And the request header "h1" is "one"
    When I send POST /am?qp1=a with body:
      """
      from the client
      """
    Then the backend received a request without the header "h1"
    And the backend received a request without the query parameter "qp1"
    And the backend received a request with the body:
      """
      """

  Rule: Remove/FormParams

    # Apigee: reference/policies/assign-message-policy#example-1_23
    Scenario: Three form parameters are removed by name
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-formparams-1">
          <Remove>
            <FormParams>
              <FormParam name="form_param_1"/>
              <FormParam name="form_param_2"/>
              <FormParam name="form_param_3"/>
            </FormParams>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-formparams-1" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        form_param_1=a&form_param_2=b&form_param_3=c&form_param_4=d
        """
      Then the backend received a request with the body:
        """
        form_param_4=d
        """

    # Apigee: reference/policies/assign-message-policy#example-2_14
    Scenario: An empty FormParams removes all form parameters
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-formparams-2">
          <Remove>
            <FormParams/>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-formparams-2" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        form_param_1=a&form_param_2=b
        """
      Then the backend received a request with the body:
        """
        """

    # Apigee: reference/policies/assign-message-policy#example-3_10
    Scenario: The second value of a form parameter is removed by index
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-formparams-3">
          <Remove>
            <FormParams>
              <FormParam name="f1"/>
              <FormParam name="f2"/>
              <FormParam name="f3.2"/>
            </FormParams>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-formparams-3" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        f1=a&f2=b&f3=first&f3=second&f3=third&f4=d
        """
      Then the backend received a request with the body:
        """
        f3=first&f3=third&f4=d
        """

    # Apigee: reference/policies/assign-message-policy#example-3_10
    Scenario: An indexed form parameter with only one value is not removed
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-formparams-3">
          <Remove>
            <FormParams>
              <FormParam name="f1"/>
              <FormParam name="f2"/>
              <FormParam name="f3.2"/>
            </FormParams>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-formparams-3" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        f1=a&f2=b&f3=only
        """
      Then the backend received a request with the body:
        """
        f3=only
        """

    # Apigee: reference/policies/assign-message-policy#remove-formparams
    Scenario: A body that is not a form is left alone
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-formparams-2">
          <Remove>
            <FormParams/>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-formparams-2" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /am with body:
        """
        {"f1":"a"}
        """
      Then the backend received a request with header "Content-Type" equal to "application/json"
      And the backend received a request with the body:
        """
        {"f1":"a"}
        """

    # Apigee: reference/policies/assign-message-policy#remove-formparams
    Scenario: A form parameter whose entry says false is kept
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-formparams-flag">
          <Remove>
            <FormParams>
              <FormParam name="f1">true</FormParam>
              <FormParam name="f2">false</FormParam>
            </FormParams>
          </Remove>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-formparams-flag" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        f1=a&f2=b
        """
      Then the backend received a request with the body:
        """
        f2=b
        """

  Rule: Remove/Headers

    # Apigee: reference/policies/assign-message-policy#example-1_24
    Scenario: One header is removed by name
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-one-header">
          <Remove>
            <Headers>
              <Header name="user-agent"/>
            </Headers>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-one-header" on the request
      And the inline bundle is deployed to "test"
      And the request header "User-Agent" is "curl/8.5"
      And the request header "h1" is "one"
      When I send GET /am
      Then the backend received a request without the header "user-agent"
      And the backend received a request with header "h1" equal to "one"

    # Apigee: reference/policies/assign-message-policy#example-2_15
    Scenario: An empty Headers removes all headers
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-all-headers">
          <Remove>
            <Headers/>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-all-headers" on the request
      And the inline bundle is deployed to "test"
      And the request header "h1" is "one"
      And the request header "h2" is "two"
      When I send GET /am?qp1=a
      Then the backend received a request without the header "h1"
      And the backend received a request without the header "h2"
      And the backend received a request with query parameter "qp1" equal to "a"

    # Apigee: reference/policies/assign-message-policy#example-3_11
    Scenario: The second value of a header is removed by index
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-headers-3">
          <Remove>
            <Headers>
              <Header name="h1"/>
              <Header name="h2"/>
              <Header name="h3.2"/>
            </Headers>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-headers-3" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am with headers:
        | name | value  |
        | h1   | one    |
        | h2   | two    |
        | h3   | first  |
        | h3   | second |
        | h3   | third  |
      Then the backend received a request without the header "h1"
      And the backend received a request without the header "h2"
      And the backend received a request with header "h3" having the values "first, third"

    # Apigee: reference/policies/assign-message-policy#example-3_11
    Scenario: An indexed header with only one value is not removed
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-headers-3">
          <Remove>
            <Headers>
              <Header name="h1"/>
              <Header name="h2"/>
              <Header name="h3.2"/>
            </Headers>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-headers-3" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am with headers:
        | name | value |
        | h1   | one   |
        | h3   | only  |
      Then the backend received a request without the header "h1"
      And the backend received a request with header "h3" having the values "only"

    # Apigee: reference/policies/assign-message-policy#remove-headers
    Scenario: A header whose entry says false is kept, and headers are removed from a response too
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-headers-flag">
          <Remove>
            <Headers>
              <Header name="X-One">true</Header>
              <Header name="X-Two">false</Header>
            </Headers>
          </Remove>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-remove-headers-flag" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the headers:
        | name  | value |
        | X-One | 1     |
        | X-Two | 2     |
      When I send GET /am
      Then the response header "X-One" is absent
      And the response header "X-Two" is "2"

  Rule: Remove/Payload

    # Apigee: reference/policies/assign-message-policy#example-1_25
    Scenario: Payload true clears the request payload
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-payload-1">
          <Remove>
            <Payload>true</Payload>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-payload-1" on the request
      And the inline bundle is deployed to "test"
      When I send POST /am with body:
        """
        from the client
        """
      Then the backend received a request with the body:
        """
        """

    # Apigee: reference/policies/assign-message-policy#remove-payload
    Scenario: Payload false keeps the payload
      Given this policy XML:
        """
        <AssignMessage name="AM-keep-payload">
          <Remove>
            <Payload>false</Payload>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-keep-payload" on the request
      And the inline bundle is deployed to "test"
      And the request header "h1" is "one"
      When I send POST /am with body:
        """
        from the client
        """
      Then the backend received a request with header "h1" equal to "one"
      And the backend received a request with the body:
        """
        from the client
        """

    # Apigee: reference/policies/assign-message-policy#8:-store-and-remove-form-params,-headers,-query-params
    @assumed
    # Assumed: the samples write an empty <Payload/> under <Remove> where the payload is to go; the page gives the default of an absent element (false) but not the meaning of an empty one, which is taken as true
    Scenario: An empty Payload element clears the payload
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-empty-payload">
          <Remove>
            <Payload/>
          </Remove>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-empty-payload" on the request
      And the inline bundle is deployed to "test"
      When I send POST /am with body:
        """
        from the client
        """
      Then the backend received a request with the body:
        """
        """

  Rule: Remove/QueryParams

    # Apigee: reference/policies/assign-message-policy#example-1_26
    Scenario: One query parameter is removed by name
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-query-param">
          <Remove>
            <QueryParams>
              <QueryParam name="apikey"/>
            </QueryParams>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-query-param" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am?apikey=secret&qp1=a
      Then the backend received a request without the query parameter "apikey"
      And the backend received a request with query parameter "qp1" equal to "a"

    # Apigee: reference/policies/assign-message-policy#example-2_16
    Scenario: An empty QueryParams removes all query parameters
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-queryparams-2">
          <Remove>
              <QueryParams/>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-queryparams-2" on the request
      And the inline bundle is deployed to "test"
      And the request header "h1" is "one"
      When I send GET /am?qp1=a&qp2=b
      Then the backend received a request without the query parameter "qp1"
      And the backend received a request without the query parameter "qp2"
      And the backend received a request with header "h1" equal to "one"

    # Apigee: reference/policies/assign-message-policy#example-3_12
    Scenario: The second value of a query parameter is removed by index
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-queryparams-3">
          <Remove>
              <QueryParams>
                <QueryParam name="qp1"/>
                <QueryParam name="qp2"/>
                <QueryParam name="qp3.2"/>
              </QueryParams>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Payload contentType="text/plain">{request.uri}</Payload>
          </Set>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-queryparams-3" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am?qp1=a&qp2=b&qp3=first&qp3=second&qp3=third
      Then the response body is "/am?qp3=first&qp3=third"

    # Apigee: reference/policies/assign-message-policy#example-3_12
    Scenario: An indexed query parameter with only one value is not removed
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-queryparams-3">
          <Remove>
              <QueryParams>
                <QueryParam name="qp1"/>
                <QueryParam name="qp2"/>
                <QueryParam name="qp3.2"/>
              </QueryParams>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-queryparams-3" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am?qp1=a&qp2=b&qp3=only
      Then the backend received a request without the query parameter "qp1"
      And the backend received a request with query parameter "qp3" equal to "only"

    # Apigee: reference/policies/assign-message-policy#remove-queryparams
    Scenario: A query parameter whose entry says false is kept
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-queryparams-flag">
          <Remove>
            <QueryParams>
              <QueryParam name="qp1">true</QueryParam>
              <QueryParam name="qp2">false</QueryParam>
            </QueryParams>
          </Remove>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-queryparams-flag" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am?qp1=a&qp2=b
      Then the backend received a request without the query parameter "qp1"
      And the backend received a request with query parameter "qp2" equal to "b"
