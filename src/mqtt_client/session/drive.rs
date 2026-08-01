use embassy_time::{Duration, Instant, with_deadline};
use embedded_io_async::Error as _;

use crate::de::PacketReader;
use crate::mqtt_client::outbound::{
    CONTROL_PACKET_LEN, ControlAction, OutboundStep, SendState, check_control_packet_size,
    serialize_control_packet, serialize_pubrel,
};
use crate::{Connection, Error, InboundPublish, debug, error, trace, warn};

use super::Io;
use super::state::ROUND_TRIP_TIMEOUT_MS;

#[derive(Copy, Clone)]
enum FlushedPacket {
    Control(ControlAction),
    Release(u16),
    Retained(u16),
}

struct WriteStep<'a> {
    packet: FlushedPacket,
    bytes: &'a [u8],
    written: usize,
    len: usize,
}

enum PreparedStep<'a> {
    Write(WriteStep<'a>),
    Flush(FlushedPacket),
    Done,
}

#[derive(Copy, Clone)]
enum Progress {
    Idle,
    Advanced,
    Inbound(usize),
}

pub(super) async fn fill_packet_reader<'buf, C: Io>(
    packet_reader: &mut PacketReader<'buf>,
    connection: &mut C,
) -> Result<(), Error<C::Error>> { panic!("STUB: not implemented") }

impl<'buf, IO: Io> Connection<'_, 'buf, IO> {
    async fn drive_packet(&mut self) -> Result<Progress, Error<IO::Error>> { panic!("STUB: not implemented") }

    pub async fn drive(&mut self) -> Result<Option<InboundPublish<'_>>, Error<IO::Error>> { panic!("STUB: not implemented") }

    pub async fn poll(&mut self) -> Result<Option<InboundPublish<'_>>, Error<IO::Error>> { panic!("STUB: not implemented") }

    async fn wait_for_progress(&mut self) -> Result<Progress, Error<IO::Error>> { panic!("STUB: not implemented") }

    pub async fn recv(&mut self) -> Result<InboundPublish<'_>, Error<IO::Error>> { panic!("STUB: not implemented") }

    pub(super) async fn service(&mut self, now: Instant) -> Result<bool, Error<IO::Error>> { panic!("STUB: not implemented") }

    fn should_queue_pingreq(&self, now: Instant) -> bool { panic!("STUB: not implemented") }

    fn maybe_queue_pingreq(&mut self, now: Instant) -> Result<(), Error<IO::Error>> { panic!("STUB: not implemented") }

    pub(super) async fn read_packet(&mut self) -> Result<(), Error<IO::Error>> { panic!("STUB: not implemented") }

    async fn service_outbound_once(&mut self, now: Instant) -> Result<bool, Error<IO::Error>> { panic!("STUB: not implemented") }

    fn complete_flush(&mut self, packet: FlushedPacket, now: Instant) { panic!("STUB: not implemented") }

    fn set_written(&mut self, packet: FlushedPacket, written: usize, len: usize) { panic!("STUB: not implemented") }

    async fn perform_outbound_step(
        &mut self,
        step: OutboundStep,
        now: Instant,
    ) -> Result<bool, Error<IO::Error>> { panic!("STUB: not implemented") }

    async fn flush_current(
        &mut self,
        packet: FlushedPacket,
        now: Instant,
    ) -> Result<(), Error<IO::Error>> { panic!("STUB: not implemented") }

    pub(super) async fn flush_outbound(&mut self) -> Result<(), Error<IO::Error>> { panic!("STUB: not implemented") }
}

async fn write_current<C: Io>(connection: &mut C, bytes: &[u8]) -> Result<usize, Error<C::Error>> { panic!("STUB: not implemented") }
