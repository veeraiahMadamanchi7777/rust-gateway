//! Fault catalog of the JWT policies, from their reference pages. Every
//! JWT fault has status 401 and sets `JWT.failed`.

use gw_core::{Fault, MessageContext};
use gw_kit::FaultSpec;

gw_kit::fault_catalog! { "steps.jwt" =>
    ALGORITHM_MISMATCH: AlgorithmMismatch, 401, "Algorithm mismatch: {0}";
    FAILED_TO_DECODE: FailedToDecode, 401, "Failed to decode JWT: {0}";
    FAILED_TO_RESOLVE_VARIABLE: FailedToResolveVariable, 401, "Failed to resolve variable {0}";
    GENERATION_FAILED: GenerationFailed, 401, "Failed to generate JWT: {0}";
    INSUFFICIENT_KEY_LENGTH: InsufficientKeyLength, 401, "Insufficient key length for algorithm {0}";
    INVALID_CLAIM: InvalidClaim, 401, "Invalid Claim: {0}";
    INVALID_KEY_CONFIGURATION: InvalidKeyConfiguration, 401, "Invalid key configuration: {0}";
    INVALID_PRIVATE_KEY: InvalidPrivateKey, 401, "Invalid private key: {0}";
    INVALID_PUBLIC_KEY: InvalidPublicKey, 401, "Invalid public key: {0}";
    INVALID_SECRET_KEY: InvalidSecretKey, 401, "Invalid secret key: {0}";
    INVALID_TOKEN: InvalidToken, 401, "Invalid token: {0}";
    AUDIENCE_MISMATCH: JwtAudienceMismatch, 401, "Invalid Claim: audience {0}";
    ISSUER_MISMATCH: JwtIssuerMismatch, 401, "Invalid Claim: issuer {0}";
    SUBJECT_MISMATCH: JwtSubjectMismatch, 401, "Invalid Claim: subject {0}";
    KEY_ID_MISSING: KeyIdMissing, 401, "The JWT has no kid header to choose a key from the JWKS{0}";
    KEY_PARSING_FAILED: KeyParsingFailed, 401, "Could not parse the public key: {0}";
    NO_ALGORITHM_IN_HEADER: NoAlgorithmFoundInHeader, 401, "No algorithm found in the JWT header{0}";
    NO_MATCHING_PUBLIC_KEY: NoMatchingPublicKey, 401, "No public key in the JWKS matches kid {0}";
    TOKEN_EXPIRED: TokenExpired, 401, "The Token has expired: {0}";
    TOKEN_NOT_YET_VALID: TokenNotYetValid, 401, "The Token is not yet valid: {0}";
    ENCRYPTION_FAILED: EncryptionFailed, 401, "Failed to encrypt the JWT: {0}";
    INVALID_CONFIGURATION: InvalidConfiguration, 401, "Invalid configuration: {0}";
    INVALID_CURVE: InvalidCurve, 401, "Invalid curve: {0}";
    INVALID_ITERATION_COUNT: InvalidIterationCount, 401, "Invalid iteration count: {0}";
    INVALID_SALT_LENGTH: InvalidSaltLength, 401, "Invalid salt length: {0}";
    INVALID_PASSWORD_KEY: InvalidPasswordKey, 401, "Invalid password key: {0}";
    INVALID_JSON_FORMAT: InvalidJsonFormat, 401, "Invalid JSON format: {0}";
    WRONG_KEY_TYPE: WrongKeyType, 401, "Wrong key type: {0}";
    UNHANDLED_CRITICAL_HEADER: UnhandledCriticalHeader, 401, "Unhandled critical header: {0}";
}

/// A refusal before it is tied to a policy: the fault and its detail.
pub use gw_kit::Refusal;

pub fn refuse(spec: FaultSpec, detail: impl ToString) -> Refusal {
    spec.with(&[&detail.to_string()])
}

/// Turn a refusal into the policy's fault and set `JWT.failed` (one
/// variable for every JWT policy, not `<family>.<policy>.failed`).
pub fn fail(ctx: &mut MessageContext, policy: &str, refusal: Refusal) -> Fault {
    ctx.set("JWT.failed", true);
    refusal.fault(policy)
}
