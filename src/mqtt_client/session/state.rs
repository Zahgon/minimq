use core::num::NonZeroU16;

use embassy_time::{Duration, Instant};
use heapless::Vec;

use crate::mqtt_client::outbound::Outbound;
use crate::{Error, QoS, ResourceError};

pub(super) const ROUND_TRIP_TIMEOUT_MS: u64 = 5_000;
const MAX_INBOUND_QOS2: usize = 8;

#[derive(Debug)]
pub(super) struct RuntimeState {
    pub(super) session_resumed: bool,
    pub(super) keepalive_interval: Duration,
    pub(super) send_quota: u16,
    pub(super) max_send_quota: u16,
    pub(super) maximum_packet_size: Option<u32>,
    pub(super) max_qos: Option<QoS>,
    pub(super) next_ping: Option<Instant>,
    pub(super) ping_timeout: Option<Instant>,
}

impl RuntimeState {
    pub(super) fn new(keepalive_interval: Duration) -> Self { panic!("STUB: not implemented") }

    pub(super) fn reset_transport(&mut self) { panic!("STUB: not implemented") }

    pub(super) fn note_outbound_activity(&mut self, now: Instant) { panic!("STUB: not implemented") }

    pub(super) fn require_packet_size<E>(&self, len: usize) -> Result<(), Error<E>> { panic!("STUB: not implemented") }

    pub(super) fn keepalive_send_interval(&self) -> Option<Duration> { panic!("STUB: not implemented") }

    pub(super) fn next_deadline(&self) -> Option<Instant> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub(super) struct SessionData<'a> {
    packet_id: NonZeroU16,
    generation: u32,
    pub(super) outbound: Outbound<'a>,
    pub(super) pending_server_packet_ids: Vec<u16, MAX_INBOUND_QOS2>,
    pub(super) session_present: bool,
}

impl<'a> SessionData<'a> {
    pub(super) fn new(outbound: &'a mut [u8]) -> Self { panic!("STUB: not implemented") }

    pub(super) fn mark_session_present(&mut self) { panic!("STUB: not implemented") }

    pub(super) fn reset(&mut self) { panic!("STUB: not implemented") }

    pub(super) fn generation(&self) -> u32 { panic!("STUB: not implemented") }

    pub(super) fn next_packet_id(&mut self) -> u16 { panic!("STUB: not implemented") }
}
