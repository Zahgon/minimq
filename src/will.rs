use crate::{
    ConfigError, QoS, Retain,
    properties::{Properties, Property, PropertyContext},
    wire::{BinaryData, Utf8String},
};
use heapless::String;

const TOPIC_CAPACITY: usize = 128;
type TopicString = String<TOPIC_CAPACITY>;

fn validate_will_properties(properties: &[Property<'_>]) -> Result<(), ConfigError> { panic!("STUB: not implemented") }

#[derive(Debug, Clone, PartialEq)]
pub struct Will<'a> {
    topic: TopicString,
    data: &'a [u8],
    qos: QoS,
    retained: Retain,
    properties: &'a [Property<'a>],
}

impl<'a> Will<'a> {
    
    pub fn new(
        topic: &str,
        data: &'a [u8],
        properties: &'a [Property<'a>],
    ) -> Result<Self, ConfigError> { panic!("STUB: not implemented") }

    pub fn retained(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn qos(mut self, qos: QoS) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn retained_flag(&self) -> Retain { panic!("STUB: not implemented") }

    pub(crate) fn qos_level(&self) -> QoS { panic!("STUB: not implemented") }
}

impl serde::Serialize for Will<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { panic!("STUB: not implemented") }
}
