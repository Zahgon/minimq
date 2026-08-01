use super::ReceivedPacket;
use crate::ProtocolError as Error;
use crate::{trace, warn};

#[derive(Debug)]
pub(crate) struct PacketReader<'a> {
    pub buffer: &'a mut [u8],
    read_bytes: usize,
    packet_length: Option<usize>,
}

impl<'a> PacketReader<'a> {
    pub(crate) fn new(buffer: &'a mut [u8]) -> PacketReader<'a> { panic!("STUB: not implemented") }

    pub(crate) fn capacity(&self) -> usize { panic!("STUB: not implemented") }

    pub(crate) fn receive_buffer(&mut self) -> Result<&mut [u8], Error> { panic!("STUB: not implemented") }

    pub(crate) fn commit(&mut self, count: usize) { panic!("STUB: not implemented") }

    fn probe_fixed_header(&mut self) -> Result<(), Error> { panic!("STUB: not implemented") }

    pub(crate) fn packet_available(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn reset(&mut self) { panic!("STUB: not implemented") }

    pub(crate) fn received_packet(&mut self) -> Result<ReceivedPacket<'_>, Error> { panic!("STUB: not implemented") }

    pub(crate) fn take_packet(&mut self) -> Result<(usize, ReceivedPacket<'_>), Error> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod test {
    use super::PacketReader;
    #[test]
    fn dont_panic_on_bad_data() {
        let mut buffer: [u8; 4] = [0x20, 0x99, 0x00, 0x00];
        let mut packet_reader = PacketReader::new(&mut buffer);
        packet_reader.commit(4);
        packet_reader
            .receive_buffer()
            .expect_err("parsed packet with invalid length");
    }
}
