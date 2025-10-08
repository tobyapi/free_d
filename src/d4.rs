use byteorder::{BigEndian, ByteOrder};
use crate::checksum::*;

// Note: Position scaling is assumed to be 1/256, consistent with D1 implementation.
// The official documentation (Appendix B) suggests 1/64 mm. This may need adjustment.
fn get_position(data: &[u8]) -> f32 {
    (BigEndian::read_int(data, 3) as f32) / 256.0
}

fn write_position(pos: f32) -> [u8; 3] {
    let val = (pos * 256.0) as i64;
    let mut bytes = [0u8; 3];
    BigEndian::write_int(&mut bytes, val, 3);
    bytes
}

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct D4 {
    pub camera_id: u8,
    pub studio_id: u8,
    pub target_number: u16,
    pub target_x_pos: f32,
    pub target_y_pos: f32,
    pub target_z_pos: f32,
    pub target_flags: u32, // 24-bit
}

impl D4 {
    pub fn decode(packet: &[u8]) -> Option<D4> {
        if packet.len() != 18 || (packet[0] != 0xD4 && packet[0] != 0xD5) || !is_valid(packet) {
            return None;
        }
        Some(D4 {
            camera_id: packet[1],
            studio_id: packet[2],
            target_number: BigEndian::read_u16(&packet[3..5]),
            target_x_pos: get_position(&packet[5..8]),
            target_y_pos: get_position(&packet[8..11]),
            target_z_pos: get_position(&packet[11..14]),
            target_flags: BigEndian::read_uint(&packet[14..17], 3) as u32,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xD4, self.camera_id, self.studio_id]; // Message type is fixed to D4 for encoding
        let mut num_buf = [0u8; 2];
        BigEndian::write_u16(&mut num_buf, self.target_number);
        packet.extend_from_slice(&num_buf);

        packet.extend_from_slice(&write_position(self.target_x_pos));
        packet.extend_from_slice(&write_position(self.target_y_pos));
        packet.extend_from_slice(&write_position(self.target_z_pos));

        let mut flags_buf = [0u8; 3];
        BigEndian::write_uint(&mut flags_buf, self.target_flags as u64, 3);
        packet.extend_from_slice(&flags_buf);

        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_d4_roundtrip() {
        let original = D4 {
            camera_id: 1,
            studio_id: 1,
            target_number: 101,
            target_x_pos: 123.45,
            target_y_pos: -67.89,
            target_z_pos: 1000.0,
            target_flags: 0x800000, // MSB set for valid target
        };
        let encoded = original.encode();
        let decoded = D4::decode(&encoded).unwrap();
        assert_eq!(decoded.camera_id, original.camera_id);
        assert_eq!(decoded.studio_id, original.studio_id);
        assert_eq!(decoded.target_number, original.target_number);
        assert!((decoded.target_x_pos - original.target_x_pos).abs() < 1e-2);
        assert!((decoded.target_y_pos - original.target_y_pos).abs() < 1e-2);
        assert!((decoded.target_z_pos - original.target_z_pos).abs() < 1e-2);
        assert_eq!(decoded.target_flags, original.target_flags);
    }
}