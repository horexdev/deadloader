//! LZ4 block decoding (the raw block format, no frame), which is how the game compresses KeyValues3 buffers.

use crate::Error;

/// Decodes `src` until exactly `expected` bytes are out. Input after that point is ignored: in older KeyValues3
/// versions other compressed data follows the buffer with no length of its own.
pub(crate) fn decompress(src: &[u8], expected: usize) -> Result<Vec<u8>, Error> {
    // One input byte yields at most 255 output bytes, so a small input cannot make us reserve a huge buffer.
    let mut out = Vec::with_capacity(expected.min(src.len().saturating_mul(255)));
    let mut pos = 0;
    while out.len() < expected {
        let token = *src
            .get(pos)
            .ok_or(Error::Corrupt("compressed data ends early"))?;
        pos += 1;

        let literals = length(src, &mut pos, usize::from(token >> 4))?;
        let end = pos
            .checked_add(literals)
            .filter(|&end| end <= src.len())
            .ok_or(Error::Corrupt("compressed data ends early"))?;
        if literals > expected - out.len() {
            return Err(Error::Corrupt("compressed data is longer than declared"));
        }
        out.extend_from_slice(&src[pos..end]);
        pos = end;
        if out.len() == expected {
            break;
        }

        let offset = match src.get(pos..pos + 2) {
            Some(b) => usize::from(u16::from_le_bytes([b[0], b[1]])),
            None => return Err(Error::Corrupt("compressed data ends early")),
        };
        pos += 2;
        if offset == 0 || offset > out.len() {
            return Err(Error::Corrupt("compressed data points outside itself"));
        }
        let matched = length(src, &mut pos, usize::from(token & 0x0F))?
            .checked_add(4)
            .ok_or(Error::Corrupt("compressed data is longer than declared"))?;
        if matched > expected - out.len() {
            return Err(Error::Corrupt("compressed data is longer than declared"));
        }
        // The match may overlap what it writes (that is how runs are stored), so it is copied byte by byte.
        let start = out.len() - offset;
        for i in 0..matched {
            out.push(out[start + i]);
        }
    }
    Ok(out)
}

/// A length that starts in four bits of the token and, when those are all set, goes on in the following bytes.
fn length(src: &[u8], pos: &mut usize, nibble: usize) -> Result<usize, Error> {
    let mut len = nibble;
    if nibble == 15 {
        loop {
            let byte = *src
                .get(*pos)
                .ok_or(Error::Corrupt("compressed data ends early"))?;
            *pos += 1;
            len = len
                .checked_add(usize::from(byte))
                .ok_or(Error::Corrupt("compressed data is longer than declared"))?;
            if byte != 255 {
                break;
            }
        }
    }
    Ok(len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    #[test]
    fn literals_only() {
        assert_eq!(
            decompress(&[0x50, b'h', b'e', b'l', b'l', b'o'], 5).expect("a valid block"),
            b"hello"
        );
    }

    #[test]
    fn nothing_expected_reads_nothing() {
        assert_eq!(decompress(&[], 0).expect("a valid block"), b"");
    }

    #[test]
    fn a_match_copies_earlier_output() {
        // "abcd", then 4 bytes from 4 back, then the literal "!".
        let src = [0x40, b'a', b'b', b'c', b'd', 4, 0, 0x10, b'!'];
        assert_eq!(decompress(&src, 9).expect("a valid block"), b"abcdabcd!");
    }

    #[test]
    fn an_overlapping_match_repeats_a_run() {
        // "x", then 9 bytes from 1 back: the run "xxxxxxxxxx".
        let src = [0x15, b'x', 1, 0];
        assert_eq!(decompress(&src, 10).expect("a valid block"), b"xxxxxxxxxx");
    }

    #[test]
    fn long_lengths_continue_in_extra_bytes() {
        let data: Vec<u8> = (0..700u32).map(|i| (i % 251) as u8).collect();
        assert_eq!(
            decompress(&testing::lz4_literals(&data), data.len()).expect("a valid block"),
            data
        );
        // A 300-byte run: 1 literal, then a match of 4 + 15 + 255 + 25 = 299.
        let src = [0x1F, b'z', 1, 0, 255, 25];
        assert_eq!(
            decompress(&src, 300).expect("a valid block"),
            vec![b'z'; 300]
        );
    }

    #[test]
    fn input_after_the_expected_size_is_ignored() {
        let src = [0x20, b'o', b'k', 0xFF, 0xFF, 0xFF];
        assert_eq!(decompress(&src, 2).expect("a valid block"), b"ok");
    }

    #[test]
    fn damaged_input_is_an_error() {
        let early = Error::Corrupt("compressed data ends early");
        let outside = Error::Corrupt("compressed data points outside itself");
        let longer = Error::Corrupt("compressed data is longer than declared");
        assert_eq!(decompress(&[], 1), Err(early));
        assert_eq!(decompress(&[0x50, b'h', b'e'], 5), Err(early));
        assert_eq!(decompress(&[0x10, b'a', 1], 9), Err(early));
        assert_eq!(decompress(&[0xF0, 255, 255], 600), Err(early));
        assert_eq!(decompress(&[0x10, b'a', 0, 0], 9), Err(outside));
        assert_eq!(decompress(&[0x10, b'a', 2, 0], 9), Err(outside));
        assert_eq!(
            decompress(&[0x50, b'h', b'e', b'l', b'l', b'o'], 4),
            Err(longer)
        );
        assert_eq!(decompress(&[0x15, b'x', 1, 0], 9), Err(longer));
    }

    #[test]
    fn a_huge_declared_size_with_a_tiny_input_fails_without_reserving_it() {
        assert_eq!(
            decompress(&[0x10, b'a'], usize::MAX),
            Err(Error::Corrupt("compressed data ends early"))
        );
    }
}
