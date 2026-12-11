//! The generated Listener contract.
#![forbid(unsafe_code)]
#[rustfmt::skip]
#[path = "generated.rs"]
mod generated;
pub use generated::*;

pub trait StreamingProtocol {
    fn streaming(&self) -> Option<&Streaming>;
}
impl StreamingProtocol for Protocol {
    fn streaming(&self) -> Option<&Streaming> {
        match self {
            Self::OpenAiRealtimeTranscription(streaming) => Some(streaming),
            Self::OpenAiTranscription | Self::Gemini => None,
        }
    }
}
