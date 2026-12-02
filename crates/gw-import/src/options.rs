//! What the user can say about an import besides its files.

/// The options of `rust-gateway import`.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// AWS: where Lambda's Invoke API is called instead of
    /// `https://lambda.<region>.amazonaws.com` (`--lambda-endpoint`, for
    /// LocalStack or a test double).
    pub lambda_endpoint: Option<String>,
}
