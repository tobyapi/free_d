use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct D3 {
    pub camera_id: u8,
    pub studio_id: u8,
    pub smoothing_value: u8,
    pub max_asymmetry: u8,
    pub half_box_width: u8,
    pub black_video_threshold: u8,
    pub white_video_threshold: u8,
    pub black_video_clip_level: u8,
    pub white_video_clip_level: u8,
    pub max_black_pixels: u8,
    pub min_white_pixels: u8,
}

impl D3 {
    pub fn decode(packet: &[u8]) -> Option<D3> {
        if packet.len() != 13 || packet[0] != 0xD3 || !is_valid(packet) {
            return None;
        }
        Some(D3 {
            camera_id: packet[1],
            studio_id: packet[2],
            smoothing_value: packet[3],
            max_asymmetry: packet[4],
            half_box_width: packet[5],
            black_video_threshold: packet[6],
            white_video_threshold: packet[7],
            black_video_clip_level: packet[8],
            white_video_clip_level: packet[9],
            max_black_pixels: packet[10],
            min_white_pixels: packet[11],
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![
            0xD3,
            self.camera_id,
            self.studio_id,
            self.smoothing_value,
            self.max_asymmetry,
            self.half_box_width,
            self.black_video_threshold,
            self.white_video_threshold,
            self.black_video_clip_level,
            self.white_video_clip_level,
            self.max_black_pixels,
            self.min_white_pixels,
        ];
        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_d3_roundtrip() {
        let original = D3 {
            camera_id: 1,
            studio_id: 2,
            smoothing_value: 10,
            max_asymmetry: 20,
            half_box_width: 30,
            black_video_threshold: 40,
            white_video_threshold: 50,
            black_video_clip_level: 60,
            white_video_clip_level: 70,
            max_black_pixels: 80,
            min_white_pixels: 90,
        };
        let encoded = original.encode();
        let decoded = D3::decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }
}
