//! Reading compiled Source 2 resources, as far as deadloader needs them: the block table of a resource file, binary
//! KeyValues3 data, and the camera points of a hero model.
//!
//! Everything here takes bytes and returns values: no files, no network. The input comes from mods, so it is treated
//! as hostile: every length is checked before it is used, sizes and nesting are capped, and damaged data is an
//! [`Error`], never a panic.

pub mod camera;
pub mod kv3;
mod lz4;
pub mod resource;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

/// Why a resource could not be read. The text inside is technical detail for the log, not for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The bytes are not a compiled resource.
    NotAResource,
    /// The block is not binary KeyValues3.
    NotKv3,
    /// A valid file that uses something this reader does not know.
    Unsupported(&'static str),
    /// The data contradicts itself or ends too early.
    Corrupt(&'static str),
    /// The data is over one of the [`kv3::Limits`].
    TooLarge(&'static str),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAResource => f.write_str("not a compiled resource"),
            Self::NotKv3 => f.write_str("not binary KeyValues3"),
            Self::Unsupported(what) => write!(f, "not supported: {what}"),
            Self::Corrupt(what) => write!(f, "damaged: {what}"),
            Self::TooLarge(what) => write!(f, "over the limit: {what}"),
        }
    }
}

impl std::error::Error for Error {}

fn u16_at(data: &[u8], pos: usize) -> Option<u16> {
    let bytes = data.get(pos..pos.checked_add(2)?)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_at(data: &[u8], pos: usize) -> Option<u32> {
    let bytes = data.get(pos..pos.checked_add(4)?)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}
