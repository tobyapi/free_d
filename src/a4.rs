use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct A4 {
    pub camera_id: u8,
    pub command: u8,
}

impl A4 {
    pub fn decode(packet: &[u8]) -> Option<A4> {
        if packet.len() != 4 || packet[0] != 0xA4 || !is_valid(packet) {
            return None;
        }
        Some(A4 {
            camera_id: packet[1],
            command: packet[2],
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xA4, self.camera_id, self.command];
        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_a4_roundtrip() {
        let original = A4 {
            camera_id: 0xFF,
            command: 0x02,
        };
        let encoded = original.encode();
        let decoded = A4::decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }
}
