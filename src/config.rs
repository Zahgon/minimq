use crate::{ConfigError, Will, types::Auth};
use embassy_time::Duration;
use heapless::String;

#[derive(Debug)]
pub struct Buffers<'a> {
    rx: &'a mut [u8],
    tx: &'a mut [u8],
}

impl<'a> Buffers<'a> {
    
    pub const fn new(rx: &'a mut [u8], tx: &'a mut [u8]) -> Self {
        Self { rx, tx }
    }

    pub const fn rx(&self) -> &[u8] {
        self.rx
    }

    pub const fn tx(&self) -> &[u8] {
        self.tx
    }

    pub(crate) fn into_parts(self) -> (&'a mut [u8], &'a mut [u8]) { panic!("STUB: not implemented") }

    pub fn split(buffer: &'a mut [u8], rx_size: usize) -> Result<Self, ConfigError> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct ConfigBuilder<'a> {
    buffers: Buffers<'a>,
    will: Option<Will<'a>>,
    client_id: String<64>,
    keepalive_interval: Duration,
    session_expiry_interval: u32,
    downgrade_qos: bool,
    auth: Option<Auth<'a>>,
}

impl<'a> ConfigBuilder<'a> {
    
    pub fn new(buffers: Buffers<'a>) -> Self { panic!("STUB: not implemented") }

    pub fn from_buffer(buffer: &'a mut [u8], rx_size: usize) -> Result<Self, ConfigError> { panic!("STUB: not implemented") }

    pub fn auth(mut self, user_name: &'a str, password: &'a [u8]) -> Result<Self, ConfigError> { panic!("STUB: not implemented") }

    pub fn client_id(mut self, id: &str) -> Result<Self, ConfigError> { panic!("STUB: not implemented") }

    pub fn keepalive_interval(mut self, seconds: u16) -> Self { panic!("STUB: not implemented") }

    pub fn session_expiry_interval(mut self, seconds: u32) -> Self { panic!("STUB: not implemented") }

    pub fn autodowngrade_qos(mut self) -> Self { panic!("STUB: not implemented") }

    pub const fn rx_len(&self) -> usize {
        self.buffers.rx().len()
    }

    pub const fn tx_len(&self) -> usize {
        self.buffers.tx().len()
    }

    pub fn will(mut self, will: Will<'a>) -> Result<Self, ConfigError> { panic!("STUB: not implemented") }

    pub(crate) fn into_parts(
        self,
    ) -> (
        Buffers<'a>,
        Option<Will<'a>>,
        String<64>,
        Duration,
        u32,
        bool,
        Option<Auth<'a>>,
    ) { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::{Buffers, ConfigBuilder};
    use crate::{ConfigError, Will};

    #[test]
    fn split_buffer() {
        let mut buffer = [0; 30];
        let buffers = Buffers::split(&mut buffer, 10).unwrap();
        assert_eq!(buffers.rx.len(), 10);
        assert_eq!(buffers.tx.len(), 20);
    }

    #[test]
    fn split_too_large() {
        let mut buffer = [0; 30];
        assert!(matches!(
            Buffers::split(&mut buffer, 31),
            Err(ConfigError::BufferSplit)
        ));
    }

    #[test]
    fn builder() {
        let mut rx = [0; 10];
        let mut tx = [0; 20];
        let (buffers, will, client_id, _, _, _, auth) = ConfigBuilder::new(Buffers {
            rx: &mut rx,
            tx: &mut tx,
        })
        .into_parts();
        assert_eq!(buffers.rx.len(), 10);
        assert_eq!(buffers.tx.len(), 20);
        assert!(will.is_none());
        assert!(client_id.is_empty());
        assert!(auth.is_none());
    }

    #[test]
    fn will_does_not_consume_tx_buffer() {
        let mut rx = [0; 10];
        let mut tx = [0; 20];
        let will = Will::new("topic", b"x", &[]).unwrap();
        let (buffers, _, _, _, _, _, _) = ConfigBuilder::new(Buffers {
            rx: &mut rx,
            tx: &mut tx,
        })
        .will(will)
        .unwrap()
        .into_parts();
        assert_eq!(buffers.tx.len(), 20);
    }
}
