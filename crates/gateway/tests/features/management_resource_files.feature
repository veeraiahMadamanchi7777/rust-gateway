Feature: Environment resource files through the management API
  `environments/{env}/resourcefiles`: create (`type` and `name` query
  parameters, the file as the body), get the contents, list (all, or of
  one type), update and delete.

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.resourcefiles/create#query-parameters
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.resourcefiles/get
  Scenario: A resource file is created and its contents read back
    When I call the management API POST /environments/test/resourcefiles?type=jsc&name=set-header.js with the text:
      """
      context.setVariable("request.header.x-env", "test");
      """
    Then the management API status is 200
    And the management API JSON at "name" is "set-header.js"
    And the management API JSON at "type" is "jsc"
    When I call the management API GET /environments/test/resourcefiles/jsc/set-header.js
    Then the management API status is 200
    And the management API reply text is 'context.setVariable("request.header.x-env", "test");'

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.resourcefiles/create
  Scenario: The file may come as multipart/form-data
    When I call the management API POST /environments/test/resourcefiles?type=properties&name=app.properties with the form:
      | field | value   |
      | file  | color=1 |
    Then the management API status is 200
    When I call the management API GET /environments/test/resourcefiles/properties/app.properties
    Then the management API reply text is "color=1"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.resourcefiles/list#query-parameters
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.resourcefiles/listEnvironmentResources
  Scenario: Resource files are listed, all or of one type
    When I call the management API POST /environments/test/resourcefiles?type=jsc&name=a.js with the text:
      """
      var a = 1;
      """
    And I call the management API POST /environments/test/resourcefiles?type=xsl&name=b.xsl with the text:
      """
      <xsl:stylesheet/>
      """
    And I call the management API GET /environments/test/resourcefiles
    Then the management API JSON at "resourceFile" has 2 items
    When I call the management API GET /environments/test/resourcefiles?type=xsl
    Then the management API JSON at "resourceFile" has 1 items
    And the management API JSON at "resourceFile[0].name" is "b.xsl"
    When I call the management API GET /environments/test/resourcefiles/jsc
    Then the management API JSON at "resourceFile" has 1 items
    And the management API JSON at "resourceFile[0].type" is "jsc"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.resourcefiles/update
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.resourcefiles/delete
  Scenario: A resource file is updated, then deleted
    When I call the management API POST /environments/test/resourcefiles?type=jsc&name=a.js with the text:
      """
      var a = 1;
      """
    And I call the management API PUT /environments/test/resourcefiles/jsc/a.js with the text:
      """
      var a = 2;
      """
    Then the management API status is 200
    And the management API JSON at "name" is "a.js"
    When I call the management API GET /environments/test/resourcefiles/jsc/a.js
    Then the management API reply text is "var a = 2;"
    When I call the management API DELETE /environments/test/resourcefiles/jsc/a.js
    Then the management API status is 200
    And the management API JSON at "type" is "jsc"
    When I call the management API GET /environments/test/resourcefiles/jsc/a.js
    Then the management API status is 404

  @assumed
  # Assumed: the types java, js, jsc, properties, py, wsdl, xsd and xsl are documented; the status of another is not, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.resourcefiles/create#query-parameters
  Scenario: An undocumented type is refused
    When I call the management API POST /environments/test/resourcefiles?type=exe&name=a.exe with the text:
      """
      MZ
      """
    Then the management API status is 400

  @assumed
  # Assumed: the reference gives no errors; a second file of the same type and name is 409
  Scenario: A type and name are taken once
    When I call the management API POST /environments/test/resourcefiles?type=jsc&name=a.js with the text:
      """
      var a = 1;
      """
    And I call the management API POST /environments/test/resourcefiles?type=jsc&name=a.js with the text:
      """
      var a = 1;
      """
    Then the management API status is 409
