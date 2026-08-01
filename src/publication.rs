use crate::properties::{Properties, Property};
use crate::{QoS, ResourceError, Retain};
use heapless::{String, Vec};

pub trait ToPayload {
    
    type Error;
    
    fn serialize(self, buffer: &mut [u8]) -> Result<usize, Self::Error>;
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) struct ResponseTarget<'a> {
    pub(crate) topic: &'a str,
    pub(crate) correlation_data: Option<&'a [u8]>,
}

impl<'a> ResponseTarget<'a> {
    pub(crate) fn publication<P>(self, payload: P) -> Publication<'a, P> { panic!("STUB: not implemented") }

    pub(crate) fn to_owned<const TOPIC: usize, const CORRELATION: usize>(
        self,
    ) -> Result<OwnedResponseTarget<TOPIC, CORRELATION>, ResourceError> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq, Eq)]

pub struct OwnedResponseTarget<const TOPIC: usize, const CORRELATION: usize> {
    topic: String<TOPIC>,
    correlation_data: Option<Vec<u8, CORRELATION>>,
}

impl<const TOPIC: usize, const CORRELATION: usize> OwnedResponseTarget<TOPIC, CORRELATION> {
    
    pub fn topic(&self) -> &str { panic!("STUB: not implemented") }

    pub fn correlation_data(&self) -> Option<&[u8]> { panic!("STUB: not implemented") }

    pub fn publication<'a, P>(&'a self, payload: P) -> Publication<'a, P> { panic!("STUB: not implemented") }
}

impl ToPayload for &[u8] {
    type Error = ();

    fn serialize(self, buffer: &mut [u8]) -> Result<usize, Self::Error> { panic!("STUB: not implemented") }
}

impl ToPayload for &str {
    type Error = ();

    fn serialize(self, buffer: &mut [u8]) -> Result<usize, Self::Error> { panic!("STUB: not implemented") }
}

impl<E, F: FnOnce(&mut [u8]) -> Result<usize, E>> ToPayload for F {
    type Error = E;
    fn serialize(self, buffer: &mut [u8]) -> Result<usize, E> { panic!("STUB: not implemented") }
}

pub struct Publication<'a, P> {
    pub(crate) topic: &'a str,
    pub(crate) properties: Properties<'a>,
    pub(crate) qos: QoS,
    pub(crate) payload: P,
    pub(crate) retain: Retain,
}

impl<'a, P> Publication<'a, P> {
    
    pub fn new(topic: &'a str, payload: P) -> Self { panic!("STUB: not implemented") }

    pub fn qos(mut self, qos: QoS) -> Self { panic!("STUB: not implemented") }

    pub fn retain(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn properties(mut self, properties: &'a [Property<'a>]) -> Self { panic!("STUB: not implemented") }

    pub fn correlate(mut self, data: &'a [u8]) -> Self { panic!("STUB: not implemented") }
}

impl<'a> Publication<'a, &'a [u8]> {
    
    pub fn bytes(topic: &'a str, payload: &'a [u8]) -> Self { panic!("STUB: not implemented") }
}

impl<'a> Publication<'a, &'a str> {
    
    pub fn text(topic: &'a str, payload: &'a str) -> Self { panic!("STUB: not implemented") }
}
