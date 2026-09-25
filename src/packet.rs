use commkit::{ByteTransfer, Direction, Packet};

/// A run of up to `N` raw bytes sent or received in one call
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UartPacket<const N: usize> {
    data: [u8; N],
    len: usize,
}

impl<const N: usize> UartPacket<N> {
    pub const fn empty() -> Self {
        Self { data: [0u8; N], len: 0 }
    }

    /// Builds a packet from a data slice. Slices longer than `N` are truncated.
    pub fn new(bytes: &[u8]) -> Self {
        let mut packet = Self::empty();
        packet.extend(bytes);
        packet
    }

    /// Appends one byte. Returns `false` if the packet is already full.
    pub fn push(&mut self, byte: u8) -> bool {
        if self.is_full() {
            return false;
        }
        self.data[self.len] = byte;
        self.len += 1;
        true
    }

    /// Appends as many bytes as fit, returning how many were taken
    pub fn extend(&mut self, bytes: &[u8]) -> usize {
        let take = core::cmp::min(bytes.len(), N - self.len);
        self.data[self.len..self.len + take].copy_from_slice(&bytes[..take]);
        self.len += take;
        take
    }

    pub const fn is_full(&self) -> bool {
        self.len == N
    }
}

impl<const N: usize> Default for UartPacket<N> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<const N: usize> ByteTransfer for UartPacket<N> {
    fn new(_direction: Direction, bytes: &[u8]) -> Self {
        Self::new(bytes)
    }

    fn as_bytes(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

impl<const N: usize> Packet for UartPacket<N> {}
