//! Reading the directory (file index) of Valve VPK packages, versions 1 and 2.
//!
//! [`read_index`] reads only the header and the directory tree, never file data, so it is cheap even for large
//! packages; conflict, part and variant detection work from it: the path and CRC32 of every file inside.
//! [`read_entry`] reads one file's data, for the few checks that have to look inside a model.

use std::io::{self, Read, Seek, SeekFrom};

pub const SIGNATURE: u32 = 0x55AA_1234;
/// Archive index meaning "the data follows the tree inside the `_dir.vpk` itself" (all single-file mods).
pub const DIR_ARCHIVE: u16 = 0x7FFF;
/// Far above any real mod's directory; stops a forged header from making us read or allocate gigabytes.
pub const MAX_TREE_SIZE: u32 = 64 * 1024 * 1024;

const ENTRY_TERMINATOR: u16 = 0xFFFF;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub version: u32,
    pub entries: Vec<Entry>,
    /// Where file data starts in the `_dir.vpk`: right after the header and the tree.
    pub data_start: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// `dir/name.ext` with forward slashes, as the game sees it.
    pub path: String,
    pub crc32: u32,
    pub preload_len: u16,
    pub archive_index: u16,
    pub offset: u32,
    pub length: u32,
}

impl Entry {
    pub fn in_dir_file(&self) -> bool {
        self.archive_index == DIR_ARCHIVE
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VpkError {
    NotAVpk,
    UnsupportedVersion(u32),
    /// The file ends before the directory it declares.
    Truncated,
    TreeTooLarge,
    /// The directory is complete but its structure is broken.
    Corrupt,
    InvalidName,
    /// The entry's data is in a numbered part (`_000.vpk`), not in this file.
    InAnotherFile,
    /// Part of the entry's data is stored inside the directory tree, which this reader does not keep.
    Preloaded,
    /// The entry is over the size the caller is willing to read.
    EntryTooLarge,
    /// The entry's data does not match the checksum in the directory.
    ChecksumMismatch,
    /// A file that was to be replaced is not in the VPK.
    NoSuchEntry,
    Io(io::ErrorKind),
}

impl std::fmt::Display for VpkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAVpk => f.write_str("not a VPK file"),
            Self::UnsupportedVersion(v) => write!(f, "VPK version {v} is not supported"),
            Self::Truncated => f.write_str("the VPK file is cut off"),
            Self::TreeTooLarge => f.write_str("the VPK directory is implausibly large"),
            Self::Corrupt => f.write_str("the VPK directory is damaged"),
            Self::InvalidName => f.write_str("the VPK contains a file name that is not valid text"),
            Self::InAnotherFile => f.write_str("the file's data is in another part of the VPK"),
            Self::Preloaded => {
                f.write_str("the file's data is split in a way that is not supported")
            }
            Self::EntryTooLarge => f.write_str("the file inside the VPK is implausibly large"),
            Self::ChecksumMismatch => f.write_str("the file inside the VPK is damaged"),
            Self::NoSuchEntry => f.write_str("the VPK has no such file"),
            Self::Io(kind) => write!(f, "reading the VPK failed: {kind}"),
        }
    }
}

impl std::error::Error for VpkError {}

fn io_error(e: io::Error) -> VpkError {
    match e.kind() {
        io::ErrorKind::UnexpectedEof => VpkError::Truncated,
        kind => VpkError::Io(kind),
    }
}

/// Reads the header and directory tree from the start of a `_dir.vpk`.
pub fn read_index(r: &mut impl Read) -> Result<Index, VpkError> {
    let mut sig = [0u8; 4];
    r.read_exact(&mut sig).map_err(|e| match e.kind() {
        io::ErrorKind::UnexpectedEof => VpkError::NotAVpk,
        kind => VpkError::Io(kind),
    })?;
    if u32::from_le_bytes(sig) != SIGNATURE {
        return Err(VpkError::NotAVpk);
    }
    let version = read_u32(r)?;
    let tree_size = read_u32(r)?;
    let header_len: u64 = match version {
        1 => 12,
        2 => {
            let mut rest = [0u8; 16];
            r.read_exact(&mut rest).map_err(io_error)?;
            28
        }
        v => return Err(VpkError::UnsupportedVersion(v)),
    };
    if tree_size > MAX_TREE_SIZE {
        return Err(VpkError::TreeTooLarge);
    }
    let mut tree = Vec::new();
    r.take(u64::from(tree_size))
        .read_to_end(&mut tree)
        .map_err(io_error)?;
    if tree.len() != tree_size as usize {
        return Err(VpkError::Truncated);
    }
    Ok(Index {
        version,
        entries: parse_tree(&tree)?,
        data_start: header_len + u64::from(tree_size),
    })
}

/// Reads the data of one entry of a `_dir.vpk` that holds its own data (every single-file mod) and checks it
/// against the directory's CRC32. Nothing is read when the entry is larger than `max_len`.
pub fn read_entry<R: Read + Seek>(
    r: &mut R,
    index: &Index,
    entry: &Entry,
    max_len: u32,
) -> Result<Vec<u8>, VpkError> {
    if !entry.in_dir_file() {
        return Err(VpkError::InAnotherFile);
    }
    if entry.preload_len != 0 {
        return Err(VpkError::Preloaded);
    }
    if entry.length > max_len {
        return Err(VpkError::EntryTooLarge);
    }
    r.seek(SeekFrom::Start(index.data_start + u64::from(entry.offset)))
        .map_err(io_error)?;
    // The length comes from the file, so the buffer grows with what is really there instead of being reserved.
    let mut data = Vec::new();
    r.take(u64::from(entry.length))
        .read_to_end(&mut data)
        .map_err(io_error)?;
    if data.len() != entry.length as usize {
        return Err(VpkError::Truncated);
    }
    if crc32(&data) != entry.crc32 {
        return Err(VpkError::ChecksumMismatch);
    }
    Ok(data)
}

/// Reads one entry of the package whose directory file is at `dir_file`, wherever its data is: in the directory
/// file itself or in a numbered part next to it (`pak01_dir.vpk` → `pak01_007.vpk`), which is how the game's own
/// packages are stored. Checked against the directory's CRC32 like [`read_entry`].
pub fn read_entry_at(
    dir_file: &std::path::Path,
    index: &Index,
    entry: &Entry,
    max_len: u32,
) -> Result<Vec<u8>, VpkError> {
    let open =
        |path: &std::path::Path| std::fs::File::open(path).map_err(|e| VpkError::Io(e.kind()));
    if entry.in_dir_file() {
        return read_entry(&mut open(dir_file)?, index, entry, max_len);
    }
    if entry.preload_len != 0 {
        return Err(VpkError::Preloaded);
    }
    if entry.length > max_len {
        return Err(VpkError::EntryTooLarge);
    }
    let name = dir_file
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_suffix("_dir.vpk"))
        .ok_or(VpkError::InAnotherFile)?;
    let part = dir_file.with_file_name(format!("{name}_{:03}.vpk", entry.archive_index));
    let mut file = open(&part)?;
    // In a part the offset counts from the start of the file.
    file.seek(SeekFrom::Start(u64::from(entry.offset)))
        .map_err(io_error)?;
    let mut data = Vec::new();
    file.take(u64::from(entry.length))
        .read_to_end(&mut data)
        .map_err(io_error)?;
    if data.len() != entry.length as usize {
        return Err(VpkError::Truncated);
    }
    if crc32(&data) != entry.crc32 {
        return Err(VpkError::ChecksumMismatch);
    }
    Ok(data)
}

/// Writes a copy of a single-file VPK to `out` with the data of some of its files replaced: `(path, new data)`.
/// Every other file keeps its bytes; offsets, lengths and checksums in the directory follow, and so do the
/// package's own MD5 checksums when it carries them. A signature, if there was one, is dropped: it would no longer
/// be valid.
pub fn rewrite<R: Read + Seek, W: io::Write>(
    r: &mut R,
    replacements: &[(&str, &[u8])],
    out: &mut W,
) -> Result<(), VpkError> {
    use md5::{Digest, Md5};

    r.seek(SeekFrom::Start(0)).map_err(io_error)?;
    let mut head = [0u8; 12];
    r.read_exact(&mut head).map_err(|e| match e.kind() {
        io::ErrorKind::UnexpectedEof => VpkError::NotAVpk,
        kind => VpkError::Io(kind),
    })?;
    let word = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    if word(0) != SIGNATURE {
        return Err(VpkError::NotAVpk);
    }
    let (version, tree_size) = (word(4), word(8));
    // Version 2 says how long its data and its checksum sections are.
    let (header_len, with_sums): (u64, bool) = match version {
        1 => (12, false),
        2 => {
            let mut rest = [0u8; 16];
            r.read_exact(&mut rest).map_err(io_error)?;
            let part_sums = u32::from_le_bytes([rest[4], rest[5], rest[6], rest[7]]);
            let own_sums = u32::from_le_bytes([rest[8], rest[9], rest[10], rest[11]]);
            if part_sums != 0 {
                return Err(VpkError::InAnotherFile);
            }
            (28, own_sums == 48)
        }
        v => return Err(VpkError::UnsupportedVersion(v)),
    };
    if tree_size > MAX_TREE_SIZE {
        return Err(VpkError::TreeTooLarge);
    }
    let mut tree = Vec::new();
    r.take(u64::from(tree_size))
        .read_to_end(&mut tree)
        .map_err(io_error)?;
    if tree.len() != tree_size as usize {
        return Err(VpkError::Truncated);
    }
    let data_start = header_len + u64::from(tree_size);

    let entries = parse_tree_with_places(&tree)?;
    if entries.iter().any(|(e, _)| !e.in_dir_file()) {
        return Err(VpkError::InAnotherFile);
    }
    if entries.iter().any(|(e, _)| e.preload_len != 0) {
        return Err(VpkError::Preloaded);
    }
    let replacement = |path: &str| {
        replacements
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, d)| *d)
    };
    if replacements
        .iter()
        .any(|(path, _)| !entries.iter().any(|(e, _)| e.path == *path))
    {
        return Err(VpkError::NoSuchEntry);
    }

    // The data keeps its order in the file; every file gets its new place and the directory is told.
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by_key(|&i| entries[i].0.offset);
    let mut data_len: u32 = 0;
    for &i in &order {
        let (entry, place) = &entries[i];
        let (crc, length) = match replacement(&entry.path) {
            Some(data) => (
                crc32(data),
                u32::try_from(data.len()).map_err(|_| VpkError::EntryTooLarge)?,
            ),
            None => (entry.crc32, entry.length),
        };
        tree[*place..*place + 4].copy_from_slice(&crc.to_le_bytes());
        tree[*place + 8..*place + 12].copy_from_slice(&data_len.to_le_bytes());
        tree[*place + 12..*place + 16].copy_from_slice(&length.to_le_bytes());
        data_len = data_len
            .checked_add(length)
            .ok_or(VpkError::EntryTooLarge)?;
    }

    let mut sum = Md5::new();
    let mut emit = |bytes: &[u8]| {
        sum.update(bytes);
        out.write_all(bytes).map_err(|e| VpkError::Io(e.kind()))
    };
    emit(&head)?;
    if version == 2 {
        emit(&data_len.to_le_bytes())?;
        emit(&0u32.to_le_bytes())?;
        emit(&if with_sums { 48u32 } else { 0 }.to_le_bytes())?;
        emit(&0u32.to_le_bytes())?;
    }
    emit(&tree)?;
    let mut chunk = vec![0u8; 64 * 1024];
    for &i in &order {
        let entry = &entries[i].0;
        if let Some(data) = replacement(&entry.path) {
            emit(data)?;
            continue;
        }
        r.seek(SeekFrom::Start(data_start + u64::from(entry.offset)))
            .map_err(io_error)?;
        let mut left = entry.length as usize;
        while left > 0 {
            let want = left.min(chunk.len());
            r.read_exact(&mut chunk[..want]).map_err(io_error)?;
            emit(&chunk[..want])?;
            left -= want;
        }
    }
    if with_sums {
        // The tree's sum, the sum of the (empty) section of per-part sums, then the sum of everything before it.
        emit(&Md5::digest(&tree))?;
        emit(&Md5::digest([]))?;
        let whole = sum.finalize();
        out.write_all(&whole).map_err(|e| VpkError::Io(e.kind()))?;
    }
    Ok(())
}

/// CRC-32 as VPK, zip and PNG use it.
pub fn crc32(data: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0u32; 256];
        let mut i = 0;
        while i < 256 {
            let mut c = i as u32;
            let mut bit = 0;
            while bit < 8 {
                c = if c & 1 != 0 {
                    0xEDB8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
                bit += 1;
            }
            table[i] = c;
            i += 1;
        }
        table
    };
    !data.iter().fold(!0u32, |crc, &byte| {
        TABLE[((crc ^ u32::from(byte)) & 0xFF) as usize] ^ (crc >> 8)
    })
}

fn read_u32(r: &mut impl Read) -> Result<u32, VpkError> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b).map_err(io_error)?;
    Ok(u32::from_le_bytes(b))
}

fn parse_tree(tree: &[u8]) -> Result<Vec<Entry>, VpkError> {
    Ok(parse_tree_with_places(tree)?
        .into_iter()
        .map(|(entry, _)| entry)
        .collect())
}

/// Every entry with where its fixed-size record (checksum, lengths, offset) starts in the tree.
fn parse_tree_with_places(tree: &[u8]) -> Result<Vec<(Entry, usize)>, VpkError> {
    let mut c = Cursor { data: tree, pos: 0 };
    let mut entries = Vec::new();
    // Each entry gets its own copy of its folder's name, so the paths can add up to far more than the tree's bytes.
    // They get the same limit as the tree itself.
    let mut path_bytes = 0usize;
    loop {
        let ext = c.cstr()?;
        if ext.is_empty() {
            return Ok(entries);
        }
        loop {
            let dir = c.cstr()?;
            if dir.is_empty() {
                break;
            }
            loop {
                let name = c.cstr()?;
                if name.is_empty() {
                    break;
                }
                let place = c.pos;
                let crc32 = c.u32()?;
                let preload_len = c.u16()?;
                let archive_index = c.u16()?;
                let offset = c.u32()?;
                let length = c.u32()?;
                if c.u16()? != ENTRY_TERMINATOR {
                    return Err(VpkError::Corrupt);
                }
                c.skip(usize::from(preload_len))?;
                path_bytes = path_bytes.saturating_add(dir.len() + name.len() + ext.len() + 2);
                if path_bytes > MAX_TREE_SIZE as usize {
                    return Err(VpkError::TreeTooLarge);
                }
                entries.push((
                    Entry {
                        path: join(dir, name, ext),
                        crc32,
                        preload_len,
                        archive_index,
                        offset,
                        length,
                    },
                    place,
                ));
            }
        }
    }
}

/// A single space stands for "no directory" / "no extension".
fn join(dir: &str, name: &str, ext: &str) -> String {
    let mut path = String::new();
    if dir != " " {
        path.push_str(dir);
        path.push('/');
    }
    path.push_str(name);
    if ext != " " {
        path.push('.');
        path.push_str(ext);
    }
    path
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], VpkError> {
        let end = self.pos.checked_add(n).ok_or(VpkError::Corrupt)?;
        let bytes = self.data.get(self.pos..end).ok_or(VpkError::Corrupt)?;
        self.pos = end;
        Ok(bytes)
    }

    fn skip(&mut self, n: usize) -> Result<(), VpkError> {
        self.take(n).map(|_| ())
    }

    fn u16(&mut self) -> Result<u16, VpkError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, VpkError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn cstr(&mut self) -> Result<&'a str, VpkError> {
        let rest = self.data.get(self.pos..).ok_or(VpkError::Corrupt)?;
        let len = rest.iter().position(|&b| b == 0).ok_or(VpkError::Corrupt)?;
        let bytes = self.take(len + 1)?;
        std::str::from_utf8(&bytes[..len]).map_err(|_| VpkError::InvalidName)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(file: &[u8]) -> (io::Cursor<&[u8]>, Index) {
        let mut r = io::Cursor::new(file);
        let index = read_index(&mut r).expect("valid vpk");
        (r, index)
    }

    fn rewritten(file: &[u8], replacements: &[(&str, &[u8])]) -> Result<Vec<u8>, VpkError> {
        let mut out = Vec::new();
        rewrite(&mut io::Cursor::new(file), replacements, &mut out)?;
        Ok(out)
    }

    fn files_of(file: &[u8]) -> Vec<(String, Vec<u8>)> {
        let (mut r, index) = open(file);
        index
            .entries
            .iter()
            .map(|e| {
                let data = read_entry(&mut r, &index, e, u32::MAX).expect("a readable entry");
                (e.path.clone(), data)
            })
            .collect()
    }

    /// The three checksums a version 2 package ends with, the way the game's tools compute them.
    fn with_checksums(mut file: Vec<u8>) -> Vec<u8> {
        use md5::{Digest, Md5};
        file[20..24].copy_from_slice(&48u32.to_le_bytes());
        let tree_len = u32::from_le_bytes([file[8], file[9], file[10], file[11]]) as usize;
        let tree = Md5::digest(&file[28..28 + tree_len]);
        file.extend_from_slice(&tree);
        file.extend_from_slice(&Md5::digest([]));
        let whole = Md5::digest(&file);
        file.extend_from_slice(&whole);
        file
    }

    fn sample_files() -> Vec<u8> {
        crate::testing::vpk_with(&[
            ("models/a.vmdl_c", b"first model"),
            ("b.txt", b""),
            ("models/c.vmdl_c", b"the third file"),
            ("sounds/d.vsnd_c", b"sound"),
        ])
    }

    #[test]
    fn replaced_files_change_and_every_other_file_keeps_its_bytes() {
        let longer: &[u8] = b"a model that is a good deal longer than it was";
        let out = rewritten(
            &sample_files(),
            &[("models/c.vmdl_c", b"x"), ("models/a.vmdl_c", longer)],
        );
        let got = files_of(&out.expect("rewritten"));
        let got: Vec<(&str, &[u8])> = got
            .iter()
            .map(|(p, d)| (p.as_str(), d.as_slice()))
            .collect();
        let want: [(&str, &[u8]); 4] = [
            ("models/a.vmdl_c", longer),
            ("b.txt", b""),
            ("models/c.vmdl_c", b"x"),
            ("sounds/d.vsnd_c", b"sound"),
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn rewriting_without_changes_gives_the_same_package() {
        let plain = sample_files();
        assert_eq!(rewritten(&plain, &[]).expect("rewritten"), plain);
        let summed = with_checksums(sample_files());
        assert_eq!(rewritten(&summed, &[]).expect("rewritten"), summed);
        let same = rewritten(&summed, &[("models/a.vmdl_c", b"first model")]);
        assert_eq!(same.expect("rewritten"), summed);
    }

    #[test]
    fn the_packages_own_checksums_follow_the_new_content() {
        let out = rewritten(
            &with_checksums(sample_files()),
            &[("b.txt", b"no longer empty")],
        );
        let out = out.expect("rewritten");
        let mut body = out.clone();
        body.truncate(out.len() - 48);
        body[20..24].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(
            with_checksums(body),
            out,
            "the same sums the tools would write"
        );
        assert_eq!(files_of(&out)[1].1, b"no longer empty");
    }

    #[test]
    fn a_signature_is_dropped_because_it_no_longer_holds() {
        let mut signed = with_checksums(sample_files());
        signed[24..28].copy_from_slice(&6u32.to_le_bytes());
        signed.extend_from_slice(b"signed");
        let out = rewritten(&signed, &[("b.txt", b"changed")]).expect("rewritten");
        assert_eq!(&out[24..28], &0u32.to_le_bytes());
        assert!(!out.ends_with(b"signed"));
        assert_eq!(files_of(&out)[1].1, b"changed");
    }

    #[test]
    fn a_version_1_package_is_rewritten_as_version_1() {
        let v2 = crate::testing::vpk_with(&[("a.txt", b"payload"), ("b.txt", b"second")]);
        let mut v1 = v2[..12].to_vec();
        v1[4..8].copy_from_slice(&1u32.to_le_bytes());
        v1.extend_from_slice(&v2[28..]);
        let out = rewritten(&v1, &[("a.txt", b"a longer payload")]).expect("rewritten");
        assert_eq!(&out[4..8], &1u32.to_le_bytes());
        let got = files_of(&out);
        assert_eq!(got[0].1, b"a longer payload");
        assert_eq!(got[1].1, b"second");
    }

    #[test]
    fn what_cannot_be_rewritten_is_refused_before_anything_is_written() {
        let file = sample_files();
        let mut out = Vec::new();
        let missing = rewrite(
            &mut io::Cursor::new(&file),
            &[("models/zzz.vmdl_c", b"x")],
            &mut out,
        );
        assert_eq!(missing, Err(VpkError::NoSuchEntry));

        // The first entry's data kept in a numbered part, then stored partly in the tree.
        let tree_at = 28;
        let entry = tree_at + "vmdl_c\0models\0a\0".len();
        let mut parted = file.clone();
        parted[entry + 6..entry + 8].copy_from_slice(&3u16.to_le_bytes());
        let in_part = rewrite(&mut io::Cursor::new(&parted), &[], &mut out);
        assert_eq!(in_part, Err(VpkError::InAnotherFile));

        let mut cut = file.clone();
        cut.truncate(file.len() - 3);
        let short = rewrite(
            &mut io::Cursor::new(&cut),
            &[("b.txt", b"x")],
            &mut Vec::new(),
        );
        assert_eq!(short, Err(VpkError::Truncated));
        assert_eq!(out, b"", "nothing was written for the refused packages");
    }

    #[test]
    fn an_entry_is_read_from_the_numbered_part_that_holds_it() {
        let dir = crate::testing::temp_dir("vpk", "parts");
        let (dir_file, part) = crate::testing::vpk_in_parts(&[
            ("models/a.vmdl_c", b"first model"),
            ("models/c.vmdl_c", b"the third file"),
        ]);
        let path = dir.join("pak01_dir.vpk");
        std::fs::write(&path, &dir_file).expect("written");
        let index = read_index(&mut dir_file.as_slice()).expect("valid vpk");
        let second = &index.entries[1];

        // Without the part there is nothing to read.
        assert_eq!(
            read_entry_at(&path, &index, second, 1024),
            Err(VpkError::Io(io::ErrorKind::NotFound))
        );
        std::fs::write(dir.join("pak01_000.vpk"), &part).expect("written");
        assert_eq!(
            read_entry_at(&path, &index, second, 1024).expect("read"),
            b"the third file"
        );
        assert_eq!(
            read_entry_at(&path, &index, second, 3),
            Err(VpkError::EntryTooLarge)
        );

        let mut damaged = part.clone();
        let last = damaged.len() - 1;
        damaged[last] ^= 1;
        std::fs::write(dir.join("pak01_000.vpk"), &damaged).expect("written");
        assert_eq!(
            read_entry_at(&path, &index, second, 1024),
            Err(VpkError::ChecksumMismatch)
        );
        assert_eq!(
            read_entry_at(&path, &index, &index.entries[0], 1024).expect("read"),
            b"first model"
        );

        // A package that keeps its own data is read from the directory file.
        let own = crate::testing::vpk_with(&[("a.txt", b"payload")]);
        let own_path = dir.join("pak07_dir.vpk");
        std::fs::write(&own_path, &own).expect("written");
        let own_index = read_index(&mut own.as_slice()).expect("valid vpk");
        assert_eq!(
            read_entry_at(&own_path, &own_index, &own_index.entries[0], 1024).expect("read"),
            b"payload"
        );
        crate::testing::remove_all(&dir);
    }

    #[test]
    fn crc32_matches_the_standard_check_values() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(
            crc32(b"The quick brown fox jumps over the lazy dog"),
            0x414F_A339
        );
    }

    #[test]
    fn an_entry_reads_back_whatever_was_read_before() {
        let file = crate::testing::vpk_with(&[
            ("models/a.vmdl_c", b"first model"),
            ("b.txt", b""),
            ("models/c.vmdl_c", b"the third file"),
        ]);
        let (mut r, index) = open(&file);
        for (i, want) in [
            (2, &b"the third file"[..]),
            (0, b"first model"),
            (1, b""),
            (2, b"the third file"),
        ] {
            assert_eq!(
                read_entry(&mut r, &index, &index.entries[i], 1024).expect("a readable entry"),
                want
            );
        }
    }

    #[test]
    fn version_1_data_starts_after_its_shorter_header() {
        let v2 = crate::testing::vpk_with(&[("a.txt", b"payload")]);
        let mut v1 = v2[..12].to_vec();
        v1[4..8].copy_from_slice(&1u32.to_le_bytes());
        v1.extend_from_slice(&v2[28..]);
        let (mut r, index) = open(&v1);
        assert_eq!(
            read_entry(&mut r, &index, &index.entries[0], 1024).expect("a readable entry"),
            b"payload"
        );
    }

    #[test]
    fn an_entry_over_the_callers_limit_is_not_read() {
        let file = crate::testing::vpk_with(&[("a.txt", b"12345678")]);
        let (mut r, index) = open(&file);
        assert_eq!(
            read_entry(&mut r, &index, &index.entries[0], 7),
            Err(VpkError::EntryTooLarge)
        );
        assert!(read_entry(&mut r, &index, &index.entries[0], 8).is_ok());
    }

    #[test]
    fn a_forged_length_does_not_reserve_memory_and_reads_as_cut_off() {
        let file = crate::testing::vpk_with(&[("a.txt", b"12345678")]);
        let (mut r, mut index) = open(&file);
        index.entries[0].length = u32::MAX;
        assert_eq!(
            read_entry(&mut r, &index, &index.entries[0], u32::MAX),
            Err(VpkError::Truncated)
        );
        index.entries[0].length = 8;
        index.entries[0].offset = u32::MAX;
        assert_eq!(
            read_entry(&mut r, &index, &index.entries[0], u32::MAX),
            Err(VpkError::Truncated)
        );
    }

    #[test]
    fn damaged_data_fails_the_checksum() {
        let mut file = crate::testing::vpk_with(&[("a.txt", b"12345678")]);
        let last = file.len() - 1;
        file[last] ^= 1;
        let (mut r, index) = open(&file);
        assert_eq!(
            read_entry(&mut r, &index, &index.entries[0], 1024),
            Err(VpkError::ChecksumMismatch)
        );
    }

    #[test]
    fn data_kept_elsewhere_is_refused_by_name() {
        let file = crate::testing::vpk_with(&[("a.txt", b"12345678")]);
        let (mut r, mut index) = open(&file);
        index.entries[0].archive_index = 3;
        assert_eq!(
            read_entry(&mut r, &index, &index.entries[0], 1024),
            Err(VpkError::InAnotherFile)
        );
        index.entries[0].archive_index = DIR_ARCHIVE;
        index.entries[0].preload_len = 4;
        assert_eq!(
            read_entry(&mut r, &index, &index.entries[0], 1024),
            Err(VpkError::Preloaded)
        );
    }

    struct File<'a> {
        ext: &'a str,
        dir: &'a str,
        name: &'a str,
        crc: u32,
        preload: &'a [u8],
        archive: u16,
        offset: u32,
        length: u32,
    }

    fn file<'a>(ext: &'a str, dir: &'a str, name: &'a str, crc: u32) -> File<'a> {
        File {
            ext,
            dir,
            name,
            crc,
            preload: &[],
            archive: DIR_ARCHIVE,
            offset: 0,
            length: 10,
        }
    }

    fn cstr(out: &mut Vec<u8>, s: &str) {
        out.extend_from_slice(s.as_bytes());
        out.push(0);
    }

    /// Every entry carries its folder's name, so a tree far below the size limit can ask for far more memory than
    /// it holds: one folder name of a megabyte, named by a hundred small entries.
    #[test]
    fn a_tree_whose_paths_add_up_to_more_than_the_limit_is_refused() {
        let mut tree = Vec::new();
        cstr(&mut tree, "vmdl_c");
        cstr(&mut tree, &"d".repeat(1 << 20));
        for i in 0..100 {
            cstr(&mut tree, &format!("n{i}"));
            tree.extend_from_slice(&0u32.to_le_bytes());
            tree.extend_from_slice(&0u16.to_le_bytes());
            tree.extend_from_slice(&DIR_ARCHIVE.to_le_bytes());
            tree.extend_from_slice(&0u32.to_le_bytes());
            tree.extend_from_slice(&10u32.to_le_bytes());
            tree.extend_from_slice(&ENTRY_TERMINATOR.to_le_bytes());
        }
        tree.extend_from_slice(&[0, 0, 0]);
        assert!(tree.len() < 2 << 20, "a small file");
        assert_eq!(
            parse_tree(&tree).map(|e| e.len()),
            Err(VpkError::TreeTooLarge)
        );
    }

    /// Builds the tree the way Valve's tools do: grouped by extension, then by directory.
    fn tree(files: &[File<'_>]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < files.len() {
            let ext = files[i].ext;
            cstr(&mut out, ext);
            while i < files.len() && files[i].ext == ext {
                let dir = files[i].dir;
                cstr(&mut out, dir);
                while i < files.len() && files[i].ext == ext && files[i].dir == dir {
                    let f = &files[i];
                    cstr(&mut out, f.name);
                    out.extend_from_slice(&f.crc.to_le_bytes());
                    out.extend_from_slice(&(f.preload.len() as u16).to_le_bytes());
                    out.extend_from_slice(&f.archive.to_le_bytes());
                    out.extend_from_slice(&f.offset.to_le_bytes());
                    out.extend_from_slice(&f.length.to_le_bytes());
                    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
                    out.extend_from_slice(f.preload);
                    i += 1;
                }
                out.push(0);
            }
            out.push(0);
        }
        out.push(0);
        out
    }

    fn vpk(version: u32, tree: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&SIGNATURE.to_le_bytes());
        out.extend_from_slice(&version.to_le_bytes());
        out.extend_from_slice(&(tree.len() as u32).to_le_bytes());
        if version == 2 {
            out.extend_from_slice(&[0u8; 16]); // data, archive md5, other md5, signature sizes
        }
        out.extend_from_slice(tree);
        out
    }

    fn paths(index: &Index) -> Vec<&str> {
        index.entries.iter().map(|e| e.path.as_str()).collect()
    }

    #[test]
    fn reads_full_paths_and_checksums() {
        let bytes = vpk(
            2,
            &tree(&[
                file("vmdl_c", "models/heroes/haze", "haze", 0x1111_1111),
                file(
                    "vtex_c",
                    "materials/models/heroes/haze",
                    "body_color",
                    0x2222_2222,
                ),
                file(
                    "vtex_c",
                    "materials/models/heroes/haze",
                    "body_normal",
                    0x3333_3333,
                ),
            ]),
        );
        let index = read_index(&mut bytes.as_slice()).expect("valid vpk");
        assert_eq!(index.version, 2);
        assert_eq!(
            paths(&index),
            [
                "models/heroes/haze/haze.vmdl_c",
                "materials/models/heroes/haze/body_color.vtex_c",
                "materials/models/heroes/haze/body_normal.vtex_c",
            ]
        );
        assert_eq!(index.entries[1].crc32, 0x2222_2222);
    }

    #[test]
    fn a_single_space_means_no_directory_or_no_extension() {
        let bytes = vpk(
            2,
            &tree(&[file(" ", " ", "README", 1), file("txt", " ", "notes", 2)]),
        );
        let index = read_index(&mut bytes.as_slice()).expect("valid vpk");
        assert_eq!(paths(&index), ["README", "notes.txt"]);
    }

    #[test]
    fn skips_preload_data_between_entries() {
        let mut first = file("vsnd_c", "sounds/haze", "ult", 7);
        first.preload = b"preload bytes";
        let bytes = vpk(2, &tree(&[first, file("vsnd_c", "sounds/haze", "dash", 8)]));
        let index = read_index(&mut bytes.as_slice()).expect("valid vpk");
        assert_eq!(
            paths(&index),
            ["sounds/haze/ult.vsnd_c", "sounds/haze/dash.vsnd_c"]
        );
        assert_eq!(index.entries[0].preload_len, 13);
    }

    #[test]
    fn records_where_the_data_lives() {
        let mut chunked = file("vpcf_c", "particles", "fx", 3);
        chunked.archive = 5;
        chunked.offset = 1024;
        chunked.length = 2048;
        let bytes = vpk(2, &tree(&[file("vpcf_c", "particles", "a", 1), chunked]));
        let index = read_index(&mut bytes.as_slice()).expect("valid vpk");
        assert!(index.entries[0].in_dir_file());
        assert!(!index.entries[1].in_dir_file());
        assert_eq!(
            (index.entries[1].offset, index.entries[1].length),
            (1024, 2048)
        );
    }

    #[test]
    fn reads_version_1_packages() {
        let bytes = vpk(1, &tree(&[file("txt", "scripts", "a", 9)]));
        let index = read_index(&mut bytes.as_slice()).expect("valid vpk");
        assert_eq!(index.version, 1);
        assert_eq!(paths(&index), ["scripts/a.txt"]);
    }

    #[test]
    fn an_empty_package_has_no_entries() {
        let bytes = vpk(2, &tree(&[]));
        assert!(
            read_index(&mut bytes.as_slice())
                .expect("valid vpk")
                .entries
                .is_empty()
        );
    }

    #[test]
    fn rejects_files_that_are_not_vpks() {
        let err = read_index(&mut &b"PK\x03\x04 a zip archive"[..]).expect_err("not a vpk");
        assert_eq!(err, VpkError::NotAVpk);
    }

    #[test]
    fn rejects_unknown_versions() {
        let bytes = vpk(3, &tree(&[]));
        assert_eq!(
            read_index(&mut bytes.as_slice()).expect_err("v3"),
            VpkError::UnsupportedVersion(3)
        );
    }

    #[test]
    fn a_truncated_tree_is_an_error() {
        let mut bytes = vpk(2, &tree(&[file("txt", "a", "b", 1)]));
        bytes.truncate(bytes.len() - 5);
        assert_eq!(
            read_index(&mut bytes.as_slice()).expect_err("truncated"),
            VpkError::Truncated
        );
    }

    #[test]
    fn a_tree_that_ends_early_inside_itself_is_corrupt() {
        // The declared tree is complete on disk, but its content stops in the middle of an entry.
        let full = tree(&[file("txt", "a", "b", 1)]);
        let cut = &full[..full.len() - 8];
        let bytes = vpk(2, cut);
        assert_eq!(
            read_index(&mut bytes.as_slice()).expect_err("corrupt"),
            VpkError::Corrupt
        );
    }

    #[test]
    fn a_missing_entry_terminator_is_corrupt() {
        let mut t = tree(&[file("txt", "a", "b", 1)]);
        let pos = t
            .windows(2)
            .position(|w| w == [0xFF, 0xFF])
            .expect("terminator");
        t[pos] = 0x00;
        let bytes = vpk(2, &t);
        assert_eq!(
            read_index(&mut bytes.as_slice()).expect_err("corrupt"),
            VpkError::Corrupt
        );
    }

    #[test]
    fn a_huge_declared_tree_is_rejected_before_reading_it() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&SIGNATURE.to_le_bytes());
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&u32::MAX.to_le_bytes());
        bytes.extend_from_slice(&[0u8; 16]);
        assert_eq!(
            read_index(&mut bytes.as_slice()).expect_err("too large"),
            VpkError::TreeTooLarge
        );
    }

    #[test]
    fn names_must_be_utf8() {
        let mut t = tree(&[file("txt", "a", "bad", 1)]);
        let pos = t.windows(3).position(|w| w == b"bad").expect("name");
        t[pos] = 0xC3; // start of a two-byte sequence followed by an ASCII byte
        let bytes = vpk(2, &t);
        assert_eq!(
            read_index(&mut bytes.as_slice()).expect_err("bad name"),
            VpkError::InvalidName
        );
    }
}
