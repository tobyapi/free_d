use byteorder::{BigEndian, ByteOrder};
use crate::checksum::*;

#[repr(C)]
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct D2 {
    pub camera_id: u8,
    pub switch_settings: u8,
    pub led_indications: u8,
    pub system_status: u8,
    pub cpu_fw_version: u8, // BCD format
    pub pld_fw_version: u8, // BCD format
    pub dsp_sw_version: u8, // BCD format
    pub dsp_status: i8,
    pub targets_seen: u8,
    pub targets_identified: u8,
    pub targets_used: u8,
    pub rms_error: u32, // 24-bit value
}

impl D2 {
    pub fn decode(packet: &[u8]) -> Option<D2> {
        if packet.len() < 15 || packet[0] != 0xD2 {
            return None;
        }
        Some(D2 {
            camera_id: packet[1],
            switch_settings: packet[2],
            led_indications: packet[3],
            system_status: packet[4],
            cpu_fw_version: packet[5],
            pld_fw_version: packet[6],
            dsp_sw_version: packet[7],
            dsp_status: packet[8] as i8,
            targets_seen: packet[9],
            targets_identified: packet[10],
            targets_used: packet[11],
            rms_error: BigEndian::read_uint(&packet[12..15], 3) as u32,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut packet = vec![
            0xD2,
            self.camera_id,
            self.switch_settings,
            self.led_indications,
            self.system_status,
            self.cpu_fw_version,
            self.pld_fw_version,
            self.dsp_sw_version,
            self.dsp_status as u8,
            self.targets_seen,
            self.targets_identified,
            self.targets_used,
        ];
        let mut rms_bytes = [0u8; 3];
        BigEndian::write_uint(&mut rms_bytes, self.rms_error as u64, 3);
        packet.extend_from_slice(&rms_bytes);

        let checksum = calc_checksum(&packet);
        packet.push(checksum);
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d2_roundtrip() {
        let original = D2 {
            camera_id: 5,
            switch_settings: 0b1010_1010,
            led_indications: 0b0101_0101,
            system_status: 0, // System normal
            cpu_fw_version: 0x12, // 1.2
            pld_fw_version: 0x34, // 3.4
            dsp_sw_version: 0x56, // 5.6
            dsp_status: 5, // 5 iterations
            targets_seen: 20,
            targets_identified: 18,
            targets_used: 18,
            rms_error: 12345, // some pixel value
        };

        let encoded_packet = original.encode();
        let decoded = D2::decode(&encoded_packet).unwrap();
        assert_eq!(original, decoded);
    }
}
