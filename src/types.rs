
use crate::{QoS, wire::Utf8String};
use serde::Serialize;

#[derive(Debug, Copy, Clone)]
pub(crate) struct Auth<'a> {
    user_name: &'a str,
    password: &'a [u8],
}

impl<'a> Auth<'a> {
    
    pub(crate) const fn new(user_name: &'a str, password: &'a [u8]) -> Self {
        Self {
            user_name,
            password,
        }
    }

    pub(crate) const fn user_name(&self) -> &'a str {
        self.user_name
    }

    pub(crate) const fn password(&self) -> &'a [u8] {
        self.password
    }
}

#[derive(Copy, Clone, Debug)]
#[repr(u8)]
pub enum RetainHandling {
    
    Immediately = 0b00,
    
    IfSubscriptionDoesNotExist = 0b01,
    
    Never = 0b10,
}

#[derive(Copy, Clone, Debug)]
pub struct SubscriptionOptions {
    maximum_qos: QoS,
    no_local: bool,
    retain_as_published: bool,
    retain_behavior: RetainHandling,
}

impl Default for SubscriptionOptions {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl SubscriptionOptions {
    
    pub fn maximum_qos(mut self, qos: QoS) -> Self { panic!("STUB: not implemented") }

    pub fn retain_behavior(mut self, handling: RetainHandling) -> Self { panic!("STUB: not implemented") }

    pub fn ignore_local_messages(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn retain_as_published(mut self) -> Self { panic!("STUB: not implemented") }
}

impl serde::Serialize for SubscriptionOptions {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { panic!("STUB: not implemented") }
}

#[derive(Serialize, Copy, Clone, Debug)]
pub struct TopicFilter<'a> {
    topic: Utf8String<'a>,
    options: SubscriptionOptions,
}

impl<'a> TopicFilter<'a> {
    
    pub fn new(topic: &'a str) -> Self { panic!("STUB: not implemented") }

    pub fn options(mut self, options: SubscriptionOptions) -> Self { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::TopicFilter;
    use crate::QoS;

    #[test]
    fn default_subscription_options_cap_inbound_qos_to_at_most_once() {
        let filter = TopicFilter::new("demo/in");
        assert_eq!(filter.options.maximum_qos, QoS::AtMostOnce);
    }
}
