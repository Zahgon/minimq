
use core::convert::TryInto;
use serde::de::{DeserializeSeed, IntoDeserializer, Visitor};

use crate::{trace, varint::read_mqtt_u32_varint};

#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub(crate) enum Error {
    
    Custom,

    BadString,

    BadBool,

    BadVarint,

    InsufficientData,
}

impl serde::ser::StdError for Error {}

impl serde::de::Error for Error {
    fn custom<T: core::fmt::Display>(_msg: T) -> Self { panic!("STUB: not implemented") }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }
}

pub(crate) struct MqttDeserializer<'a> {
    buf: &'a [u8],
    index: usize,
    next_bytes_len: Option<usize>,
}

impl<'a> MqttDeserializer<'a> {
    
    pub(crate) fn new(buf: &'a [u8]) -> Self { panic!("STUB: not implemented") }

    fn set_next_bytes_len(&mut self, len: usize) { panic!("STUB: not implemented") }

    fn try_take_n(&mut self, n: usize) -> Result<&'a [u8], Error> { panic!("STUB: not implemented") }

    fn pop(&mut self) -> Result<u8, Error> { panic!("STUB: not implemented") }

    fn read_u16(&mut self) -> Result<u16, Error> { panic!("STUB: not implemented") }

    fn len(&self) -> usize { panic!("STUB: not implemented") }

    fn read_varint(&mut self) -> Result<u32, Error> { panic!("STUB: not implemented") }

    pub(crate) fn deserialized_bytes(&self) -> usize { panic!("STUB: not implemented") }

    pub(crate) fn remainder(&self) -> &'a [u8] { panic!("STUB: not implemented") }
}

impl<'de> serde::de::Deserializer<'de> for &'_ mut MqttDeserializer<'de> {
    type Error = Error;

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_i8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_i16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_u8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_u16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_u32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _visitor: V,
    ) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _visitor: V,
    ) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_map<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_identifier<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_unit<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_ignored_any<V: Visitor<'de>>(
        self,
        _visitor: V,
    ) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_f32<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_f64<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_char<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_i64<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_u64<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }

    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }
}

struct ElementAccess<'a, 'de: 'a> {
    deserializer: &'a mut MqttDeserializer<'de>,
    count: usize,
}

impl<'a, 'de: 'a> serde::de::SeqAccess<'de> for ElementAccess<'a, 'de> {
    type Error = Error;

    fn next_element_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<Option<V::Value>, Error> { panic!("STUB: not implemented") }

    fn size_hint(&self) -> Option<usize> { panic!("STUB: not implemented") }
}

struct SeqAccess<'a, 'de: 'a> {
    deserializer: &'a mut MqttDeserializer<'de>,
    length: usize,
}

impl<'a, 'de: 'a> serde::de::SeqAccess<'de> for SeqAccess<'a, 'de> {
    type Error = Error;

    fn next_element_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<Option<V::Value>, Error> { panic!("STUB: not implemented") }

    fn size_hint(&self) -> Option<usize> { panic!("STUB: not implemented") }
}

impl<'de> serde::de::VariantAccess<'de> for &'_ mut MqttDeserializer<'de> {
    type Error = Error;

    fn unit_variant(self) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn newtype_variant_seed<V: DeserializeSeed<'de>>(self, seed: V) -> Result<V::Value, Error> { panic!("STUB: not implemented") }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> { panic!("STUB: not implemented") }

    fn tuple_variant<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> { panic!("STUB: not implemented") }
}

impl<'de> serde::de::EnumAccess<'de> for &'_ mut MqttDeserializer<'de> {
    type Error = Error;
    type Variant = Self;

    fn variant_seed<V: DeserializeSeed<'de>>(self, seed: V) -> Result<(V::Value, Self), Error> { panic!("STUB: not implemented") }
}
