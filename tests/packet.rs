use commkit::ByteTransfer;
use commkit_link_uart::UartPacket;
#[test]
fn construction_is_atomic_and_partial_append_is_explicit() {
    assert!(UartPacket::<2>::new(&[1, 2, 3]).is_err());
    let mut packet = UartPacket::<3>::new(&[1]).unwrap();
    assert_eq!(packet.extend(&[2, 3, 4]), 2);
    assert!(!packet.push(4));
    assert_eq!(packet.as_bytes(), &[1, 2, 3]);
}
