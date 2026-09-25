/// Errors reported by any [`UartDataLink`](crate::UartDataLink) implementation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UartError {
    /// A received byte was lost because the previous one had not been read yet
    Overrun,

    /// A stop bit was not found where expected (baud mismatch or line break)
    Framing,

    /// The parity bit did not match the received data
    Parity,

    /// Noise was detected on the line while receiving
    Noise,

    /// Any other hardware fault
    Other,
}
