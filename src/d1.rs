use byteorder::{BigEndian, ByteOrder};
use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct D1 {
    pub camera_id: u8,
    pub pan: f32,
    pub tilt: f32,
    pub roll: f32,
    pub z: f32,
    pub x: f32,
    pub y: f32,
    pub zoom: u32,
    pub focus: u32,
    pub spare: u16,
}

impl D1 {
    pub fn decode(packet: &[u8]) -> Option<D1> {
        if packet.len() != 29 || packet[0] != 0xD1 || !is_valid(packet) {
            return None;
        }
        Some(D1 {
            camera_id: packet[1],
            pan: get_rotation(&packet[2..5]),
            tilt: get_rotation(&packet[5..8]),
            roll: get_rotation(&packet[8..11]),
            z: get_position(&packet[11..14]),
            x: get_position(&packet[14..17]),
            y: get_position(&packet[17..20]),
            zoom: BigEndian::read_uint(&packet[20..23], 3) as u32,
            focus: BigEndian::read_uint(&packet[23..26], 3) as u32,
            spare: BigEndian::read_u16(&packet[26..28]),
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![0xD1, self.camera_id];

        let pan_val = (self.pan * 32768.0) as i64;
        let tilt_val = (self.tilt * 32768.0) as i64;
        let roll_val = (self.roll * 32768.0) as i64;
        let x_val = (self.x * 256.0) as i64;
        let y_val = (self.y * 256.0) as i64;
        let z_val = (self.z * 256.0) as i64;

        let mut pan_bytes = [0u8; 3];
        BigEndian::write_int(&mut pan_bytes, pan_val, 3);
        let mut tilt_bytes = [0u8; 3];
        BigEndian::write_int(&mut tilt_bytes, tilt_val, 3);
        let mut roll_bytes = [0u8; 3];
        BigEndian::write_int(&mut roll_bytes, roll_val, 3);
        let mut x_bytes = [0u8; 3];
        BigEndian::write_int(&mut x_bytes, x_val, 3);
        let mut y_bytes = [0u8; 3];
        BigEndian::write_int(&mut y_bytes, y_val, 3);
        let mut z_bytes = [0u8; 3];
        BigEndian::write_int(&mut z_bytes, z_val, 3);
        let mut zoom_bytes = [0u8; 3];
        BigEndian::write_uint(&mut zoom_bytes, self.zoom as u64, 3);
        let mut focus_bytes = [0u8; 3];
        BigEndian::write_uint(&mut focus_bytes, self.focus as u64, 3);
        let mut spare_bytes = [0u8; 2];
        BigEndian::write_u16(&mut spare_bytes, self.spare);

        packet.extend_from_slice(&pan_bytes);
        packet.extend_from_slice(&tilt_bytes);
        packet.extend_from_slice(&roll_bytes);
        packet.extend_from_slice(&z_bytes);
        packet.extend_from_slice(&x_bytes);
        packet.extend_from_slice(&y_bytes);
        packet.extend_from_slice(&zoom_bytes);
        packet.extend_from_slice(&focus_bytes);
        packet.extend_from_slice(&spare_bytes);

        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

fn get_rotation(data: &[u8]) -> f32 {
    (BigEndian::read_int(data, 3) as f32) / 32768.0
}

fn get_position(data: &[u8]) -> f32 {
    (BigEndian::read_int(data, 3) as f32) / 256.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_d1() {
        // This test remains to verify decoding based on a known byte packet.
        let pan_val = (12.214172 * 32768.0) as i64;
        let tilt_val = (1.257782 * 32768.0) as i64;
        let roll_val = (0.005371 * 32768.0) as i64;
        let x_val = (2532.87 * 256.0) as i64;
        let y_val = (3274.1094 * 256.0) as i64;
        let z_val = (1014.3281 * 256.0) as i64;
        let zoom_val = 534;
        let focus_val = 1127;

        let mut pan_bytes = [0u8; 3];
        BigEndian::write_int(&mut pan_bytes, pan_val, 3);
        let mut tilt_bytes = [0u8; 3];
        BigEndian::write_int(&mut tilt_bytes, tilt_val, 3);
        let mut roll_bytes = [0u8; 3];
        BigEndian::write_int(&mut roll_bytes, roll_val, 3);
        let mut x_bytes = [0u8; 3];
        BigEndian::write_int(&mut x_bytes, x_val, 3);
        let mut y_bytes = [0u8; 3];
        BigEndian::write_int(&mut y_bytes, y_val, 3);
        let mut z_bytes = [0u8; 3];
        BigEndian::write_int(&mut z_bytes, z_val, 3);
        let mut zoom_bytes = [0u8; 3];
        BigEndian::write_uint(&mut zoom_bytes, zoom_val, 3);
        let mut focus_bytes = [0u8; 3];
        BigEndian::write_uint(&mut focus_bytes, focus_val, 3);

        let mut packet_data = vec![0xD1, 1];
        packet_data.extend_from_slice(&pan_bytes);
        packet_data.extend_from_slice(&tilt_bytes);
        packet_data.extend_from_slice(&roll_bytes);
        packet_data.extend_from_slice(&z_bytes);
        packet_data.extend_from_slice(&x_bytes);
        packet_data.extend_from_slice(&y_bytes);
        packet_data.extend_from_slice(&zoom_bytes);
        packet_data.extend_from_slice(&focus_bytes);
        packet_data.extend_from_slice(&[0, 0]);

        let checksum = calc_checksum(&packet_data);
        let mut full_packet = packet_data.clone();
        full_packet.push(checksum);

        let decoded = D1::decode(&full_packet).unwrap();

        assert!((decoded.pan - 12.214172).abs() < 1e-4);
        assert!((decoded.tilt - 1.257782).abs() < 1e-4);
        assert!((decoded.roll - 0.005371).abs() < 1e-4);
        assert!((decoded.x - 2532.87).abs() < 1e-2);
        assert!((decoded.y - 3274.1094).abs() < 1e-2);
        assert!((decoded.z - 1014.3281).abs() < 1e-2);
        assert_eq!(decoded.zoom, 534);
        assert_eq!(decoded.focus, 1127);
        assert_eq!(decoded.spare, 0);
    }

    #[test]
    fn test_encode_d1_roundtrip() {
        let original = D1 {
            camera_id: 1,
            pan: 12.214172,
            tilt: 1.257782,
            roll: 0.005371,
            x: 2532.87,
            y: 3274.1094,
            z: 1014.3281,
            zoom: 534,
            focus: 1127,
            spare: 0,
        };

        let encoded_packet = original.encode();
        let decoded = D1::decode(&encoded_packet).unwrap();

        assert_eq!(original.camera_id, decoded.camera_id);
        assert!((original.pan - decoded.pan).abs() < 1e-4);
        assert!((original.tilt - decoded.tilt).abs() < 1e-4);
        assert!((original.roll - decoded.roll).abs() < 1e-4);
        assert!((original.x - decoded.x).abs() < 1e-2);
        assert!((original.y - decoded.y).abs() < 1e-2);
        assert!((original.z - decoded.z).abs() < 1e-2);
        assert_eq!(original.zoom, decoded.zoom);
        assert_eq!(original.focus, decoded.focus);
        assert_eq!(original.spare, decoded.spare);
    }
}