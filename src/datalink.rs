use commkit::{ConfigurableLink, DataLink, ProfiledLink};

use crate::config::UartConfig;
use crate::error::UartError;

/// A UART interface: moves raw bytes, carried in any [`ByteTransfer`](commkit::ByteTransfer) packet
///
/// A UART has no framing of its own, so a received packet is simply whatever bytes arrived since the last
/// `recv`. Message boundaries/buffering are the job of the transport above (COBS, newl, etc).
pub trait UartDataLink: DataLink<PhysicalConfig = UartConfig, Error = UartError> {}

/// One accepted packet at a time. After cancellation, wait for the prefix to drain.
pub trait TrackedUart: UartDataLink {
    fn poll_tx(&mut self) -> Result<bool, UartError>;
    fn cancel_tx(&mut self);
    fn drained(&mut self) -> bool;
    /// Fallible drain check for drivers that can report device errors.
    fn poll_drain(&mut self) -> Result<bool, UartError> {
        Ok(self.drained())
    }
}

/// Optional reconfiguration for the stream behind a packet link.
pub trait ConfigureUart {
    fn verify_uart(&self, config: &UartConfig) -> Result<(), UartError>;
    fn apply_uart(&mut self, config: &UartConfig) -> Result<(), UartError>;
}

impl<L: UartDataLink + ConfigurableLink> UartDataLink for ProfiledLink<L> {}

impl<L: TrackedUart + ConfigurableLink> TrackedUart for ProfiledLink<L> {
    fn poll_tx(&mut self) -> Result<bool, UartError> {
        self.inner_mut().poll_tx()
    }

    fn cancel_tx(&mut self) {
        self.inner_mut().cancel_tx();
    }

    fn drained(&mut self) -> bool {
        self.inner_mut().drained()
    }
    fn poll_drain(&mut self) -> Result<bool, UartError> {
        self.inner_mut().poll_drain()
    }
}
