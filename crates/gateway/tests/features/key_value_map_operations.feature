Feature: KeyValueMapOperations reads, writes and deletes key value map entries
  The scenarios run the policy on the request and read the variables it
  assigned back through an AssignMessage payload on the response. Maps and
  entries the policy wrote are checked through the management API.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Show">
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <Set>
          <Payload contentType="text/plain">value=[{kvm.value}] second=[{kvm.second}] foo_variable=[{foo_variable}] shorturl=[{urlencoding.shorturl}] encrypted=[{private.encryptedVar}] pick=[{top.movie.pick}] director=[{movie.director}] failed=[{keyvaluemapoperations.KVM-Empty.failed}]</Payload>
        </Set>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Vars">
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignVariable>
          <Name>urlencoding.requesturl.hashed</Name>
          <Value>ed24e12820f2f900ae383b7cc4f2b31c402db1be</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>urlencoding.longurl.encoded</Name>
          <Value>http://tinyurl.com/38lwmlr</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>flow.variable</Name>
          <Ref>request.queryparam.map</Ref>
        </AssignVariable>
        <AssignVariable>
          <Name>userID</Name>
          <Value>u42</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>role</Name>
          <Value>admin</Value>
        </AssignVariable>
      </AssignMessage>
      """

  Rule: The page's samples

    # Apigee: reference/policies/key-value-map-operations-policy#put-kvm-with-a-literal
    # Apigee: reference/policies/key-value-map-operations-policy#get-kvm-from-a-literal
    Scenario: A key is put with two literal values and the second is read back by index
      Given this policy XML:
        """
        <KeyValueMapOperations async="false" continueOnError="false" enabled="true" name="FooKVM" mapIdentifier="FooKVM">
          <DisplayName>FooKVM</DisplayName>
          <ExpiryTimeInSecs>86400</ExpiryTimeInSecs>
          <Scope>environment</Scope>
          <Put>
            <Key>
              <Parameter>FooKey_1</Parameter>
            </Key>
            <Value>foo</Value>
            <Value>bar</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And this policy XML:
        """
        <KeyValueMapOperations mapIdentifier="FooKVM" async="false" continueOnError="false" enabled="true" name="GetKVM">
          <DisplayName>GetKVM</DisplayName>
          <ExpiryTimeInSecs>86400</ExpiryTimeInSecs>
          <Scope>environment</Scope>
          <Get assignTo="foo_variable" index="2">
            <Key>
              <Parameter>FooKey_1</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "FooKVM, GetKVM" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "foo_variable=[bar]"
      When I call the management API GET /environments/test/keyvaluemaps/FooKVM/entries/FooKey_1
      Then the management API status is 200
      And the management API JSON at "value" is "foo,bar"

    # Apigee: reference/policies/key-value-map-operations-policy#access-a-kvm-dynamically
    Scenario: The map is named by a flow variable
      When I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "dynamic"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/dynamic/entries with body:
        """
        {"name": "FooKey_1", "value": "foo,bar"}
        """
      Given this policy XML:
        """
        <KeyValueMapOperations async="false" continueOnError="false" enabled="true" name="GetKVM">
          <DisplayName>GetKVM</DisplayName>
          <MapName ref="flow.variable"/>
          <ExpiryTimeInSecs>86400</ExpiryTimeInSecs>
          <Scope>environment</Scope>
          <Get assignTo="foo_variable" index="2">
            <Key>
              <Parameter>FooKey_1</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "AM-Vars, GetKVM" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm?map=dynamic
      Then the response body contains "foo_variable=[bar]"

    # Apigee: reference/policies/key-value-map-operations-policy#put-kvm-with-a-variable
    # Apigee: reference/policies/key-value-map-operations-policy#get-kvm-from-a-variable
    Scenario: The URL shortener puts two values from variables at API proxy scope and gets the first back
      Given this policy XML:
        """
        <KeyValueMapOperations name="putUrl" mapIdentifier="urlMapper">
          <Scope>apiproxy</Scope>
          <Put override="true">
            <Key>
              <Parameter ref="urlencoding.requesturl.hashed"/>
            </Key>
            <Value ref="urlencoding.longurl.encoded"/>
            <Value ref="request.queryparam.url"/>
          </Put>
        </KeyValueMapOperations>
        """
      And this policy XML:
        """
        <KeyValueMapOperations name="getUrl" mapIdentifier="urlMapper">
          <Scope>apiproxy</Scope>
          <Get assignTo="urlencoding.shorturl" index='1'>
            <Key>
              <Parameter ref="urlencoding.requesturl.hashed"/>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "shortener" with base path "/kvm" that runs "AM-Vars, putUrl, getUrl" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm?url=http://apigee.com
      Then the response body contains "shorturl=[http://tinyurl.com/38lwmlr]"
      When I call the management API GET /apis/shortener/keyvaluemaps/urlMapper/entries/ed24e12820f2f900ae383b7cc4f2b31c402db1be
      Then the management API JSON at "name" is "ed24e12820f2f900ae383b7cc4f2b31c402db1be"
      And the management API JSON at "value" is "http://tinyurl.com/38lwmlr,http://apigee.com"

    # Apigee: reference/policies/key-value-map-operations-policy#get-encrypted
    # Apigee: reference/policies/key-value-map-operations-policy#excluding-retrieved-data-from-debug-sessions
    Scenario: A value is assigned to a variable with the private. prefix
      When I call the management API POST /apis/kvm/keyvaluemaps with body:
        """
        {"name": "encrypted_map", "encrypted": true}
        """
      And I call the management API POST /apis/kvm/keyvaluemaps/encrypted_map/entries with body:
        """
        {"name": "foo", "value": "s3cret"}
        """
      Given this policy XML:
        """
        <KeyValueMapOperations name="getEncrypted" mapIdentifier="encrypted_map">
          <Scope>apiproxy</Scope>
          <Get assignTo="private.encryptedVar" index='1'>
            <Key>
              <Parameter>foo</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "getEncrypted" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "encrypted=[s3cret]"

    # Apigee: reference/policies/key-value-map-operations-policy#get-multiple-items-from-a-kvm
    Scenario: The top movie is picked by index and its director is looked up with the result
      When I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "movies"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/movies/entries with body:
        """
        {"name": "top_movies", "value": "Princess Bride,The Godfather,Citizen Kane"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/movies/entries with body:
        """
        {"name": "Citizen Kane", "value": "Orson Welles"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/movies/entries with body:
        """
        {"name": "Princess Bride", "value": "Rob Reiner"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/movies/entries with body:
        """
        {"name": "The Godfather", "value": "Francis Ford Coppola"}
        """
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Movies" mapIdentifier="movies">
          <Get assignTo="top.movie.pick" index="1">
            <Key>
              <Parameter>top_movies</Parameter>
            </Key>
          </Get>
          <Get assignTo="movie.director">
            <Key>
              <Parameter ref="top.movie.pick"/>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Movies" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "pick=[Princess Bride] director=[Rob Reiner]"

    # Apigee: reference/policies/key-value-map-operations-policy#InitialEntries_Entry_ValueElement
    Scenario: A key from organization.name gets the proxy and environment names as its values
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="names">
          <Put>
            <Key>
              <Parameter ref="organization.name"/>
            </Key>
            <Value ref="apiproxy.name"/>
            <Value ref="environment.name"/>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "bar" with base path "/kvm" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API GET /environments/test/keyvaluemaps/names/entries/acme
      Then the management API JSON at "value" is "bar,test"

  Rule: Which map is used

    # Apigee: reference/policies/key-value-map-operations-policy#keyvaluemapoperations_attributes
    Scenario: Without mapIdentifier and MapName the map named kvmap is used
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put">
          <Put>
            <Key>
              <Parameter>k</Parameter>
            </Key>
            <Value>v</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API GET /environments/test/keyvaluemaps/kvmap/entries/k
      Then the management API JSON at "value" is "v"

    # Apigee: reference/policies/key-value-map-operations-policy#MapName
    Scenario: MapName may hold the map name as a literal
      When I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "literal_string"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/literal_string/entries with body:
        """
        {"name": "k", "value": "from-literal"}
        """
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get">
          <MapName>literal_string</MapName>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[from-literal]"

    # Apigee: reference/policies/key-value-map-operations-policy#MapName
    Scenario: MapName falls back to its literal when the flow variable is empty
      When I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "literal_string"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/literal_string/entries with body:
        """
        {"name": "k", "value": "from-literal"}
        """
      And I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "other"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/other/entries with body:
        """
        {"name": "k", "value": "from-other"}
        """
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get">
          <MapName ref="flow.variable">literal_string</MapName>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "AM-Vars, KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[from-literal]"
      When I send GET /kvm?map=other
      Then the response body contains "value=[from-other]"

    # Apigee: reference/policies/key-value-map-operations-policy#keyvaluemapoperations_attributes
    # Apigee: reference/policies/key-value-map-operations-policy#MapName
    Scenario: mapIdentifier together with MapName is refused
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="one">
          <MapName>two</MapName>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "MapName"

    # Apigee: reference/policies/key-value-map-operations-policy#MapName
    # Apigee: reference/policies/key-value-map-operations-policy#PutElement
    @assumed
    # Assumed: the page says Apigee "throws a runtime error" for a map named with <MapName> that does not exist, without naming it; the fault code and status 500 are this gateway's
    Scenario: A map named with MapName that does not exist is not created and the policy fails
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put">
          <MapName>never_created</MapName>
          <Put>
            <Key>
              <Parameter>k</Parameter>
            </Key>
            <Value>v</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response status is 500
      And the fault code is "steps.keyvaluemapoperations.KeyValueMapStoreFailed"
      When I call the management API GET /environments/test/keyvaluemaps/never_created/entries
      Then the management API status is 404

  Rule: Scope

    # Apigee: reference/policies/key-value-map-operations-policy#ScopeElement
    Scenario: The default scope is the environment
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="scoped">
          <Put>
            <Key>
              <Parameter>k</Parameter>
            </Key>
            <Value>env-wide</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API GET /environments/test/keyvaluemaps/scoped/entries/k
      Then the management API JSON at "value" is "env-wide"

    # Apigee: reference/policies/key-value-map-operations-policy#ScopeElement
    Scenario: The organization scope
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="scoped">
          <Scope>organization</Scope>
          <Put>
            <Key>
              <Parameter>k</Parameter>
            </Key>
            <Value>org-wide</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API GET /keyvaluemaps/scoped/entries/k
      Then the management API JSON at "value" is "org-wide"

    # Apigee: reference/policies/key-value-map-operations-policy#ScopeElement
    Scenario: An entry written at apiproxy scope is not found at environment scope
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="scoped">
          <Scope>apiproxy</Scope>
          <Put>
            <Key>
              <Parameter>k</Parameter>
            </Key>
            <Value>proxy-only</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="scoped">
          <Scope>environment</Scope>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get-Proxy" mapIdentifier="scoped">
          <Scope>apiproxy</Scope>
          <Get assignTo="kvm.second">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Put, KVM-Get, KVM-Get-Proxy" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[] second=[proxy-only]"
      When I call the management API GET /apis/kvm/keyvaluemaps/scoped/entries/k
      Then the management API JSON at "value" is "proxy-only"

    # Apigee: reference/policies/key-value-map-operations-policy#ScopeElement
    Scenario: An entry written at policy scope is read at policy scope and not at apiproxy scope
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="scoped">
          <Scope>policy</Scope>
          <Put>
            <Key>
              <Parameter>k</Parameter>
            </Key>
            <Value>this-revision</Value>
          </Put>
          <Get assignTo="kvm.second">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="scoped">
          <Scope>apiproxy</Scope>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Put, KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[] second=[this-revision]"

    @gateway-only
    Scenario: A scope that is not one of the four documented values is refused
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="scoped">
          <Scope>galaxy</Scope>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "galaxy"

  Rule: Keys and values

    # Apigee: reference/policies/key-value-map-operations-policy#parameter
    Scenario: Several parameters are joined with a double underscore
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="weights">
          <Put>
            <Key>
              <Parameter>targeturl</Parameter>
              <Parameter ref="apiproxy.name"/>
              <Parameter>weight</Parameter>
            </Key>
            <Value>7</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "abc1" with base path "/kvm" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API GET /environments/test/keyvaluemaps/weights/entries/targeturl__abc1__weight
      Then the management API JSON at "value" is "7"

    # Apigee: reference/policies/key-value-map-operations-policy#KeyElement
    Scenario: A composite key is built from two variables
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="roles">
          <Put>
            <Key>
              <Parameter ref='userID'/>
              <Parameter ref='role'/>
            </Key>
            <Value>yes</Value>
          </Put>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter ref='userID'/>
              <Parameter ref='role'/>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "AM-Vars, KVM-Put" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[yes]"
      When I call the management API GET /environments/test/keyvaluemaps/roles/entries/u42__admin
      Then the management API JSON at "value" is "yes"

    # Apigee: reference/policies/key-value-map-operations-policy#PutElement
    Scenario: A put whose key variable is null writes the documented empty-key entry
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="nulls">
          <Put>
            <Key>
              <Parameter ref="no.such.variable"/>
            </Key>
            <Value>lost</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API GET /environments/test/keyvaluemaps/nulls/entries
      Then the management API JSON at "keyValueEntries[0].name" is "__$$_EDGE_KVM_EMPTY_KEY_$$__"
      And the management API JSON at "keyValueEntries[0].value" is "lost"

  Rule: Get

    Background:
      When I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "settings"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/settings/entries with body:
        """
        {"name": "single", "value": "only"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/settings/entries with body:
        """
        {"name": "many", "value": "a,b,c"}
        """

    # Apigee: reference/policies/key-value-map-operations-policy#get-a-single-item-from-a-kvm
    # Apigee: reference/policies/key-value-map-operations-policy#getelement-attributes
    Scenario: Index 1 is the first value
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="settings">
          <Get assignTo="kvm.value" index="1">
            <Key>
              <Parameter>many</Parameter>
            </Key>
          </Get>
          <Get assignTo="kvm.second" index="3">
            <Key>
              <Parameter>many</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[a] second=[c]"

    # Apigee: reference/policies/key-value-map-operations-policy#getelement-attributes
    @assumed
    # Assumed: without an index Apigee assigns a java.util.List; the page does not show it as text (its own example reads a single value as plain text), so the values are joined with commas, as they are stored
    Scenario: Without an index every value is assigned
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="settings">
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>many</Parameter>
            </Key>
          </Get>
          <Get assignTo="kvm.second">
            <Key>
              <Parameter>single</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[a,b,c] second=[only]"

    @assumed
    # Assumed: the page does not say what a key that is not in the map, or an index past the last value, does; the variable stays unset and the flow goes on
    Scenario: A missing key or an index past the last value leaves the variable unset
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="settings">
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>absent</Parameter>
            </Key>
          </Get>
          <Get assignTo="kvm.second" index="4">
            <Key>
              <Parameter>many</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response status is 200
      And the response body contains "value=[] second=[]"

  Rule: Put and Delete

    Background:
      When I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "settings"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/settings/entries with body:
        """
        {"name": "rating", "value": "10"}
        """

    # Apigee: reference/policies/key-value-map-operations-policy#putelement-attributes
    Scenario: Put with override false leaves an existing entry alone and writes a missing one
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="settings">
          <Put override="false">
            <Key>
              <Parameter>rating</Parameter>
            </Key>
            <Value>8</Value>
          </Put>
          <Put override="false">
            <Key>
              <Parameter>fresh</Parameter>
            </Key>
            <Value>new</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API GET /environments/test/keyvaluemaps/settings/entries/rating
      Then the management API JSON at "value" is "10"
      When I call the management API GET /environments/test/keyvaluemaps/settings/entries/fresh
      Then the management API JSON at "value" is "new"

    # Apigee: reference/policies/key-value-map-operations-policy#putelement-attributes
    Scenario: Put overrides an existing entry by default
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="settings">
          <Put>
            <Key>
              <Parameter>rating</Parameter>
            </Key>
            <Value>8</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API GET /environments/test/keyvaluemaps/settings/entries/rating
      Then the management API JSON at "value" is "8"

    # Apigee: reference/policies/key-value-map-operations-policy#DeleteElement
    Scenario: Delete removes the entry
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Delete" mapIdentifier="settings">
          <Delete>
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Delete>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Delete" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response status is 200
      When I call the management API GET /environments/test/keyvaluemaps/settings/entries/rating
      Then the management API status is 404

    # Apigee: reference/policies/key-value-map-operations-policy#GetElement
    Scenario: Several operations in one policy run in the order written
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-All" mapIdentifier="settings">
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Get>
          <Put>
            <Key>
              <Parameter>rating</Parameter>
            </Key>
            <Value>8</Value>
          </Put>
          <Get assignTo="kvm.second">
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Get>
          <Delete>
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Delete>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-All" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[10] second=[8]"
      When I call the management API GET /environments/test/keyvaluemaps/settings/entries/rating
      Then the management API status is 404

  Rule: InitialEntries

    # Apigee: reference/policies/key-value-map-operations-policy#InitialEntriesElement
    # Apigee: reference/policies/key-value-map-operations-policy#InitialEntries_Entry_ValueElement
    Scenario: Initial entries overwrite differing values and are added alongside the other keys
      When I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "seeded"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/seeded/entries with body:
        """
        {"name": "k1", "value": "old"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/seeded/entries with body:
        """
        {"name": "other", "value": "kept"}
        """
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Seed" mapIdentifier="seeded">
          <InitialEntries>
            <Entry>
              <Key>
                <Parameter>k1</Parameter>
              </Key>
              <Value>v1</Value>
              <Value>v2</Value>
            </Entry>
            <Entry>
              <Key>
                <Parameter>k2</Parameter>
              </Key>
              <Value>v3</Value>
              <Value>v4</Value>
            </Entry>
          </InitialEntries>
          <Get assignTo="kvm.value" index="1">
            <Key>
              <Parameter>k1</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Seed" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[v1]"
      When I call the management API GET /environments/test/keyvaluemaps/seeded/entries/k1
      Then the management API JSON at "value" is "v1,v2"
      When I call the management API GET /environments/test/keyvaluemaps/seeded/entries/k2
      Then the management API JSON at "value" is "v3,v4"
      When I call the management API GET /environments/test/keyvaluemaps/seeded/entries/other
      Then the management API JSON at "value" is "kept"

    # Apigee: reference/policies/key-value-map-operations-policy#InitialEntriesElement
    Scenario: Initial entries are written for a deployment, not on every request
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Seed" mapIdentifier="seeded">
          <InitialEntries>
            <Entry>
              <Key>
                <Parameter>k1</Parameter>
              </Key>
              <Value>v1</Value>
            </Entry>
          </InitialEntries>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>absent</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Seed" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API PUT /environments/test/keyvaluemaps/seeded/entries/k1 with body:
        """
        {"value": "changed"}
        """
      And I send GET /kvm
      And I call the management API GET /environments/test/keyvaluemaps/seeded/entries/k1
      Then the management API JSON at "value" is "changed"

    # Apigee: reference/policies/key-value-map-operations-policy#InitialEntriesElement
    # Apigee: reference/policies/key-value-map-operations-policy#MapName
    Scenario: InitialEntries with MapName is refused
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Seed">
          <MapName ref="flow.variable"/>
          <InitialEntries>
            <Entry>
              <Key>
                <Parameter>k1</Parameter>
              </Key>
              <Value>v1</Value>
            </Entry>
          </InitialEntries>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k1</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Seed" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InitialEntries"

    # Apigee: reference/policies/key-value-map-operations-policy#InitialEntriesElement
    Scenario: A variable reference inside InitialEntries is refused
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Seed" mapIdentifier="seeded">
          <InitialEntries>
            <Entry>
              <Key>
                <Parameter ref="request.queryparam.key"/>
              </Key>
              <Value>v1</Value>
            </Entry>
          </InitialEntries>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k1</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Seed" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "must be literals"

  Rule: The read cache and ExpiryTimeInSecs

    Background:
      When I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "MyKVM"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/MyKVM/entries with body:
        """
        {"name": "rating", "value": "10"}
        """

    # Apigee: reference/policies/key-value-map-operations-policy#expirytimeinsecselement-exampleakvmnamedmykvmhasakeyvalueofrating10
    # Apigee: reference/policies/key-value-map-operations-policy#ExpiryTimeInSecsElement
    Scenario: The documented caching example
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="MyKVM">
          <ExpiryTimeInSecs>60</ExpiryTimeInSecs>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="MyKVM">
          <ExpiryTimeInSecs>20</ExpiryTimeInSecs>
          <Put>
            <Key>
              <Parameter>rating</Parameter>
            </Key>
            <Value>8</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "kvm-put" with base path "/kvm-put" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response body contains "value=[10]"
      When the clock advances 30 seconds
      And I send GET /kvm
      Then the response body contains "value=[10]"
      When the clock advances 5 seconds
      And I send GET /kvm-put
      And the clock advances 15 seconds
      And I send GET /kvm
      Then the response body contains "value=[8]"

    # Apigee: reference/policies/key-value-map-operations-policy#ExpiryTimeInSecsElement
    Scenario: A change through the management API is not seen until the cached value expires
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="MyKVM">
          <ExpiryTimeInSecs>60</ExpiryTimeInSecs>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API PUT /environments/test/keyvaluemaps/MyKVM/entries/rating with body:
        """
        {"value": "9"}
        """
      And the clock advances 59 seconds
      And I send GET /kvm
      Then the response body contains "value=[10]"
      When the clock advances 2 seconds
      And I send GET /kvm
      Then the response body contains "value=[9]"

    # Apigee: reference/policies/key-value-map-operations-policy#ExpiryTimeInSecsElement
    Scenario: A put keeps the value cached for the put policy's own expiry time
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="MyKVM">
          <ExpiryTimeInSecs>60</ExpiryTimeInSecs>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Put" mapIdentifier="MyKVM">
          <ExpiryTimeInSecs>20</ExpiryTimeInSecs>
          <Put>
            <Key>
              <Parameter>rating</Parameter>
            </Key>
            <Value>8</Value>
          </Put>
        </KeyValueMapOperations>
        """
      And a proxy "kvm-put" with base path "/kvm-put" that runs "KVM-Put" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I send GET /kvm-put
      And I call the management API PUT /environments/test/keyvaluemaps/MyKVM/entries/rating with body:
        """
        {"value": "7"}
        """
      And the clock advances 19 seconds
      And I send GET /kvm
      Then the response body contains "value=[8]"
      When the clock advances 2 seconds
      And I send GET /kvm
      Then the response body contains "value=[7]"

    # Apigee: reference/policies/key-value-map-operations-policy#ExpiryTimeInSecsElement
    Scenario: Without ExpiryTimeInSecs a value is cached for 300 seconds
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="MyKVM">
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API PUT /environments/test/keyvaluemaps/MyKVM/entries/rating with body:
        """
        {"value": "9"}
        """
      And the clock advances 299 seconds
      And I send GET /kvm
      Then the response body contains "value=[10]"
      When the clock advances 2 seconds
      And I send GET /kvm
      Then the response body contains "value=[9]"

    # Apigee: reference/policies/key-value-map-operations-policy#ExpiryTimeInSecsElement
    Scenario: An ExpiryTimeInSecs of -1 means 300 seconds
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="MyKVM">
          <ExpiryTimeInSecs>-1</ExpiryTimeInSecs>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API PUT /environments/test/keyvaluemaps/MyKVM/entries/rating with body:
        """
        {"value": "9"}
        """
      And the clock advances 299 seconds
      And I send GET /kvm
      Then the response body contains "value=[10]"
      When the clock advances 2 seconds
      And I send GET /kvm
      Then the response body contains "value=[9]"

    # Apigee: reference/policies/key-value-map-operations-policy#ExpiryTimeInSecsElement
    Scenario: An ExpiryTimeInSecs of 0 means 300 seconds
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="MyKVM">
          <ExpiryTimeInSecs>0</ExpiryTimeInSecs>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>rating</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      And I call the management API PUT /environments/test/keyvaluemaps/MyKVM/entries/rating with body:
        """
        {"value": "9"}
        """
      And the clock advances 299 seconds
      And I send GET /kvm
      Then the response body contains "value=[10]"
      When the clock advances 2 seconds
      And I send GET /kvm
      Then the response body contains "value=[9]"

  Rule: Errors

    # Apigee: reference/policies/key-value-map-operations-policy#runtime-errors
    Scenario: An empty mapIdentifier is UnsupportedOperationException with status 500
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Empty" mapIdentifier="">
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Empty" on the request
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response status is 500
      And the fault code is "steps.keyvaluemapoperations.UnsupportedOperationException"
      And the fault name is "UnsupportedOperationException"

    # Apigee: reference/policies/key-value-map-operations-policy#errorcodes
    @assumed
    # Assumed: the page says fault variables are set but lists none; the name follows the other policies, keyvaluemapoperations.<policy>.failed
    Scenario: A failed policy sets keyvaluemapoperations.{policy_name}.failed
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Empty" mapIdentifier="" continueOnError="true">
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Empty" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /kvm
      Then the response status is 200
      And the response body contains "failed=[true]"

    # Apigee: reference/policies/key-value-map-operations-policy#deployment-errors
    Scenario: An index of zero is InvalidIndex
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="settings">
          <Get assignTo="kvm.value" index="0">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidIndex"

    # Apigee: reference/policies/key-value-map-operations-policy#deployment-errors
    Scenario: A negative index is InvalidIndex
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="settings">
          <Get assignTo="kvm.value" index="-2">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidIndex"

    # Apigee: reference/policies/key-value-map-operations-policy#deployment-errors
    Scenario: An initial entry without a Key is KeyIsMissing
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Seed" mapIdentifier="seeded">
          <InitialEntries>
            <Entry>
              <Value>v1</Value>
            </Entry>
          </InitialEntries>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k1</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Seed" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "KeyIsMissing"

    # Apigee: reference/policies/key-value-map-operations-policy#deployment-errors
    Scenario: An initial entry whose Key has no Parameter is KeyIsMissing
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Seed" mapIdentifier="seeded">
          <InitialEntries>
            <Entry>
              <Key/>
              <Value>v1</Value>
            </Entry>
          </InitialEntries>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k1</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Seed" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "KeyIsMissing"

    # Apigee: reference/policies/key-value-map-operations-policy#deployment-errors
    Scenario: An initial entry without a Value is ValueIsMissing
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Seed" mapIdentifier="seeded">
          <InitialEntries>
            <Entry>
              <Key>
                <Parameter>k1</Parameter>
              </Key>
            </Entry>
          </InitialEntries>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k1</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Seed" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "ValueIsMissing"

    # Apigee: reference/policies/key-value-map-operations-policy#GetElement
    Scenario: A policy without Get, Put or Delete is refused
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Nothing" mapIdentifier="settings">
          <Scope>environment</Scope>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Nothing" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "<Get>"

    # Apigee: reference/policies/key-value-map-operations-policy#getelement-attributes
    Scenario: A Get without assignTo is refused
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="settings">
          <Get>
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "assignTo"

    @gateway-only
    Scenario: migrate-check reports the deprecated ExclusiveCache element as not acted on
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Get" mapIdentifier="settings">
          <ExclusiveCache>false</ExclusiveCache>
          <Get assignTo="kvm.value">
            <Key>
              <Parameter>k</Parameter>
            </Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "kvm" with base path "/kvm" that runs "KVM-Get" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "KVM-Get" as "partially supported"
      And the migration report mentions "ExclusiveCache"
