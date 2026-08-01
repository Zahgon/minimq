use serde::ser::SerializeSeq;

pub(crate) const MQTT_VARINT_MAX: u32 = 0x0FFF_FFFF;

#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub(crate) struct Varint(pub(crate) u32);

impl Varint {
    
    pub(crate) fn encoded_len(&self) -> usize { panic!("STUB: not implemented") }
}

impl From<u32> for Varint {
    fn from(val: u32) -> Varint { panic!("STUB: not implemented") }
}

pub(crate) struct VarintBuffer {
    data: [u8; 4],
    len: u8,
}

impl VarintBuffer {
    #[inline]
    pub(crate) const fn new() -> Self {
        Self {
            data: [0; 4],
            len: 0,
        }
    }

    #[inline]
    pub(crate) fn as_slice(&self) -> &[u8] { panic!("STUB: not implemented") }

    #[inline]
    fn push(&mut self, byte: u8) -> Result<(), ()> { panic!("STUB: not implemented") }
}

struct VarintVisitor;

#[inline]
pub(crate) fn write_mqtt_u32_varint(mut value: u32, out: &mut VarintBuffer) -> Result<(), ()> { panic!("STUB: not implemented") }

#[inline]
pub(crate) fn read_mqtt_u32_varint<E>(
    mut read: impl FnMut() -> Result<u8, E>,
    mut invalid: impl FnMut() -> E,
) -> Result<u32, E> { panic!("STUB: not implemented") }

impl<'de> serde::de::Visitor<'de> for VarintVisitor {
    type Value = Varint;

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> { panic!("STUB: not implemented") }
}

impl<'de> serde::de::Deserialize<'de> for Varint {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Varint, D::Error> { panic!("STUB: not implemented") }
}

impl serde::Serialize for Varint {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::{MQTT_VARINT_MAX, VarintBuffer, read_mqtt_u32_varint, write_mqtt_u32_varint};

    #[test]
    fn mqtt_varint_rejects_fourth_byte_overflow() {
        let mut bytes = [0xFF, 0xFF, 0xFF, 0xFF].into_iter();
        let result = read_mqtt_u32_varint(|| bytes.next().ok_or("missing"), || "invalid");
        assert_eq!(result, Err("invalid"));
    }

    #[test]
    fn mqtt_varint_encodes_four_bytes_max() {
        let mut buffer = VarintBuffer::new();
        write_mqtt_u32_varint(MQTT_VARINT_MAX, &mut buffer).unwrap();
        assert_eq!(buffer.as_slice(), &[0xFF, 0xFF, 0xFF, 0x7F]);
    }

    #[test]
    fn mqtt_varint_rejects_overlong_zero() {
        let mut bytes = [0x80, 0x00].into_iter();
        let result = read_mqtt_u32_varint(|| bytes.next().ok_or("missing"), || "invalid");
        assert_eq!(result, Err("invalid"));
    }

    #[test]
    fn mqtt_varint_rejects_oversize_encode() {
        let mut buffer = VarintBuffer::new();
        assert_eq!(
            write_mqtt_u32_varint(MQTT_VARINT_MAX + 1, &mut buffer),
            Err(())
        );
    }
}
