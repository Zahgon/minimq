use crate::{
    PeerError,
    de::MqttDeserializer,
    trace,
    varint::{MQTT_VARINT_MAX, Varint},
    wire::{BinaryData, Utf8String},
};

use core::convert::TryFrom;
use num_enum::TryFromPrimitive;
use serde::Deserialize;
use serde::ser::{SerializeSeq, SerializeStruct};

#[derive(Debug, Copy, Clone, PartialEq, TryFromPrimitive)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u32)]
pub(crate) enum PropertyIdentifier {
    Invalid = u32::MAX,

    PayloadFormatIndicator = 0x01,
    MessageExpiryInterval = 0x02,
    ContentType = 0x03,

    ResponseTopic = 0x08,
    CorrelationData = 0x09,

    SubscriptionIdentifier = 0x0B,

    SessionExpiryInterval = 0x11,
    AssignedClientIdentifier = 0x12,
    ServerKeepAlive = 0x13,
    AuthenticationMethod = 0x15,
    AuthenticationData = 0x16,
    RequestProblemInformation = 0x17,
    WillDelayInterval = 0x18,
    RequestResponseInformation = 0x19,

    ResponseInformation = 0x1A,

    ServerReference = 0x1C,

    ReasonString = 0x1F,

    ReceiveMaximum = 0x21,
    TopicAliasMaximum = 0x22,
    TopicAlias = 0x23,
    MaximumQoS = 0x24,
    RetainAvailable = 0x25,
    UserProperty = 0x26,
    MaximumPacketSize = 0x27,
    WildcardSubscriptionAvailable = 0x28,
    SubscriptionIdentifierAvailable = 0x29,
    SharedSubscriptionAvailable = 0x2A,
}

struct PropertyIdVisitor;

impl serde::de::Visitor<'_> for PropertyIdVisitor {
    type Value = PropertyIdentifier;

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }

    fn visit_u32<E: serde::de::Error>(self, v: u32) -> Result<Self::Value, E> { panic!("STUB: not implemented") }
}

impl<'de> serde::de::Deserialize<'de> for PropertyIdentifier {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Property<'a> {
    
    PayloadFormatIndicator(u8),
    
    MessageExpiryInterval(u32),
    
    ContentType(&'a str),
    
    ResponseTopic(&'a str),
    
    CorrelationData(&'a [u8]),
    
    SubscriptionIdentifier(u32),
    
    SessionExpiryInterval(u32),
    
    AssignedClientIdentifier(&'a str),
    
    ServerKeepAlive(u16),
    
    AuthenticationMethod(&'a str),
    
    AuthenticationData(&'a [u8]),
    
    RequestProblemInformation(u8),
    
    WillDelayInterval(u32),
    
    RequestResponseInformation(u8),
    
    ResponseInformation(&'a str),
    
    ServerReference(&'a str),
    
    ReasonString(&'a str),
    
    ReceiveMaximum(u16),
    
    TopicAliasMaximum(u16),
    
    TopicAlias(u16),
    
    MaximumQoS(u8),
    
    RetainAvailable(u8),
    
    UserProperty(&'a str, &'a str),
    
    MaximumPacketSize(u32),
    
    WildcardSubscriptionAvailable(u8),
    
    SubscriptionIdentifierAvailable(u8),
    
    SharedSubscriptionAvailable(u8),
}

#[derive(Debug, Copy, Clone)]
pub(crate) enum PropertyContext {
    Publish,
    Subscribe,
    Unsubscribe,
    Disconnect,
    Will,
}

impl Property<'_> {
    fn has_valid_value(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn is_valid_for(&self, context: PropertyContext) -> bool { panic!("STUB: not implemented") }
}

#[derive(Debug, PartialEq)]
pub struct Properties<'a> {
    inner: PropertiesData<'a>,
}

#[derive(Debug, PartialEq)]
enum PropertiesData<'a> {
    Slice(&'a [Property<'a>]),
    Encoded(&'a [u8]),
    WithCorrelation {
        correlation: Property<'a>,
        properties: &'a [Property<'a>],
    },
}

impl Properties<'_> {
    
    pub const fn empty() -> Self {
        Self::from_slice(&[])
    }

    pub const fn from_slice<'a>(properties: &'a [Property<'a>]) -> Properties<'a> {
        Properties {
            inner: PropertiesData::Slice(properties),
        }
    }

    pub fn size(&self) -> usize { panic!("STUB: not implemented") }
}

impl<'a> Properties<'a> {
    pub(crate) const fn encoded(data: &'a [u8]) -> Self {
        Self {
            inner: PropertiesData::Encoded(data),
        }
    }

    pub fn iter(&'a self) -> impl Iterator<Item = Result<Property<'a>, PeerError>> + 'a {
        self.iter_inner()
    }

    pub fn response_topic(&'a self) -> Option<&'a str> { panic!("STUB: not implemented") }

    pub fn correlation_data(&'a self) -> Option<&'a [u8]> { panic!("STUB: not implemented") }

    pub(crate) fn with_properties(self, properties: &'a [Property<'a>]) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn with_correlation(self, data: &'a [u8]) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn valid_for(&'a self, context: PropertyContext) -> bool { panic!("STUB: not implemented") }

    fn iter_inner(&'a self) -> PropertiesIter<'a> { panic!("STUB: not implemented") }
}

struct PropertiesIter<'a> {
    inner: PropertiesIterInner<'a>,
}

enum PropertiesIterInner<'a> {
    Encoded {
        props: &'a [u8],
        index: usize,
    },
    Slice {
        props: &'a [Property<'a>],
        index: usize,
    },
    WithCorrelation {
        correlation: Property<'a>,
        yielded_correlation: bool,
        props: &'a [Property<'a>],
        index: usize,
    },
}

impl<'a> core::iter::Iterator for PropertiesIter<'a> {
    type Item = Result<Property<'a>, PeerError>;

    fn next(&mut self) -> Option<Self::Item> { panic!("STUB: not implemented") }
}

impl serde::Serialize for Properties<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { panic!("STUB: not implemented") }
}

struct PropertiesVisitor;

impl<'de> serde::de::Visitor<'de> for PropertiesVisitor {
    type Value = Properties<'de>;

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }

    fn visit_seq<S: serde::de::SeqAccess<'de>>(self, mut seq: S) -> Result<Self::Value, S::Error> { panic!("STUB: not implemented") }
}

impl<'a, 'de: 'a> serde::de::Deserialize<'de> for Properties<'a> {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { panic!("STUB: not implemented") }
}

struct UserPropertyVisitor<'a> {
    _data: core::marker::PhantomData<&'a ()>,
}

impl<'a, 'de: 'a> serde::de::Visitor<'de> for UserPropertyVisitor<'a> {
    type Value = (&'a str, &'a str);

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> { panic!("STUB: not implemented") }
}

struct PropertyVisitor<'a> {
    _data: core::marker::PhantomData<&'a ()>,
}

impl<'a, 'de: 'a> serde::de::Visitor<'de> for PropertyVisitor<'a> {
    type Value = Property<'a>;

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }

    fn visit_enum<A: serde::de::EnumAccess<'de>>(self, data: A) -> Result<Self::Value, A::Error> { panic!("STUB: not implemented") }
}

impl<'a, 'de: 'a> serde::de::Deserialize<'de> for Property<'a> {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { panic!("STUB: not implemented") }
}

impl serde::Serialize for Property<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { panic!("STUB: not implemented") }
}

impl<'a> From<&Property<'a>> for PropertyIdentifier {
    fn from(prop: &Property<'a>) -> PropertyIdentifier { panic!("STUB: not implemented") }
}

impl Property<'_> {
    pub(crate) fn size(&self) -> usize { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::{Properties, Property};
    use heapless::Vec;

    #[test]
    fn iterate_slice_properties() {
        let props = [Property::ReceiveMaximum(2), Property::MaximumQoS(1)];
        let properties = Properties::from_slice(&props);
        let values: Vec<_, 4> = properties.iter().collect();
        let expected: Vec<_, 4> =
            Vec::from_slice(&[Ok(props[0].clone()), Ok(props[1].clone())]).unwrap();
        assert_eq!(values, expected);
    }

    #[test]
    fn iterate_correlated_properties() {
        let props = [Property::ReceiveMaximum(2)];
        let correlation = Property::CorrelationData(b"abc");
        let properties = Properties::from_slice(&props).with_correlation(b"abc");
        let values: Vec<_, 4> = properties.iter().collect();
        let expected: Vec<_, 4> =
            Vec::from_slice(&[Ok(correlation), Ok(props[0].clone())]).unwrap();
        assert_eq!(values, expected);
    }
}
