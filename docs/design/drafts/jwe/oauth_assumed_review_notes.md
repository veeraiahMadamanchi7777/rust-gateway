oauth_authorization_code:202 state: access-tokens#requestinganauthorizationcode-optionalparameters "state - A string that will be sent back with the response"; returns via 302 redirect with ?code... -> page says sent back with response; that it is a query param of the redirect: not stated. Keep @assumed, clearer reason.
:266 code twice: no page states. keep.
:308 code default lifetime: oauthv2 #expiresinelement "If not specified, system default configured at system level" -> undocumented value. keep.
:319 another app: not stated. keep.
oauth_info:295 GetOAuthV2Info revoked -> invalid_access_token: page intro "must be valid or invalid_access_token"; #ignoreaccesstokenstatuselement says revoked tokens need IgnoreAccessTokenStatus. Strong support; fault mapping still inferred.
oauth_info:503 SetOAuthV2Info revoked: page "must be valid and in an approved state"; runtime errors list invalid_access_token (500). Strong support.
oauth_jwt:322 expired JWT access token fault: using-jwt-oauth says nothing.
oauth_jwt:332 InvalidateToken on JWT: using-jwt-oauth#usage-notes "You cannot revoke a JWT access token" ; fault not stated.
oauth_refresh:269 Invalid Scope cause.
