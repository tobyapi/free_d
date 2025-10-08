
use byteorder::{BigEndian, ByteOrder};
use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct D9 {
    pub camera_id: u8,
    pub eeprom_address: u16,
}

impl D9 {
    pub fn decode(packet: &[u8]) -> Option<D9> {
        if packet.len() != 5 || packet[0] != 0xD9 || !is_valid(packet) {
            return None;
        }
        Some(D9 {
            camera_id: packet[1],
            eeprom_address: BigEndian::read_u16(&packet[2..4]),
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xD9, self.camera_id];
        let mut addr_buf = [0u8; 2];
        BigEndian::write_u16(&mut addr_buf, self.eeprom_address);
        packet.extend_from_slice(&addr_buf);

        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_d9_roundtrip() {
        let original = D9 {
            camera_id: 1,
            eeprom_address: 0x5678,
        };
        let encoded = original.encode();
        let decoded = D9::decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }
}
