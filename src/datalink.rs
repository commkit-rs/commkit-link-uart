use commkit::DataLink;

use crate::config::UartConfig;
use crate::error::UartError;

/// A UART interface: moves raw bytes, carried in any [`ByteTransfer`](commkit::ByteTransfer) packet
///
/// A UART has no framing of its own, so a received packet is simply whatever bytes arrived since the last
/// `recv`. Message boundaries/buffering are the job of the transport above (COBS, newl, etc).
pub trait UartDataLink: DataLink<PhysicalConfig = UartConfig, Error = UartError> {}
