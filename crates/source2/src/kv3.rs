//! Binary KeyValues3: the tree of named values that most blocks of a compiled resource are stored as.
//!
//! Supported: the two layouts the game writes today (magic bytes ending in 4 and 5), uncompressed or LZ4. The data
//! is a set of "lanes" (all 1-byte values together, all 4-byte values together, …), a string table, and a stream of
//! type bytes that says in which order to take values from the lanes.

use crate::{Error, lz4, u32_at};

const MAGIC_V4: u32 = 0x4B56_3304;
const MAGIC_V5: u32 = 0x4B56_3305;
/// Every binary KeyValues3 magic is one of these three bytes followed or preceded by a version byte.
const MAGIC_FAMILY: u32 = 0x004B_5633;
const LEGACY_MAGIC: u32 = 0x0356_4B56;

const METHOD_RAW: u32 = 0;
const METHOD_LZ4: u32 = 1;
const METHOD_ZSTD: u32 = 2;

/// Caps that keep a hostile file from costing memory or time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Bytes of one block after decompression.
    pub decoded_bytes: usize,
    /// Values in one block, counting every array element.
    pub values: usize,
    /// Arrays and objects inside each other.
    pub depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            decoded_bytes: 64 * 1024 * 1024,
            values: 2_000_000,
            depth: 64,
        }
    }
}

/// A decoded block.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    strings: Vec<String>,
    root: Value,
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Uint(u64),
    Float(f64),
    /// A 32-bit float, with where it is stored.
    F32(f32, Slot),
    /// An index into the string table; anything outside it reads as the empty string.
    Str(i32),
    /// Binary data, which this reader skips.
    Blob,
    Array(Vec<Value>),
    Object(Vec<(i32, Value)>),
}

impl Document {
    pub fn root(&self) -> Node<'_> {
        Node {
            doc: self,
            value: &self.root,
        }
    }

    fn string(&self, id: i32) -> &str {
        usize::try_from(id)
            .ok()
            .and_then(|i| self.strings.get(i))
            .map_or("", String::as_str)
    }
}

/// One value of a [`Document`].
#[derive(Debug, Clone, Copy)]
pub struct Node<'a> {
    doc: &'a Document,
    value: &'a Value,
}

impl<'a> Node<'a> {
    fn wrap(self, value: &'a Value) -> Self {
        Node {
            doc: self.doc,
            value,
        }
    }

    /// A member of an object. When a name repeats, the last one counts, as in the game.
    pub fn get(self, name: &str) -> Option<Node<'a>> {
        match self.value {
            Value::Object(members) => members
                .iter()
                .rev()
                .find(|(id, _)| self.doc.string(*id) == name)
                .map(|(_, value)| self.wrap(value)),
            _ => None,
        }
    }

    /// The elements of an array; nothing for any other value.
    pub fn items(self) -> impl Iterator<Item = Node<'a>> {
        let items: &[Value] = match self.value {
            Value::Array(items) => items,
            _ => &[],
        };
        items.iter().map(move |value| self.wrap(value))
    }

    pub fn first(self) -> Option<Node<'a>> {
        self.items().next()
    }

    pub fn is_null(self) -> bool {
        matches!(self.value, Value::Null)
    }

    pub fn as_str(self) -> Option<&'a str> {
        match self.value {
            Value::Str(id) => Some(self.doc.string(*id)),
            _ => None,
        }
    }

    pub fn as_bool(self) -> Option<bool> {
        match self.value {
            Value::Bool(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_i64(self) -> Option<i64> {
        match self.value {
            Value::Int(v) => Some(*v),
            Value::Uint(v) => i64::try_from(*v).ok(),
            _ => None,
        }
    }

    pub fn as_u64(self) -> Option<u64> {
        match self.value {
            Value::Uint(v) => Some(*v),
            Value::Int(v) => u64::try_from(*v).ok(),
            _ => None,
        }
    }

    /// Where this value is stored, when it is a 32-bit float.
    pub fn f32_slot(self) -> Option<Slot> {
        match self.value {
            Value::F32(_, slot) => Some(*slot),
            _ => None,
        }
    }

    /// Any number as a float.
    pub fn as_f64(self) -> Option<f64> {
        match self.value {
            Value::Float(v) => Some(*v),
            Value::F32(v, _) => Some(f64::from(*v)),
            Value::Int(v) => Some(*v as f64),
            Value::Uint(v) => Some(*v as f64),
            _ => None,
        }
    }
}

/// Where a 32-bit float is stored in a block's decoded buffers, so it can be rewritten in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    buffer: u8,
    offset: u32,
}

/// A decoded block together with its buffers, for changing numbers without re-encoding anything else.
#[derive(Debug, Clone)]
pub struct Unpacked {
    document: Document,
    v5: bool,
    blobs: usize,
    /// The block's header as read.
    head: Vec<u8>,
    buffers: [Vec<u8>; 2],
    /// Whatever follows the buffers in the block.
    tail: Vec<u8>,
}

impl Unpacked {
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Overwrites the float at `slot` (taken from this block's [`Node::f32_slot`]).
    pub fn set_f32(&mut self, slot: Slot, value: f32) -> Result<(), Error> {
        let outside = Error::Corrupt("a value outside the block");
        let start = slot.offset as usize;
        let target = self
            .buffers
            .get_mut(usize::from(slot.buffer))
            .and_then(|buffer| buffer.get_mut(start..start.checked_add(4)?))
            .ok_or(outside)?;
        target.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }

    /// The block again, with the changed numbers, stored uncompressed. Everything but the numbers and the
    /// compression is byte for byte what was read. Only the current layout without binary blobs can be written.
    pub fn into_block(self) -> Result<Vec<u8>, Error> {
        if !self.v5 {
            return Err(Error::Unsupported("rewriting the older KeyValues3 layout"));
        }
        if self.blobs != 0 {
            return Err(Error::Unsupported("rewriting a block with binary blobs"));
        }
        let [first, second] = &self.buffers;
        let size = |len: usize| u32::try_from(len).map_err(|_| Error::TooLarge("decoded size"));
        let mut out = self.head;
        let mut put = |pos: usize, bytes: &[u8]| {
            out.get_mut(pos..pos + bytes.len())
                .map(|field| field.copy_from_slice(bytes))
                .ok_or(Error::Corrupt("header"))
        };
        // Uncompressed: the method, no compression frame, and stored sizes equal to the decoded ones.
        put(20, &METHOD_RAW.to_le_bytes())?;
        put(26, &0u16.to_le_bytes())?;
        put(52, &size(first.len() + second.len())?.to_le_bytes())?;
        put(76, &size(first.len())?.to_le_bytes())?;
        put(84, &size(second.len())?.to_le_bytes())?;
        out.extend_from_slice(first);
        out.extend_from_slice(second);
        out.extend_from_slice(&self.tail);
        Ok(out)
    }
}

/// Decodes one block and keeps its buffers.

/// Decodes one block with the default [`Limits`].
pub fn decode(block: &[u8]) -> Result<Document, Error> {
    decode_with(block, Limits::default())
}

pub fn decode_with(block: &[u8], limits: Limits) -> Result<Document, Error> {
    unpack(block, limits).map(|unpacked| unpacked.document)
}

/// Decodes one block and keeps its buffers.
pub fn unpack(block: &[u8], limits: Limits) -> Result<Unpacked, Error> {
    let magic = u32_at(block, 0).ok_or(Error::NotKv3)?;
    let v5 = match magic {
        MAGIC_V5 => true,
        MAGIC_V4 => false,
        LEGACY_MAGIC => return Err(Error::Unsupported("the oldest KeyValues3 layout")),
        m if m >> 8 == MAGIC_FAMILY => return Err(Error::Unsupported("this KeyValues3 version")),
        _ => return Err(Error::NotKv3),
    };
    let header = Header::read(block, v5)?;
    let total = header
        .size1
        .checked_add(header.size2)
        .ok_or(Error::Corrupt("header"))?;
    if total > limits.decoded_bytes {
        return Err(Error::TooLarge("decoded size"));
    }
    let body = block.get(header.len..).ok_or(Error::Corrupt("header"))?;
    let (buffer1, buffer2) = header.unpack(body)?;
    let tail = header
        .stored_len()
        .and_then(|len| body.get(len..))
        .unwrap_or_default()
        .to_vec();

    let document = {
        let mut reader = if v5 {
            let mut aux = Lanes::split(&buffer1, 0, header.aux_counts, false)?.0;
            let count = aux.b4.i32()?;
            let strings = read_strings(aux.b1.data, count)?;
            aux.b1.pos = strings.1;

            let lengths = header
                .objects
                .checked_mul(4)
                .and_then(|len| buffer2.get(..len))
                .ok_or(Error::Corrupt("object table"))?;
            let (main, end) = Lanes::split(&buffer2, lengths.len(), header.main_counts, false)?;
            let types = end
                .checked_add(header.types)
                .and_then(|stop| buffer2.get(end..stop))
                .ok_or(Error::Corrupt("type stream"))?;
            Reader {
                main,
                aux: Some(aux),
                object_lengths: Some(Lane::new(lengths)),
                types: Lane::new(types),
                strings: strings.0,
                budget: limits.values,
                max_depth: limits.depth,
            }
        } else {
            let (mut main, end) = Lanes::split(&buffer1, 0, header.main_counts, true)?;
            let count = main.b4.i32()?;
            let rest = buffer1.get(end..).ok_or(Error::Corrupt("string table"))?;
            let strings = read_strings(rest, count)?;
            // Before version 5 the header counts the string table and the type stream together.
            let types = header
                .types
                .checked_sub(strings.1)
                .and_then(|len| rest.get(strings.1..strings.1.checked_add(len)?))
                .ok_or(Error::Corrupt("type stream"))?;
            Reader {
                main,
                aux: None,
                object_lengths: None,
                types: Lane::new(types),
                strings: strings.0,
                budget: limits.values,
                max_depth: limits.depth,
            }
        };

        let kind = reader.kind()?;
        let root = reader.value(kind, false, 0)?;
        Document {
            strings: reader.strings,
            root,
        }
    };
    Ok(Unpacked {
        document,
        v5,
        blobs: header.blobs,
        head: block[..header.len].to_vec(),
        buffers: [buffer1, buffer2],
        tail,
    })
}

/// How many values each lane of a buffer holds.
#[derive(Debug, Clone, Copy, Default)]
struct Counts {
    b1: usize,
    b2: usize,
    b4: usize,
    b8: usize,
}

struct Header {
    len: usize,
    method: u32,
    /// Decoded and stored sizes of the first buffer (the only one before version 5) and of the second.
    size1: usize,
    stored1: Option<usize>,
    size2: usize,
    stored2: usize,
    /// Lanes of the buffer that holds the tree: the only buffer before version 5, the second one since.
    main_counts: Counts,
    /// Lanes of version 5's first buffer.
    aux_counts: Counts,
    types: usize,
    objects: usize,
    /// Binary blobs whose data follows the buffers.
    blobs: usize,
}

impl Header {
    fn read(block: &[u8], v5: bool) -> Result<Self, Error> {
        let field = |pos: usize| {
            u32_at(block, pos)
                .map(|v| v as usize)
                .ok_or(Error::Corrupt("header"))
        };
        let method = u32_at(block, 20).ok_or(Error::Corrupt("header"))?;
        match method {
            METHOD_RAW | METHOD_LZ4 => {}
            METHOD_ZSTD => return Err(Error::Unsupported("Zstandard compression")),
            _ => return Err(Error::Unsupported("this compression method")),
        }
        let first = Counts {
            b1: field(28)?,
            b2: field(64)?,
            b4: field(32)?,
            b8: field(36)?,
        };
        let types = field(40)?;
        if !v5 {
            return Ok(Self {
                len: 72,
                method,
                size1: field(48)?,
                // What follows the buffer has no length of its own here, so the stored size is not trusted.
                stored1: None,
                size2: 0,
                stored2: 0,
                main_counts: first,
                aux_counts: Counts::default(),
                types,
                objects: 0,
                blobs: field(56)?,
            });
        }
        Ok(Self {
            len: 120,
            method,
            size1: field(72)?,
            stored1: Some(field(76)?),
            size2: field(80)?,
            stored2: field(84)?,
            main_counts: Counts {
                b1: field(88)?,
                b2: field(92)?,
                b4: field(96)?,
                b8: field(100)?,
            },
            aux_counts: first,
            types,
            objects: field(108)?,
            blobs: field(56)?,
        })
    }

    /// How many bytes of the block the buffers take, when the header says so (it does not before version 5).
    fn stored_len(&self) -> Option<usize> {
        match (self.method, self.stored1) {
            (METHOD_RAW, _) => self.size1.checked_add(self.size2),
            (_, Some(stored1)) => stored1.checked_add(self.stored2),
            (_, None) => None,
        }
    }

    /// The decoded buffers. The second is empty before version 5.
    fn unpack(&self, body: &[u8]) -> Result<(Vec<u8>, Vec<u8>), Error> {
        let short = Error::Corrupt("the data ends before its declared size");
        if self.method == METHOD_RAW {
            let first = body.get(..self.size1).ok_or(short)?;
            let second = body
                .get(self.size1..)
                .and_then(|rest| rest.get(..self.size2))
                .ok_or(short)?;
            return Ok((first.to_vec(), second.to_vec()));
        }
        let Some(stored1) = self.stored1 else {
            return Ok((lz4::decompress(body, self.size1)?, Vec::new()));
        };
        let first = body.get(..stored1).ok_or(short)?;
        let second = body
            .get(stored1..)
            .and_then(|rest| rest.get(..self.stored2))
            .ok_or(short)?;
        Ok((
            lz4::decompress(first, self.size1)?,
            lz4::decompress(second, self.size2)?,
        ))
    }
}

/// A run of same-sized values that is read front to back.
#[derive(Debug, Clone, Copy)]
struct Lane<'a> {
    data: &'a [u8],
    pos: usize,
    /// Where `data` starts in its buffer.
    base: usize,
}

impl<'a> Lane<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            base: 0,
        }
    }

    fn take<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let bytes = self
            .data
            .get(self.pos..)
            .and_then(|rest| rest.first_chunk::<N>())
            .ok_or(Error::Corrupt("fewer values than the type stream asks for"))?;
        self.pos += N;
        Ok(*bytes)
    }

    fn u8(&mut self) -> Result<u8, Error> {
        Ok(self.take::<1>()?[0])
    }

    fn i32(&mut self) -> Result<i32, Error> {
        Ok(i32::from_le_bytes(self.take()?))
    }
}

struct Lanes<'a> {
    b1: Lane<'a>,
    b2: Lane<'a>,
    b4: Lane<'a>,
    b8: Lane<'a>,
}

impl<'a> Lanes<'a> {
    /// Cuts the four lanes out of `buffer` starting at `start`; also returns where they end. Each lane is aligned
    /// to its value size, counted from the start of the buffer; an empty lane takes no padding, except that the
    /// older layout always ends on a multiple of 8.
    fn split(
        buffer: &'a [u8],
        start: usize,
        counts: Counts,
        pad_empty_tail: bool,
    ) -> Result<(Self, usize), Error> {
        let mut pos = start;
        let mut lane = |count: usize, width: usize, pad_if_empty: bool| {
            if count > 0 || pad_if_empty {
                pos = pos.checked_next_multiple_of(width)?;
            }
            let end = pos.checked_add(count.checked_mul(width)?)?;
            let lane = Lane {
                data: buffer.get(pos..end)?,
                pos: 0,
                base: pos,
            };
            pos = end;
            Some(lane)
        };
        let lanes = (|| {
            Some(Self {
                b1: lane(counts.b1, 1, false)?,
                b2: lane(counts.b2, 2, false)?,
                b4: lane(counts.b4, 4, false)?,
                b8: lane(counts.b8, 8, pad_empty_tail)?,
            })
        })()
        .ok_or(Error::Corrupt("the lanes do not fit the buffer"))?;
        Ok((lanes, pos))
    }
}

/// `count` zero-terminated strings from the start of `data`, and how many bytes they take.
fn read_strings(data: &[u8], count: i32) -> Result<(Vec<String>, usize), Error> {
    let count = usize::try_from(count).map_err(|_| Error::Corrupt("string table"))?;
    // Every string takes at least its terminator, so a count above the byte count is a lie.
    if count > data.len() {
        return Err(Error::Corrupt("string table"));
    }
    let mut strings = Vec::with_capacity(count);
    let mut pos = 0;
    for _ in 0..count {
        let len = data[pos..]
            .iter()
            .position(|&b| b == 0)
            .ok_or(Error::Corrupt("string table"))?;
        strings.push(String::from_utf8_lossy(&data[pos..pos + len]).into_owned());
        pos += len + 1;
    }
    Ok((strings, pos))
}

struct Reader<'a> {
    main: Lanes<'a>,
    /// Version 5's first buffer, where the numbers of "auxiliary" typed arrays live. Before it, they are in `main`.
    aux: Option<Lanes<'a>>,
    /// Version 5 keeps object sizes in their own table; before it they are in the 4-byte lane.
    object_lengths: Option<Lane<'a>>,
    types: Lane<'a>,
    strings: Vec<String>,
    budget: usize,
    max_depth: usize,
}

impl Reader<'_> {
    /// The next type byte, without the bits that announce extra bytes (which are skipped).
    fn kind(&mut self) -> Result<u8, Error> {
        let byte = self.types.u8()?;
        if byte & 0x80 != 0 {
            self.types.u8()?;
        }
        if byte & 0x40 != 0 {
            self.types.u8()?;
        }
        Ok(byte & 0x3F)
    }

    fn length(raw: i32) -> Result<usize, Error> {
        usize::try_from(raw).map_err(|_| Error::Corrupt("a negative length"))
    }

    fn spend(&mut self, values: usize) -> Result<(), Error> {
        self.budget = self
            .budget
            .checked_sub(values)
            .ok_or(Error::TooLarge("values in a block"))?;
        Ok(())
    }

    /// Numbers come from the auxiliary lanes when the value is an element of an "auxiliary" array; strings and the
    /// sizes of arrays and objects always come from the main ones.
    fn value(&mut self, kind: u8, in_aux: bool, depth: usize) -> Result<Value, Error> {
        self.spend(1)?;
        // Version 5 keeps the auxiliary lanes in its first buffer and the main ones in its second.
        let buffer = u8::from(self.aux.is_some() && !in_aux);
        let lanes = match (&mut self.aux, in_aux) {
            (Some(aux), true) => aux,
            _ => &mut self.main,
        };
        Ok(match kind {
            1 => Value::Null,
            2 => Value::Bool(lanes.b1.u8()? != 0),
            3 => Value::Int(i64::from_le_bytes(lanes.b8.take()?)),
            4 => Value::Uint(u64::from_le_bytes(lanes.b8.take()?)),
            5 => Value::Float(f64::from_le_bytes(lanes.b8.take()?)),
            6 => Value::Str(self.main.b4.i32()?),
            7 => Value::Blob,
            8 => {
                let len = Self::length(self.main.b4.i32()?)?;
                self.enter(depth, len)?;
                let mut items = Vec::with_capacity(len.min(1024));
                for _ in 0..len {
                    let kind = self.kind()?;
                    items.push(self.value(kind, false, depth + 1)?);
                }
                Value::Array(items)
            }
            9 => {
                let raw = match &mut self.object_lengths {
                    Some(lengths) => lengths.i32()?,
                    None => self.main.b4.i32()?,
                };
                let len = Self::length(raw)?;
                self.enter(depth, len)?;
                let mut members = Vec::with_capacity(len.min(1024));
                for _ in 0..len {
                    let kind = self.kind()?;
                    let name = self.main.b4.i32()?;
                    members.push((name, self.value(kind, false, depth + 1)?));
                }
                Value::Object(members)
            }
            10 | 24 | 25 => {
                let len = if kind == 10 {
                    Self::length(self.main.b4.i32()?)?
                } else {
                    usize::from(self.main.b1.u8()?)
                };
                self.enter(depth, len)?;
                let element = self.kind()?;
                let mut items = Vec::with_capacity(len.min(1024));
                for _ in 0..len {
                    items.push(self.value(element, kind == 25, depth + 1)?);
                }
                Value::Array(items)
            }
            11 => Value::Int(i64::from(i32::from_le_bytes(lanes.b4.take()?))),
            12 => Value::Uint(u64::from(u32::from_le_bytes(lanes.b4.take()?))),
            13 => Value::Bool(true),
            14 => Value::Bool(false),
            15 => Value::Int(0),
            16 => Value::Int(1),
            17 => Value::Float(0.0),
            18 => Value::Float(1.0),
            19 => {
                let offset = u32::try_from(lanes.b4.base + lanes.b4.pos)
                    .map_err(|_| Error::TooLarge("decoded size"))?;
                let value = f32::from_le_bytes(lanes.b4.take()?);
                Value::F32(value, Slot { buffer, offset })
            }
            20 => Value::Int(i64::from(i16::from_le_bytes(lanes.b2.take()?))),
            21 => Value::Uint(u64::from(u16::from_le_bytes(lanes.b2.take()?))),
            22 => Value::Int(i64::from(i8::from_le_bytes(lanes.b1.take()?))),
            23 => Value::Uint(u64::from(lanes.b1.u8()?)),
            26 => Value::Uint(0),
            27 => Value::Uint(1),
            _ => return Err(Error::Unsupported("a KeyValues3 value type")),
        })
    }

    /// Called before the elements of an array or object are read.
    fn enter(&self, depth: usize, len: usize) -> Result<(), Error> {
        if depth >= self.max_depth {
            return Err(Error::TooLarge("nesting"));
        }
        // A forged length fails here, before two million values are read only to hit the cap.
        if len > self.budget {
            return Err(Error::TooLarge("values in a block"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{self, Packing, Tv, Version};

    const LAYOUTS: [(Version, Packing); 4] = [
        (Version::V4, Packing::Raw),
        (Version::V4, Packing::Lz4),
        (Version::V5, Packing::Raw),
        (Version::V5, Packing::Lz4),
    ];

    fn sample() -> Tv {
        Tv::Object(vec![
            ("null", Tv::Null),
            ("yes", Tv::Flag(true)),
            ("no", Tv::Flag(false)),
            ("byte_bool", Tv::Bool(true)),
            ("int_zero", Tv::IntBit(false)),
            ("int_one", Tv::IntBit(true)),
            ("uint_zero", Tv::UintBit(false)),
            ("uint_one", Tv::UintBit(true)),
            ("double_zero", Tv::DoubleBit(false)),
            ("double_one", Tv::DoubleBit(true)),
            ("i8", Tv::I8(-8)),
            ("u8", Tv::U8(200)),
            ("i16", Tv::I16(-1600)),
            ("u16", Tv::U16(60000)),
            ("i32", Tv::I32(-320_000)),
            ("u32", Tv::U32(4_000_000_000)),
            ("f32", Tv::F32(-0.5)),
            ("i64", Tv::I64(i64::MIN)),
            ("u64", Tv::U64(u64::MAX)),
            ("f64", Tv::F64(94.25)),
            ("text", Tv::Str("root_motion")),
            ("empty", Tv::Str("")),
            ("blob", Tv::Blob),
            (
                "mixed",
                Tv::Array(vec![Tv::I32(1), Tv::Str("two"), Tv::Array(vec![])]),
            ),
            ("typed", Tv::Typed(vec![Tv::I16(1), Tv::I16(2), Tv::I16(3)])),
            ("short", Tv::TypedShort(vec![Tv::F64(1.5), Tv::F64(2.5)])),
            (
                "aux",
                Tv::TypedAux(vec![Tv::F32(0.25), Tv::F32(0.5), Tv::F32(0.75)]),
            ),
            ("aux_bytes", Tv::TypedAux(vec![Tv::U8(7), Tv::U8(9)])),
            ("names", Tv::TypedAux(vec![Tv::Str("a"), Tv::Str("b")])),
            (
                "flagged",
                Tv::Flagged(Box::new(Tv::Str("resource/name.vmat"))),
            ),
            (
                "inner",
                Tv::Object(vec![("deep", Tv::Object(vec![("x", Tv::I32(42))]))]),
            ),
            ("after", Tv::U32(7)),
        ])
    }

    fn floats(node: Node<'_>) -> Vec<f64> {
        node.items()
            .map(|n| n.as_f64().expect("a number"))
            .collect()
    }

    #[test]
    fn every_kind_of_value_reads_back_in_every_layout() {
        for (version, packing) in LAYOUTS {
            let doc = decode(&testing::kv3(&sample(), version, packing))
                .unwrap_or_else(|e| panic!("{version:?} {packing:?}: {e}"));
            let root = doc.root();
            let get = |name: &str| root.get(name).unwrap_or_else(|| panic!("no {name}"));

            assert!(get("null").is_null());
            assert_eq!(get("yes").as_bool(), Some(true));
            assert_eq!(get("no").as_bool(), Some(false));
            assert_eq!(get("byte_bool").as_bool(), Some(true));
            assert_eq!(get("int_zero").as_i64(), Some(0));
            assert_eq!(get("int_one").as_i64(), Some(1));
            assert_eq!(get("uint_zero").as_u64(), Some(0));
            assert_eq!(get("uint_one").as_u64(), Some(1));
            assert_eq!(get("double_zero").as_f64(), Some(0.0));
            assert_eq!(get("double_one").as_f64(), Some(1.0));
            assert_eq!(get("i8").as_i64(), Some(-8));
            assert_eq!(get("u8").as_u64(), Some(200));
            assert_eq!(get("i16").as_i64(), Some(-1600));
            assert_eq!(get("u16").as_u64(), Some(60000));
            assert_eq!(get("i32").as_i64(), Some(-320_000));
            assert_eq!(get("u32").as_u64(), Some(4_000_000_000));
            assert_eq!(get("f32").as_f64(), Some(-0.5));
            assert_eq!(get("i64").as_i64(), Some(i64::MIN));
            assert_eq!(get("u64").as_u64(), Some(u64::MAX));
            assert_eq!(get("f64").as_f64(), Some(94.25));
            assert_eq!(get("text").as_str(), Some("root_motion"));
            assert_eq!(get("empty").as_str(), Some(""));
            assert!(get("blob").as_str().is_none() && !get("blob").is_null());

            let mixed: Vec<Node<'_>> = get("mixed").items().collect();
            assert_eq!(mixed.len(), 3);
            assert_eq!(mixed[0].as_i64(), Some(1));
            assert_eq!(mixed[1].as_str(), Some("two"));
            assert_eq!(mixed[2].items().count(), 0);

            assert_eq!(floats(get("typed")), [1.0, 2.0, 3.0]);
            assert_eq!(floats(get("short")), [1.5, 2.5]);
            assert_eq!(floats(get("aux")), [0.25, 0.5, 0.75]);
            assert_eq!(floats(get("aux_bytes")), [7.0, 9.0]);
            let names: Vec<_> = get("names")
                .items()
                .map(|n| n.as_str().expect("a string"))
                .collect();
            assert_eq!(names, ["a", "b"]);
            assert_eq!(get("flagged").as_str(), Some("resource/name.vmat"));
            let x = get("inner")
                .get("deep")
                .and_then(|d| d.get("x"))
                .expect("the nested member");
            assert_eq!(x.as_i64(), Some(42));
            // Everything before it was taken from the lanes in the right amounts.
            assert_eq!(get("after").as_u64(), Some(7));
        }
    }

    #[test]
    fn the_root_can_be_any_value() {
        for (version, packing) in LAYOUTS {
            let doc =
                decode(&testing::kv3(&Tv::Str("alone"), version, packing)).expect("a valid block");
            assert_eq!(doc.root().as_str(), Some("alone"));
            let doc = decode(&testing::kv3(&Tv::Object(vec![]), version, packing))
                .expect("a valid block");
            assert!(doc.root().get("anything").is_none());
        }
    }

    #[test]
    fn lookups_on_the_wrong_kind_of_value_find_nothing() {
        let doc =
            decode(&testing::kv3(&sample(), Version::V5, Packing::Raw)).expect("a valid block");
        let text = doc.root().get("text").expect("the member");
        assert!(text.get("x").is_none());
        assert!(text.first().is_none());
        assert!(text.as_f64().is_none() && text.as_bool().is_none() && text.as_i64().is_none());
        assert!(doc.root().as_str().is_none());
        assert_eq!(doc.root().get("u64").expect("the member").as_i64(), None);
        assert_eq!(doc.root().get("i8").expect("the member").as_u64(), None);
    }

    #[test]
    fn a_repeated_name_means_the_last_value() {
        let twice = Tv::Object(vec![("k", Tv::I32(1)), ("k", Tv::I32(2))]);
        let doc = decode(&testing::kv3(&twice, Version::V5, Packing::Raw)).expect("a valid block");
        assert_eq!(doc.root().get("k").expect("the member").as_i64(), Some(2));
    }

    #[test]
    fn other_data_is_not_kv3() {
        assert_eq!(decode(b""), Err(Error::NotKv3));
        assert_eq!(decode(b"abc"), Err(Error::NotKv3));
        assert_eq!(decode(b"<!-- kv3 encoding:text -->"), Err(Error::NotKv3));
    }

    #[test]
    fn layouts_this_reader_does_not_know_are_named_not_guessed() {
        let mut block = testing::kv3(&sample(), Version::V5, Packing::Raw);
        for version in [1u8, 2, 3, 6, 9] {
            block[0] = version;
            assert_eq!(
                decode(&block),
                Err(Error::Unsupported("this KeyValues3 version")),
                "version byte {version}"
            );
        }
        block[..4].copy_from_slice(b"VKV\x03");
        assert_eq!(
            decode(&block),
            Err(Error::Unsupported("the oldest KeyValues3 layout"))
        );

        for (version, packing) in LAYOUTS {
            let mut block = testing::kv3(&sample(), version, packing);
            block[20] = 2;
            assert_eq!(
                decode(&block),
                Err(Error::Unsupported("Zstandard compression"))
            );
            block[20] = 3;
            assert_eq!(
                decode(&block),
                Err(Error::Unsupported("this compression method"))
            );
        }
    }

    #[test]
    fn an_unknown_value_type_is_named() {
        // The root's type byte is the first of the type stream: with one string and no lanes it is easy to find.
        for (version, packing) in [(Version::V4, Packing::Raw), (Version::V5, Packing::Raw)] {
            let mut block = testing::kv3(&Tv::Null, version, packing);
            let at = block.len() - 5;
            assert_eq!(block[at], 1, "the null root's type byte");
            block[at] = 28;
            assert_eq!(
                decode(&block),
                Err(Error::Unsupported("a KeyValues3 value type"))
            );
            block[at] = 0;
            assert_eq!(
                decode(&block),
                Err(Error::Unsupported("a KeyValues3 value type"))
            );
        }
    }

    #[test]
    fn no_prefix_of_a_block_panics_and_none_reads_as_whole() {
        for (version, packing) in LAYOUTS {
            let block = testing::kv3(&sample(), version, packing);
            // The last four bytes are an end marker that nothing reads.
            for len in 0..block.len() - 4 {
                assert!(
                    decode(&block[..len]).is_err(),
                    "{version:?} {packing:?} cut to {len}"
                );
            }
        }
    }

    #[test]
    fn no_single_damaged_byte_panics() {
        for (version, packing) in LAYOUTS {
            let block = testing::kv3(&sample(), version, packing);
            for at in 0..block.len() {
                for change in [0x01u8, 0x80, 0xFF] {
                    let mut damaged = block.clone();
                    damaged[at] ^= change;
                    let _ = decode(&damaged);
                }
            }
        }
    }

    #[test]
    fn a_32_bit_float_is_rewritten_in_place_and_nothing_else_changes() {
        for packing in [Packing::Raw, Packing::Lz4] {
            let block = testing::kv3(&sample(), Version::V5, packing);
            let mut unpacked = unpack(&block, Limits::default()).expect("a valid block");
            let root = unpacked.document().root();
            let plain = root
                .get("f32")
                .and_then(Node::f32_slot)
                .expect("a stored float");
            let second = root
                .get("aux")
                .and_then(|a| a.items().nth(1))
                .and_then(Node::f32_slot);
            unpacked.set_f32(plain, 3.5).expect("set");
            unpacked
                .set_f32(second.expect("a stored float"), -7.25)
                .expect("set");
            let out = unpacked.into_block().expect("written");

            let before = decode(&block).expect("a valid block");
            let after = decode(&out).expect("still a valid block");
            assert_eq!(after.root().get("f32").and_then(Node::as_f64), Some(3.5));
            assert_eq!(
                floats(after.root().get("aux").expect("the member")),
                [0.25, -7.25, 0.75]
            );
            for name in ["text", "u64", "i8", "after", "flagged", "f64"] {
                let (was, is) = (before.root().get(name), after.root().get(name));
                assert_eq!(was.map(|n| n.value), is.map(|n| n.value), "{name}");
            }
            assert_eq!(
                floats(after.root().get("short").expect("the member")),
                [1.5, 2.5]
            );
            assert_eq!(out[20], 0, "stored uncompressed");

            // Writing an unchanged block that is already uncompressed gives the same bytes.
            let again = unpack(&out, Limits::default())
                .expect("a valid block")
                .into_block();
            assert_eq!(again.as_deref(), Ok(out.as_slice()));
        }
    }

    #[test]
    fn only_32_bit_floats_have_a_slot() {
        let unpacked = unpack(
            &testing::kv3(&sample(), Version::V5, Packing::Raw),
            Limits::default(),
        );
        let unpacked = unpacked.expect("a valid block");
        let root = unpacked.document().root();
        for name in ["f64", "double_one", "i32", "text", "inner"] {
            assert_eq!(root.get(name).and_then(Node::f32_slot), None, "{name}");
        }
        let doubles = root.get("short").and_then(Node::first);
        assert_eq!(doubles.and_then(Node::f32_slot), None);
    }

    #[test]
    fn a_slot_that_is_not_in_the_block_is_refused() {
        let small = testing::kv3(&Tv::F32(1.0), Version::V5, Packing::Raw);
        let big = testing::kv3(&sample(), Version::V5, Packing::Raw);
        let far = unpack(&big, Limits::default()).expect("a valid block");
        let far = far
            .document()
            .root()
            .get("aux")
            .and_then(|a| a.items().nth(2));
        let far = far.and_then(Node::f32_slot).expect("a stored float");
        let mut unpacked = unpack(&small, Limits::default()).expect("a valid block");
        assert_eq!(
            unpacked.set_f32(far, 2.0),
            Err(Error::Corrupt("a value outside the block"))
        );
    }

    #[test]
    fn what_cannot_be_written_back_is_refused_by_name() {
        let older = testing::kv3(&sample(), Version::V4, Packing::Raw);
        let older = unpack(&older, Limits::default()).expect("a valid block");
        assert_eq!(
            older.into_block(),
            Err(Error::Unsupported("rewriting the older KeyValues3 layout"))
        );

        // A block that says it carries binary blobs: their data follows the buffers in a form this code does not
        // rewrite.
        let mut with_blobs = testing::kv3(&sample(), Version::V5, Packing::Raw);
        with_blobs[56] = 1;
        let with_blobs = unpack(&with_blobs, Limits::default()).expect("a valid block");
        assert_eq!(
            with_blobs.into_block(),
            Err(Error::Unsupported("rewriting a block with binary blobs"))
        );
    }

    fn nested(levels: usize) -> Tv {
        let mut value = Tv::I32(1);
        for _ in 0..levels {
            value = Tv::Array(vec![value]);
        }
        value
    }

    #[test]
    fn nesting_is_capped() {
        let limits = Limits {
            depth: 8,
            ..Limits::default()
        };
        for (version, packing) in LAYOUTS {
            assert!(decode_with(&testing::kv3(&nested(8), version, packing), limits).is_ok());
            assert_eq!(
                decode_with(&testing::kv3(&nested(9), version, packing), limits),
                Err(Error::TooLarge("nesting"))
            );
        }
    }

    #[test]
    fn the_number_of_values_is_capped() {
        let ten = Tv::Typed(vec![Tv::I32(5); 9]);
        let block = testing::kv3(&ten, Version::V5, Packing::Raw);
        let limits = |values| Limits {
            values,
            ..Limits::default()
        };
        assert!(decode_with(&block, limits(10)).is_ok());
        assert_eq!(
            decode_with(&block, limits(9)),
            Err(Error::TooLarge("values in a block"))
        );
    }

    #[test]
    fn an_array_of_values_that_take_no_bytes_cannot_run_forever() {
        // Elements stored in the type byte alone cost nothing in the file, so only the value cap stops a forged
        // length of two billion.
        let zeros = Tv::Typed(vec![Tv::DoubleBit(false); 3]);
        for version in [Version::V4, Version::V5] {
            let mut block = testing::kv3(&zeros, version, Packing::Raw);
            let length = block
                .windows(4)
                .rposition(|w| w == 3i32.to_le_bytes())
                .expect("the array's length");
            block[length..length + 4].copy_from_slice(&i32::MAX.to_le_bytes());
            assert_eq!(decode(&block), Err(Error::TooLarge("values in a block")));
        }
    }

    #[test]
    fn a_negative_length_is_damage() {
        let list = Tv::Array(vec![Tv::Null, Tv::Null, Tv::Null]);
        let mut block = testing::kv3(&list, Version::V5, Packing::Raw);
        let length = block
            .windows(4)
            .rposition(|w| w == 3i32.to_le_bytes())
            .expect("the array's length");
        block[length..length + 4].copy_from_slice(&(-1i32).to_le_bytes());
        assert_eq!(decode(&block), Err(Error::Corrupt("a negative length")));
    }

    #[test]
    fn the_decoded_size_is_checked_before_anything_is_unpacked() {
        let limits = Limits {
            decoded_bytes: 64,
            ..Limits::default()
        };
        for (version, packing) in LAYOUTS {
            let block = testing::kv3(&sample(), version, packing);
            assert_eq!(
                decode_with(&block, limits),
                Err(Error::TooLarge("decoded size"))
            );
        }
    }

    #[test]
    fn a_string_id_outside_the_table_reads_as_empty() {
        let doc = decode(&testing::kv3(&Tv::Str("only"), Version::V5, Packing::Raw))
            .expect("a valid block");
        assert_eq!(doc.string(-1), "");
        assert_eq!(doc.string(1), "");
        assert_eq!(doc.string(0), "only");
    }
}
