#![no_std]

mod config;
mod datalink;
mod error;
mod packet;
mod stream_link;

pub use config::{DataBits, Parity, StopBits, UartConfig};
pub use datalink::{ConfigureUart, TrackedUart, UartDataLink};
pub use error::UartError;
pub use packet::UartPacket;
pub use stream_link::{StreamPacketLink, UartTxError};
