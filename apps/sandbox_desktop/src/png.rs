//! A picture as a PNG file, not compressed (PNG specification, W3C, third edition; the
//! "stored" blocks of RFC 1951 inside the zlib frame of RFC 1950). It saves a dependency.

/// The PNG file of `width` by `height` pixels, four bytes each (red, green, blue, alpha),
/// rows from the top.
pub fn encode(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let row = width as usize * 4;
    assert_eq!(rgba.len(), row * height as usize, "four bytes a pixel");
    // Every row begins with the number of its filter: 0, none.
    let mut raw = Vec::with_capacity(rgba.len() + height as usize);
    for line in rgba.chunks_exact(row) {
        raw.push(0);
        raw.extend_from_slice(line);
    }

    let mut packed = vec![0x78, 0x01];
    let blocks = raw.chunks(0xffff);
    let last = blocks.len().saturating_sub(1);
    for (number, block) in blocks.enumerate() {
        let length = block.len() as u16;
        packed.push(u8::from(number == last));
        packed.extend_from_slice(&length.to_le_bytes());
        packed.extend_from_slice(&(!length).to_le_bytes());
        packed.extend_from_slice(block);
    }
    packed.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    // 8 bits a channel, colour with alpha, and the only methods there are.
    header.extend_from_slice(&[8, 6, 0, 0, 0]);

    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut file, b"IHDR", &header);
    chunk(&mut file, b"IDAT", &packed);
    chunk(&mut file, b"IEND", &[]);
    file
}

fn chunk(file: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    file.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = file.len();
    file.extend_from_slice(name);
    file.extend_from_slice(data);
    let check = crc32(&file[start..]);
    file.extend_from_slice(&check.to_be_bytes());
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg())
        })
    })
}

fn adler32(bytes: &[u8]) -> u32 {
    let (a, b) = bytes.iter().fold((1u32, 0u32), |(a, b), byte| {
        let a = (a + u32::from(*byte)) % 65521;
        (a, (b + a) % 65521)
    });
    b << 16 | a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_sums_are_the_published_ones() {
        // The check value of CRC-32/ISO-HDLC, and the example of the Adler-32 article.
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
    }

    #[test]
    fn a_picture_comes_out_as_it_went_in() {
        // Large enough for more than one stored block.
        let (width, height) = (150u32, 120u32);
        let rgba: Vec<u8> = (0..width * height * 4)
            .map(|k| (k * 7 % 251) as u8)
            .collect();
        let file = encode(width, height, &rgba);
        assert_eq!(&file[..8], b"\x89PNG\r\n\x1a\n");
        let mut at = 8;
        let mut names = Vec::new();
        let mut packed = Vec::new();
        while at < file.len() {
            let word = |at: usize| u32::from_be_bytes(file[at..at + 4].try_into().expect("four"));
            let length = word(at) as usize;
            let name = &file[at + 4..at + 8];
            let data = &file[at + 8..at + 8 + length];
            assert_eq!(word(at + 8 + length), crc32(&file[at + 4..at + 8 + length]));
            if name == b"IDAT" {
                packed = data.to_vec();
            }
            names.push(name.to_vec());
            at += 12 + length;
        }
        assert_eq!(names, [b"IHDR", b"IDAT", b"IEND"]);
        // The stored blocks, one after the other.
        let (mut raw, mut at) = (Vec::new(), 2);
        loop {
            let is_last = packed[at] == 1;
            let length = usize::from(u16::from_le_bytes([packed[at + 1], packed[at + 2]]));
            raw.extend_from_slice(&packed[at + 5..at + 5 + length]);
            at += 5 + length;
            if is_last {
                break;
            }
        }
        assert_eq!(packed[at..], adler32(&raw).to_be_bytes());
        let pixels: Vec<u8> = raw
            .chunks(width as usize * 4 + 1)
            .flat_map(|row| row[1..].to_vec())
            .collect();
        assert_eq!(pixels, rgba);
    }
}
