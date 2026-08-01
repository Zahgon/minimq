use crate::packets::{PingReq, PubAck, PubComp, PubRec, PubRel, PublishHeader};
use crate::publication::ToPayload;
use crate::ser::{MAX_FIXED_HEADER_SIZE, MqttSerializer};
use crate::wire::ControlPacket;
use crate::{Error, ProtocolError, PubError, ReasonCode, ResourceError, error, trace};
use heapless::Vec;

use super::Io;

pub(super) const CONTROL_PACKET_LEN: usize = 9;
pub(super) const MAX_RETAINED: usize = 8;
pub(super) const MAX_PENDING_CONTROL: usize = 8;
pub(super) const MAX_PENDING_RELEASE: usize = 8;

#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub(super) enum ControlAction {
    PubAck { packet_id: u16, reason: ReasonCode },
    PubRec { packet_id: u16, reason: ReasonCode },
    PubComp { packet_id: u16, reason: ReasonCode },
    PingReq,
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct PendingControl {
    action: ControlAction,
    state: SendState,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) struct PendingRelease {
    pub(super) packet_id: u16,
    pub(super) reason: ReasonCode,
    state: SendState,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct RetainedPacket {
    packet_id: u16,
    offset: usize,
    len: usize,
    state: SendState,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum SendState {
    Write { written: usize },
    Flush,
    Sent,
}

impl SendState {
    fn is_fresh(self) -> bool { panic!("STUB: not implemented") }

    fn is_in_progress(self) -> bool { panic!("STUB: not implemented") }

    fn set_written(&mut self, written: usize, len: usize) { panic!("STUB: not implemented") }

    fn matches_priority(self, in_progress: bool) -> bool { panic!("STUB: not implemented") }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) struct RetainedStep {
    pub(super) packet_id: u16,
    pub(super) offset: usize,
    pub(super) len: usize,
    pub(super) state: SendState,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) struct ReleaseStep {
    pub(super) packet_id: u16,
    pub(super) reason: ReasonCode,
    pub(super) state: SendState,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) struct ControlStep {
    pub(super) action: ControlAction,
    pub(super) state: SendState,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) enum OutboundStep {
    Control(ControlStep),
    Release(ReleaseStep),
    Retained(RetainedStep),
}

#[derive(Debug)]
pub(super) struct Outbound<'a> {
    buf: &'a mut [u8],
    used: usize,
    pending_control: Vec<PendingControl, MAX_PENDING_CONTROL>,
    retained: Vec<RetainedPacket, MAX_RETAINED>,
    pending_release: Vec<PendingRelease, MAX_PENDING_RELEASE>,
}

impl<'a> Outbound<'a> {
    pub(super) fn new(buf: &'a mut [u8]) -> Self { panic!("STUB: not implemented") }

    pub(super) fn clear(&mut self) { panic!("STUB: not implemented") }

    fn has_pending_state(&self) -> bool { panic!("STUB: not implemented") }

    pub(super) fn is_quiescent(&self) -> bool { panic!("STUB: not implemented") }

    pub(super) fn retained_full(&self) -> bool { panic!("STUB: not implemented") }

    pub(super) fn used(&self) -> usize { panic!("STUB: not implemented") }

    pub(super) fn capacity(&self) -> usize { panic!("STUB: not implemented") }

    pub(super) fn retained_len(&self) -> usize { panic!("STUB: not implemented") }

    pub(super) fn pending_control_len(&self) -> usize { panic!("STUB: not implemented") }

    pub(super) fn pending_release_len(&self) -> usize { panic!("STUB: not implemented") }

    pub(super) fn max_inflight(&self) -> u16 { panic!("STUB: not implemented") }

    fn used_after_compact(&self) -> usize { panic!("STUB: not implemented") }

    pub(super) fn scratch_len(&self) -> usize { panic!("STUB: not implemented") }

    pub(super) fn can_retain(&self) -> bool { panic!("STUB: not implemented") }

    pub(super) fn scratch_space(&mut self) -> &mut [u8] { panic!("STUB: not implemented") }

    pub(super) fn queue_control(&mut self, action: ControlAction) -> Result<(), ProtocolError> { panic!("STUB: not implemented") }

    pub(super) fn has_pending_pingreq(&self) -> bool { panic!("STUB: not implemented") }

    pub(super) fn ack_packet(&mut self, packet_id: u16) -> bool { panic!("STUB: not implemented") }

    pub(super) fn has_retained(&self, packet_id: u16) -> bool { panic!("STUB: not implemented") }

    pub(super) fn queue_release(
        &mut self,
        packet_id: u16,
        reason: ReasonCode,
    ) -> Result<(), ProtocolError> { panic!("STUB: not implemented") }

    pub(super) fn ack_release(&mut self, packet_id: u16) -> bool { panic!("STUB: not implemented") }

    pub(super) fn has_pending_release(&self, packet_id: u16) -> bool { panic!("STUB: not implemented") }

    pub(super) fn mark_retained_dup(&mut self) { panic!("STUB: not implemented") }

    pub(super) fn encode_publish<P: ToPayload, E>(
        &mut self,
        header: &PublishHeader<'_>,
        payload: P,
    ) -> Result<(usize, usize), PubError<P::Error, E>> { panic!("STUB: not implemented") }

    pub(super) fn encode_packet<T>(&mut self, packet: &T) -> Result<(usize, usize), ProtocolError>
    where
        T: serde::Serialize + ControlPacket,
    { panic!("STUB: not implemented") }

    pub(super) fn retained_packet(&self, offset: usize, len: usize) -> &[u8] { panic!("STUB: not implemented") }

    pub(super) fn retain_packet(
        &mut self,
        packet_id: u16,
        offset: usize,
        len: usize,
    ) -> Result<(), ProtocolError> { panic!("STUB: not implemented") }

    pub(super) fn next_step(&self) -> Option<OutboundStep> { panic!("STUB: not implemented") }

    pub(super) fn set_control_written(
        &mut self,
        action: ControlAction,
        written: usize,
        len: usize,
    ) -> bool { panic!("STUB: not implemented") }

    pub(super) fn flush_control(&mut self, action: ControlAction) -> bool { panic!("STUB: not implemented") }

    pub(super) fn set_retained_written(
        &mut self,
        packet_id: u16,
        written: usize,
        len: usize,
    ) -> bool { panic!("STUB: not implemented") }

    pub(super) fn flush_retained(&mut self, packet_id: u16) -> bool { panic!("STUB: not implemented") }

    pub(super) fn set_release_written(
        &mut self,
        packet_id: u16,
        written: usize,
        len: usize,
    ) -> bool { panic!("STUB: not implemented") }

    pub(super) fn flush_release(&mut self, packet_id: u16) -> bool { panic!("STUB: not implemented") }

    pub(super) fn arm_replay(&mut self) { panic!("STUB: not implemented") }

    fn compact(&mut self) { panic!("STUB: not implemented") }
}

pub(super) fn serialize_control_packet<E>(
    buffer: &mut [u8],
    packet: ControlAction,
    maximum_packet_size: Option<u32>,
) -> Result<&[u8], Error<E>> { panic!("STUB: not implemented") }

fn encode_control_packet(buffer: &mut [u8], packet: ControlAction) -> Result<&[u8], ProtocolError> { panic!("STUB: not implemented") }

fn require_packet_size(maximum_packet_size: Option<u32>, len: usize) -> Result<(), ProtocolError> { panic!("STUB: not implemented") }

pub(super) fn check_control_packet_size(
    maximum_packet_size: Option<u32>,
    action: ControlAction,
) -> Result<(), ProtocolError> { panic!("STUB: not implemented") }

pub(super) fn check_pubrel_size(
    maximum_packet_size: Option<u32>,
    packet_id: u16,
    reason: ReasonCode,
) -> Result<(), ProtocolError> { panic!("STUB: not implemented") }

pub(super) fn serialize_pubrel<E>(
    buffer: &mut [u8],
    packet_id: u16,
    reason: ReasonCode,
    maximum_packet_size: Option<u32>,
) -> Result<&[u8], Error<E>> { panic!("STUB: not implemented") }

fn encode_pubrel(
    buffer: &mut [u8],
    packet_id: u16,
    reason: ReasonCode,
) -> Result<&[u8], ProtocolError> { panic!("STUB: not implemented") }

pub(super) async fn write_packet<C: Io, T>(
    buffer: &mut [u8],
    connection: &mut C,
    packet: &T,
) -> Result<(), Error<C::Error>>
where
    T: serde::Serialize + ControlPacket + core::fmt::Debug,
{ panic!("STUB: not implemented") }

pub(super) async fn write_all<C: Io>(
    connection: &mut C,
    mut bytes: &[u8],
) -> Result<(), Error<C::Error>> { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use super::{ControlAction, MAX_FIXED_HEADER_SIZE, Outbound, OutboundStep, SendState};
    use crate::{
        Error, Properties, PubError, ReasonCode, ResourceError,
        packets::{PublishHeader, Subscribe},
        publication::Publication,
        types::TopicFilter,
        wire::Utf8String,
    };

    #[test]
    fn encode_packet_returns_absolute_offset_after_retained_prefix() {
        let mut storage = [0u8; 64];
        let mut outbound = Outbound::new(&mut storage);

        outbound.retain_packet(7, 0, 10).unwrap();

        let (offset, len) = outbound
            .encode_packet(&Subscribe {
                packet_id: 16,
                dup: false,
                properties: Properties::from_slice(&[]),
                topics: &[TopicFilter::new("ABC")],
            })
            .unwrap();

        assert_eq!(&outbound.retained_packet(offset, len)[..2], &[0x82, 0x09]);
    }

    #[test]
    fn can_retain_requires_fixed_header_scratch() {
        let mut storage = [0u8; MAX_FIXED_HEADER_SIZE + 4];
        let mut outbound = Outbound::new(&mut storage);

        outbound.retain_packet(7, 0, 5).unwrap();

        assert!(!outbound.can_retain());
    }

    #[test]
    fn encode_publish_returns_insufficient_memory_when_only_header_gap_remains() {
        let mut storage = [0u8; MAX_FIXED_HEADER_SIZE + 4];
        let mut outbound = Outbound::new(&mut storage);

        outbound.retain_packet(7, 0, 5).unwrap();

        let publication = Publication::bytes("a", b"x");
        let header = PublishHeader {
            topic: Utf8String(publication.topic),
            packet_id: None,
            properties: publication.properties,
            retain: publication.retain,
            qos: publication.qos,
            dup: false,
        };
        let result = outbound.encode_publish::<_, ()>(&header, publication.payload);

        assert!(matches!(
            result,
            Err(PubError::Session(Error::Resource(
                ResourceError::BufferTooSmall
            )))
        ));
    }

    #[test]
    fn arm_replay_restarts_pending_control_from_byte_zero() {
        let mut storage = [0u8; 32];
        let mut outbound = Outbound::new(&mut storage);
        let action = ControlAction::PubAck {
            packet_id: 7,
            reason: ReasonCode::Success,
        };
        outbound.queue_control(action).unwrap();
        outbound.set_control_written(action, 5, 5);

        outbound.arm_replay();

        assert!(matches!(
            outbound.next_step(),
            Some(OutboundStep::Control(step))
                if step.action == action && step.state == SendState::Write { written: 0 }
        ));
    }
}
