mod drive;
mod handshake;
mod inbound;
mod operations;
mod state;

#[cfg(test)]
mod tests;

use crate::de::PacketReader;
use crate::ser::MAX_FIXED_HEADER_SIZE;
use crate::types::Auth;
use crate::{ConfigBuilder, Op, QoS, Will};
use heapless::String;

use super::{ConnectEvent, Io, OpKind, OpStatus};

use state::{RuntimeState, SessionData};

pub struct Session<'buf> {
    client_id: String<64>,
    packet_reader: PacketReader<'buf>,
    data: SessionData<'buf>,
    runtime: RuntimeState,
    will: Option<Will<'buf>>,
    auth: Option<Auth<'buf>>,
    session_expiry_interval: u32,
    downgrade_qos: bool,
}

impl<'buf> Session<'buf> {
    
    pub fn new(config: ConfigBuilder<'buf>) -> Self { panic!("STUB: not implemented") }

    pub fn max_rx_packet_size(&self) -> usize { panic!("STUB: not implemented") }

    pub fn max_tx_packet_size(&self) -> usize { panic!("STUB: not implemented") }

    fn can_publish(&self, qos: QoS) -> bool { panic!("STUB: not implemented") }

    pub fn is_publish_quiescent(&self) -> bool { panic!("STUB: not implemented") }

    fn status(&self, op: &Op) -> OpStatus { panic!("STUB: not implemented") }

    pub fn is_pending(&self, op: &Op) -> bool { panic!("STUB: not implemented") }

    pub fn is_complete(&self, op: &Op) -> bool { panic!("STUB: not implemented") }

    pub fn is_invalidated(&self, op: &Op) -> bool { panic!("STUB: not implemented") }
}

pub struct Connection<'a, 'buf, IO> {
    pub(super) session: &'a mut Session<'buf>,
    pub(super) io: IO,
    pub(super) event: ConnectEvent,
    pub(super) live: bool,
}

impl<'buf, IO: Io> Connection<'_, 'buf, IO> {
    
    pub fn connect_event(&self) -> ConnectEvent { panic!("STUB: not implemented") }

    pub fn session(&self) -> &Session<'buf> { panic!("STUB: not implemented") }

    pub fn can_publish(&self, qos: QoS) -> bool { panic!("STUB: not implemented") }

    pub fn is_connected(&self) -> bool { panic!("STUB: not implemented") }

    pub fn is_pending(&self, op: &Op) -> bool { panic!("STUB: not implemented") }

    pub fn is_complete(&self, op: &Op) -> bool { panic!("STUB: not implemented") }

    pub fn is_invalidated(&self, op: &Op) -> bool { panic!("STUB: not implemented") }

    pub fn into_inner(mut self) -> IO { panic!("STUB: not implemented") }

    pub fn handle_disconnect(&mut self) { panic!("STUB: not implemented") }
}
