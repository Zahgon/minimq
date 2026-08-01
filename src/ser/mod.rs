
use crate::{
    packets::PublishHeader,
    publication::ToPayload,
    trace,
    varint::{VarintBuffer, write_mqtt_u32_varint},
    wire::{ControlPacket, MessageType},
};
use serde::Serialize;

pub(crate) const MAX_FIXED_HEADER_SIZE: usize = 5;

#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub(crate) enum Error {
    
    InsufficientMemory,

    Custom,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub(crate) enum PubError<E> {
    Encode(Error),
    Payload(E),
}

impl serde::ser::StdError for Error {}

impl serde::ser::Error for Error {
    fn custom<T: core::fmt::Display>(_msg: T) -> Self { panic!("STUB: not implemented") }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }
}

pub(crate) struct MqttSerializer<'a> {
    buf: &'a mut [u8],
    index: usize,
}

impl<'a> MqttSerializer<'a> {
    
    fn new(buf: &'a mut [u8]) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn encode_with_offset<T: Serialize + ControlPacket>(
        buf: &'a mut [u8],
        packet: &T,
    ) -> Result<(usize, &'a [u8]), Error> { panic!("STUB: not implemented") }

    pub(crate) fn encode_publish_with_offset<P: ToPayload>(
        buf: &'a mut [u8],
        header: &PublishHeader<'_>,
        payload: P,
    ) -> Result<(usize, &'a [u8]), PubError<P::Error>> { panic!("STUB: not implemented") }

    pub(crate) fn encode_publish<P: ToPayload>(
        buf: &'a mut [u8],
        header: &PublishHeader<'_>,
        payload: P,
    ) -> Result<&'a [u8], PubError<P::Error>> { panic!("STUB: not implemented") }

    pub(crate) fn encode<T: Serialize + ControlPacket>(
        buf: &'a mut [u8],
        packet: &T,
    ) -> Result<&'a [u8], Error> { panic!("STUB: not implemented") }

    fn finalize(self, typ: MessageType, flags: u8) -> Result<(usize, &'a [u8]), Error> { panic!("STUB: not implemented") }

    fn push_bytes(&mut self, data: &[u8]) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn push(&mut self, byte: u8) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn remainder(&mut self) -> &mut [u8] { panic!("STUB: not implemented") }

    fn commit(&mut self, len: usize) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl serde::Serializer for &mut MqttSerializer<'_> {
    type Ok = ();
    type Error = Error;

    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_none(self) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Error> { panic!("STUB: not implemented") }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Error> { panic!("STUB: not implemented") }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Error> { panic!("STUB: not implemented") }

    fn serialize_char(self, _v: char) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_unit(self) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Error> { panic!("STUB: not implemented") }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Error> { panic!("STUB: not implemented") }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Error> { panic!("STUB: not implemented") }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Error> { panic!("STUB: not implemented") }

    fn collect_str<T: ?Sized>(self, _value: &T) -> Result<Self::Ok, Error> { panic!("STUB: not implemented") }

    fn serialize_f32(self, _v: f32) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }

    fn serialize_f64(self, _v: f64) -> Result<Self::Ok, Self::Error> { panic!("STUB: not implemented") }
}

impl serde::ser::SerializeStruct for &mut MqttSerializer<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        _key: &'static str,
        value: &T,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn end(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl serde::ser::SerializeSeq for &mut MqttSerializer<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn end(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl serde::ser::SerializeTuple for &mut MqttSerializer<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn end(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl serde::ser::SerializeTupleStruct for &mut MqttSerializer<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, _value: &T) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn end(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl serde::ser::SerializeTupleVariant for &mut MqttSerializer<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, _value: &T) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn end(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl serde::ser::SerializeMap for &mut MqttSerializer<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_key<T: ?Sized + Serialize>(&mut self, _key: &T) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn serialize_value<T: ?Sized + Serialize>(&mut self, _value: &T) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn end(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl serde::ser::SerializeStructVariant for &mut MqttSerializer<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        _key: &'static str,
        _value: &T,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn end(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::{Error, MAX_FIXED_HEADER_SIZE, MqttSerializer};
    use crate::{
        packets::{PingReq, PublishHeader},
        publication::Publication,
        ser::PubError,
        wire::Utf8String,
    };

    #[test]
    fn control_packet_encode_rejects_buffers_smaller_than_fixed_header() {
        for len in 0..MAX_FIXED_HEADER_SIZE {
            let mut buf = vec![0u8; len];
            let result = MqttSerializer::encode(&mut buf, &PingReq);
            assert!(matches!(result, Err(Error::InsufficientMemory)));
        }
    }

    #[test]
    fn publish_encode_rejects_buffers_smaller_than_fixed_header() {
        for len in 0..MAX_FIXED_HEADER_SIZE {
            let mut buf = vec![0u8; len];
            let publication = Publication::bytes("a", b"x");
            let header = PublishHeader {
                topic: Utf8String(publication.topic),
                packet_id: None,
                properties: publication.properties,
                retain: publication.retain,
                qos: publication.qos,
                dup: false,
            };
            let result = MqttSerializer::encode_publish(&mut buf, &header, publication.payload);
            assert!(matches!(
                result,
                Err(PubError::Encode(Error::InsufficientMemory))
            ));
        }
    }
}
