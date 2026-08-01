use crate::PeerError;
use num_enum::{FromPrimitive, IntoPrimitive};

#[derive(PartialEq, Eq, PartialOrd, Copy, Clone, Debug, FromPrimitive, IntoPrimitive)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum ReasonCode {
    
    Success = 0x00,
    
    GrantedQos1 = 0x01,
    
    GrantedQos2 = 0x02,
    
    DisconnectWithWill = 0x04,
    
    NoMatchingSubscribers = 0x10,
    
    NoSubscriptionExisted = 0x11,
    
    ContinueAuthentication = 0x18,
    
    Reauthenticate = 0x19,

    UnspecifiedError = 0x80,
    
    MalformedPacket = 0x81,
    
    ProtocolError = 0x82,
    
    ImplementationError = 0x83,
    
    UnsupportedProtocol = 0x84,
    
    ClientIdentifierInvalid = 0x85,
    
    BadUsernameOrPassword = 0x86,
    
    NotAuthorized = 0x87,
    
    ServerUnavailable = 0x88,
    
    ServerBusy = 0x89,
    
    BadAuthMethod = 0x8c,
    
    KeepAliveTimeout = 0x8d,
    
    SessionTakenOver = 0x8e,
    
    TopicFilterInvalid = 0x8f,
    
    TopicNameInvalid = 0x90,
    
    PacketIdInUse = 0x91,
    
    PacketIdNotFound = 0x92,
    
    ReceiveMaxExceeded = 0x93,
    
    TopicAliasInvalid = 0x94,
    
    PacketTooLarge = 0x95,
    
    MessageRateTooHigh = 0x96,
    
    QuotaExceeded = 0x97,
    
    AdministrativeAction = 0x98,
    
    PayloadFormatInvalid = 0x99,
    
    RetainNotSupported = 0x9A,
    
    QoSNotSupported = 0x9b,
    
    UseAnotherServer = 0x9c,
    
    ServerMoved = 0x9d,
    
    SharedSubscriptionsNotSupported = 0x9e,
    
    ConnectionRateExceeded = 0x9f,
    
    MaximumConnectTime = 0xa0,
    
    SubscriptionIdentifiersNotSupported = 0xa1,
    
    WildcardSubscriptionsNotSupported = 0xa2,

    #[num_enum(default)]
    Unknown = 0xFF,
}

impl serde::Serialize for ReasonCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { panic!("STUB: not implemented") }
}

struct ReasonCodeVisitor;

impl serde::de::Visitor<'_> for ReasonCodeVisitor {
    type Value = ReasonCode;

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }

    fn visit_u8<E: serde::de::Error>(self, data: u8) -> Result<Self::Value, E> { panic!("STUB: not implemented") }
}

impl<'de> serde::de::Deserialize<'de> for ReasonCode {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { panic!("STUB: not implemented") }
}

impl From<&ReasonCode> for u8 {
    fn from(code: &ReasonCode) -> u8 { panic!("STUB: not implemented") }
}

impl ReasonCode {
    
    pub fn as_result(&self) -> Result<(), PeerError> { panic!("STUB: not implemented") }

    pub fn success(&self) -> bool { panic!("STUB: not implemented") }

    pub fn failed(&self) -> bool { panic!("STUB: not implemented") }
}
