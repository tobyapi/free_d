
use byteorder::{BigEndian, ByteOrder};
use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct D8 {
    pub camera_id: u8,
    pub eeprom_address: u16,
    pub eeprom_data: [u8; 16],
}

impl D8 {
    pub fn decode(packet: &[u8]) -> Option<D8> {
        if packet.len() != 21 || packet[0] != 0xD8 || !is_valid(packet) {
            return None;
        }
        let mut data = [0u8; 16];
        data.copy_from_slice(&packet[4..20]);

        Some(D8 {
            camera_id: packet[1],
            eeprom_address: BigEndian::read_u16(&packet[2..4]),
            eeprom_data: data,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xD8, self.camera_id];
        let mut addr_buf = [0u8; 2];
        BigEndian::write_u16(&mut addr_buf, self.eeprom_address);
        packet.extend_from_slice(&addr_buf);
        packet.extend_from_slice(&self.eeprom_data);

        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_d8_roundtrip() {
        let original = D8 {
            camera_id: 1,
            eeprom_address: 0x1234,
            eeprom_data: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        };
        let encoded = original.encode();
        let decoded = D8::decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }
}
