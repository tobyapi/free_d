use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct DB {
    pub camera_id: u8,
    pub diagnostic_mode: u8,
}

impl DB {
    pub fn decode(packet: &[u8]) -> Option<DB> {
        if packet.len() != 4 || packet[0] != 0xDB || !is_valid(packet) {
            return None;
        }
        Some(DB {
            camera_id: packet[1],
            diagnostic_mode: packet[2],
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xDB, self.camera_id, self.diagnostic_mode];
        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_db_roundtrip() {
        let original = DB {
            camera_id: 1,
            diagnostic_mode: 0x40,
        };
        let encoded = original.encode();
        let decoded = DB::decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }
}
