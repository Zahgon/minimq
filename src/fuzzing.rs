use crate::{
    QoS, ReasonCode,
    de::{PacketReader, ReceivedPacket},
    packets::{
        Connect, Disconnect, PingReq, PubAck, PubComp, PubRec, PubRel, PublishHeader, Reason,
        Subscribe, Unsubscribe,
    },
    properties::{Properties, Property},
    publication::Publication,
    ser::MqttSerializer,
    types::TopicFilter,
    wire::Utf8String,
};

pub fn parse_received_packet(buf: &[u8]) { panic!("STUB: not implemented") }

pub fn drive_packet_reader(storage: &mut [u8], input: &[u8], fragments: &[u8]) { panic!("STUB: not implemented") }

fn fuzz_qos(qos: u8) -> QoS { panic!("STUB: not implemented") }

static EMPTY_PROPERTIES: [Property<'static>; 0] = [];
static PUBLISH_RESPONSE_TOPIC: [Property<'static>; 1] = [Property::ResponseTopic("r")];
static PUBLISH_USER_PROPERTY: [Property<'static>; 1] = [Property::UserProperty("k", "v")];
static PUBLISH_CONTENT_TYPE: [Property<'static>; 1] = [Property::ContentType("t")];
static SUBSCRIBE_ID: [Property<'static>; 1] = [Property::SubscriptionIdentifier(1)];
static SHARED_USER_PROPERTY: [Property<'static>; 1] = [Property::UserProperty("a", "b")];
static CONNECT_SESSION: [Property<'static>; 1] = [Property::SessionExpiryInterval(1)];
static CONNECT_LIMITS: [Property<'static>; 3] = [
    Property::ReceiveMaximum(2),
    Property::MaximumPacketSize(32),
    Property::RequestProblemInformation(1),
];
static REASON_STRING: [Property<'static>; 1] = [Property::ReasonString("r")];
static REASON_USER_PROPERTY: [Property<'static>; 1] = [Property::UserProperty("x", "y")];

fn publish_properties(sel: u8) -> &'static [Property<'static>] { panic!("STUB: not implemented") }

fn subscribe_properties(sel: u8) -> &'static [Property<'static>] { panic!("STUB: not implemented") }

fn generic_properties(sel: u8) -> &'static [Property<'static>] { panic!("STUB: not implemented") }

fn connect_properties(sel: u8) -> &'static [Property<'static>] { panic!("STUB: not implemented") }

fn reason(sel: u8) -> Reason<'static> { panic!("STUB: not implemented") }

pub fn encode_packet(
    buf: &mut [u8],
    tag: u8,
    topic: &str,
    payload: &[u8],
    qos: u8,
    retain: bool,
    aux: u8,
) { panic!("STUB: not implemented") }
