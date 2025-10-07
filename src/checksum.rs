pub fn is_valid(packet: &[u8]) -> bool {
    if packet.is_empty() {
        return false;
    }
    let (checksum, data) = packet.split_last().unwrap();
    calc_checksum(data) == *checksum
}

pub fn calc_checksum(data: &[u8]) -> u8 {
    let mut sum: i32 = 0x40;
    for &e in data {
        sum -= e as i32;
    }
    (sum & 0xff) as u8
}
