Feature: AccessEntity loads an entity profile into AccessEntity.{policy_name}
  The policy finds an app, API product, consumer key or developer by the
  identifiers it is given and stores the profile as XML in a flow variable
  named after the policy. The scenarios read that variable back through an
  AssignMessage payload.

  Background:
    Given an API product "premium" for the proxy "profiles"
    And an API product "basic" for the proxy "profiles"
    And a developer "joe@example.com"
    And a developer "jane@example.com"
    And an app "weather" of developer "joe@example.com" with the API product "basic"
    And an app "weather" of developer "jane@example.com" with the API product "premium"
    When I call the management API GET /developers/jane@example.com/apps/weather
    Then the management API JSON at "appId" is kept as "appid"
    And the management API JSON at "developerId" is kept as "developerid"
    Given this policy XML:
      """
      <AssignMessage name="AM-Profile">
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <Set>
          <Payload contentType="text/plain">{AccessEntity.GetProfile}{AccessEntity.GetDeveloperProfile}{AccessEntity.GetAPIProduct}{AccessEntity.GetApp}</Payload>
        </Set>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Vars">
        <AssignVariable>
          <Name>developer.app.name</Name>
          <Ref>request.queryparam.appname</Ref>
        </AssignVariable>
        <AssignVariable>
          <Name>developer.id</Name>
          <Ref>request.queryparam.developerid</Ref>
        </AssignVariable>
      </AssignMessage>
      """

  Rule: The page's samples

    # Apigee: reference/policies/access-entity-policy#getting-developer-email-for-use-in-other-policies
    # Apigee: reference/policies/access-entity-policy#variables
    Scenario: The developer profile is found from the API key in a query parameter
      Given this policy XML:
        """
        <AccessEntity name="GetDeveloperProfile">
          <!-- This is the type entity whose profile we need to pull from the Apigee datastore. -->
          <EntityType  value="developer"/>
          <!-- We tell the policy to use the API key (presented as query parameter) to identify the developer. -->
          <EntityIdentifier ref="request.queryparam.apikey" type="consumerkey"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetDeveloperProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?apikey=${key}
      Then the response status is 200
      And the response body contains "<Developer>"
      And the response body contains "<Email>jane@example.com</Email>"

    # Apigee: reference/policies/access-entity-policy#entityidentifierelement-example
    # Apigee: reference/policies/access-entity-policy#secondary_identifiers
    Scenario: An API product is found by app name, narrowed by the developer id
      Given this policy XML:
        """
        <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
        <AccessEntity async="false" continueOnError="false" enabled="true" name="GetAPIProduct">
            <DisplayName>GetAPIProduct</DisplayName>
            <EntityType value="apiproduct"></EntityType>
            <EntityIdentifier ref="developer.app.name" type="appname"/>
            <SecondaryIdentifier ref="developer.id" type="developerid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "AM-Vars, GetAPIProduct" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?appname=weather&developerid=${developerid}
      Then the response body contains '<ApiProduct name="premium">'

    # Apigee: reference/policies/access-entity-policy#secondary_identifiers
    Scenario: An API product is found from the consumer key alone
      Given this policy XML:
        """
        <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
        <AccessEntity async="false" continueOnError="false" enabled="true" name="GetApp">
            <DisplayName>GetAppProfile</DisplayName>
            <EntityType value="apiproduct"></EntityType>
            <EntityIdentifier ref="request.queryparam.apikey" type="consumerkey"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetApp" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?apikey=${key}
      Then the response body contains '<ApiProduct name="premium">'

  Rule: Developers, by each identifier type

    # Apigee: reference/policies/access-entity-policy#Entities
    # Apigee: reference/policies/access-entity-policy#developer
    Scenario: A developer is found by email and the profile has the documented elements in order
      When I call the management API POST /developers with body:
        """
        {"email": "ntesla@theramin.com", "firstName": "Nikola", "lastName": "Tesla", "userName": "theramin",
         "attributes": [{"name": "project_type", "value": "public"}]}
        """
      Then the management API JSON at "developerId" is kept as "tesla"
      And the management API JSON at "createdAt" is kept as "created"
      Given an app "weatherappx" of developer "ntesla@theramin.com" with the API product "basic"
      And an app "weatherapp" of developer "ntesla@theramin.com" with the API product "basic"
      And this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="developeremail"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=ntesla@theramin.com
      Then the response body is:
        """
        <Developer><Apps><App>weatherappx</App><App>weatherapp</App></Apps><Email>ntesla@theramin.com</Email><DeveloperId>${tesla}</DeveloperId><FirstName>Nikola</FirstName><LastName>Tesla</LastName><UserName>theramin</UserName><OrganizationName>acme</OrganizationName><Status>active</Status><Attributes><Attribute><Name>project_type</Name><Value>public</Value></Attribute></Attributes><CreatedAt>${created}</CreatedAt><CreatedBy/><LastModifiedAt>${created}</LastModifiedAt><LastModifiedBy/></Developer>
        """

    # Apigee: reference/policies/access-entity-policy#Entities
    Scenario: A developer is found by developer id
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="developerid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${developerid}
      Then the response body contains "<Email>jane@example.com</Email>"

    # Apigee: reference/policies/access-entity-policy#Entities
    Scenario: A developer is found by the id of one of their apps
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="appid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${appid}
      Then the response body contains "<Email>jane@example.com</Email>"

    # Apigee: reference/policies/access-entity-policy#Entities
    Scenario: A developer is found by a consumer key of one of their apps
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="consumerkey"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${weather.key}
      Then the response body contains "<Email>jane@example.com</Email>"

  Rule: Apps, by each identifier type

    # Apigee: reference/policies/access-entity-policy#Entities
    # Apigee: reference/policies/access-entity-policy#apps
    Scenario: An app is found by app id and the profile has the documented elements in order
      When I call the management API POST /developers/jane@example.com/apps with body:
        """
        {"name": "thomas-app", "apiProducts": ["basic"], "callbackUrl": "http://tom.app/login",
         "attributes": [{"name": "DisplayName", "value": "Tom's Weather App"}]}
        """
      Then the management API JSON at "appId" is kept as "tom"
      And the management API JSON at "createdAt" is kept as "created"
      And the management API JSON at "credentials[0].consumerKey" is kept as "tomkey"
      And the management API JSON at "credentials[0].consumerSecret" is kept as "tomsecret"
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier ref="request.queryparam.id" type="appid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${tom}
      Then the response body is:
        """
        <App name="thomas-app"><AccessType/><ApiProducts/><Credentials><Credential><Attributes/><ConsumerKey>${tomkey}</ConsumerKey><ConsumerSecret>${tomsecret}</ConsumerSecret><ApiProducts><ApiProduct><Name>basic</Name><Status>approved</Status></ApiProduct></ApiProducts><Scopes/><Status>approved</Status></Credential></Credentials><AppFamily>default</AppFamily><AppId>${tom}</AppId><Attributes><Attribute><Name>DisplayName</Name><Value>Tom's Weather App</Value></Attribute></Attributes><CallbackUrl>http://tom.app/login</CallbackUrl><CreatedAt>${created}</CreatedAt><CreatedBy/><DeveloperId>${developerid}</DeveloperId><LastModifiedAt>${created}</LastModifiedAt><LastModifiedBy/><Scopes/><Status>approved</Status></App>
        """

    # Apigee: reference/policies/access-entity-policy#Entities
    # Apigee: reference/policies/access-entity-policy#secondary_identifiers
    Scenario: An app name alone gives the first app of that name
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier ref="request.queryparam.id" type="appname"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=weather
      Then the response body contains '<App name="weather">'

    # Apigee: reference/policies/access-entity-policy#Entities
    Scenario: An app is found by app name and developer email
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier ref="request.queryparam.id" type="appname"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="developeremail"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=weather&second=jane@example.com
      Then the response body contains "<AppId>${appid}</AppId>"
      And the response body contains "<ConsumerKey>${key}</ConsumerKey>"

    # Apigee: reference/policies/access-entity-policy#Entities
    Scenario: An app is found by app name and developer id
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier ref="request.queryparam.id" type="appname"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="developerid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=weather&second=${developerid}
      Then the response body contains "<AppId>${appid}</AppId>"

    # Apigee: reference/policies/access-entity-policy#Entities
    Scenario: An app is found by one of its consumer keys
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier ref="request.queryparam.id" type="consumerkey"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${key}
      Then the response body contains "<AppId>${appid}</AppId>"

  Rule: API products, by each identifier type

    # Apigee: reference/policies/access-entity-policy#Entities
    # Apigee: reference/policies/access-entity-policy#api-product
    Scenario: An API product is found by name and the profile has the documented elements in order
      When I call the management API POST /apiproducts with body:
        """
        {"name": "weather_free", "displayName": "Free API Product", "description": "Free API Product",
         "approvalType": "auto", "apiResources": ["/forecastrss", "/reports"],
         "attributes": [{"name": "description", "value": "Introductory API Product"},
                        {"name": "servicePlan", "value": "Introductory"}]}
        """
      Then the management API JSON at "createdAt" is kept as "created"
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="apiproduct"/>
          <EntityIdentifier ref="request.queryparam.id" type="apiproductname"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=weather_free
      Then the response body is:
        """
        <ApiProduct name="weather_free"><ApiResources><ApiResource>/forecastrss</ApiResource><ApiResource>/reports</ApiResource></ApiResources><ApprovalType>auto</ApprovalType><Attributes><Attribute><Name>description</Name><Value>Introductory API Product</Value></Attribute><Attribute><Name>servicePlan</Name><Value>Introductory</Value></Attribute></Attributes><CreatedAt>${created}</CreatedAt><CreatedBy/><Description>Free API Product</Description><DisplayName>Free API Product</DisplayName><Environments/><LastModifiedAt>${created}</LastModifiedAt><LastModifiedBy/><Proxies/><Scopes/></ApiProduct>
        """

    @assumed
    # Assumed: the page's sample profile has empty <Environments/>, <Proxies/> and <Scopes/>; their items are taken to be <Environment>, <Proxy> and <Scope>
    Scenario: The environments, proxies and scopes of a product are listed one element each
      When I call the management API POST /apiproducts with body:
        """
        {"name": "scoped", "environments": ["test"], "proxies": ["profiles"], "scopes": ["read", "write"]}
        """
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="apiproduct"/>
          <EntityIdentifier ref="request.queryparam.id" type="apiproductname"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=scoped
      Then the response body contains "<Environments><Environment>test</Environment></Environments>"
      And the response body contains "<Proxies><Proxy>profiles</Proxy></Proxies>"
      And the response body contains "<Scopes><Scope>read</Scope><Scope>write</Scope></Scopes>"

    # Apigee: reference/policies/access-entity-policy#Entities
    Scenario: An API product is found by app id
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="apiproduct"/>
          <EntityIdentifier ref="request.queryparam.id" type="appid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${appid}
      Then the response body contains '<ApiProduct name="premium">'

    # Apigee: reference/policies/access-entity-policy#Entities
    Scenario: An API product is found by app name and developer email
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="apiproduct"/>
          <EntityIdentifier ref="request.queryparam.id" type="appname"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="developeremail"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=weather&second=joe@example.com
      Then the response body contains '<ApiProduct name="basic">'

    # Apigee: reference/policies/access-entity-policy#Entities
    Scenario: An API product is found by a consumer key
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="apiproduct"/>
          <EntityIdentifier ref="request.queryparam.id" type="consumerkey"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${key}
      Then the response body contains '<ApiProduct name="premium">'

  Rule: The apiresource secondary identifier picks among an app's products

    Background:
      When I call the management API POST /apiproducts with body:
        """
        {"name": "forecasts", "apiResources": ["/forecast/**"]}
        """
      And I call the management API POST /apiproducts with body:
        """
        {"name": "reports", "apiResources": ["/reports"]}
        """
      And I call the management API POST /developers/jane@example.com/apps with body:
        """
        {"name": "multi", "apiProducts": ["forecasts", "reports"]}
        """
      Then the management API JSON at "appId" is kept as "multi"
      And the management API JSON at "credentials[0].consumerKey" is kept as "multikey"

    # Apigee: reference/policies/access-entity-policy#secondary_identifiers
    Scenario: Without a secondary identifier the first of the app's products is given
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="apiproduct"/>
          <EntityIdentifier ref="request.queryparam.id" type="appid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${multi}
      Then the response body contains '<ApiProduct name="forecasts">'

    # Apigee: reference/policies/access-entity-policy#Entities
    @assumed
    # Assumed: the page lists apiresource as a secondary identifier without saying how it is matched; it is taken as a path that one of the product's API resources covers
    Scenario: An API product is found by app id and API resource
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="apiproduct"/>
          <EntityIdentifier ref="request.queryparam.id" type="appid"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="apiresource"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${multi}&second=/reports
      Then the response body contains '<ApiProduct name="reports">'

    # Apigee: reference/policies/access-entity-policy#Entities
    @assumed
    # Assumed: apiresource is matched as a path that one of the product's API resources covers
    Scenario: An API product is found by app name and API resource
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="apiproduct"/>
          <EntityIdentifier ref="request.queryparam.id" type="appname"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="apiresource"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=multi&second=/reports
      Then the response body contains '<ApiProduct name="reports">'

    # Apigee: reference/policies/access-entity-policy#Entities
    @assumed
    # Assumed: apiresource is matched as a path that one of the product's API resources covers
    Scenario: An API product is found by consumer key and API resource
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="apiproduct"/>
          <EntityIdentifier ref="request.queryparam.id" type="consumerkey"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="apiresource"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${multikey}&second=/forecast/today
      Then the response body contains '<ApiProduct name="forecasts">'

  Rule: Consumer keys

    # Apigee: reference/policies/access-entity-policy#Entities
    # Apigee: reference/policies/access-entity-policy#consumer-key
    Scenario: A consumer key profile has the documented elements in order
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="consumerkey"/>
          <EntityIdentifier ref="request.queryparam.id" type="consumerkey"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=${key}
      Then the response body is:
        """
        <Credential><Attributes/><ConsumerKey>${key}</ConsumerKey><ConsumerSecret>${secret}</ConsumerSecret><ApiProducts><ApiProduct><Name>premium</Name><Status>approved</Status></ApiProduct></ApiProducts><Scopes/><Status>approved</Status></Credential>
        """

  Rule: Output format, missing entities and caching

    # Apigee: reference/policies/access-entity-policy#outputformat-element
    Scenario: OutputFormat XML is the default and may be written out
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="developeremail"/>
          <OutputFormat>XML</OutputFormat>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=jane@example.com
      Then the response body contains "<Developer><Apps><App>weather</App></Apps><Email>jane@example.com</Email>"

    # Apigee: reference/policies/access-entity-policy#outputformat-element
    @assumed
    # Assumed: the page gives no JSON profile; it is the management API's JSON record under a key named like the XML root
    Scenario: OutputFormat JSON stores the profile as JSON
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="developeremail"/>
          <OutputFormat>JSON</OutputFormat>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=jane@example.com
      Then the response JSON at "Developer.email" is "jane@example.com"
      And the response JSON at "Developer.developerId" is "${developerid}"

    @assumed
    # Assumed: the page lists no runtime errors and does not say what a missing entity does; the variable stays unset and the flow goes on
    Scenario: An entity that does not exist sets no variable and raises no fault
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="developeremail"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=nobody@example.com
      Then the response status is 200
      And the response body is ""

    # Apigee: reference/policies/access-entity-policy
    Scenario: A profile stays cached for 180 seconds after it was accessed
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="developeremail"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=jane@example.com
      Then the response body contains "<FirstName>jane</FirstName>"
      When I call the management API PUT /developers/jane@example.com with body:
        """
        {"firstName": "Janet", "lastName": "Developer", "userName": "jane"}
        """
      And the clock advances 179 seconds
      And I send GET /profiles?id=jane@example.com
      Then the response body contains "<FirstName>jane</FirstName>"

    @assumed
    # Assumed: the page says "a minimum of 180 seconds"; the profile is read again on the first access after 180 seconds
    Scenario: A profile is read again once the 180 seconds have passed
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="developeremail"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request and "AM-Profile" on the response
      And the inline bundle is deployed to "test"
      When I send GET /profiles?id=jane@example.com
      And I call the management API PUT /developers/jane@example.com with body:
        """
        {"firstName": "Janet", "lastName": "Developer", "userName": "jane"}
        """
      And the clock advances 180 seconds
      And I send GET /profiles?id=jane@example.com
      Then the response body contains "<FirstName>Janet</FirstName>"

  Rule: What a deployment refuses

    # Apigee: reference/policies/access-entity-policy#deployment-errors
    Scenario: An entity type that is not in the supported list is InvalidEntityType
      Given this policy XML:
        """
        <AccessEntity name="GetWidget">
          <EntityType value="widget"/>
          <EntityIdentifier ref="request.queryparam.id" type="appid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetWidget" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidEntityType"
      And the deployment error mentions "Invalid type widget in ACCESSENTITYStepDefinition GetWidget"

    # Apigee: reference/policies/access-entity-policy#EntityTypeElement
    Scenario: A policy without an entity type is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityIdentifier ref="request.queryparam.id" type="appid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "EntityType"

    # Apigee: reference/policies/access-entity-policy#EntityIdentifierElement
    Scenario: A policy without an entity identifier is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "EntityIdentifier"

    # Apigee: reference/policies/access-entity-policy#entityidentifierelement-attributes
    Scenario: An entity identifier without a ref is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier type="appid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "ref"

    # Apigee: reference/policies/access-entity-policy#secondaryidentifierelement-attributes
    Scenario: A secondary identifier without a type is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier ref="request.queryparam.id" type="appname"/>
          <SecondaryIdentifier ref="request.queryparam.second"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "type"

    # Apigee: reference/policies/access-entity-policy#SecondaryIdentifierElement
    Scenario: More than one secondary identifier is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier ref="request.queryparam.id" type="appname"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="developerid"/>
          <SecondaryIdentifier ref="request.queryparam.third" type="developeremail"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "SecondaryIdentifier"

    @gateway-only
    Scenario: An identifier type the page does not list for the entity type is refused by name
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <EntityIdentifier ref="request.queryparam.id" type="apiproductname"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "apiproductname"

    @gateway-only
    Scenario: A secondary identifier the page does not list for the identifier is refused by name
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier ref="request.queryparam.id" type="appid"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="developerid"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "developerid"

  Rule: Entities this gateway keeps no records of are refused by name

    @gateway-only
    Scenario: The authorizationcode entity type is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="authorizationcode"/>
          <EntityIdentifier ref="request.queryparam.id" type="authorizationcode"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "entity type `authorizationcode` is not supported by this gateway"

    @gateway-only
    Scenario: The appgroupname entity type is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="appgroupname"/>
          <EntityIdentifier ref="request.queryparam.id" type="appgroupname"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "entity type `appgroupname` is not supported by this gateway"

    @gateway-only
    Scenario: The consumerkey_scope entity type is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="consumerkey_scope"/>
          <EntityIdentifier ref="request.queryparam.id" type="consumerkey"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "entity type `consumerkey_scope` is not supported by this gateway"

    @gateway-only
    Scenario: The requesttoken entity type is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="requesttoken"/>
          <EntityIdentifier ref="request.queryparam.id" type="requesttoken"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="consumerkey"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "entity type `requesttoken` is not supported by this gateway"

    @gateway-only
    Scenario: The verifier entity type is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="verifier"/>
          <EntityIdentifier ref="request.queryparam.id" type="verifier"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "entity type `verifier` is not supported by this gateway"

    @gateway-only
    Scenario: The appgroupname secondary identifier is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="app"/>
          <EntityIdentifier ref="request.queryparam.id" type="appname"/>
          <SecondaryIdentifier ref="request.queryparam.second" type="appgroupname"/>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "identifier type `appgroupname` is not supported by this gateway"

    @gateway-only
    Scenario: The Identifiers element, for several entities at once, is refused
      Given this policy XML:
        """
        <AccessEntity name="GetProfile">
          <EntityType value="developer"/>
          <Identifiers>
            <Identifier>
              <EntityIdentifier ref="request.queryparam.id" type="developeremail"/>
            </Identifier>
            <Identifier>
              <EntityIdentifier ref="request.queryparam.second" type="developeremail"/>
            </Identifier>
          </Identifiers>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetProfile" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "<Identifiers> in <AccessEntity> is not supported by this gateway"

    @gateway-only
    Scenario: migrate-check reports a policy the gateway supports in full
      Given this policy XML:
        """
        <AccessEntity async="false" continueOnError="false" enabled="true" name="GetAPIProduct">
            <DisplayName>GetAPIProduct</DisplayName>
            <EntityType value="apiproduct"></EntityType>
            <EntityIdentifier ref="developer.app.name" type="appname"/>
            <SecondaryIdentifier ref="developer.id" type="developerid"/>
            <OutputFormat>XML</OutputFormat>
        </AccessEntity>
        """
      And a proxy "profiles" with base path "/profiles" that runs "GetAPIProduct" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "GetAPIProduct" as "supported"
