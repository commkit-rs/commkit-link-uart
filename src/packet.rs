use commkit::{BufferTooSmall, ByteTransfer, Bytes, MessageBuffer, Packet};

/// A chunk of raw bytes, not a wire-level message boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UartPacket<const N: usize>(Bytes<N>);
impl<const N: usize> UartPacket<N> {
    pub const fn empty() -> Self {
        Self(Bytes::empty())
    }
    pub fn new(bytes: &[u8]) -> Result<Self, BufferTooSmall> {
        Bytes::new(bytes).map(Self)
    }
    pub(crate) fn read_from<S: commkit::ReadStream>(
        stream: &mut S,
    ) -> Result<Option<Self>, S::Error> {
        let mut packet = Self::empty();
        let count = stream.read(packet.0.storage_mut())?;
        packet
            .0
            .set_len(count)
            .expect("stream exceeded read buffer");
        Ok((count != 0).then_some(packet))
    }

    pub fn push(&mut self, byte: u8) -> bool {
        self.extend(&[byte]) == 1
    }
    /// Explicit partial append, returning the number accepted.
    pub fn extend(&mut self, bytes: &[u8]) -> usize {
        let len = self.0.len();
        let take = bytes.len().min(N - len);
        self.0.storage_mut()[len..len + take].copy_from_slice(&bytes[..take]);
        let _ = self.0.set_len(len + take);
        take
    }
    pub fn is_full(&self) -> bool {
        self.0.len() == N
    }
}
impl<const N: usize> Default for UartPacket<N> {
    fn default() -> Self {
        Self::empty()
    }
}
impl<const N: usize> ByteTransfer for UartPacket<N> {
    fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}
impl<const N: usize> Packet for UartPacket<N> {}
