mod outbound;
mod session;

pub use session::{Connection, Session};

use crate::{
    Properties, QoS, ResourceError, Retain,
    publication::{OwnedResponseTarget, Publication, ResponseTarget},
};
use embedded_io_async::{ErrorType, Read, Write};

pub trait Io: Read + Write + ErrorType {}

impl<T> Io for T where T: Read + Write + ErrorType {}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum OpKind {
    PublishAtLeastOnce,
    PublishExactlyOnce,
    Subscribe,
    Unsubscribe,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Op {
    kind: OpKind,
    packet_id: u16,
    generation: u32,
}

impl Op {
    pub(crate) fn new(kind: OpKind, packet_id: u16, generation: u32) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum OpStatus {
    
    Pending,
    
    Complete,
    
    Invalidated,
}

#[derive(Debug)]
pub struct InboundPublish<'a> {
    topic: &'a str,
    payload: &'a [u8],
    properties: Properties<'a>,
    retain: Retain,
    qos: QoS,
}

impl<'a> InboundPublish<'a> {
    pub(crate) fn new(
        topic: &'a str,
        payload: &'a [u8],
        properties: Properties<'a>,
        retain: Retain,
        qos: QoS,
    ) -> Self { panic!("STUB: not implemented") }

    pub const fn topic(&self) -> &'a str {
        self.topic
    }

    pub const fn payload(&self) -> &'a [u8] {
        self.payload
    }

    pub const fn properties(&self) -> &Properties<'a> {
        &self.properties
    }

    pub const fn retained(&self) -> bool {
        matches!(self.retain, Retain::Retained)
    }

    pub const fn qos(&self) -> QoS {
        self.qos
    }

    pub fn response_topic(&'a self) -> Option<&'a str> { panic!("STUB: not implemented") }

    pub fn correlation_data(&'a self) -> Option<&'a [u8]> { panic!("STUB: not implemented") }

    fn response_target(&'a self) -> Option<ResponseTarget<'a>> { panic!("STUB: not implemented") }

    pub fn reply<P>(&'a self, payload: P) -> Option<Publication<'a, P>> { panic!("STUB: not implemented") }

    pub fn reply_owned<const TOPIC: usize, const CORRELATION: usize>(
        &'a self,
    ) -> Result<Option<OwnedResponseTarget<TOPIC, CORRELATION>>, ResourceError> { panic!("STUB: not implemented") }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ConnectEvent {
    
    Connected,
    
    Reconnected,
}
