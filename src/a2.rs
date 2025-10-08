use byteorder::{BigEndian, ByteOrder};
use crate::checksum::*;

#[repr(C)]
#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct A2 {
    pub camera_id: u8,
    pub pan: f32,
    pub tilt: f32,
    pub zoom: u32, // 24-bit
    pub focus: u32, // 24-bit
    pub height: f32,
    pub x_pos: f32,
    pub y_pos: f32,
    pub spare: u16,
}

impl A2 {
    pub fn decode(packet: &[u8]) -> Option<A2> {
        if packet.len() != 30 || packet[0] != 0xA2 || !is_valid(packet) {
            return None;
        }
        Some(A2 {
            camera_id: packet[1],
            pan: (BigEndian::read_int(&packet[2..5], 3) as f32 - 0x080000 as f32) / 900.0,
            tilt: (BigEndian::read_int(&packet[5..8], 3) as f32 - 0x080000 as f32) / 900.0,
            zoom: BigEndian::read_uint(&packet[8..11], 3) as u32,
            focus: BigEndian::read_uint(&packet[11..14], 3) as u32,
            height: (BigEndian::read_int(&packet[14..17], 3) as f32) / 82.2,
            x_pos: decode_radamec_pos(&packet[17..21]),
            y_pos: decode_radamec_pos(&packet[21..25]),
            // pedestal orientation is bytes 25 and 26, always 0.
            spare: BigEndian::read_u16(&packet[27..29]),
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xA2, self.camera_id];
        let mut buf3 = [0u8; 3];

        let pan_val = (self.pan * 900.0) as i64 + 0x080000;
        BigEndian::write_int(&mut buf3, pan_val, 3);
        packet.extend_from_slice(&buf3);

        let tilt_val = (self.tilt * 900.0) as i64 + 0x080000;
        BigEndian::write_int(&mut buf3, tilt_val, 3);
        packet.extend_from_slice(&buf3);

        BigEndian::write_uint(&mut buf3, self.zoom as u64, 3);
        packet.extend_from_slice(&buf3);
        BigEndian::write_uint(&mut buf3, self.focus as u64, 3);
        packet.extend_from_slice(&buf3);

        let height_val = (self.height * 82.2) as i64;
        BigEndian::write_int(&mut buf3, height_val, 3);
        packet.extend_from_slice(&buf3);

        packet.extend_from_slice(&encode_radamec_pos(self.x_pos));
        packet.extend_from_slice(&encode_radamec_pos(self.y_pos));

        packet.extend_from_slice(&[0, 0]); // Pedestal orientation

        let mut spare_buf = [0u8; 2];
        BigEndian::write_u16(&mut spare_buf, self.spare);
        packet.extend_from_slice(&spare_buf);

        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

fn decode_radamec_pos(data: &[u8]) -> f32 {
    let frac = BigEndian::read_u16(&data[0..2]) as f32 / 65536.0;
    let int = BigEndian::read_i16(&data[2..4]) as f32;
    int + frac
}

fn encode_radamec_pos(pos: f32) -> [u8; 4] {
    let mut buf = [0u8; 4];
    let int_part = pos.floor() as i16;
    let frac_part = (pos - pos.floor()) * 65536.0;
    BigEndian::write_u16(&mut buf[0..2], frac_part as u16);
    BigEndian::write_i16(&mut buf[2..4], int_part);
    buf
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_a2_roundtrip() {
        let original = A2 {
            camera_id: 1,
            pan: 10.0,
            tilt: -20.0,
            zoom: 12345,
            focus: 54321,
            height: 1500.0,
            x_pos: -123.45,
            y_pos: 67.89,
            spare: 0,
        };
        let encoded = original.encode();
        let decoded = A2::decode(&encoded).unwrap();

        assert_eq!(original.camera_id, decoded.camera_id);
        assert!((original.pan - decoded.pan).abs() < 1e-2);
        assert!((original.tilt - decoded.tilt).abs() < 1e-2);
        assert_eq!(original.zoom, decoded.zoom);
        assert_eq!(original.focus, decoded.focus);
        assert!((original.height - decoded.height).abs() < 1e-1);
        assert!((original.x_pos - decoded.x_pos).abs() < 1e-4);
        assert!((original.y_pos - decoded.y_pos).abs() < 1e-4);
        assert_eq!(original.spare, decoded.spare);
    }
}
