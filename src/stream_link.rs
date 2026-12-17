use crate::{TrackedUart, UartConfig, UartDataLink, UartError, UartPacket};
use commkit::{ByteTransfer, DataLink, ReadStream, Stream, WriteStream};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UartTxError {
    pub error: UartError,
    /// Prefix submitted to the device, excluding discarded software buffers.
    pub written: usize,
}

/// Exclusive packet view over a UART stream. One outstanding packet at a time.
pub struct StreamPacketLink<S, const N: usize> {
    stream: S,
    tx: Option<UartPacket<N>>,
    written: usize,
}

impl<S, const N: usize> StreamPacketLink<S, N> {
    pub const fn new(stream: S) -> Self {
        assert!(N > 0, "packet capacity must be nonzero");
        Self {
            stream,
            tx: None,
            written: 0,
        }
    }

    pub fn stream(&self) -> &S {
        &self.stream
    }

    pub fn inner(&mut self) -> &mut S {
        &mut self.stream
    }
    pub fn release(self) -> S {
        self.stream
    }
}

impl<S: WriteStream<Error = UartError>, const N: usize> StreamPacketLink<S, N> {
    pub fn cancel_tx(&mut self) -> usize {
        self.tx = None;
        let queued = self.stream.discard_tx();
        core::mem::take(&mut self.written).saturating_sub(queued)
    }

    fn advance_tx(&mut self) -> Result<bool, UartError> {
        let Some(packet) = &self.tx else {
            return Ok(true);
        };
        if self.written < packet.len() {
            self.written += self.stream.write(&packet.as_bytes()[self.written..])?;
        }
        Ok(self.stream.poll_drain()? && self.written == packet.len())
    }

    pub fn poll_tx(&mut self) -> Result<bool, UartTxError> {
        match self.advance_tx() {
            Ok(true) => {
                self.tx = None;
                self.written = 0;
                Ok(true)
            }
            Ok(false) => Ok(false),
            Err(error) => Err(UartTxError {
                error,
                written: self.cancel_tx(),
            }),
        }
    }
}

impl<S: Stream + ReadStream<Error = UartError>, const N: usize> DataLink
    for StreamPacketLink<S, N>
{
    type Packet = UartPacket<N>;
    type PhysicalConfig = UartConfig;
    type Error = UartError;

    fn send(&mut self, packet: &Self::Packet) -> Result<(), UartError> {
        if self.tx.is_some() {
            return Err(UartError::TxBusy);
        }
        self.tx = Some(*packet);
        self.written = 0;
        Ok(())
    }

    fn recv(&mut self) -> Result<Option<Self::Packet>, UartError> {
        UartPacket::read_from(&mut self.stream)
    }
}

impl<S: Stream + ReadStream<Error = UartError>, const N: usize> UartDataLink
    for StreamPacketLink<S, N>
{
}

impl<S: Stream + ReadStream<Error = UartError>, const N: usize> TrackedUart
    for StreamPacketLink<S, N>
{
    fn poll_tx(&mut self) -> Result<bool, UartError> {
        StreamPacketLink::poll_tx(self).map_err(|e| e.error)
    }

    fn cancel_tx(&mut self) {
        StreamPacketLink::cancel_tx(self);
    }

    fn drained(&mut self) -> bool {
        self.poll_drain().unwrap_or(false)
    }

    fn poll_drain(&mut self) -> Result<bool, UartError> {
        Ok(self.tx.is_none() && self.stream.poll_drain()?)
    }
}

impl<S, const N: usize> commkit::ConfigurableLink for StreamPacketLink<S, N>
where
    S: Stream + ReadStream<Error = UartError> + crate::ConfigureUart,
{
    fn verify_config(&self, config: &UartConfig) -> Result<(), UartError> {
        self.stream.verify_uart(config)
    }

    fn apply_config(&mut self, config: &UartConfig) -> Result<(), UartError> {
        if !self.poll_drain()? {
            return Err(UartError::TxBusy);
        }
        self.stream.apply_uart(config)
    }
}
