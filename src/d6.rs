use byteorder::{BigEndian, ByteOrder};
use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct D6 {
    pub camera_id: u8,
    pub target_index: u8,
    pub target_number: u16,
    pub x_pos_in_image: u32, // 24-bit, 1/256 pixel units
    pub y_pos_in_image: u32, // 24-bit, 1/256 pixel units
    pub error_x: i32, // 24-bit signed
    pub error_y: i32, // 24-bit signed
}

impl D6 {
    pub fn decode(packet: &[u8]) -> Option<D6> {
        if packet.len() != 18 || (packet[0] != 0xD6 && packet[0] != 0xD7) || !is_valid(packet) {
            return None;
        }
        Some(D6 {
            camera_id: packet[1],
            target_index: packet[2],
            target_number: BigEndian::read_u16(&packet[3..5]),
            x_pos_in_image: BigEndian::read_uint(&packet[5..8], 3) as u32,
            y_pos_in_image: BigEndian::read_uint(&packet[8..11], 3) as u32,
            error_x: BigEndian::read_int(&packet[11..14], 3) as i32,
            error_y: BigEndian::read_int(&packet[14..17], 3) as i32,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xD6, self.camera_id, self.target_index]; // Message type is fixed to D6 for encoding
        let mut num_buf = [0u8; 2];
        BigEndian::write_u16(&mut num_buf, self.target_number);
        packet.extend_from_slice(&num_buf);

        let mut buf3 = [0u8; 3];
        BigEndian::write_uint(&mut buf3, self.x_pos_in_image as u64, 3);
        packet.extend_from_slice(&buf3);
        BigEndian::write_uint(&mut buf3, self.y_pos_in_image as u64, 3);
        packet.extend_from_slice(&buf3);
        BigEndian::write_int(&mut buf3, self.error_x as i64, 3);
        packet.extend_from_slice(&buf3);
        BigEndian::write_int(&mut buf3, self.error_y as i64, 3);
        packet.extend_from_slice(&buf3);

        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_d6_roundtrip() {
        let original = D6 {
            camera_id: 1,
            target_index: 0,
            target_number: 101,
            x_pos_in_image: 123 * 256,
            y_pos_in_image: 45 * 256 + 128,
            error_x: -10,
            error_y: 25,
        };
        let encoded = original.encode();
        let decoded = D6::decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }
}