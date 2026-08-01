use crate::{
    Properties, Property, QoS, Retain,
    reason_codes::ReasonCode,
    types::{Auth, TopicFilter},
    will::Will,
    wire::{BinaryData, Utf8String},
};
use serde::{Deserialize, Serialize};

use serde::ser::SerializeStruct;

#[derive(Debug)]
pub(crate) struct Connect<'a> {
    pub(crate) keepalive: u16,
    pub(crate) properties: Properties<'a>,
    pub(crate) client_id: Utf8String<'a>,
    pub(crate) auth: Option<Auth<'a>>,
    pub(crate) will: Option<Will<'a>>,
    pub(crate) clean_start: bool,
}

impl serde::Serialize for Connect<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { panic!("STUB: not implemented") }
}

#[derive(Debug, Deserialize)]
pub(crate) struct ConnAck<'a> {
    pub(crate) session_present: bool,
    pub(crate) reason_code: ReasonCode,
    #[serde(borrow)]
    pub(crate) properties: Properties<'a>,
}

#[derive(Debug, Serialize)]
pub(crate) struct PublishHeader<'a> {
    pub(crate) topic: Utf8String<'a>,
    pub(crate) packet_id: Option<u16>,
    pub(crate) properties: Properties<'a>,
    #[serde(skip)]
    pub(crate) retain: Retain,
    #[serde(skip)]
    pub(crate) qos: QoS,
    #[serde(skip)]
    pub(crate) dup: bool,
}

pub(crate) struct Publish<'a, P> {
    pub(crate) topic: Utf8String<'a>,
    pub(crate) packet_id: Option<u16>,
    pub(crate) properties: Properties<'a>,
    pub(crate) payload: P,
    pub(crate) retain: Retain,
    pub(crate) qos: QoS,
    pub(crate) dup: bool,
}

impl<P> core::fmt::Debug for Publish<'_, P> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Debug, Serialize)]
pub(crate) struct Subscribe<'a> {
    pub(crate) packet_id: u16,
    #[serde(skip)]
    pub(crate) dup: bool,
    pub(crate) properties: Properties<'a>,
    pub(crate) topics: &'a [TopicFilter<'a>],
}

#[derive(Debug)]
pub(crate) struct Unsubscribe<'a> {
    pub(crate) packet_id: u16,
    pub(crate) dup: bool,
    pub(crate) properties: Properties<'a>,
    pub(crate) topics: &'a [&'a str],
}

impl serde::Serialize for Unsubscribe<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { panic!("STUB: not implemented") }
}

struct TopicFilters<'a>(&'a [&'a str]);

impl serde::Serialize for TopicFilters<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { panic!("STUB: not implemented") }
}

#[derive(Debug, Serialize)]
pub(crate) struct PingReq;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct PubAck<'a> {
    pub(crate) packet_id: u16,
    #[serde(borrow)]
    pub(crate) reason: Reason<'a>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SubAck<'a> {
    pub(crate) packet_id: u16,
    #[serde(borrow, rename = "properties")]
    pub(crate) _properties: Properties<'a>,
    #[serde(skip)]
    pub(crate) codes: &'a [u8],
}

#[derive(Debug, Deserialize)]
pub(crate) struct UnsubAck<'a> {
    pub(crate) packet_id: u16,
    #[serde(borrow, rename = "properties")]
    pub(crate) _properties: Properties<'a>,
    #[serde(skip)]
    pub(crate) codes: &'a [u8],
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PubRec<'a> {
    pub(crate) packet_id: u16,
    #[serde(borrow)]
    pub(crate) reason: Reason<'a>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct PubRel<'a> {
    pub(crate) packet_id: u16,
    #[serde(borrow)]
    pub(crate) reason: Reason<'a>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PubComp<'a> {
    pub(crate) packet_id: u16,
    #[serde(borrow)]
    pub(crate) reason: Reason<'a>,
}

#[derive(Debug, Serialize)]
pub struct Disconnect<'a> {
    reason_code: Option<ReasonCode>,
    properties: Option<Properties<'a>>,
}

impl Default for Disconnect<'_> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl Disconnect<'_> {
    
    pub const fn success() -> Self {
        Self {
            reason_code: None,
            properties: None,
        }
    }

    pub const fn with_reason(reason_code: ReasonCode) -> Self {
        Self {
            reason_code: Some(reason_code),
            properties: None,
        }
    }

    pub const fn with_will() -> Self {
        Self::with_reason(ReasonCode::DisconnectWithWill)
    }
}

impl<'a> Disconnect<'a> {
    
    pub const fn with_properties(mut self, properties: &'a [Property<'a>]) -> Self {
        if self.reason_code.is_none() {
            self.reason_code = Some(ReasonCode::Success);
        }
        self.properties = Some(Properties::from_slice(properties));
        self
    }

    pub fn reason_code(&self) -> ReasonCode { panic!("STUB: not implemented") }

    pub const fn properties(&self) -> Option<&Properties<'a>> {
        self.properties.as_ref()
    }
}

impl<'a, 'de: 'a> Deserialize<'de> for Disconnect<'a> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { panic!("STUB: not implemented") }
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Reason<'a> {
    #[serde(borrow)]
    reason: Option<ReasonData<'a>>,
}

impl From<ReasonCode> for Reason<'_> {
    fn from(code: ReasonCode) -> Self { panic!("STUB: not implemented") }
}

impl<'a> Reason<'a> {
    #[cfg_attr(not(feature = "fuzzing"), allow(dead_code))]
    pub(crate) fn with_properties(code: ReasonCode, properties: &'a [Property<'a>]) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn code(&self) -> ReasonCode { panic!("STUB: not implemented") }
}

#[derive(Debug, Deserialize, Serialize)]
struct ReasonData<'a> {
    pub code: ReasonCode,
    #[serde(borrow, rename = "properties")]
    pub _properties: Option<Properties<'a>>,
}

#[cfg(test)]
mod tests {
    use super::{
        Connect, Disconnect, PingReq, PubAck, PubComp, PubRel, PublishHeader, Reason, ReasonData,
        Subscribe, Unsubscribe,
    };
    use crate::properties::{Properties, Property};
    use crate::reason_codes::ReasonCode;
    use crate::ser::MqttSerializer;
    use crate::will::Will;
    use crate::{QoS, Retain};
    use crate::{types::TopicFilter, wire::Utf8String};

    #[test]
    pub fn serialize_publish() {
        let good_publish: [u8; 10] = [
            0x30, 
            0x08, 
            0x00, 0x03, 0x41, 0x42, 0x43, 
            0x00, 
            0xAB, 0xCD, 
        ];

        let header = PublishHeader {
            qos: QoS::AtMostOnce,
            packet_id: None,
            dup: false,
            properties: Properties::from_slice(&[]),
            retain: Retain::NotRetained,
            topic: Utf8String("ABC"),
        };
        let payload = &[0xAB, 0xCD][..];

        let mut buffer: [u8; 900] = [0; 900];
        let message = MqttSerializer::encode_publish(&mut buffer, &header, payload).unwrap();

        assert_eq!(message, good_publish);
    }

    #[test]
    pub fn serialize_publish_qos1() {
        let good_publish: [u8; 12] = [
            0x32, 
            0x0a, 
            0x00, 0x03, 0x41, 0x42, 0x43, 
            0xBE, 0xEF, 
            0x00, 
            0xAB, 0xCD, 
        ];

        let header = PublishHeader {
            qos: QoS::AtLeastOnce,
            topic: Utf8String("ABC"),
            packet_id: Some(0xBEEF),
            dup: false,
            properties: Properties::from_slice(&[]),
            retain: Retain::NotRetained,
        };
        let payload = &[0xAB, 0xCD][..];

        let mut buffer: [u8; 900] = [0; 900];
        let message = MqttSerializer::encode_publish(&mut buffer, &header, payload).unwrap();

        assert_eq!(message, good_publish);
    }

    #[test]
    pub fn serialize_publish_qos1_dup() {
        let good_publish: [u8; 12] = [
            0x3A, 
            0x0a, 
            0x00, 0x03, 0x41, 0x42, 0x43, 
            0xBE, 0xEF, 
            0x00, 
            0xAB, 0xCD, 
        ];

        let header = PublishHeader {
            qos: QoS::AtLeastOnce,
            topic: Utf8String("ABC"),
            packet_id: Some(0xBEEF),
            dup: true,
            properties: Properties::from_slice(&[]),
            retain: Retain::NotRetained,
        };
        let payload = &[0xAB, 0xCD][..];

        let mut buffer: [u8; 900] = [0; 900];
        let message = MqttSerializer::encode_publish(&mut buffer, &header, payload).unwrap();

        assert_eq!(message, good_publish);
    }

    #[test]
    fn serialize_subscribe() {
        let good_subscribe: [u8; 11] = [
            0x82, 
            0x09, 
            0x00, 0x10, 
            0x00, 
            0x00, 0x03, 0x41, 0x42, 0x43, 
            0x00, 
        ];

        let subscribe = Subscribe {
            packet_id: 16,
            dup: false,
            properties: Properties::from_slice(&[]),
            topics: &[TopicFilter::new("ABC")],
        };

        let mut buffer: [u8; 900] = [0; 900];
        let message = MqttSerializer::encode(&mut buffer, &subscribe).unwrap();

        assert_eq!(message, good_subscribe);
    }

    #[test]
    fn serialize_unsubscribe() {
        let good_unsubscribe: [u8; 10] = [
            0xA2, 
            0x08, 
            0x00, 0x10, 
            0x00, 
            0x00, 0x03, 0x41, 0x42, 0x43, 
        ];

        let unsubscribe = Unsubscribe {
            packet_id: 16,
            dup: false,
            properties: Properties::from_slice(&[]),
            topics: &["ABC"],
        };

        let mut buffer: [u8; 900] = [0; 900];
        let message = MqttSerializer::encode(&mut buffer, &unsubscribe).unwrap();

        assert_eq!(message, good_unsubscribe);
    }

    #[test]
    pub fn serialize_publish_with_properties() {
        let good_publish: [u8; 14] = [
            0x30, 
            0x0c, 
            0x00, 0x03, 0x41, 0x42, 0x43, 
            0x04, 
            0x08, 0x00, 0x01, 0x41, 
            0xAB, 0xCD, 
        ];

        let header = PublishHeader {
            qos: QoS::AtMostOnce,
            topic: Utf8String("ABC"),
            packet_id: None,
            dup: false,
            properties: Properties::from_slice(&[Property::ResponseTopic("A")]),
            retain: Retain::NotRetained,
        };
        let payload = &[0xAB, 0xCD][..];

        let mut buffer: [u8; 900] = [0; 900];
        let message = MqttSerializer::encode_publish(&mut buffer, &header, payload).unwrap();

        assert_eq!(message, good_publish);
    }

    #[test]
    pub fn serialize_publish_with_user_prop() {
        let good_publish: [u8; 17] = [
            0x30, 
            0x0f, 
            0x00, 0x03, 0x41, 0x42, 0x43, 
            0x07, 
            0x26, 0x00, 0x01, 0x41, 0x00, 0x01, 0x42, 
            0xAB, 0xCD, 
        ];

        let header = PublishHeader {
            qos: QoS::AtMostOnce,
            topic: Utf8String("ABC"),
            packet_id: None,
            dup: false,
            properties: Properties::from_slice(&[Property::UserProperty("A", "B")]),
            retain: Retain::NotRetained,
        };
        let payload = &[0xAB, 0xCD][..];

        let mut buffer: [u8; 900] = [0; 900];
        let message = MqttSerializer::encode_publish(&mut buffer, &header, payload).unwrap();

        assert_eq!(message, good_publish);
    }

    #[test]
    fn serialize_connect() {
        let good_serialized_connect: [u8; 18] = [
            0x10, 
            0x10, 
            0x00, 0x04, 0x4d, 0x51, 0x54, 0x54, 0x05, 
            0x02, 
            0x00, 0x0a, 
            0x00, 
            0x00, 0x03, 0x41, 0x42, 0x43, 
        ];

        let mut buffer: [u8; 900] = [0; 900];
        let connect: Connect<'_> = Connect {
            client_id: Utf8String("ABC"),
            auth: None,
            will: None,
            keepalive: 10,
            properties: Properties::from_slice(&[]),
            clean_start: true,
        };

        let message = MqttSerializer::encode(&mut buffer, &connect).unwrap();

        assert_eq!(message, good_serialized_connect)
    }

    #[test]
    fn serialize_connect_with_will() {
        #[rustfmt::skip]
        let good_serialized_connect: [u8; 28] = [
            0x10, 
            26, 
    
            0x00, 0x04, 0x4d, 0x51, 0x54, 0x54, 0x05,
    
            0b0000_0110,
    
            0x00, 0x0a,
    
            0x00,
            
            0x00, 0x03, 0x41, 0x42, 0x43,
            
            0x00,
            
            0x00, 0x03, 0x45, 0x46, 0x47,
            
            0x00, 0x02, 0xAB, 0xCD,
        ];

        let mut buffer: [u8; 900] = [0; 900];
        let will = Will::new("EFG", &[0xAB, 0xCD], &[])
            .unwrap()
            .qos(QoS::AtMostOnce);

        let connect = Connect {
            clean_start: true,
            keepalive: 10,
            properties: Properties::from_slice(&[]),
            client_id: Utf8String("ABC"),
            auth: None,
            will: Some(will),
        };

        let message = MqttSerializer::encode(&mut buffer, &connect).unwrap();

        assert_eq!(message, good_serialized_connect)
    }

    #[test]
    fn serialize_ping_req() {
        let good_ping_req: [u8; 2] = [
            0xc0, 
            0x00, 
        ];

        let mut buffer: [u8; 1024] = [0; 1024];
        let message = MqttSerializer::encode(&mut buffer, &PingReq {}).unwrap();
        assert_eq!(message, good_ping_req);
    }

    #[test]
    fn serialize_disconnect_success() {
        let mut buffer = [0u8; 16];
        let message = MqttSerializer::encode(&mut buffer, &Disconnect::success()).unwrap();
        assert_eq!(message, [0xe0, 0x00]);
    }

    #[test]
    fn serialize_disconnect_with_will() {
        let mut buffer = [0u8; 16];
        let message = MqttSerializer::encode(&mut buffer, &Disconnect::with_will()).unwrap();
        assert_eq!(message, [0xe0, 0x01, ReasonCode::DisconnectWithWill as u8]);
    }

    #[test]
    fn serialize_disconnect_with_explicit_empty_properties() {
        let mut buffer = [0u8; 16];
        let disconnect = Disconnect::with_reason(ReasonCode::Success).with_properties(&[]);
        let message = MqttSerializer::encode(&mut buffer, &disconnect).unwrap();
        assert_eq!(message, [0xe0, 0x02, ReasonCode::Success as u8, 0x00]);
    }

    #[test]
    fn serialize_pubrel() {
        let good_pubrel: [u8; 5] = [
            6 << 4 | 0b10, 
            0x03,          
            0x00,
            0x05, 
            0x10, 
        ];

        let pubrel = PubRel {
            packet_id: 5,
            reason: ReasonCode::NoMatchingSubscribers.into(),
        };

        let mut buffer: [u8; 1024] = [0; 1024];
        assert_eq!(
            MqttSerializer::encode(&mut buffer, &pubrel).unwrap(),
            good_pubrel
        );
    }

    #[test]
    fn serialize_puback() {
        let good_puback: [u8; 5] = [
            4 << 4, 
            0x03,   
            0x00,
            0x15, 
            0x00, 
        ];

        let pubrel = PubAck {
            packet_id: 0x15,
            reason: Reason {
                reason: Some(ReasonData {
                    code: ReasonCode::Success,
                    _properties: None,
                }),
            },
        };

        let mut buffer: [u8; 1024] = [0; 1024];
        assert_eq!(
            MqttSerializer::encode(&mut buffer, &pubrel).unwrap(),
            good_puback
        );
    }

    #[test]
    fn serialize_pubcomp() {
        let good_pubcomp: [u8; 5] = [
            7 << 4, 
            0x03,   
            0x00,
            0x15, 
            0x00, 
        ];

        let pubrel = PubComp {
            packet_id: 0x15,
            reason: Reason {
                reason: Some(ReasonData {
                    code: ReasonCode::Success,
                    _properties: None,
                }),
            },
        };

        let mut buffer: [u8; 1024] = [0; 1024];
        assert_eq!(
            MqttSerializer::encode(&mut buffer, &pubrel).unwrap(),
            good_pubcomp
        );
    }
}
