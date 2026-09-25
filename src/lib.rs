#![no_std]

mod config;
mod datalink;
mod error;
mod packet;

pub use config::{DataBits, Parity, StopBits, UartConfig};
pub use datalink::UartDataLink;
pub use error::UartError;
pub use packet::UartPacket;
