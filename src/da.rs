use byteorder::{BigEndian, ByteOrder};
use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct DA {
    pub camera_id: u8,
    pub lens_x_centre: i32, // 24-bit signed
    pub lens_y_centre: i32, // 24-bit signed
    pub lens_x_scale: i32,  // 24-bit signed
    pub lens_y_scale: i32,  // 24-bit signed
    pub lens_distortion_a: i32, // 24-bit signed
    pub lens_distortion_b: i32, // 24-bit signed
    pub x_offset: i32,      // 24-bit signed
    pub y_offset: i32,      // 24-bit signed
    pub z_offset: i32,      // 24-bit signed
}

impl DA {
    pub fn decode(packet: &[u8]) -> Option<DA> {
        if packet.len() != 30 || packet[0] != 0xDA || !is_valid(packet) {
            return None;
        }
        Some(DA {
            camera_id: packet[1],
            lens_x_centre: BigEndian::read_int(&packet[2..5], 3) as i32,
            lens_y_centre: BigEndian::read_int(&packet[5..8], 3) as i32,
            lens_x_scale: BigEndian::read_int(&packet[8..11], 3) as i32,
            lens_y_scale: BigEndian::read_int(&packet[11..14], 3) as i32,
            lens_distortion_a: BigEndian::read_int(&packet[14..17], 3) as i32,
            lens_distortion_b: BigEndian::read_int(&packet[17..20], 3) as i32,
            x_offset: BigEndian::read_int(&packet[20..23], 3) as i32,
            y_offset: BigEndian::read_int(&packet[23..26], 3) as i32,
            z_offset: BigEndian::read_int(&packet[26..29], 3) as i32,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xDA, self.camera_id];
        let mut buf = [0u8; 3];

        BigEndian::write_int(&mut buf, self.lens_x_centre as i64, 3);
        packet.extend_from_slice(&buf);
        BigEndian::write_int(&mut buf, self.lens_y_centre as i64, 3);
        packet.extend_from_slice(&buf);
        BigEndian::write_int(&mut buf, self.lens_x_scale as i64, 3);
        packet.extend_from_slice(&buf);
        BigEndian::write_int(&mut buf, self.lens_y_scale as i64, 3);
        packet.extend_from_slice(&buf);
        BigEndian::write_int(&mut buf, self.lens_distortion_a as i64, 3);
        packet.extend_from_slice(&buf);
        BigEndian::write_int(&mut buf, self.lens_distortion_b as i64, 3);
        packet.extend_from_slice(&buf);
        BigEndian::write_int(&mut buf, self.x_offset as i64, 3);
        packet.extend_from_slice(&buf);
        BigEndian::write_int(&mut buf, self.y_offset as i64, 3);
        packet.extend_from_slice(&buf);
        BigEndian::write_int(&mut buf, self.z_offset as i64, 3);
        packet.extend_from_slice(&buf);

        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_da_roundtrip() {
        let original = DA {
            camera_id: 1,
            lens_x_centre: 1,
            lens_y_centre: 2,
            lens_x_scale: 3,
            lens_y_scale: 4,
            lens_distortion_a: 5,
            lens_distortion_b: 6,
            x_offset: 7,
            y_offset: 8,
            z_offset: 9,
        };
        let encoded = original.encode();
        let decoded = DA::decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }
}
