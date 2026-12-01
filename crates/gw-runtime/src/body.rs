//! Message bodies as hyper sees them: buffered bytes or a stream read
//! piece by piece, in both directions.

use async_trait::async_trait;
use bytes::Bytes;
use futures_util::stream;
use gw_core::ports::{BodyReader, BodyStream};
use http_body_util::combinators::UnsyncBoxBody;
use http_body_util::{BodyExt, Full, StreamBody};
use hyper::body::{Frame, Incoming};

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;
/// A body the gateway writes: to a backend or to the client.
pub type Outgoing = UnsyncBoxBody<Bytes, BoxError>;

/// A body the gateway reads from hyper: a client's request or a
/// backend's response.
pub struct IncomingReader(pub Incoming);

#[async_trait]
impl BodyReader for IncomingReader {
    async fn chunk(&mut self) -> Option<Result<Vec<u8>, String>> {
        loop {
            match self.0.frame().await? {
                Err(error) => return Some(Err(error.to_string())),
                Ok(frame) => {
                    if let Ok(data) = frame.into_data() {
                        return Some(Ok(data.to_vec()));
                    }
                }
            }
        }
    }
}

pub fn buffered(bytes: Vec<u8>) -> Outgoing {
    Full::new(Bytes::from(bytes))
        .map_err(BoxError::from)
        .boxed_unsync()
}

pub fn streamed(body: BodyStream) -> Outgoing {
    let frames = stream::unfold(body, |mut body| async move {
        let chunk = body.chunk().await?;
        let frame = chunk
            .map(|bytes| Frame::data(Bytes::from(bytes)))
            .map_err(BoxError::from);
        Some((frame, body))
    });
    StreamBody::new(frames).boxed_unsync()
}

/// The stream when there is one, else the buffered bytes.
pub fn outgoing(bytes: Vec<u8>, stream: Option<BodyStream>) -> Outgoing {
    match stream {
        Some(body) => streamed(body),
        None => buffered(bytes),
    }
}
