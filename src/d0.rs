use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct D0 {
    pub camera_id: u8,
    pub command: u8,
}

impl D0 {
    pub fn decode(packet: &[u8]) -> Option<D0> {
        if packet.len() != 4 || packet[0] != 0xD0 || !is_valid(packet) {
            return None;
        }
        Some(D0 {
            camera_id: packet[1],
            command: packet[2],
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xD0, self.camera_id, self.command];
        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d0_roundtrip() {
        let original = D0 {
            camera_id: 3,
            command: 10,
        };

        let encoded_packet = original.encode();
        assert_eq!(encoded_packet.len(), 4);

        let decoded = D0::decode(&encoded_packet).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn test_d0_decode_invalid() {
        // Invalid length
        assert_eq!(D0::decode(&[0xD0, 1, 1]), None);
        // Invalid checksum
        assert_eq!(D0::decode(&[0xD0, 1, 1, 0]), None);
        // Invalid message type
        assert_eq!(D0::decode(&[0xD1, 1, 1, 99]), None);
    }
}