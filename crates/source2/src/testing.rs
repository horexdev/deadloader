//! Builders of small resources for tests: a resource container, binary KeyValues3 in the layouts the reader
//! supports, and a hero model with camera points. Tests build their input here, so the repository carries no files
//! taken from the game or from mods.

/// A value to write, with its exact encoding: the format has several ways to store the same number.
#[derive(Debug, Clone, PartialEq)]
pub enum Tv {
    Null,
    /// A boolean stored in the type byte alone.
    Flag(bool),
    /// A boolean stored as a byte.
    Bool(bool),
    /// 0 or 1 stored in the type byte alone, as a 64-bit integer.
    IntBit(bool),
    /// 0 or 1 stored in the type byte alone, as an unsigned 32-bit integer.
    UintBit(bool),
    /// 0.0 or 1.0 stored in the type byte alone.
    DoubleBit(bool),
    I8(i8),
    U8(u8),
    I16(i16),
    U16(u16),
    I32(i32),
    U32(u32),
    F32(f32),
    I64(i64),
    U64(u64),
    F64(f64),
    Str(&'static str),
    Blob,
    Array(Vec<Tv>),
    Object(Vec<(&'static str, Tv)>),
    /// One type for all elements, the length as 32 bits.
    Typed(Vec<Tv>),
    /// One type for all elements, the length as one byte.
    TypedShort(Vec<Tv>),
    /// As `TypedShort`, with the elements' numbers in the auxiliary buffer.
    TypedAux(Vec<Tv>),
    /// A value whose type byte announces a flag byte after it.
    Flagged(Box<Tv>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    V4,
    V5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Packing {
    Raw,
    Lz4,
}

#[derive(Default)]
struct Lanes {
    b1: Vec<u8>,
    b2: Vec<u8>,
    b4: Vec<u8>,
    b8: Vec<u8>,
}

struct Writer {
    v5: bool,
    main: Lanes,
    aux: Lanes,
    types: Vec<u8>,
    object_lengths: Vec<u8>,
    strings: Vec<&'static str>,
}

impl Writer {
    fn string_id(&mut self, s: &'static str) -> i32 {
        let id = match self.strings.iter().position(|known| *known == s) {
            Some(id) => id,
            None => {
                self.strings.push(s);
                self.strings.len() - 1
            }
        };
        i32::try_from(id).expect("few strings")
    }

    fn kind(value: &Tv) -> u8 {
        match value {
            Tv::Null => 1,
            Tv::Bool(_) => 2,
            Tv::I64(_) => 3,
            Tv::U64(_) => 4,
            Tv::F64(_) => 5,
            Tv::Str(_) => 6,
            Tv::Blob => 7,
            Tv::Array(_) => 8,
            Tv::Object(_) => 9,
            Tv::Typed(_) => 10,
            Tv::I32(_) => 11,
            Tv::U32(_) => 12,
            Tv::Flag(true) => 13,
            Tv::Flag(false) => 14,
            Tv::IntBit(false) => 15,
            Tv::IntBit(true) => 16,
            Tv::DoubleBit(false) => 17,
            Tv::DoubleBit(true) => 18,
            Tv::F32(_) => 19,
            Tv::I16(_) => 20,
            Tv::U16(_) => 21,
            Tv::I8(_) => 22,
            Tv::U8(_) => 23,
            Tv::TypedShort(_) => 24,
            Tv::TypedAux(_) => 25,
            Tv::UintBit(false) => 26,
            Tv::UintBit(true) => 27,
            Tv::Flagged(inner) => Self::kind(inner),
        }
    }

    fn type_byte(&mut self, value: &Tv) {
        match value {
            Tv::Flagged(_) => self.types.extend([Self::kind(value) | 0x80, 1]),
            _ => self.types.push(Self::kind(value)),
        }
    }

    /// Writes what follows the type byte. `aux` says the value is an element of a `TypedAux` array.
    fn value(&mut self, value: &Tv, aux: bool) {
        match value {
            Tv::Flagged(inner) => self.value(inner, aux),
            Tv::Null
            | Tv::Flag(_)
            | Tv::IntBit(_)
            | Tv::UintBit(_)
            | Tv::DoubleBit(_)
            | Tv::Blob => {}
            Tv::Bool(v) => self.lanes(aux).b1.push(u8::from(*v)),
            Tv::I8(v) => self.lanes(aux).b1.extend(v.to_le_bytes()),
            Tv::U8(v) => self.lanes(aux).b1.push(*v),
            Tv::I16(v) => self.lanes(aux).b2.extend(v.to_le_bytes()),
            Tv::U16(v) => self.lanes(aux).b2.extend(v.to_le_bytes()),
            Tv::I32(v) => self.lanes(aux).b4.extend(v.to_le_bytes()),
            Tv::U32(v) => self.lanes(aux).b4.extend(v.to_le_bytes()),
            Tv::F32(v) => self.lanes(aux).b4.extend(v.to_le_bytes()),
            Tv::I64(v) => self.lanes(aux).b8.extend(v.to_le_bytes()),
            Tv::U64(v) => self.lanes(aux).b8.extend(v.to_le_bytes()),
            Tv::F64(v) => self.lanes(aux).b8.extend(v.to_le_bytes()),
            Tv::Str(s) => {
                let id = self.string_id(s);
                self.main.b4.extend(id.to_le_bytes());
            }
            Tv::Array(items) => {
                self.main.b4.extend(len32(items.len()));
                for item in items {
                    self.type_byte(item);
                    self.value(item, false);
                }
            }
            Tv::Object(members) => {
                if self.v5 {
                    self.object_lengths.extend(len32(members.len()));
                } else {
                    self.main.b4.extend(len32(members.len()));
                }
                for (name, member) in members {
                    self.type_byte(member);
                    let id = self.string_id(name);
                    self.main.b4.extend(id.to_le_bytes());
                    self.value(member, false);
                }
            }
            Tv::Typed(items) | Tv::TypedShort(items) | Tv::TypedAux(items) => {
                if matches!(value, Tv::Typed(_)) {
                    self.main.b4.extend(len32(items.len()));
                } else {
                    self.main
                        .b1
                        .push(u8::try_from(items.len()).expect("a short array"));
                }
                let first = items.first().expect("typed arrays are never empty");
                self.type_byte(first);
                let in_aux = matches!(value, Tv::TypedAux(_));
                for item in items {
                    assert_eq!(
                        Self::kind(item),
                        Self::kind(first),
                        "one type for all elements"
                    );
                    self.value(item, in_aux);
                }
            }
        }
    }

    fn lanes(&mut self, aux: bool) -> &mut Lanes {
        // Before version 5 there is one buffer, and "auxiliary" elements live in it as well.
        if aux && self.v5 {
            &mut self.aux
        } else {
            &mut self.main
        }
    }
}

fn len32(len: usize) -> [u8; 4] {
    i32::try_from(len).expect("a short list").to_le_bytes()
}

fn pad(out: &mut Vec<u8>, to: usize) {
    while !out.len().is_multiple_of(to) {
        out.push(0);
    }
}

fn count(len: usize) -> [u8; 4] {
    u32::try_from(len).expect("a small buffer").to_le_bytes()
}

/// Lays out the lanes of one buffer after `out`'s current content, the way the format aligns them.
fn lay_out(out: &mut Vec<u8>, lanes: &Lanes, pad_empty_tail: bool) {
    out.extend(&lanes.b1);
    if !lanes.b2.is_empty() {
        pad(out, 2);
        out.extend(&lanes.b2);
    }
    if !lanes.b4.is_empty() {
        pad(out, 4);
        out.extend(&lanes.b4);
    }
    if !lanes.b8.is_empty() {
        pad(out, 8);
        out.extend(&lanes.b8);
    } else if pad_empty_tail {
        pad(out, 8);
    }
}

const TRAILER: u32 = 0xFFEE_DD00;
const LZ4_FRAME: u16 = 16384;

/// A binary KeyValues3 block holding `root`.
pub fn kv3(root: &Tv, version: Version, packing: Packing) -> Vec<u8> {
    let v5 = version == Version::V5;
    let mut w = Writer {
        v5,
        main: Lanes::default(),
        aux: Lanes::default(),
        types: Vec::new(),
        object_lengths: Vec::new(),
        strings: Vec::new(),
    };
    w.type_byte(root);
    w.value(root, false);

    let mut strings = Vec::new();
    for s in &w.strings {
        strings.extend(s.as_bytes());
        strings.push(0);
    }
    let string_count = len32(w.strings.len());

    let pack = |data: &[u8]| match packing {
        Packing::Raw => data.to_vec(),
        Packing::Lz4 => lz4_literals(data),
    };
    let (method, frame) = match packing {
        Packing::Raw => (0u32, 0u16),
        Packing::Lz4 => (1, LZ4_FRAME),
    };

    let mut out = Vec::new();
    out.extend(if v5 { 0x4B56_3305u32 } else { 0x4B56_3304u32 }.to_le_bytes());
    out.extend([0x7C; 16]); // the format id, which the reader does not look at
    out.extend(method.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend(frame.to_le_bytes());

    if v5 {
        // Buffer 1: the string table and the auxiliary lanes; its 4-byte lane starts with the string count.
        let mut first = Lanes {
            b1: strings,
            b2: w.aux.b2.clone(),
            b4: string_count.to_vec(),
            b8: w.aux.b8.clone(),
        };
        first.b1.extend(&w.aux.b1);
        first.b4.extend(&w.aux.b4);
        let mut buffer1 = Vec::new();
        lay_out(&mut buffer1, &first, false);

        let mut buffer2 = w.object_lengths.clone();
        lay_out(&mut buffer2, &w.main, false);
        buffer2.extend(&w.types);
        buffer2.extend(TRAILER.to_le_bytes());

        let (packed1, packed2) = (pack(&buffer1), pack(&buffer2));
        out.extend(count(first.b1.len()));
        out.extend(count(first.b4.len() / 4));
        out.extend(count(first.b8.len() / 8));
        out.extend(count(w.types.len()));
        out.extend([0; 4]); // object and array counts: hints only
        out.extend(count(buffer1.len() + buffer2.len()));
        out.extend(count(packed1.len() + packed2.len()));
        out.extend([0; 8]); // no binary blobs
        out.extend(count(first.b2.len() / 2));
        out.extend([0; 4]);
        out.extend(count(buffer1.len()));
        out.extend(count(packed1.len()));
        out.extend(count(buffer2.len()));
        out.extend(count(packed2.len()));
        out.extend(count(w.main.b1.len()));
        out.extend(count(w.main.b2.len() / 2));
        out.extend(count(w.main.b4.len() / 4));
        out.extend(count(w.main.b8.len() / 8));
        out.extend([0; 4]);
        out.extend(count(w.object_lengths.len() / 4));
        out.extend([0; 8]);
        assert_eq!(out.len(), 120);
        out.extend(packed1);
        out.extend(packed2);
    } else {
        let mut lanes = Lanes {
            b1: w.main.b1.clone(),
            b2: w.main.b2.clone(),
            b4: string_count.to_vec(),
            b8: w.main.b8.clone(),
        };
        lanes.b4.extend(&w.main.b4);
        let mut buffer = Vec::new();
        lay_out(&mut buffer, &lanes, true);
        buffer.extend(&strings);
        buffer.extend(&w.types);
        buffer.extend(TRAILER.to_le_bytes());

        let packed = pack(&buffer);
        out.extend(count(lanes.b1.len()));
        out.extend(count(lanes.b4.len() / 4));
        out.extend(count(lanes.b8.len() / 8));
        out.extend(count(strings.len() + w.types.len()));
        out.extend([0; 4]);
        out.extend(count(buffer.len()));
        out.extend(count(packed.len()));
        out.extend([0; 8]);
        out.extend(count(lanes.b2.len() / 2));
        out.extend([0; 4]);
        assert_eq!(out.len(), 72);
        out.extend(packed);
    }
    out
}

/// A valid LZ4 block that stores `data` as literals only.
pub fn lz4_literals(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 8);
    if data.len() < 15 {
        out.push((data.len() as u8) << 4);
    } else {
        out.push(0xF0);
        let mut rest = data.len() - 15;
        while rest >= 255 {
            out.push(255);
            rest -= 255;
        }
        out.push(rest as u8);
    }
    out.extend(data);
    out
}

/// A resource file with the given blocks.
pub fn resource(blocks: &[([u8; 4], &[u8])]) -> Vec<u8> {
    let table = 16;
    let mut data_at = table + blocks.len() * 12;
    let mut out = Vec::new();
    out.extend([0; 4]); // the file size, filled in below
    out.extend(12u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(8u32.to_le_bytes()); // the table follows this header: 8 bytes after this field's position
    out.extend(count(blocks.len()));
    for (i, (kind, data)) in blocks.iter().enumerate() {
        let field = table + i * 12 + 4;
        out.extend(kind);
        out.extend(count(data_at - field));
        out.extend(count(data.len()));
        data_at += data.len();
    }
    for (_, data) in blocks {
        out.extend(*data);
    }
    let size = count(out.len());
    out[..4].copy_from_slice(&size);
    out
}

/// A camera point of a hero model: its name, the bone it hangs on, and its rotation (x, y, z, w) on that bone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub name: &'static str,
    pub bone: &'static str,
    pub rotation: [f32; 4],
    pub offset: [f32; 3],
    /// A second bone the point also hangs on: its name, rotation and offset there.
    pub second: Option<(&'static str, [f32; 4], [f32; 3])>,
}

/// The rotation every `root_motion` point had before the game update of 2026-10-16.
pub const OLD_ROTATION: [f32; 4] = [-0.5, -0.5, -0.5, 0.5];
/// The rotation the pivots have since.
pub const CURRENT_ROTATION: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

pub fn point(name: &'static str, bone: &'static str, rotation: [f32; 4]) -> Point {
    Point {
        name,
        bone,
        rotation,
        offset: [0.0, 94.0, 0.0],
        second: None,
    }
}

/// The mesh data of a model with these attachments, shaped like the game's.
pub fn mesh(points: &[Point]) -> Tv {
    let vector = |v: &[f32]| Tv::TypedAux(v.iter().map(|x| Tv::F32(*x)).collect());
    let attachments = points
        .iter()
        .map(|p| {
            let second = p.second.unwrap_or(("", CURRENT_ROTATION, [0.0; 3]));
            Tv::Object(vec![
                ("key", Tv::Str(p.name)),
                (
                    "value",
                    Tv::Object(vec![
                        ("m_name", Tv::Str(p.name)),
                        (
                            "m_influenceNames",
                            Tv::Array(vec![Tv::Str(p.bone), Tv::Str(second.0), Tv::Str("")]),
                        ),
                        (
                            "m_vInfluenceRotations",
                            Tv::TypedShort(vec![
                                vector(&p.rotation),
                                vector(&second.1),
                                vector(&CURRENT_ROTATION),
                            ]),
                        ),
                        (
                            "m_vInfluenceOffsets",
                            Tv::TypedShort(vec![
                                vector(&p.offset),
                                vector(&second.2),
                                vector(&[0.0; 3]),
                            ]),
                        ),
                        ("m_influenceWeights", vector(&[1.0, 0.0, 0.0])),
                        (
                            "m_nInfluences",
                            Tv::U8(if p.second.is_some() { 2 } else { 1 }),
                        ),
                        ("m_bIgnoreRotation", Tv::Flag(false)),
                    ]),
                ),
            ])
        })
        .collect();
    Tv::Object(vec![
        ("_class", Tv::Str("CRenderMesh")),
        ("m_attachments", Tv::Array(attachments)),
    ])
}

/// A compiled model with one mesh per item of `meshes`, each carrying its own copy of its camera points.
pub fn model(meshes: &[&[Point]]) -> Vec<u8> {
    let encoded: Vec<Vec<u8>> = meshes
        .iter()
        .map(|points| kv3(&mesh(points), Version::V5, Packing::Lz4))
        .collect();
    let mut blocks: Vec<([u8; 4], &[u8])> = vec![(*b"DATA", b"not looked at")];
    blocks.extend(encoded.iter().map(|m| (*b"MDAT", m.as_slice())));
    resource(&blocks)
}
