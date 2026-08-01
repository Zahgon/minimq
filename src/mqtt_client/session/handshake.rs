use embassy_time::{Duration, Instant};
use embedded_io_async::Error as _;
use heapless::String;

use crate::de::ReceivedPacket;
use crate::mqtt_client::ConnectEvent;
use crate::mqtt_client::outbound::write_packet;
use crate::packets::Connect;
use crate::properties::Properties;
use crate::wire::Utf8String;
use crate::{Error, PeerError, Property, QoS, debug, info, warn};

use super::{Connection, Io, Session, drive::fill_packet_reader};

impl<'buf> Session<'buf> {
    
    pub async fn connect<IO: Io>(
        &mut self,
        mut io: IO,
    ) -> Result<Connection<'_, 'buf, IO>, Error<IO::Error>> { panic!("STUB: not implemented") }

    pub(super) fn handle_disconnect(&mut self) { panic!("STUB: not implemented") }

    async fn connect_handshake<IO: Io>(
        &mut self,
        connection: &mut IO,
    ) -> Result<ConnectEvent, Error<IO::Error>> { panic!("STUB: not implemented") }
}
