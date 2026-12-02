Feature: Management API timestamps come from the gateway's clock
  createdAt and lastModifiedAt are "time in milliseconds since epoch" of
  the creation and of the last change; the management API reads the
  same clock as the rest of the gateway.

  # Apigee: reference/apigee/rest/v1/organizations.developers#Developer (createdAt, lastModifiedAt)
  Scenario: A developer's createdAt and lastModifiedAt are the time it was written
    Given the clock is set to "2030-01-02 03:04:05"
    When I call the management API POST /developers with body:
      """
      {"email": "clock@example.com", "firstName": "C", "lastName": "Lock", "userName": "clock"}
      """
    Then the management API JSON at "createdAt" is "1893553445000"
    And the management API JSON at "lastModifiedAt" is "1893553445000"
    Given the clock advances 1 hour
    When I call the management API PUT /developers/clock@example.com with body:
      """
      {"email": "clock@example.com", "firstName": "C", "lastName": "Lock", "userName": "clock"}
      """
    Then the management API JSON at "createdAt" is "1893553445000"
    And the management API JSON at "lastModifiedAt" is "1893557045000"

  # Apigee: reference/apigee/rest/v1/organizations.apiproducts#ApiProduct (createdAt)
  Scenario: An API product's createdAt is the time it was created
    Given the clock is set to "2030-01-02 03:04:05"
    When I call the management API POST /apiproducts with body:
      """
      {"name": "clocked", "displayName": "Clocked", "approvalType": "auto"}
      """
    Then the management API JSON at "createdAt" is "1893553445000"
