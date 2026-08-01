use core::convert::Infallible;

use crate::de::ReceivedPacket;
use crate::mqtt_client::outbound::{ControlAction, check_control_packet_size, check_pubrel_size};
use crate::{
    Connection, Error, InboundPublish, Io, PeerError, ProtocolError, QoS, ReasonCode,
    ResourceError, debug, info, trace, warn,
};

use super::state::{RuntimeState, SessionData};

impl<'a> SessionData<'a> {
    pub(super) fn handle_packet(
        &mut self,
        runtime: &mut RuntimeState,
        packet: ReceivedPacket<'_>,
    ) -> Result<bool, Error<Infallible>> { panic!("STUB: not implemented") }
}

impl<'buf, IO: Io> Connection<'_, 'buf, IO> {
    pub(super) fn process_received_packet(&mut self) -> Result<Option<usize>, Error<IO::Error>> { panic!("STUB: not implemented") }

    pub(super) fn decode_inbound_publish(&self, packet_length: usize) -> InboundPublish<'_> { panic!("STUB: not implemented") }
}
