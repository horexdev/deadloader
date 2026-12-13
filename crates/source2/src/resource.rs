//! The container of a compiled resource (`.vmdl_c`, `.vmat_c`, …): a short header and a table of named blocks.

use crate::{Error, u16_at, u32_at};

/// The only header version the game has used for these files.
const HEADER_VERSION: u16 = 12;
/// Real models have a few dozen blocks.
pub const MAX_BLOCKS: usize = 4096;

/// One block of a resource: its four-letter kind (`MDAT`, `DATA`, …) and its bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block<'a> {
    pub kind: [u8; 4],
    pub data: &'a [u8],
}

/// The blocks of a resource file, in the order of its table.
pub fn blocks(file: &[u8]) -> Result<Vec<Block<'_>>, Error> {
    if u16_at(file, 4) != Some(HEADER_VERSION) {
        return Err(Error::NotAResource);
    }
    // Offsets in this format are relative to the position of the field that holds them.
    let table = field_target(file, 8).ok_or(Error::NotAResource)?;
    let count = u32_at(file, 12).ok_or(Error::NotAResource)? as usize;
    if count > MAX_BLOCKS {
        return Err(Error::TooLarge("blocks in a resource"));
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let entry = table + i * 12;
        let kind = file
            .get(entry..entry + 4)
            .ok_or(Error::Corrupt("block table"))?;
        let start = field_target(file, entry + 4).ok_or(Error::Corrupt("block table"))?;
        let size = u32_at(file, entry + 8).ok_or(Error::Corrupt("block table"))? as usize;
        let data = start
            .checked_add(size)
            .and_then(|end| file.get(start..end))
            .ok_or(Error::Corrupt("block outside the file"))?;
        out.push(Block {
            kind: [kind[0], kind[1], kind[2], kind[3]],
            data,
        });
    }
    Ok(out)
}

/// Where the offset stored at `pos` points to.
fn field_target(file: &[u8], pos: usize) -> Option<usize> {
    pos.checked_add(u32_at(file, pos)? as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    #[test]
    fn blocks_come_back_in_table_order_with_their_bytes() {
        let file =
            testing::resource(&[(*b"DATA", b"first"), (*b"MDAT", b""), (*b"MDAT", b"third!")]);
        let blocks = blocks(&file).expect("a valid resource");
        let seen: Vec<(&[u8], &[u8])> = blocks.iter().map(|b| (&b.kind[..], b.data)).collect();
        assert_eq!(
            seen,
            [
                (&b"DATA"[..], &b"first"[..]),
                (&b"MDAT"[..], &b""[..]),
                (&b"MDAT"[..], &b"third!"[..])
            ]
        );
    }

    #[test]
    fn a_file_with_no_blocks_is_an_empty_list() {
        assert_eq!(
            blocks(&testing::resource(&[])).expect("a valid resource"),
            []
        );
    }

    #[test]
    fn other_files_are_not_resources() {
        assert_eq!(blocks(b""), Err(Error::NotAResource));
        assert_eq!(
            blocks(b"PK\x03\x04 a zip archive, not a model"),
            Err(Error::NotAResource)
        );
        let mut file = testing::resource(&[(*b"DATA", b"x")]);
        file[4] = 11;
        assert_eq!(blocks(&file), Err(Error::NotAResource));
    }

    #[test]
    fn a_block_that_ends_after_the_file_is_damage() {
        let mut file = testing::resource(&[(*b"DATA", b"12345678")]);
        file.truncate(file.len() - 1);
        assert_eq!(blocks(&file), Err(Error::Corrupt("block outside the file")));
    }

    #[test]
    fn a_table_that_ends_after_the_file_is_damage() {
        let mut file = testing::resource(&[(*b"DATA", b"")]);
        file[12] = 2;
        assert_eq!(blocks(&file), Err(Error::Corrupt("block table")));
    }

    #[test]
    fn an_absurd_block_count_is_refused_before_anything_is_allocated() {
        let mut file = testing::resource(&[]);
        file[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(blocks(&file), Err(Error::TooLarge("blocks in a resource")));
    }

    #[test]
    fn no_prefix_of_a_file_panics() {
        let file = testing::resource(&[(*b"DATA", b"first"), (*b"MDAT", b"second")]);
        for len in 0..file.len() {
            let _ = blocks(&file[..len]);
        }
    }
}
