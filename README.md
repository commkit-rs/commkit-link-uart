# commkit-link-uart

This crate defines UART links for [commkit](https://github.com/commkit-rs/commkit). `StreamPacketLink` groups bytes from a nonblocking stream into `UartPacket` chunks. A transport such as COBS determines where each message ends.
