use crate::{
    ProtocolError, QoS, Retain,
    packets::{ConnAck, Disconnect, PubAck, PubComp, PubRec, PubRel, Publish, SubAck, UnsubAck},
    varint::Varint,
    wire::MessageType,
};

use crate::{de::MqttDeserializer, trace, warn};

use core::convert::TryFrom;
use serde::Deserialize;

#[derive(Debug)]
pub(crate) enum ReceivedPacket<'a> {
    ConnAck(ConnAck<'a>),
    Publish(Publish<'a, &'a [u8]>),
    PubAck(PubAck<'a>),
    SubAck(SubAck<'a>),
    UnsubAck(UnsubAck<'a>),
    PubRel(PubRel<'a>),
    PubRec(PubRec<'a>),
    PubComp(PubComp<'a>),
    Disconnect(Disconnect<'a>),
    PingResp,
}

impl<'a> ReceivedPacket<'a> {
    pub(crate) fn kind(&self) -> &'static str { panic!("STUB: not implemented") }

    pub(crate) fn from_buffer(buf: &'a [u8]) -> Result<Self, ProtocolError> { panic!("STUB: not implemented") }
}

struct ControlPacketVisitor;

fn next_required<'de, A, T>(seq: &mut A, field: &'static str) -> Result<T, A::Error>
where
    A: serde::de::SeqAccess<'de>,
    T: Deserialize<'de>,
{ panic!("STUB: not implemented") }

impl<'de> serde::de::Visitor<'de> for ControlPacketVisitor {
    type Value = ReceivedPacket<'de>;

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> { panic!("STUB: not implemented") }
}

impl<'de> Deserialize<'de> for ReceivedPacket<'de> {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod test {
    use super::ReceivedPacket;
    use crate::reason_codes::ReasonCode;
    use crate::tests::init_host_logging;
    use crate::{DeError, ProtocolError};

    #[test]
    fn deserialize_good_connack() {
        init_host_logging();
        let serialized_connack: [u8; 5] = [
            0x20, 0x03, 
            0x00, 
            0x00, 
            0x00, 
                  
        ];

        let packet = ReceivedPacket::from_buffer(&serialized_connack).unwrap();
        match packet {
            ReceivedPacket::ConnAck(conn_ack) => {
                assert_eq!(conn_ack.reason_code, ReasonCode::Success);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_good_publish() {
        let serialized_publish: [u8; 7] = [
            0x30, 
            0x05, 
            0x00, 0x01, 
            0x41, 
            0x00, 
            0x05, 
        ];

        let packet = ReceivedPacket::from_buffer(&serialized_publish).unwrap();
        match packet {
            ReceivedPacket::Publish(pub_info) => {
                assert_eq!(pub_info.topic.0, "A");
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_rejects_overflowing_property_varint() {
        let serialized_disconnect: [u8; 9] = [0xE0, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xA3, 0xA3];
        assert!(matches!(
            ReceivedPacket::from_buffer(&serialized_disconnect),
            Err(ProtocolError::Deserialization(DeError::BadVarint))
        ));
    }

    #[test]
    fn deserialize_good_puback() {
        let serialized_puback: [u8; 6] = [
            0x40, 
            0x04, 
            0x00, 0x05, 
            0x10, 
            0x00, 
        ];

        let packet = ReceivedPacket::from_buffer(&serialized_puback).unwrap();
        match packet {
            ReceivedPacket::PubAck(pub_ack) => {
                assert_eq!(pub_ack.reason.code(), ReasonCode::NoMatchingSubscribers);
                assert_eq!(pub_ack.packet_id, 5);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_good_puback_without_reason() {
        let serialized_puback: [u8; 4] = [
            0x40, 
            0x02, 
            0x00, 0x06, 
        ];

        let packet = ReceivedPacket::from_buffer(&serialized_puback).unwrap();
        match packet {
            ReceivedPacket::PubAck(pub_ack) => {
                assert_eq!(pub_ack.packet_id, 6);
                assert_eq!(pub_ack.reason.code(), ReasonCode::Success);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_good_puback_without_properties() {
        let serialized_puback: [u8; 5] = [
            0x40, 
            0x03, 
            0x00, 0x06, 
            0x10, 
        ];

        let packet = ReceivedPacket::from_buffer(&serialized_puback).unwrap();
        match packet {
            ReceivedPacket::PubAck(pub_ack) => {
                assert_eq!(pub_ack.packet_id, 6);
                assert_eq!(pub_ack.reason.code(), ReasonCode::NoMatchingSubscribers);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_good_suback() {
        let serialized_suback: [u8; 6] = [
            0x90, 
            0x04, 
            0x00, 0x05, 
            0x00, 
            0x02, 
        ];

        let packet = ReceivedPacket::from_buffer(&serialized_suback).unwrap();
        match packet {
            ReceivedPacket::SubAck(sub_ack) => {
                assert_eq!(sub_ack.codes.len(), 1);
                assert_eq!(ReasonCode::from(sub_ack.codes[0]), ReasonCode::GrantedQos2);
                assert_eq!(sub_ack.packet_id, 5);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_good_unsuback() {
        let serialized_unsuback: [u8; 6] = [
            0xB0, 
            0x04, 
            0x00, 0x05, 
            0x00, 
            0x11, 
        ];

        let packet = ReceivedPacket::from_buffer(&serialized_unsuback).unwrap();
        match packet {
            ReceivedPacket::UnsubAck(unsub_ack) => {
                assert_eq!(unsub_ack.codes.len(), 1);
                assert_eq!(
                    ReasonCode::from(unsub_ack.codes[0]),
                    ReasonCode::NoSubscriptionExisted
                );
                assert_eq!(unsub_ack.packet_id, 5);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_good_ping_resp() {
        let serialized_ping_req: [u8; 2] = [
            0xd0, 
            0x00, 
        ];

        let packet = ReceivedPacket::from_buffer(&serialized_ping_req).unwrap();
        match packet {
            ReceivedPacket::PingResp => {}
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn reject_ping_resp_with_invalid_flags() {
        let serialized_ping_resp: [u8; 2] = [
            0xd1, 
            0x00,
        ];

        assert!(matches!(
            ReceivedPacket::from_buffer(&serialized_ping_resp),
            Err(ProtocolError::Deserialization(DeError::Custom))
        ));
    }

    #[test]
    fn reject_pubrel_with_invalid_flags() {
        let serialized_pubrel: [u8; 4] = [
            0x60, 
            0x02, 0x00, 0x05,
        ];

        assert!(matches!(
            ReceivedPacket::from_buffer(&serialized_pubrel),
            Err(ProtocolError::Deserialization(DeError::Custom))
        ));
    }

    #[test]
    fn deserialize_good_pubcomp() {
        let serialized_pubcomp: [u8; 6] = [
            7 << 4, 
            0x04,   
            0x00,
            0x05, 
            0x92, 
            0x00, 
        ];
        let packet = ReceivedPacket::from_buffer(&serialized_pubcomp).unwrap();
        match packet {
            ReceivedPacket::PubComp(comp) => {
                assert_eq!(comp.packet_id, 5);
                assert_eq!(comp.reason.code(), ReasonCode::PacketIdNotFound);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_short_pubcomp() {
        let serialized_pubcomp: [u8; 4] = [
            7 << 4, 
            0x02,   
            0x00,
            0x05, 
        ];
        let packet = ReceivedPacket::from_buffer(&serialized_pubcomp).unwrap();
        match packet {
            ReceivedPacket::PubComp(comp) => {
                assert_eq!(comp.packet_id, 5);
                assert_eq!(comp.reason.code(), ReasonCode::Success);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_good_pubrec() {
        let serialized_pubrec: [u8; 6] = [
            5 << 4, 
            0x04,   
            0x00,
            0x05, 
            0x10, 
            0x00, 
        ];
        let packet = ReceivedPacket::from_buffer(&serialized_pubrec).unwrap();
        match packet {
            ReceivedPacket::PubRec(rec) => {
                assert_eq!(rec.packet_id, 5);
                assert_eq!(rec.reason.code(), ReasonCode::NoMatchingSubscribers);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_short_pubrec() {
        let serialized_pubrec: [u8; 4] = [
            5 << 4, 
            0x02,   
            0x00,
            0x05, 
        ];
        let packet = ReceivedPacket::from_buffer(&serialized_pubrec).unwrap();
        match packet {
            ReceivedPacket::PubRec(rec) => {
                assert_eq!(rec.packet_id, 5);
                assert_eq!(rec.reason.code(), ReasonCode::Success);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_good_pubrel() {
        let serialized_pubrel: [u8; 6] = [
            6 << 4 | 0b10, 
            0x04,          
            0x00,
            0x05, 
            0x10, 
            0x00, 
        ];
        let packet = ReceivedPacket::from_buffer(&serialized_pubrel).unwrap();
        match packet {
            ReceivedPacket::PubRel(rec) => {
                assert_eq!(rec.packet_id, 5);
                assert_eq!(rec.reason.code(), ReasonCode::NoMatchingSubscribers);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_short_pubrel() {
        let serialized_pubrel: [u8; 4] = [
            6 << 4 | 0b10, 
            0x02,          
            0x00,
            0x05, 
        ];
        let packet = ReceivedPacket::from_buffer(&serialized_pubrel).unwrap();
        match packet {
            ReceivedPacket::PubRel(rec) => {
                assert_eq!(rec.packet_id, 5);
                assert_eq!(rec.reason.code(), ReasonCode::Success);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_disconnect_with_reason_only() {
        let serialized_disconnect: [u8; 3] = [
            14 << 4, 
            0x01,    
            0x82,    
        ];
        let packet = ReceivedPacket::from_buffer(&serialized_disconnect).unwrap();
        match packet {
            ReceivedPacket::Disconnect(disconnect) => {
                assert_eq!(disconnect.reason_code(), ReasonCode::ProtocolError);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_disconnect_with_explicit_empty_properties() {
        let serialized_disconnect: [u8; 4] = [
            14 << 4, 
            0x02,    
            0x00,    
            0x00,    
        ];
        let packet = ReceivedPacket::from_buffer(&serialized_disconnect).unwrap();
        match packet {
            ReceivedPacket::Disconnect(disconnect) => {
                assert_eq!(disconnect.reason_code(), ReasonCode::Success);
                assert_eq!(disconnect.properties().unwrap().size(), 0);
            }
            _ => panic!("Invalid message"),
        }
    }

    #[test]
    fn deserialize_disconnect_without_reason() {
        let serialized_disconnect: [u8; 2] = [
            14 << 4, 
            0x00,    
        ];
        let packet = ReceivedPacket::from_buffer(&serialized_disconnect).unwrap();
        match packet {
            ReceivedPacket::Disconnect(disconnect) => {
                assert_eq!(disconnect.reason_code(), ReasonCode::Success);
            }
            _ => panic!("Invalid message"),
        }
    }
}
