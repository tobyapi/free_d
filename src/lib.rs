pub mod checksum;
pub mod d0;
pub mod d1;
pub mod d2;
pub mod d3;
pub mod d4;
pub mod d6;
pub mod d8;
pub mod d9;
pub mod da;
pub mod db;
pub mod a2;
pub mod a4;

#[derive(Debug, PartialEq)]
pub enum DecodedMessage {
    D0(d0::D0),
    D1(d1::D1),
    D2(d2::D2),
    D3(d3::D3),
    D4(d4::D4),
    D6(d6::D6),
    D8(d8::D8),
    D9(d9::D9),
    DA(da::DA),
    DB(db::DB),
    A2(a2::A2),
    A4(a4::A4),
}

pub fn decode_packet(packet: &[u8]) -> Result<DecodedMessage, String> {
    if packet.is_empty() {
        return Err("Packet is empty".to_string());
    }

    let message_type = packet[0];

    match message_type {
        0xD0 => {
            if let Some(d0_struct) = d0::D0::decode(packet) {
                Ok(DecodedMessage::D0(d0_struct))
            } else {
                Err("Failed to decode D0 packet".to_string())
            }
        }
        0xD1 => {
            if let Some(d1_struct) = d1::D1::decode(packet) {
                Ok(DecodedMessage::D1(d1_struct))
            } else {
                Err("Failed to decode D1 packet".to_string())
            }
        }
        0xD2 => {
            if let Some(d2_struct) = d2::D2::decode(packet) {
                Ok(DecodedMessage::D2(d2_struct))
            } else {
                Err("Failed to decode D2 packet".to_string())
            }
        }
        0xD3 => {
            if let Some(d3_struct) = d3::D3::decode(packet) {
                Ok(DecodedMessage::D3(d3_struct))
            } else {
                Err("Failed to decode D3 packet".to_string())
            }
        }
        0xD4 | 0xD5 => {
            if let Some(d4_struct) = d4::D4::decode(packet) {
                Ok(DecodedMessage::D4(d4_struct))
            } else {
                Err("Failed to decode D4/D5 packet".to_string())
            }
        }
        0xD6 | 0xD7 => {
            if let Some(d6_struct) = d6::D6::decode(packet) {
                Ok(DecodedMessage::D6(d6_struct))
            } else {
                Err("Failed to decode D6/D7 packet".to_string())
            }
        }
        0xD8 => {
            if let Some(d8_struct) = d8::D8::decode(packet) {
                Ok(DecodedMessage::D8(d8_struct))
            } else {
                Err("Failed to decode D8 packet".to_string())
            }
        }
        0xD9 => {
            if let Some(d9_struct) = d9::D9::decode(packet) {
                Ok(DecodedMessage::D9(d9_struct))
            } else {
                Err("Failed to decode D9 packet".to_string())
            }
        }
        0xDA => {
            if let Some(da_struct) = da::DA::decode(packet) {
                Ok(DecodedMessage::DA(da_struct))
            } else {
                Err("Failed to decode DA packet".to_string())
            }
        }
        0xDB => {
            if let Some(db_struct) = db::DB::decode(packet) {
                Ok(DecodedMessage::DB(db_struct))
            } else {
                Err("Failed to decode DB packet".to_string())
            }
        }
        0xA2 => {
            if let Some(a2_struct) = a2::A2::decode(packet) {
                Ok(DecodedMessage::A2(a2_struct))
            } else {
                Err("Failed to decode A2 packet".to_string())
            }
        }
        0xA4 => {
            if let Some(a4_struct) = a4::A4::decode(packet) {
                Ok(DecodedMessage::A4(a4_struct))
            } else {
                Err("Failed to decode A4 packet".to_string())
            }
        }
        _ => Err(format!("Unknown message type: 0x{:X}", message_type)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checksum::*;
    use d0::D0;
    use d1::D1;

    #[test]
    fn test_checksum() {
        let data = vec![0x01, 0x02, 0x03];
        // 0x40 - 1 - 2 - 3 = 0x3A
        assert_eq!(calc_checksum(&data), 0x3A);
    }

    #[test]
    fn test_decode_packet_d0() {
        let d0_packet = D0 { camera_id: 1, command: 10 }.encode();
        let decoded = decode_packet(&d0_packet).unwrap();
        assert_eq!(decoded, DecodedMessage::D0(D0 { camera_id: 1, command: 10 }));
    }

    #[test]
    fn test_decode_packet_d1() {
        let d1_packet = D1 {
            camera_id: 5,
            pan: -5.0,
            tilt: 3.0,
            roll: 0.1,
            x: 100.0,
            y: -200.0,
            z: 50.0,
            zoom: 1000,
            focus: 2000,
            spare: 1,
        }.encode();
        let decoded = decode_packet(&d1_packet).unwrap();
        // Cannot directly compare DecodedMessage::D1(D1) due to float precision.
        // Instead, check if it's the correct variant and then compare fields.
        if let DecodedMessage::D1(d1_decoded) = decoded {
            let original = D1 {
                camera_id: 5,
                pan: -5.0,
                tilt: 3.0,
                roll: 0.1,
                x: 100.0,
                y: -200.0,
                z: 50.0,
                zoom: 1000,
                focus: 2000,
                spare: 1,
            };
            assert_eq!(original.camera_id, d1_decoded.camera_id);
            assert!((original.pan - d1_decoded.pan).abs() < 1e-4);
            assert!((original.tilt - d1_decoded.tilt).abs() < 1e-4);
            assert!((original.roll - d1_decoded.roll).abs() < 1e-4);
            assert!((original.x - d1_decoded.x).abs() < 1e-2);
            assert!((original.y - d1_decoded.y).abs() < 1e-2);
            assert!((original.z - d1_decoded.z).abs() < 1e-2);
            assert_eq!(original.zoom, d1_decoded.zoom);
            assert_eq!(original.focus, d1_decoded.focus);
            assert_eq!(original.spare, d1_decoded.spare);
        } else {
            panic!("Decoded message is not D1 variant");
        }
    }

    #[test]
    fn test_decode_packet_unknown_type() {
        let unknown_packet = vec![0xFF, 1, 2, 3];
        let result = decode_packet(&unknown_packet);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Unknown message type: 0xFF");
    }
}
