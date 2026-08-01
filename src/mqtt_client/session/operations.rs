use embassy_time::Instant;
use embedded_io_async::Error as _;

use crate::mqtt_client::OpKind;
use crate::mqtt_client::outbound::{CONTROL_PACKET_LEN, write_all};
use crate::packets::{Disconnect, PublishHeader, Subscribe, Unsubscribe};
use crate::properties::{Properties, PropertyContext};
use crate::publication::{Publication, ToPayload};
use crate::ser::MqttSerializer;
use crate::types::TopicFilter;
use crate::wire::Utf8String;
use crate::{Connection, Error, Io, Op, Property, PubError, QoS, ResourceError, debug, info, warn};

impl<'buf, IO: Io> Connection<'_, 'buf, IO> {
    
    pub async fn disconnect_with(
        &mut self,
        disconnect: Disconnect<'_>,
    ) -> Result<(), Error<IO::Error>> { panic!("STUB: not implemented") }

    pub async fn disconnect(&mut self) -> Result<(), Error<IO::Error>> { panic!("STUB: not implemented") }

    pub async fn subscribe(
        &mut self,
        topics: &[TopicFilter<'_>],
        properties: &[Property<'_>],
    ) -> Result<Op, Error<IO::Error>> { panic!("STUB: not implemented") }

    pub async fn unsubscribe(
        &mut self,
        topics: &[&str],
        properties: &[Property<'_>],
    ) -> Result<Op, Error<IO::Error>> { panic!("STUB: not implemented") }

    pub async fn publish<P>(
        &mut self,
        publication: Publication<'_, P>,
    ) -> Result<Option<Op>, PubError<P::Error, IO::Error>>
    where
        P: ToPayload,
    { panic!("STUB: not implemented") }

    pub(super) fn require_retained_slot(&self) -> Result<(), Error<IO::Error>> { panic!("STUB: not implemented") }
}
