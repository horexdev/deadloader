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

/// The file with some blocks' data replaced: `(index in the table, new data)`. Every other block keeps its bytes,
/// its place in the table and its alignment; only positions and sizes in the table change.
pub fn replace_blocks(file: &[u8], replacements: &[(usize, &[u8])]) -> Result<Vec<u8>, Error> {
    let table = table_of(file)?;
    // (index in the table, start, size)
    let mut placed = Vec::with_capacity(table.count);
    for index in 0..table.count {
        let entry = table.start + index * 12;
        let start = field_target(file, entry + 4).ok_or(Error::Corrupt("block table"))?;
        let size = u32_at(file, entry + 8).ok_or(Error::Corrupt("block table"))? as usize;
        if start.checked_add(size).is_none_or(|end| end > file.len()) {
            return Err(Error::Corrupt("block outside the file"));
        }
        placed.push((index, start, size));
    }
    if replacements.iter().any(|(index, _)| *index >= table.count) {
        return Err(Error::Corrupt("no such block"));
    }
    // Blocks are written in the order they have in the file. An empty block keeps its place between its
    // neighbours without padding of its own.
    placed.sort_by_key(|&(_, start, size)| (start, size));
    let Some(&(_, first_start, _)) = placed.iter().find(|(_, _, size)| *size > 0) else {
        return Ok(file.to_vec());
    };
    if first_start < table.start + table.count * 12 {
        return Err(Error::Corrupt("block table"));
    }
    let old_end = placed
        .iter()
        .map(|&(_, start, size)| start + size)
        .max()
        .unwrap_or(first_start);

    let mut out = file
        .get(..first_start)
        .ok_or(Error::Corrupt("block outside the file"))?
        .to_vec();
    for &(index, start, size) in &placed {
        let data = replacements
            .iter()
            .find(|(i, _)| *i == index)
            .map_or(&file[start..start + size], |(_, data)| *data);
        if size > 0 {
            // As aligned as it was, up to the 16 bytes the game's tools use.
            let align = 1usize << start.trailing_zeros().min(4);
            out.resize(out.len().next_multiple_of(align), 0);
        }
        let entry = table.start + index * 12;
        let offset =
            u32::try_from(out.len() - (entry + 4)).map_err(|_| Error::TooLarge("resource"))?;
        let len = u32::try_from(data.len()).map_err(|_| Error::TooLarge("resource"))?;
        out[entry + 4..entry + 8].copy_from_slice(&offset.to_le_bytes());
        out[entry + 8..entry + 12].copy_from_slice(&len.to_le_bytes());
        out.extend_from_slice(data);
    }
    // Whatever followed the last block stays at the end.
    out.extend_from_slice(file.get(old_end..).unwrap_or_default());
    // The header starts with the file's size when the file is nothing but its blocks.
    if u32_at(file, 0) == u32::try_from(file.len()).ok() {
        let size = u32::try_from(out.len()).map_err(|_| Error::TooLarge("resource"))?;
        out[..4].copy_from_slice(&size.to_le_bytes());
    }
    Ok(out)
}

struct Table {
    start: usize,
    count: usize,
}

fn table_of(file: &[u8]) -> Result<Table, Error> {
    if u16_at(file, 4) != Some(HEADER_VERSION) {
        return Err(Error::NotAResource);
    }
    // Offsets in this format are relative to the position of the field that holds them.
    let start = field_target(file, 8).ok_or(Error::NotAResource)?;
    let count = u32_at(file, 12).ok_or(Error::NotAResource)? as usize;
    if count > MAX_BLOCKS {
        return Err(Error::TooLarge("blocks in a resource"));
    }
    if start
        .checked_add(count * 12)
        .is_none_or(|end| end > file.len())
    {
        return Err(Error::Corrupt("block table"));
    }
    Ok(Table { start, count })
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

    fn sample() -> Vec<u8> {
        testing::resource(&[
            (*b"DATA", b"first"),
            (*b"MDAT", b"old mesh"),
            (*b"PHYS", b""),
            (*b"MDAT", b"second mesh"),
            (*b"CTRL", b"last"),
        ])
    }

    fn contents(file: &[u8]) -> Vec<(String, Vec<u8>)> {
        blocks(file)
            .expect("a valid resource")
            .iter()
            .map(|b| {
                (
                    String::from_utf8_lossy(&b.kind).into_owned(),
                    b.data.to_vec(),
                )
            })
            .collect()
    }

    #[test]
    fn replaced_blocks_change_and_every_other_block_keeps_its_bytes_and_its_place() {
        let longer: &[u8] = b"a new mesh block that is much longer than the old one";
        let out = replace_blocks(&sample(), &[(3, b"x"), (1, longer)]).expect("replaced");
        let want: [(&str, &[u8]); 5] = [
            ("DATA", b"first"),
            ("MDAT", longer),
            ("PHYS", b""),
            ("MDAT", b"x"),
            ("CTRL", b"last"),
        ];
        let got = contents(&out);
        let got: Vec<(&str, &[u8])> = got
            .iter()
            .map(|(k, d)| (k.as_str(), d.as_slice()))
            .collect();
        assert_eq!(got, want);
        assert_eq!(
            u32_at(&out, 0),
            Some(out.len() as u32),
            "the size in the header follows"
        );
    }

    #[test]
    fn replacing_nothing_or_with_the_same_bytes_gives_the_same_file() {
        let file = sample();
        assert_eq!(replace_blocks(&file, &[]).expect("unchanged"), file);
        assert_eq!(
            replace_blocks(&file, &[(1, b"old mesh")]).expect("unchanged"),
            file
        );
    }

    #[test]
    fn blocks_stay_aligned_the_way_they_were() {
        // The game's tools start blocks on multiples of 16 (some on 8), with padding between them.
        let mut file = testing::resource(&[(*b"DATA", b""), (*b"MDAT", b""), (*b"CTRL", b"")]);
        let table = 16;
        let mut place = |file: &mut Vec<u8>, index: usize, data: &[u8], align: usize| {
            while !file.len().is_multiple_of(align) {
                file.push(0xEE);
            }
            let field = table + index * 12 + 4;
            let offset = (file.len() - field) as u32;
            file[field..field + 4].copy_from_slice(&offset.to_le_bytes());
            file[field + 4..field + 8].copy_from_slice(&(data.len() as u32).to_le_bytes());
            file.extend_from_slice(data);
        };
        place(&mut file, 0, b"data!", 16);
        place(&mut file, 1, b"mesh", 16);
        place(&mut file, 2, b"control", 8);
        let size = file.len() as u32;
        file[..4].copy_from_slice(&size.to_le_bytes());

        let out = replace_blocks(&file, &[(1, b"a mesh of another length")]).expect("replaced");
        let starts: Vec<usize> = blocks(&out)
            .expect("a valid resource")
            .iter()
            .map(|b| b.data.as_ptr() as usize - out.as_ptr() as usize)
            .collect();
        assert_eq!(starts[0] % 16, 0);
        assert_eq!(starts[1] % 16, 0);
        assert_eq!(starts[2] % 8, 0);
        assert!(
            starts[0] < starts[1] && starts[1] < starts[2],
            "the order in the file is kept"
        );
        let got = contents(&out);
        assert_eq!(got[0].1, b"data!");
        assert_eq!(got[1].1, b"a mesh of another length");
        assert_eq!(got[2].1, b"control");
    }

    #[test]
    fn a_block_that_is_not_in_the_table_cannot_be_replaced() {
        assert_eq!(
            replace_blocks(&sample(), &[(5, b"x")]),
            Err(Error::Corrupt("no such block"))
        );
        assert_eq!(
            replace_blocks(b"not a resource", &[]),
            Err(Error::NotAResource)
        );
    }

    #[test]
    fn no_prefix_of_a_file_panics() {
        let file = testing::resource(&[(*b"DATA", b"first"), (*b"MDAT", b"second")]);
        for len in 0..file.len() {
            let _ = blocks(&file[..len]);
        }
    }
}
