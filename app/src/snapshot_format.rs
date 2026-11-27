use std::{fmt, fs, io, path::Path};

use biosim_core::{world::Cell, WORLD_WIDTH};
use bytemuck::cast_slice;

// Layout: magic (4 bytes), generation (u32), time_ms (u64), then the cells.
// Header fields are little-endian; cells are written in native byte order by bytemuck.
pub const MAGIC: [u8; 4] = *b"BSNP";
pub const HEADER_LEN: usize = 16;

const CELL_SIZE: usize = size_of::<Cell>();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotMetadata {
    pub time_ms: u64,
    pub generation: u32,
}

#[derive(Debug)]
pub enum SnapshotError {
    Io(io::Error),
    BadMagic,
    Truncated,
    WrongCellCount { expected: usize, found: usize },
    InvalidCell(u32),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapshotError::Io(err) => write!(f, "could not read snapshot: {err}"),
            SnapshotError::BadMagic => write!(f, "not a snapshot file (bad magic bytes)"),
            SnapshotError::Truncated => write!(f, "snapshot file is shorter than its header"),
            SnapshotError::WrongCellCount { expected, found } => write!(
                f,
                "snapshot has {found} cells but this build's world has {expected}; it was probably saved with a different WORLD_WIDTH"
            ),
            SnapshotError::InvalidCell(value) => write!(f, "snapshot contains an invalid cell value {value}"),
        }
    }
}

impl std::error::Error for SnapshotError {}

impl From<io::Error> for SnapshotError {
    fn from(err: io::Error) -> Self {
        SnapshotError::Io(err)
    }
}

pub fn encode(metadata: &SnapshotMetadata, cells: &[Cell]) -> Vec<u8> {
    let cell_bytes: &[u8] = cast_slice(cells);
    let mut bytes = Vec::with_capacity(HEADER_LEN + cell_bytes.len());
    bytes.extend_from_slice(&MAGIC);
    bytes.extend_from_slice(&metadata.generation.to_le_bytes());
    bytes.extend_from_slice(&metadata.time_ms.to_le_bytes());
    bytes.extend_from_slice(cell_bytes);
    bytes
}

pub fn decode_metadata(bytes: &[u8]) -> Result<SnapshotMetadata, SnapshotError> {
    if bytes.len() < HEADER_LEN {
        return Err(SnapshotError::Truncated);
    }
    if bytes[0..4] != MAGIC {
        return Err(SnapshotError::BadMagic);
    }
    let generation = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let time_ms = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
    Ok(SnapshotMetadata { time_ms, generation })
}

pub fn decode(bytes: &[u8]) -> Result<(SnapshotMetadata, Vec<Cell>), SnapshotError> {
    let metadata = decode_metadata(bytes)?;
    let cell_bytes = &bytes[HEADER_LEN..];

    let expected = WORLD_WIDTH * WORLD_WIDTH;
    let found = cell_bytes.len() / CELL_SIZE;
    if cell_bytes.len() % CELL_SIZE != 0 || found != expected {
        return Err(SnapshotError::WrongCellCount { expected, found });
    }

    // Cells are validated one by one rather than cast, since only 0 and 1 are valid `Cell` values. When Cells become more complicated, we'll likely use bytemuck
    let cells = cell_bytes
        .chunks_exact(CELL_SIZE)
        .map(|chunk| match u32::from_ne_bytes(chunk.try_into().unwrap()) {
            0 => Ok(Cell::Dead),
            1 => Ok(Cell::Alive),
            other => Err(SnapshotError::InvalidCell(other)),
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok((metadata, cells))
}

pub fn write(path: &Path, metadata: &SnapshotMetadata, cells: &[Cell]) -> io::Result<()> {
    fs::write(path, encode(metadata, cells))
}

pub fn read(path: &Path) -> Result<(SnapshotMetadata, Vec<Cell>), SnapshotError> {
    decode(&fs::read(path)?)
}
