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

use std::slice;
use libc::{c_uchar, size_t};
use paste::paste;

// Internal Rust-native decoding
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
        0xD0 => d0::D0::decode(packet).map(DecodedMessage::D0).ok_or_else(|| "Failed to decode D0".into()),
        0xD1 => d1::D1::decode(packet).map(DecodedMessage::D1).ok_or_else(|| "Failed to decode D1".into()),
        0xD2 => d2::D2::decode(packet).map(DecodedMessage::D2).ok_or_else(|| "Failed to decode D2".into()),
        0xD3 => d3::D3::decode(packet).map(DecodedMessage::D3).ok_or_else(|| "Failed to decode D3".into()),
        0xD4 | 0xD5 => d4::D4::decode(packet).map(DecodedMessage::D4).ok_or_else(|| "Failed to decode D4/D5".into()),
        0xD6 | 0xD7 => d6::D6::decode(packet).map(DecodedMessage::D6).ok_or_else(|| "Failed to decode D6/D7".into()),
        0xD8 => d8::D8::decode(packet).map(DecodedMessage::D8).ok_or_else(|| "Failed to decode D8".into()),
        0xD9 => d9::D9::decode(packet).map(DecodedMessage::D9).ok_or_else(|| "Failed to decode D9".into()),
        0xDA => da::DA::decode(packet).map(DecodedMessage::DA).ok_or_else(|| "Failed to decode DA".into()),
        0xDB => db::DB::decode(packet).map(DecodedMessage::DB).ok_or_else(|| "Failed to decode DB".into()),
        0xA2 => a2::A2::decode(packet).map(DecodedMessage::A2).ok_or_else(|| "Failed to decode A2".into()),
        0xA4 => a4::A4::decode(packet).map(DecodedMessage::A4).ok_or_else(|| "Failed to decode A4".into()),
        _ => Err(format!("Unknown message type: 0x{:X}", message_type)),
    }
}

// FFI Layer for C# / Unity (No Unions)

macro_rules! ffi_fn {
    ($name:ident, $type:ty) => {
        paste! {
            #[unsafe(no_mangle)]
            pub extern "C" fn [<decode_ $name>](packet_ptr: *const c_uchar, packet_len: size_t) -> *mut $type {
                if packet_ptr.is_null() {
                    return std::ptr::null_mut();
                }
                let packet = unsafe { slice::from_raw_parts(packet_ptr, packet_len) };
                if let Some(decoded) = <$type>::decode(packet) {
                    Box::into_raw(Box::new(decoded))
                } else {
                    std::ptr::null_mut()
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<free_ $name>](ptr: *mut $type) {
                if !ptr.is_null() {
                    unsafe {
                        let _ = Box::from_raw(ptr);
                    }
                }
            }
        }
    };
}

// Generate FFI functions for each message type
ffi_fn!(d0, d0::D0);
ffi_fn!(d1, d1::D1);
ffi_fn!(d2, d2::D2);
ffi_fn!(d3, d3::D3);
ffi_fn!(d4, d4::D4);
ffi_fn!(d6, d6::D6);
ffi_fn!(d8, d8::D8);
ffi_fn!(d9, d9::D9);
ffi_fn!(da, da::DA);
ffi_fn!(db, db::DB);
ffi_fn!(a2, a2::A2);
ffi_fn!(a4, a4::A4);


#[repr(C)]
pub struct ByteArray {
    pub ptr: *mut c_uchar,
    pub len: size_t,
}

#[unsafe(no_mangle)]
pub extern "C" fn free_byte_array(ptr: *mut ByteArray) {
    if !ptr.is_null() {
        unsafe {
            let byte_array = Box::from_raw(ptr);
            // Reconstruct the Vec from the raw parts to deallocate it
            let _ = Vec::from_raw_parts(byte_array.ptr, byte_array.len, byte_array.len);
        }
    }
}

macro_rules! ffi_encode_fn {
    ($name:ident, $type:ty) => {
        paste! {
            #[unsafe(no_mangle)]
            pub extern "C" fn [<encode_ $name>](ptr: *const $type) -> *mut ByteArray {
                if ptr.is_null() {
                    return std::ptr::null_mut();
                }
                let rust_struct = unsafe { &*ptr };
                let mut vec = rust_struct.encode().into_boxed_slice();
                let byte_array = Box::new(ByteArray {
                    ptr: vec.as_mut_ptr(),
                    len: vec.len(),
                });
                std::mem::forget(vec);
                Box::into_raw(byte_array)
            }
        }
    };
}

// Generate FFI encode functions for each message type
ffi_encode_fn!(d0, d0::D0);
ffi_encode_fn!(d1, d1::D1);
ffi_encode_fn!(d2, d2::D2);
ffi_encode_fn!(d3, d3::D3);
ffi_encode_fn!(d4, d4::D4);
ffi_encode_fn!(d6, d6::D6);
ffi_encode_fn!(d8, d8::D8);
ffi_encode_fn!(d9, d9::D9);
ffi_encode_fn!(da, da::DA);
ffi_encode_fn!(db, db::DB);
ffi_encode_fn!(a2, a2::A2);
ffi_encode_fn!(a4, a4::A4);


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
