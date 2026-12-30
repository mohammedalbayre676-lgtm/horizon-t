//! Clean-room Microsoft XACT Wave Bank (`WBND`, version 46) parser and decoder.
//!
//! Reads header and metadata tables directly without loading large `.xwb` archives
//! (such as Terraria's ~495 MB `Content/Wave Bank.xwb`) into memory, and decodes
//! individual entries on demand for PCM8, PCM16, and MS-ADPCM (`format_tag == 2`).

use std::fmt;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Mutex;

/// Little-endian XACT Wave Bank magic signature (`"WBND"`).
pub const XWB_MAGIC: [u8; 4] = *b"WBND";
/// Big-endian XACT Wave Bank magic signature (`"DNBW"`), rejected cleanly on little-endian PC banks.
pub const XWB_MAGIC_BE: [u8; 4] = *b"DNBW";
/// Canonical XACT3 Wave Bank format version used by Terraria 1.4.5.0 (`Content/Wave Bank.xwb`).
pub const XWB_VERSION_46: u32 = 46;
/// Minimum XACT3 Wave Bank format version supported by this reader.
pub const XWB_MIN_SUPPORTED_VERSION: u32 = 42;
/// Fixed length of the null-padded bank name field inside `WaveBankData`.
pub const XWB_BANK_NAME_SIZE: usize = 64;
/// Number of segment descriptors in an XACT3 Wave Bank header.
pub const XWB_SEGMENT_COUNT: usize = 5;
/// Fixed byte size of the XACT3 `WaveBankHeader` (4 + 4 + 4 + 5 * 8 = 52 bytes).
pub const XWB_HEADER_SIZE: usize = 52;
/// Fixed byte size of the XACT3 `WaveBankData` segment (96 bytes).
pub const XWB_BANK_DATA_SIZE: usize = 96;
/// Standard (non-compact) `WaveBankEntry` metadata size in bytes.
pub const XWB_STANDARD_ENTRY_META_SIZE: u32 = 24;
/// Compact `WaveBankEntryCompact` metadata size in bytes.
pub const XWB_COMPACT_ENTRY_META_SIZE: u32 = 4;

/// Bank type bitmask (`0 = in-memory buffer`, `1 = streaming`).
pub const WAVEBANK_TYPE_STREAMING: u32 = 0x0000_0001;
/// Bank contains an `EntryNames` string table segment.
pub const WAVEBANK_FLAGS_ENTRYNAMES: u32 = 0x0001_0000;
/// Bank uses compact 4-byte entry metadata with a shared `compact_format`.
pub const WAVEBANK_FLAGS_COMPACT: u32 = 0x0002_0000;
/// Bank disables synchronized streaming.
pub const WAVEBANK_FLAGS_SYNC_DISABLED: u32 = 0x0004_0000;
/// Bank includes a seek tables segment.
pub const WAVEBANK_FLAGS_SEEKTABLES: u32 = 0x0008_0000;

/// XACT3 ADPCM mini-wave-format block alignment conversion offset.
///
/// For `format_tag == 2` (ADPCM), XACT encodes `wBlockAlign` as `(bytes_per_block / channels) - 22`.
pub const ADPCM_BLOCK_ALIGN_CONVERSION_OFFSET: u16 = 22;

/// Standard MS-ADPCM step adaptation table (RFC 2361 / Microsoft Multimedia Data Standards).
const MS_ADPCM_ADAPTATION_TABLE: [i32; 16] = [
    230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230,
];

/// Standard MS-ADPCM first linear-prediction coefficients (7 predictor sets).
const MS_ADPCM_COEFF1: [i32; 7] = [256, 512, 0, 192, 240, 460, 392];

/// Standard MS-ADPCM second linear-prediction coefficients (7 predictor sets).
const MS_ADPCM_COEFF2: [i32; 7] = [0, -256, 0, 64, 0, -208, -232];

/// Indices for the 5 segment descriptors in `WaveBankHeader::segments`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum WaveBankSegment {
    BankData = 0,
    EntryMetaData = 1,
    SeekTables = 2,
    EntryNames = 3,
    EntryWaveData = 4,
}

/// Byte or sample region descriptor `(offset, length)` used throughout XWB headers and entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WaveBankRegion {
    pub offset: u32,
    pub length: u32,
}

/// Audio codec tag stored in the low 2 bits of an XACT `WAVEBANKMINIWAVEFORMAT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WaveBankFormatTag {
    Pcm = 0,
    Xma = 1,
    Adpcm = 2,
    Wma = 3,
}

impl WaveBankFormatTag {
    /// Converts a 2-bit raw XACT format tag (`0..=3`) into a `WaveBankFormatTag`.
    #[inline]
    pub const fn from_raw(tag: u8) -> Option<Self> {
        match tag {
            0 => Some(Self::Pcm),
            1 => Some(Self::Xma),
            2 => Some(Self::Adpcm),
            3 => Some(Self::Wma),
            _ => None,
        }
    }

    #[inline]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

/// Structured error type describing XWB parsing or decoding failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XwbError {
    Io(String),
    InvalidMagic([u8; 4]),
    BigEndianUnsupported,
    UnsupportedVersion {
        version: u32,
        header_version: u32,
    },
    MalformedHeader(String),
    MalformedEntryMeta(String),
    EntryIndexOutOfBounds {
        index: usize,
        count: usize,
    },
    UnsupportedProprietaryCodec {
        tag: WaveBankFormatTag,
        index: usize,
    },
    InvalidAudioData(String),
}

impl fmt::Display for XwbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "XWB I/O error: {msg}"),
            Self::InvalidMagic(m) => write!(
                f,
                "XWB invalid magic: expected 'WBND', got {:02X} {:02X} {:02X} {:02X}",
                m[0], m[1], m[2], m[3]
            ),
            Self::BigEndianUnsupported => {
                write!(f, "XWB big-endian ('DNBW') wave banks are not supported")
            }
            Self::UnsupportedVersion {
                version,
                header_version,
            } => write!(
                f,
                "XWB unsupported version {version} (header_version={header_version}); expected XACT3 v{XWB_MIN_SUPPORTED_VERSION}..={XWB_VERSION_46}"
            ),
            Self::MalformedHeader(msg) => write!(f, "XWB malformed header: {msg}"),
            Self::MalformedEntryMeta(msg) => write!(f, "XWB malformed entry metadata: {msg}"),
            Self::EntryIndexOutOfBounds { index, count } => {
                write!(f, "XWB entry index {index} out of bounds (entry_count={count})")
            }
            Self::UnsupportedProprietaryCodec { tag, index } => write!(
                f,
                "XWB unsupported proprietary codec {:?} (format_tag={}) at entry {index}",
                tag,
                tag.as_u8()
            ),
            Self::InvalidAudioData(msg) => write!(f, "XWB invalid audio payload: {msg}"),
        }
    }
}

impl std::error::Error for XwbError {}

impl From<XwbError> for String {
    fn from(err: XwbError) -> Self {
        err.to_string()
    }
}

/// Top-level XACT Wave Bank header (52 bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaveBankHeader {
    pub magic: [u8; 4],
    pub version: u32,
    pub header_version: u32,
    pub segments: [WaveBankRegion; XWB_SEGMENT_COUNT],
}

impl WaveBankHeader {
    #[inline]
    pub const fn segment(&self, seg: WaveBankSegment) -> WaveBankRegion {
        self.segments[seg as usize]
    }

    #[inline]
    pub const fn bank_data(&self) -> WaveBankRegion {
        self.segment(WaveBankSegment::BankData)
    }

    #[inline]
    pub const fn entry_meta_data(&self) -> WaveBankRegion {
        self.segment(WaveBankSegment::EntryMetaData)
    }

    #[inline]
    pub const fn seek_tables(&self) -> WaveBankRegion {
        self.segment(WaveBankSegment::SeekTables)
    }

    #[inline]
    pub const fn entry_names(&self) -> WaveBankRegion {
        self.segment(WaveBankSegment::EntryNames)
    }

    #[inline]
    pub const fn entry_wave_data(&self) -> WaveBankRegion {
        self.segment(WaveBankSegment::EntryWaveData)
    }
}

/// XACT `WAVEBANKDATA` segment (96 bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaveBankData {
    pub flags: u32,
    pub entry_count: u32,
    pub bank_name: String,
    pub bank_name_raw: [u8; XWB_BANK_NAME_SIZE],
    pub entry_meta_element_size: u32,
    pub entry_name_element_size: u32,
    pub alignment: u32,
    pub compact_format: u32,
    pub build_time: u64,
}

impl WaveBankData {
    #[inline]
    pub const fn is_streaming(&self) -> bool {
        (self.flags & WAVEBANK_TYPE_STREAMING) != 0
    }

    #[inline]
    pub const fn is_compact(&self) -> bool {
        (self.flags & WAVEBANK_FLAGS_COMPACT) != 0
    }
}

/// Unpacked XACT `WAVEBANKMINIWAVEFORMAT` bitfield.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MiniWaveFormat {
    pub format_tag: u8,
    pub channels: u16,
    pub sample_rate: u32,
    pub raw_block_align: u8,
    pub block_align: u16,
    pub bits_per_sample: u16,
}

impl MiniWaveFormat {
    /// Unpacks a 32-bit XACT `WAVEBANKMINIWAVEFORMAT` word.
    ///
    /// Bit layout (LSB to MSB):
    /// - bits `0..=1`: `wFormatTag` (`0=PCM`, `1=XMA`, `2=ADPCM`, `3=WMA`)
    /// - bits `2..=4`: `nChannels` (`1..=7`)
    /// - bits `5..=22`: `nSamplesPerSec` (`0..=262143` Hz)
    /// - bits `23..=30`: `wBlockAlign` (`0..=255`; for ADPCM, actual bytes/block = `(raw + 22) * channels`)
    /// - bit `31`: `wBitsPerSample` (`0 => 8-bit` for PCM / `4-bit` for ADPCM, `1 => 16-bit` for PCM)
    pub fn from_u32(raw: u32) -> Self {
        let format_tag = (raw & 0x3) as u8;
        let channels = ((raw >> 2) & 0x7) as u16;
        let sample_rate = (raw >> 5) & 0x3_FFFF;
        let raw_block_align = ((raw >> 23) & 0xFF) as u8;
        let bit_flag = (raw >> 31) & 1;

        let bits_per_sample = match format_tag {
            0 => {
                if bit_flag == 1 {
                    16
                } else {
                    8
                }
            }
            2 => 4,
            _ => {
                if bit_flag == 1 {
                    16
                } else {
                    8
                }
            }
        };

        let block_align = match format_tag {
            0 => {
                let raw_ba = u16::from(raw_block_align);
                if raw_ba > 0 {
                    raw_ba
                } else {
                    channels.saturating_mul(bits_per_sample / 8)
                }
            }
            2 => (u16::from(raw_block_align) + ADPCM_BLOCK_ALIGN_CONVERSION_OFFSET)
                .saturating_mul(channels),
            _ => u16::from(raw_block_align),
        };

        Self {
            format_tag,
            channels,
            sample_rate,
            raw_block_align,
            block_align,
            bits_per_sample,
        }
    }

    /// Packs a `WAVEBANKMINIWAVEFORMAT` 32-bit word from explicit audio parameters.
    ///
    /// For ADPCM (`format_tag == 2`), `block_align_bytes` is the full byte size of one block
    /// across all channels (e.g. `140` for stereo 128-sample blocks).
    pub fn pack(
        format_tag: WaveBankFormatTag,
        channels: u16,
        sample_rate: u32,
        block_align_bytes: u16,
        bits_per_sample: u16,
    ) -> Result<u32, XwbError> {
        if channels == 0 || channels > 7 {
            return Err(XwbError::MalformedEntryMeta(format!(
                "invalid channel count {channels} (expected 1..=7)"
            )));
        }
        if sample_rate == 0 || sample_rate > 0x3_FFFF {
            return Err(XwbError::MalformedEntryMeta(format!(
                "invalid sample rate {sample_rate} (expected 1..=262143)"
            )));
        }

        let raw_block_align: u32 = match format_tag {
            WaveBankFormatTag::Adpcm => {
                if !block_align_bytes.is_multiple_of(channels) {
                    return Err(XwbError::MalformedEntryMeta(format!(
                        "ADPCM block_align {block_align_bytes} is not divisible by channels {channels}"
                    )));
                }
                let per_ch = block_align_bytes / channels;
                if per_ch < ADPCM_BLOCK_ALIGN_CONVERSION_OFFSET {
                    return Err(XwbError::MalformedEntryMeta(format!(
                        "ADPCM per-channel block size {per_ch} < {ADPCM_BLOCK_ALIGN_CONVERSION_OFFSET}"
                    )));
                }
                let encoded = per_ch - ADPCM_BLOCK_ALIGN_CONVERSION_OFFSET;
                if encoded > 0xFF {
                    return Err(XwbError::MalformedEntryMeta(format!(
                        "ADPCM encoded block_align {encoded} exceeds 8-bit field"
                    )));
                }
                u32::from(encoded)
            }
            _ => {
                if block_align_bytes > 0xFF {
                    return Err(XwbError::MalformedEntryMeta(format!(
                        "block_align {block_align_bytes} exceeds 8-bit field"
                    )));
                }
                u32::from(block_align_bytes)
            }
        };

        let bit_flag: u32 = match format_tag {
            WaveBankFormatTag::Pcm => match bits_per_sample {
                8 => 0,
                16 => 1,
                other => {
                    return Err(XwbError::MalformedEntryMeta(format!(
                        "unsupported PCM bits_per_sample {other} (expected 8 or 16)"
                    )));
                }
            },
            WaveBankFormatTag::Adpcm => 0,
            _ => u32::from(bits_per_sample >= 16),
        };

        Ok(u32::from(format_tag.as_u8())
            | (u32::from(channels) << 2)
            | (sample_rate << 5)
            | (raw_block_align << 23)
            | (bit_flag << 31))
    }
}

/// Parsed metadata for a single wave entry inside an XWB bank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaveBankEntry {
    pub flags_and_duration: u32,
    pub format_tag: u8,
    pub channels: u16,
    pub sample_rate: u32,
    pub block_align: u16,
    pub bits_per_sample: u16,
    pub play_region: WaveBankRegion,
    pub loop_region: WaveBankRegion,
    pub name: Option<String>,
}

impl WaveBankEntry {
    /// Entry flags stored in the low 4 bits of `flags_and_duration`.
    #[inline]
    pub const fn flags(&self) -> u8 {
        (self.flags_and_duration & 0xF) as u8
    }

    /// Entry playback duration in sample frames (high 28 bits of `flags_and_duration`).
    #[inline]
    pub const fn duration_samples(&self) -> u32 {
        self.flags_and_duration >> 4
    }

    /// Returns the typed `WaveBankFormatTag` for this entry.
    #[inline]
    pub const fn format(&self) -> Option<WaveBankFormatTag> {
        WaveBankFormatTag::from_raw(self.format_tag)
    }
}

enum XwbBackend {
    File(File),
    Memory(Vec<u8>),
}

impl XwbBackend {
    fn len(&mut self) -> Result<u64, XwbError> {
        match self {
            Self::File(file) => file
                .metadata()
                .map(|m| m.len())
                .map_err(|e| XwbError::Io(e.to_string())),
            Self::Memory(buf) => Ok(buf.len() as u64),
        }
    }

    fn read_exact_at(&mut self, offset: u64, dst: &mut [u8]) -> Result<(), XwbError> {
        match self {
            Self::File(file) => {
                file.seek(SeekFrom::Start(offset))
                    .map_err(|e| XwbError::Io(e.to_string()))?;
                file.read_exact(dst)
                    .map_err(|e| XwbError::Io(e.to_string()))
            }
            Self::Memory(buf) => {
                let start = usize::try_from(offset)
                    .map_err(|_| XwbError::MalformedHeader("offset exceeds usize".to_string()))?;
                let end = start.checked_add(dst.len()).ok_or_else(|| {
                    XwbError::MalformedHeader("region length overflow".to_string())
                })?;
                if end > buf.len() {
                    return Err(XwbError::Io(format!(
                        "unexpected EOF reading {len} bytes at offset {offset} (total {total})",
                        len = dst.len(),
                        total = buf.len()
                    )));
                }
                dst.copy_from_slice(&buf[start..end]);
                Ok(())
            }
        }
    }
}

/// On-demand, read-only XACT Wave Bank (`WBND` v46) reader.
///
/// Only the header and entry metadata tables are read on [`XwbReader::open`]; wave audio
/// payloads are streamed directly from disk per entry without buffering the entire archive.
pub struct XwbReader {
    header: WaveBankHeader,
    bank_data: WaveBankData,
    entries: Vec<WaveBankEntry>,
    total_size: u64,
    backend: Mutex<XwbBackend>,
}

impl fmt::Debug for XwbReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("XwbReader")
            .field("header", &self.header)
            .field("bank_data", &self.bank_data)
            .field("entry_count", &self.entries.len())
            .field("total_size", &self.total_size)
            .finish()
    }
}

impl XwbReader {
    /// Opens an `.xwb` file read-only, parsing ONLY its header and metadata tables.
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| XwbError::Io(e.to_string()).to_string())?;
        Self::from_backend(XwbBackend::File(file)).map_err(Into::into)
    }

    /// Parses an XWB archive from an in-memory byte vector (useful for tests or embedded banks).
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, String> {
        Self::from_backend(XwbBackend::Memory(bytes)).map_err(Into::into)
    }

    fn from_backend(mut backend: XwbBackend) -> Result<Self, XwbError> {
        let total_size = backend.len()?;
        if total_size < XWB_HEADER_SIZE as u64 {
            return Err(XwbError::MalformedHeader(format!(
                "file too small ({total_size} bytes, need at least {XWB_HEADER_SIZE})"
            )));
        }

        // 1. Read 52-byte WaveBankHeader.
        let mut hdr_buf = [0u8; XWB_HEADER_SIZE];
        backend.read_exact_at(0, &mut hdr_buf)?;
        let header = parse_header(&hdr_buf)?;

        // 2. Read 96-byte WaveBankData segment.
        let bd_region = header.bank_data();
        if (bd_region.length as usize) < XWB_BANK_DATA_SIZE {
            return Err(XwbError::MalformedHeader(format!(
                "BankData segment too small ({} bytes, need at least {XWB_BANK_DATA_SIZE})",
                bd_region.length
            )));
        }
        validate_region_bounds("BankData", bd_region, total_size)?;
        let mut bd_buf = [0u8; XWB_BANK_DATA_SIZE];
        backend.read_exact_at(u64::from(bd_region.offset), &mut bd_buf)?;
        let bank_data = parse_bank_data(&bd_buf)?;

        // 3. Validate EntryWaveData segment bounds.
        let wave_region = header.entry_wave_data();
        validate_region_bounds("EntryWaveData", wave_region, total_size)?;

        // 4. Optional EntryNames table.
        let names = read_entry_names(&mut backend, &header, &bank_data, total_size)?;

        // 5. Read EntryMetaData segment.
        let entries = read_entry_metadata(&mut backend, &header, &bank_data, &names, total_size)?;

        Ok(Self {
            header,
            bank_data,
            entries,
            total_size,
            backend: Mutex::new(backend),
        })
    }

    /// Returns the parsed top-level `WaveBankHeader`.
    #[inline]
    pub fn header(&self) -> &WaveBankHeader {
        &self.header
    }

    /// Returns the parsed `WaveBankData` descriptor.
    #[inline]
    pub fn bank_data(&self) -> &WaveBankData {
        &self.bank_data
    }

    /// Returns the number of wave entries stored in the bank.
    #[inline]
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Returns metadata for entry `index`, or `None` if out of bounds.
    #[inline]
    pub fn entry_info(&self, index: usize) -> Option<&WaveBankEntry> {
        self.entries.get(index)
    }

    /// Reads and decodes entry `index` into `(sample_rate, channels, interleaved_pcm16_samples)`.
    ///
    /// Supports uncompressed PCM8/PCM16 (`format_tag == 0`) and MS-ADPCM (`format_tag == 2`).
    /// Returns an explicit structured error for proprietary XMA (`1`) and WMA (`3`) codecs.
    pub fn read_entry_pcm16(&self, index: usize) -> Result<(u32, u16, Vec<i16>), String> {
        self.read_entry_pcm16_typed(index).map_err(Into::into)
    }

    /// Typed variant of [`XwbReader::read_entry_pcm16`] returning [`XwbError`].
    pub fn read_entry_pcm16_typed(&self, index: usize) -> Result<(u32, u16, Vec<i16>), XwbError> {
        let entry = self
            .entries
            .get(index)
            .ok_or(XwbError::EntryIndexOutOfBounds {
                index,
                count: self.entries.len(),
            })?;

        let format_tag = entry.format().ok_or_else(|| {
            XwbError::MalformedEntryMeta(format!(
                "invalid format_tag {} at entry {index}",
                entry.format_tag
            ))
        })?;

        match format_tag {
            WaveBankFormatTag::Xma | WaveBankFormatTag::Wma => {
                return Err(XwbError::UnsupportedProprietaryCodec {
                    tag: format_tag,
                    index,
                });
            }
            WaveBankFormatTag::Pcm | WaveBankFormatTag::Adpcm => {}
        }

        if entry.channels == 0 {
            return Err(XwbError::InvalidAudioData(format!(
                "entry {index} has 0 channels"
            )));
        }
        if entry.sample_rate == 0 {
            return Err(XwbError::InvalidAudioData(format!(
                "entry {index} has sample_rate 0"
            )));
        }

        let wave_base = u64::from(self.header.entry_wave_data().offset);
        let play_offset = wave_base
            .checked_add(u64::from(entry.play_region.offset))
            .ok_or_else(|| XwbError::InvalidAudioData("play_region offset overflow".to_string()))?;
        let play_len = entry.play_region.length as usize;
        let play_end = play_offset
            .checked_add(u64::from(entry.play_region.length))
            .ok_or_else(|| XwbError::InvalidAudioData("play_region end overflow".to_string()))?;
        let wave_end = wave_base
            .checked_add(u64::from(self.header.entry_wave_data().length))
            .ok_or_else(|| XwbError::MalformedHeader("EntryWaveData end overflow".to_string()))?;

        if play_end > wave_end || play_end > self.total_size {
            return Err(XwbError::InvalidAudioData(format!(
                "entry {index} play_region ({play_offset}..{play_end}) exceeds wave data bounds ({wave_base}..{wave_end})"
            )));
        }

        let mut raw = vec![0u8; play_len];
        {
            let mut backend = self
                .backend
                .lock()
                .map_err(|_| XwbError::Io("XWB reader mutex poisoned".to_string()))?;
            backend.read_exact_at(play_offset, &mut raw)?;
        }

        let mut samples = match format_tag {
            WaveBankFormatTag::Pcm => {
                decode_pcm_to_i16(&raw, entry.bits_per_sample, entry.channels)?
            }
            WaveBankFormatTag::Adpcm => {
                decode_ms_adpcm_to_i16(&raw, entry.channels, entry.block_align)?
            }
            WaveBankFormatTag::Xma | WaveBankFormatTag::Wma => unreachable!(),
        };

        // Trim trailing padding samples if duration_samples specifies an exact sample frame count.
        let expected_samples =
            (entry.duration_samples() as usize).saturating_mul(usize::from(entry.channels));
        if expected_samples > 0 && samples.len() > expected_samples {
            samples.truncate(expected_samples);
        }

        Ok((entry.sample_rate, entry.channels, samples))
    }

    /// Reads and decodes up to `max_frames` sample frames from entry `index` into
    /// `(sample_rate, channels, interleaved_pcm16_samples)` without loading the full entry.
    ///
    /// Useful for fast streaming peeks and validating large MS-ADPCM banks (such as all 104
    /// entries in Terraria's ~495 MB `Wave Bank.xwb`) with minimal I/O and memory.
    pub fn read_entry_pcm16_prefix(
        &self,
        index: usize,
        max_frames: usize,
    ) -> Result<(u32, u16, Vec<i16>), String> {
        self.read_entry_pcm16_prefix_typed(index, max_frames)
            .map_err(Into::into)
    }

    /// Typed variant of [`XwbReader::read_entry_pcm16_prefix`] returning [`XwbError`].
    pub fn read_entry_pcm16_prefix_typed(
        &self,
        index: usize,
        max_frames: usize,
    ) -> Result<(u32, u16, Vec<i16>), XwbError> {
        let entry = self
            .entries
            .get(index)
            .ok_or(XwbError::EntryIndexOutOfBounds {
                index,
                count: self.entries.len(),
            })?;

        let format_tag = entry.format().ok_or_else(|| {
            XwbError::MalformedEntryMeta(format!(
                "invalid format_tag {} at entry {index}",
                entry.format_tag
            ))
        })?;

        match format_tag {
            WaveBankFormatTag::Xma | WaveBankFormatTag::Wma => {
                return Err(XwbError::UnsupportedProprietaryCodec {
                    tag: format_tag,
                    index,
                });
            }
            WaveBankFormatTag::Pcm | WaveBankFormatTag::Adpcm => {}
        }

        if entry.channels == 0 {
            return Err(XwbError::InvalidAudioData(format!(
                "entry {index} has 0 channels"
            )));
        }
        if entry.sample_rate == 0 {
            return Err(XwbError::InvalidAudioData(format!(
                "entry {index} has sample_rate 0"
            )));
        }
        if max_frames == 0 {
            return Ok((entry.sample_rate, entry.channels, Vec::new()));
        }

        let wave_base = u64::from(self.header.entry_wave_data().offset);
        let play_offset = wave_base
            .checked_add(u64::from(entry.play_region.offset))
            .ok_or_else(|| XwbError::InvalidAudioData("play_region offset overflow".to_string()))?;
        let play_len = entry.play_region.length as usize;
        let play_end = play_offset
            .checked_add(u64::from(entry.play_region.length))
            .ok_or_else(|| XwbError::InvalidAudioData("play_region end overflow".to_string()))?;
        let wave_end = wave_base
            .checked_add(u64::from(self.header.entry_wave_data().length))
            .ok_or_else(|| XwbError::MalformedHeader("EntryWaveData end overflow".to_string()))?;

        if play_end > wave_end || play_end > self.total_size {
            return Err(XwbError::InvalidAudioData(format!(
                "entry {index} play_region ({play_offset}..{play_end}) exceeds wave data bounds ({wave_base}..{wave_end})"
            )));
        }

        let target_frames = if entry.duration_samples() > 0 {
            max_frames.min(entry.duration_samples() as usize)
        } else {
            max_frames
        };

        let bytes_to_read = match format_tag {
            WaveBankFormatTag::Pcm => {
                let bytes_per_sample = usize::from(entry.bits_per_sample / 8).max(1);
                let frame_bytes = usize::from(entry.channels).saturating_mul(bytes_per_sample);
                target_frames.saturating_mul(frame_bytes).min(play_len)
            }
            WaveBankFormatTag::Adpcm => {
                let ch = usize::from(entry.channels);
                let header_bytes = ch * 7;
                let block_size = usize::from(entry.block_align);
                if block_size < header_bytes || (ch != 1 && ch != 2) {
                    play_len
                } else {
                    let frames_per_block = (2 + ((block_size - header_bytes) * 2) / ch).max(1);
                    let blocks_needed = target_frames.div_ceil(frames_per_block);
                    blocks_needed.saturating_mul(block_size).min(play_len)
                }
            }
            WaveBankFormatTag::Xma | WaveBankFormatTag::Wma => unreachable!(),
        };

        let mut raw = vec![0u8; bytes_to_read];
        {
            let mut backend = self
                .backend
                .lock()
                .map_err(|_| XwbError::Io("XWB reader mutex poisoned".to_string()))?;
            backend.read_exact_at(play_offset, &mut raw)?;
        }

        let mut samples = match format_tag {
            WaveBankFormatTag::Pcm => {
                decode_pcm_to_i16(&raw, entry.bits_per_sample, entry.channels)?
            }
            WaveBankFormatTag::Adpcm => {
                decode_ms_adpcm_to_i16(&raw, entry.channels, entry.block_align)?
            }
            WaveBankFormatTag::Xma | WaveBankFormatTag::Wma => unreachable!(),
        };

        let max_samples = target_frames.saturating_mul(usize::from(entry.channels));
        if samples.len() > max_samples {
            samples.truncate(max_samples);
        }

        Ok((entry.sample_rate, entry.channels, samples))
    }
}

fn read_u32_le(buf: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        buf[offset],
        buf[offset + 1],
        buf[offset + 2],
        buf[offset + 3],
    ])
}

fn read_u64_le(buf: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes([
        buf[offset],
        buf[offset + 1],
        buf[offset + 2],
        buf[offset + 3],
        buf[offset + 4],
        buf[offset + 5],
        buf[offset + 6],
        buf[offset + 7],
    ])
}

fn parse_header(buf: &[u8; XWB_HEADER_SIZE]) -> Result<WaveBankHeader, XwbError> {
    let magic = [buf[0], buf[1], buf[2], buf[3]];
    if magic == XWB_MAGIC_BE {
        return Err(XwbError::BigEndianUnsupported);
    }
    if magic != XWB_MAGIC {
        return Err(XwbError::InvalidMagic(magic));
    }

    let version = read_u32_le(buf, 4);
    let header_version = read_u32_le(buf, 8);
    if !(XWB_MIN_SUPPORTED_VERSION..=XWB_VERSION_46).contains(&version) {
        return Err(XwbError::UnsupportedVersion {
            version,
            header_version,
        });
    }

    let mut segments = [WaveBankRegion::default(); XWB_SEGMENT_COUNT];
    for (idx, seg) in segments.iter_mut().enumerate() {
        let base = 12 + idx * 8;
        seg.offset = read_u32_le(buf, base);
        seg.length = read_u32_le(buf, base + 4);
    }

    Ok(WaveBankHeader {
        magic,
        version,
        header_version,
        segments,
    })
}

fn parse_bank_data(buf: &[u8; XWB_BANK_DATA_SIZE]) -> Result<WaveBankData, XwbError> {
    let flags = read_u32_le(buf, 0);
    let entry_count = read_u32_le(buf, 4);

    let mut bank_name_raw = [0u8; XWB_BANK_NAME_SIZE];
    bank_name_raw.copy_from_slice(&buf[8..8 + XWB_BANK_NAME_SIZE]);
    let nul_pos = bank_name_raw
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(XWB_BANK_NAME_SIZE);
    let bank_name = String::from_utf8_lossy(&bank_name_raw[..nul_pos]).into_owned();

    let entry_meta_element_size = read_u32_le(buf, 72);
    let entry_name_element_size = read_u32_le(buf, 76);
    let alignment = read_u32_le(buf, 80);
    let compact_format = read_u32_le(buf, 84);
    let build_time = read_u64_le(buf, 88);

    Ok(WaveBankData {
        flags,
        entry_count,
        bank_name,
        bank_name_raw,
        entry_meta_element_size,
        entry_name_element_size,
        alignment,
        compact_format,
        build_time,
    })
}

fn validate_region_bounds(
    label: &str,
    region: WaveBankRegion,
    total_size: u64,
) -> Result<(), XwbError> {
    if region.length == 0 {
        return Ok(());
    }
    let end = u64::from(region.offset)
        .checked_add(u64::from(region.length))
        .ok_or_else(|| XwbError::MalformedHeader(format!("{label} region overflow")))?;
    if end > total_size {
        return Err(XwbError::MalformedHeader(format!(
            "{label} region ({}..{end}) exceeds file size ({total_size})",
            region.offset
        )));
    }
    Ok(())
}

fn read_entry_names(
    backend: &mut XwbBackend,
    header: &WaveBankHeader,
    bank_data: &WaveBankData,
    total_size: u64,
) -> Result<Vec<Option<String>>, XwbError> {
    let count = bank_data.entry_count as usize;
    let names_region = header.entry_names();
    if names_region.length == 0 || bank_data.entry_name_element_size == 0 {
        return Ok(vec![None; count]);
    }
    validate_region_bounds("EntryNames", names_region, total_size)?;

    let stride = bank_data.entry_name_element_size as usize;
    let required = count
        .checked_mul(stride)
        .ok_or_else(|| XwbError::MalformedHeader("EntryNames size overflow".to_string()))?;
    if required > names_region.length as usize {
        return Err(XwbError::MalformedHeader(format!(
            "EntryNames segment ({} bytes) smaller than entry_count * stride ({required})",
            names_region.length
        )));
    }

    let mut raw = vec![0u8; required];
    backend.read_exact_at(u64::from(names_region.offset), &mut raw)?;

    let mut out = Vec::with_capacity(count);
    for chunk in raw.chunks_exact(stride) {
        let nul = chunk.iter().position(|&b| b == 0).unwrap_or(chunk.len());
        out.push(Some(String::from_utf8_lossy(&chunk[..nul]).into_owned()));
    }
    Ok(out)
}

fn read_entry_metadata(
    backend: &mut XwbBackend,
    header: &WaveBankHeader,
    bank_data: &WaveBankData,
    names: &[Option<String>],
    total_size: u64,
) -> Result<Vec<WaveBankEntry>, XwbError> {
    let count = bank_data.entry_count as usize;
    let meta_region = header.entry_meta_data();
    if count == 0 {
        return Ok(Vec::new());
    }
    validate_region_bounds("EntryMetaData", meta_region, total_size)?;

    let stride = bank_data.entry_meta_element_size as usize;
    let required = count
        .checked_mul(stride)
        .ok_or_else(|| XwbError::MalformedEntryMeta("EntryMetaData size overflow".to_string()))?;
    if required > meta_region.length as usize {
        return Err(XwbError::MalformedEntryMeta(format!(
            "EntryMetaData segment ({} bytes) smaller than entry_count * stride ({required})",
            meta_region.length
        )));
    }

    let mut raw = vec![0u8; required];
    backend.read_exact_at(u64::from(meta_region.offset), &mut raw)?;

    let mut entries = Vec::with_capacity(count);
    if bank_data.is_compact() {
        if stride < XWB_COMPACT_ENTRY_META_SIZE as usize {
            return Err(XwbError::MalformedEntryMeta(format!(
                "compact entry stride {stride} < {XWB_COMPACT_ENTRY_META_SIZE}"
            )));
        }
        let fmt = MiniWaveFormat::from_u32(bank_data.compact_format);
        let align = bank_data.alignment.max(1);
        let wave_len = header.entry_wave_data().length;

        let mut offsets_and_devs = Vec::with_capacity(count);
        for idx in 0..count {
            let word = read_u32_le(&raw, idx * stride);
            let offset = (word & 0x001F_FFFF).saturating_mul(align);
            let length_dev = (word >> 21) & 0x7FF;
            offsets_and_devs.push((offset, length_dev));
        }

        for idx in 0..count {
            let (offset, length_dev) = offsets_and_devs[idx];
            let next_offset = if idx + 1 < count {
                offsets_and_devs[idx + 1].0
            } else {
                wave_len
            };
            let length = next_offset
                .saturating_sub(offset)
                .saturating_sub(length_dev);
            entries.push(WaveBankEntry {
                flags_and_duration: 0,
                format_tag: fmt.format_tag,
                channels: fmt.channels,
                sample_rate: fmt.sample_rate,
                block_align: fmt.block_align,
                bits_per_sample: fmt.bits_per_sample,
                play_region: WaveBankRegion { offset, length },
                loop_region: WaveBankRegion::default(),
                name: names.get(idx).cloned().flatten(),
            });
        }
    } else {
        if stride < XWB_STANDARD_ENTRY_META_SIZE as usize {
            return Err(XwbError::MalformedEntryMeta(format!(
                "standard entry stride {stride} < {XWB_STANDARD_ENTRY_META_SIZE}"
            )));
        }
        for idx in 0..count {
            let base = idx * stride;
            let flags_and_duration = read_u32_le(&raw, base);
            let format_word = read_u32_le(&raw, base + 4);
            let play_offset = read_u32_le(&raw, base + 8);
            let play_length = read_u32_le(&raw, base + 12);
            let loop_start = read_u32_le(&raw, base + 16);
            let loop_length = read_u32_le(&raw, base + 20);
            let fmt = MiniWaveFormat::from_u32(format_word);

            entries.push(WaveBankEntry {
                flags_and_duration,
                format_tag: fmt.format_tag,
                channels: fmt.channels,
                sample_rate: fmt.sample_rate,
                block_align: fmt.block_align,
                bits_per_sample: fmt.bits_per_sample,
                play_region: WaveBankRegion {
                    offset: play_offset,
                    length: play_length,
                },
                loop_region: WaveBankRegion {
                    offset: loop_start,
                    length: loop_length,
                },
                name: names.get(idx).cloned().flatten(),
            });
        }
    }

    Ok(entries)
}

/// Decodes uncompressed PCM8 (unsigned 8-bit) or PCM16 (signed little-endian 16-bit) into `Vec<i16>`.
pub fn decode_pcm_to_i16(
    raw: &[u8],
    bits_per_sample: u16,
    channels: u16,
) -> Result<Vec<i16>, XwbError> {
    if channels == 0 {
        return Err(XwbError::InvalidAudioData(
            "PCM stream has 0 channels".to_string(),
        ));
    }
    match bits_per_sample {
        8 => {
            let frame_bytes = usize::from(channels);
            if !raw.len().is_multiple_of(frame_bytes) {
                return Err(XwbError::InvalidAudioData(format!(
                    "PCM8 payload length {} is not aligned to {frame_bytes}-byte frames",
                    raw.len()
                )));
            }
            Ok(raw.iter().map(|&b| (i16::from(b) - 128) << 8).collect())
        }
        16 => {
            let frame_bytes = usize::from(channels) * 2;
            if !raw.len().is_multiple_of(frame_bytes) {
                return Err(XwbError::InvalidAudioData(format!(
                    "PCM16 payload length {} is not aligned to {frame_bytes}-byte frames",
                    raw.len()
                )));
            }
            Ok(raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| i16::from_le_bytes(*pair))
                .collect())
        }
        other => Err(XwbError::InvalidAudioData(format!(
            "unsupported PCM bit depth {other} (expected 8 or 16)"
        ))),
    }
}

/// Decodes a clean-room Microsoft ADPCM (`format_tag == 2`) byte stream into interleaved `i16` PCM.
///
/// Supports mono (`channels == 1`) and stereo (`channels == 2`) MS-ADPCM blocks.
pub fn decode_ms_adpcm_to_i16(
    raw: &[u8],
    channels: u16,
    block_align: u16,
) -> Result<Vec<i16>, XwbError> {
    let ch = usize::from(channels);
    if ch != 1 && ch != 2 {
        return Err(XwbError::InvalidAudioData(format!(
            "MS-ADPCM supports 1 or 2 channels, got {channels}"
        )));
    }
    let header_bytes = ch * 7;
    let block_size = usize::from(block_align);
    if block_size < header_bytes {
        return Err(XwbError::InvalidAudioData(format!(
            "MS-ADPCM block_align {block_align} smaller than block header ({header_bytes} bytes)"
        )));
    }
    if raw.is_empty() {
        return Ok(Vec::new());
    }

    let data_bytes_per_block = block_size - header_bytes;
    let full_blocks = raw.len() / block_size;
    let rem_bytes = raw.len() % block_size;
    let samples_per_block = (2 + (data_bytes_per_block * 2) / ch) * ch;
    let mut out = Vec::with_capacity(
        full_blocks
            .saturating_add(usize::from(rem_bytes >= header_bytes))
            .saturating_mul(samples_per_block),
    );

    let mut offset = 0usize;
    while offset + header_bytes <= raw.len() {
        let end = (offset + block_size).min(raw.len());
        let block = &raw[offset..end];
        decode_ms_adpcm_block(block, ch, &mut out)?;
        offset += block_size;
    }

    Ok(out)
}

#[inline]
fn decode_ms_adpcm_nibble(
    nibble: u8,
    coeff1: i32,
    coeff2: i32,
    delta: &mut i32,
    samp1: &mut i16,
    samp2: &mut i16,
) -> i16 {
    let signed_nibble = if nibble >= 8 {
        i32::from(nibble) - 16
    } else {
        i32::from(nibble)
    };

    let predicted = ((i32::from(*samp1) * coeff1) + (i32::from(*samp2) * coeff2)) >> 8;
    let sample =
        (predicted + signed_nibble * *delta).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;

    *samp2 = *samp1;
    *samp1 = sample;
    *delta = ((MS_ADPCM_ADAPTATION_TABLE[usize::from(nibble)] * *delta) >> 8).max(16);

    sample
}

fn decode_ms_adpcm_block(
    block: &[u8],
    channels: usize,
    out: &mut Vec<i16>,
) -> Result<(), XwbError> {
    let mut coeff1 = [0i32; 2];
    let mut coeff2 = [0i32; 2];
    let mut delta = [0i32; 2];
    let mut samp1 = [0i16; 2];
    let mut samp2 = [0i16; 2];

    for c in 0..channels {
        let pred = usize::from(block[c]);
        if pred >= MS_ADPCM_COEFF1.len() {
            return Err(XwbError::InvalidAudioData(format!(
                "invalid MS-ADPCM predictor index {pred} (must be 0..=6)"
            )));
        }
        coeff1[c] = MS_ADPCM_COEFF1[pred];
        coeff2[c] = MS_ADPCM_COEFF2[pred];

        let delta_off = channels + c * 2;
        delta[c] = i32::from(i16::from_le_bytes([block[delta_off], block[delta_off + 1]])).max(16);

        let s1_off = channels * 3 + c * 2;
        samp1[c] = i16::from_le_bytes([block[s1_off], block[s1_off + 1]]);

        let s2_off = channels * 5 + c * 2;
        samp2[c] = i16::from_le_bytes([block[s2_off], block[s2_off + 1]]);
    }

    // Emit the two initial samples from the block header: samp2 (older), then samp1 (newer).
    for &s in &samp2[..channels] {
        out.push(s);
    }
    for &s in &samp1[..channels] {
        out.push(s);
    }

    let payload = &block[channels * 7..];
    if channels == 1 {
        for &byte in payload {
            let hi = (byte >> 4) & 0x0F;
            let lo = byte & 0x0F;
            out.push(decode_ms_adpcm_nibble(
                hi,
                coeff1[0],
                coeff2[0],
                &mut delta[0],
                &mut samp1[0],
                &mut samp2[0],
            ));
            out.push(decode_ms_adpcm_nibble(
                lo,
                coeff1[0],
                coeff2[0],
                &mut delta[0],
                &mut samp1[0],
                &mut samp2[0],
            ));
        }
    } else {
        for &byte in payload {
            let hi = (byte >> 4) & 0x0F;
            let lo = byte & 0x0F;
            out.push(decode_ms_adpcm_nibble(
                hi,
                coeff1[0],
                coeff2[0],
                &mut delta[0],
                &mut samp1[0],
                &mut samp2[0],
            ));
            out.push(decode_ms_adpcm_nibble(
                lo,
                coeff1[1],
                coeff2[1],
                &mut delta[1],
                &mut samp1[1],
                &mut samp2[1],
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SyntheticEntrySpec {
        name: Option<&'static str>,
        format_tag: WaveBankFormatTag,
        channels: u16,
        sample_rate: u32,
        block_align: u16,
        bits_per_sample: u16,
        duration_samples: u32,
        payload: Vec<u8>,
    }

    /// Builds a valid XACT3 `WBND` v46 wave bank buffer in memory for deterministic unit testing.
    fn build_synthetic_xwb_v46(bank_name: &str, entries: &[SyntheticEntrySpec]) -> Vec<u8> {
        let has_names = entries.iter().any(|e| e.name.is_some());
        let entry_count = entries.len() as u32;
        let bank_data_offset = XWB_HEADER_SIZE as u32;
        let bank_data_len = XWB_BANK_DATA_SIZE as u32;
        let meta_offset = bank_data_offset + bank_data_len;
        let meta_len = entry_count * XWB_STANDARD_ENTRY_META_SIZE;

        let names_stride = 64u32;
        let (names_offset, names_len) = if has_names {
            (meta_offset + meta_len, entry_count * names_stride)
        } else {
            (0, 0)
        };

        let alignment = 2048u32;
        let pre_wave_end = if has_names {
            names_offset + names_len
        } else {
            meta_offset + meta_len
        };
        let wave_data_offset = pre_wave_end.div_ceil(alignment) * alignment;

        let mut wave_blob = Vec::new();
        let mut play_regions = Vec::with_capacity(entries.len());
        for entry in entries {
            let off = wave_blob.len() as u32;
            let len = entry.payload.len() as u32;
            wave_blob.extend_from_slice(&entry.payload);
            while !wave_blob.len().is_multiple_of(4) {
                wave_blob.push(0);
            }
            play_regions.push(WaveBankRegion {
                offset: off,
                length: len,
            });
        }
        let wave_data_len = wave_blob.len() as u32;

        let mut out = Vec::new();
        // Header (52 bytes)
        out.extend_from_slice(&XWB_MAGIC);
        out.extend_from_slice(&XWB_VERSION_46.to_le_bytes());
        out.extend_from_slice(&44u32.to_le_bytes()); // header_version
        let segments = [
            WaveBankRegion {
                offset: bank_data_offset,
                length: bank_data_len,
            },
            WaveBankRegion {
                offset: meta_offset,
                length: meta_len,
            },
            WaveBankRegion::default(), // SeekTables
            WaveBankRegion {
                offset: names_offset,
                length: names_len,
            },
            WaveBankRegion {
                offset: wave_data_offset,
                length: wave_data_len,
            },
        ];
        for seg in segments {
            out.extend_from_slice(&seg.offset.to_le_bytes());
            out.extend_from_slice(&seg.length.to_le_bytes());
        }
        assert_eq!(out.len(), XWB_HEADER_SIZE);

        // BankData (96 bytes)
        let mut flags = WAVEBANK_TYPE_STREAMING;
        if has_names {
            flags |= WAVEBANK_FLAGS_ENTRYNAMES;
        }
        out.extend_from_slice(&flags.to_le_bytes());
        out.extend_from_slice(&entry_count.to_le_bytes());
        let mut name_raw = [0u8; XWB_BANK_NAME_SIZE];
        let name_bytes = bank_name.as_bytes();
        let copy_len = name_bytes.len().min(XWB_BANK_NAME_SIZE - 1);
        name_raw[..copy_len].copy_from_slice(&name_bytes[..copy_len]);
        out.extend_from_slice(&name_raw);
        out.extend_from_slice(&XWB_STANDARD_ENTRY_META_SIZE.to_le_bytes());
        out.extend_from_slice(&names_stride.to_le_bytes());
        out.extend_from_slice(&alignment.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes()); // compact_format
        out.extend_from_slice(&134_000_000_000_000_000u64.to_le_bytes()); // build_time
        assert_eq!(out.len(), meta_offset as usize);

        // EntryMetaData (24 bytes each)
        for (entry, region) in entries.iter().zip(play_regions.iter()) {
            let flags_and_duration = entry.duration_samples << 4;
            let fmt_word = MiniWaveFormat::pack(
                entry.format_tag,
                entry.channels,
                entry.sample_rate,
                entry.block_align,
                entry.bits_per_sample,
            )
            .expect("valid synthetic MiniWaveFormat");
            out.extend_from_slice(&flags_and_duration.to_le_bytes());
            out.extend_from_slice(&fmt_word.to_le_bytes());
            out.extend_from_slice(&region.offset.to_le_bytes());
            out.extend_from_slice(&region.length.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes()); // loop start
            out.extend_from_slice(&entry.duration_samples.to_le_bytes()); // loop length
        }

        // Optional EntryNames
        if has_names {
            for entry in entries {
                let mut ename = [0u8; 64];
                if let Some(s) = entry.name {
                    let b = s.as_bytes();
                    let n = b.len().min(63);
                    ename[..n].copy_from_slice(&b[..n]);
                }
                out.extend_from_slice(&ename);
            }
        }

        // Alignment padding before wave data
        out.resize(wave_data_offset as usize, 0);
        out.extend_from_slice(&wave_blob);
        out
    }

    /// Encodes a mono or stereo MS-ADPCM block deterministically using predictor 0 (simple delta).
    fn encode_test_ms_adpcm_stereo_block(
        left_init: (i16, i16),
        right_init: (i16, i16),
        nibbles: &[(u8, u8)],
        block_align: usize,
    ) -> Vec<u8> {
        let mut block = Vec::with_capacity(block_align);
        // bPredictor L=0, R=0 (coeff1=256, coeff2=0 -> predicted = samp1)
        block.push(0);
        block.push(0);
        // iDelta L=16, R=16
        block.extend_from_slice(&16i16.to_le_bytes());
        block.extend_from_slice(&16i16.to_le_bytes());
        // iSamp1 (second sample) L, R
        block.extend_from_slice(&left_init.1.to_le_bytes());
        block.extend_from_slice(&right_init.1.to_le_bytes());
        // iSamp2 (first sample) L, R
        block.extend_from_slice(&left_init.0.to_le_bytes());
        block.extend_from_slice(&right_init.0.to_le_bytes());
        for &(l_nib, r_nib) in nibbles {
            block.push(((l_nib & 0x0F) << 4) | (r_nib & 0x0F));
        }
        while block.len() < block_align {
            block.push(0);
        }
        block
    }

    #[test]
    fn test_synthetic_xwb_v46_pcm16_pcm8_and_ms_adpcm_decode() {
        // Entry 0: Stereo PCM16
        let pcm16_samples: [i16; 8] = [0, 1000, -1000, 16000, -16000, 32767, -32768, 42];
        let mut pcm16_bytes = Vec::new();
        for s in pcm16_samples {
            pcm16_bytes.extend_from_slice(&s.to_le_bytes());
        }

        // Entry 1: Mono PCM8
        let pcm8_bytes = vec![0u8, 128, 255, 64];

        // Entry 2: Stereo MS-ADPCM (140-byte block, matching Terraria's exact block geometry)
        // Using predictor 0 (coeff1=256, coeff2=0) and initial delta=16:
        // nibbles: (+1, +2) => L: 100 + 16 = 116, R: -200 + 32 = -168
        // next delta: nibble 1 -> (230 * 16) >> 8 = 14 -> clamped to 16; nibble 2 -> 16
        // nibbles: (-1 [0xF], +3) => L: 116 - 16 = 100, R: -168 + 48 = -120
        let adpcm_block =
            encode_test_ms_adpcm_stereo_block((50, 100), (-250, -200), &[(1, 2), (0x0F, 3)], 140);

        let xwb_bytes = build_synthetic_xwb_v46(
            "TestBank",
            &[
                SyntheticEntrySpec {
                    name: Some("track_pcm16"),
                    format_tag: WaveBankFormatTag::Pcm,
                    channels: 2,
                    sample_rate: 44_100,
                    block_align: 4,
                    bits_per_sample: 16,
                    duration_samples: 4,
                    payload: pcm16_bytes,
                },
                SyntheticEntrySpec {
                    name: Some("track_pcm8"),
                    format_tag: WaveBankFormatTag::Pcm,
                    channels: 1,
                    sample_rate: 22_050,
                    block_align: 1,
                    bits_per_sample: 8,
                    duration_samples: 4,
                    payload: pcm8_bytes,
                },
                SyntheticEntrySpec {
                    name: Some("track_adpcm"),
                    format_tag: WaveBankFormatTag::Adpcm,
                    channels: 2,
                    sample_rate: 44_100,
                    block_align: 140,
                    bits_per_sample: 4,
                    duration_samples: 128,
                    payload: adpcm_block,
                },
            ],
        );

        let reader = XwbReader::from_bytes(xwb_bytes).expect("valid synthetic WBND v46");
        assert_eq!(reader.header().magic, *b"WBND");
        assert_eq!(reader.header().version, 46);
        assert_eq!(reader.header().header_version, 44);
        assert_eq!(reader.bank_data().bank_name, "TestBank");
        assert_eq!(reader.entry_count(), 3);

        // Verify PCM16 entry
        let e0 = reader.entry_info(0).unwrap();
        assert_eq!(e0.name.as_deref(), Some("track_pcm16"));
        assert_eq!(e0.format_tag, 0);
        assert_eq!(e0.bits_per_sample, 16);
        let (sr0, ch0, dec0) = reader.read_entry_pcm16(0).expect("PCM16 decode");
        assert_eq!((sr0, ch0), (44_100, 2));
        assert_eq!(dec0, pcm16_samples);

        // Verify PCM8 entry
        let (sr1, ch1, dec1) = reader.read_entry_pcm16(1).expect("PCM8 decode");
        assert_eq!((sr1, ch1), (22_050, 1));
        assert_eq!(dec1, vec![-32768, 0, 32512, -16384]);

        // Verify MS-ADPCM entry
        let e2 = reader.entry_info(2).unwrap();
        assert_eq!(e2.format_tag, 2);
        assert_eq!(e2.block_align, 140);
        assert_eq!(e2.duration_samples(), 128);
        let (sr2, ch2, dec2) = reader.read_entry_pcm16(2).expect("MS-ADPCM decode");
        assert_eq!((sr2, ch2), (44_100, 2));
        assert_eq!(dec2.len(), 128 * 2);
        // Header samples: samp2 (frame 0), samp1 (frame 1)
        assert_eq!((dec2[0], dec2[1]), (50, -250));
        assert_eq!((dec2[2], dec2[3]), (100, -200));
        // Decoded nibble frames 2 & 3
        assert_eq!((dec2[4], dec2[5]), (116, -168));
        assert_eq!((dec2[6], dec2[7]), (100, -120));
    }

    #[test]
    fn test_proprietary_xma_and_wma_return_explicit_structured_errors() {
        let xwb_bytes = build_synthetic_xwb_v46(
            "ProprietaryBank",
            &[
                SyntheticEntrySpec {
                    name: Some("xma_track"),
                    format_tag: WaveBankFormatTag::Xma,
                    channels: 2,
                    sample_rate: 44_100,
                    block_align: 4,
                    bits_per_sample: 16,
                    duration_samples: 64,
                    payload: vec![0u8; 64],
                },
                SyntheticEntrySpec {
                    name: Some("wma_track"),
                    format_tag: WaveBankFormatTag::Wma,
                    channels: 2,
                    sample_rate: 44_100,
                    block_align: 4,
                    bits_per_sample: 16,
                    duration_samples: 64,
                    payload: vec![0u8; 64],
                },
            ],
        );

        let reader = XwbReader::from_bytes(xwb_bytes).expect("header parses even for XMA/WMA");
        assert_eq!(reader.entry_count(), 2);

        let xma_err = reader.read_entry_pcm16_typed(0).unwrap_err();
        assert_eq!(
            xma_err,
            XwbError::UnsupportedProprietaryCodec {
                tag: WaveBankFormatTag::Xma,
                index: 0,
            }
        );
        assert!(reader.read_entry_pcm16(0).unwrap_err().contains("Xma"));

        let wma_err = reader.read_entry_pcm16_typed(1).unwrap_err();
        assert_eq!(
            wma_err,
            XwbError::UnsupportedProprietaryCodec {
                tag: WaveBankFormatTag::Wma,
                index: 1,
            }
        );
        assert!(reader.read_entry_pcm16(1).unwrap_err().contains("Wma"));

        let oob_err = reader.read_entry_pcm16_typed(99).unwrap_err();
        assert_eq!(
            oob_err,
            XwbError::EntryIndexOutOfBounds {
                index: 99,
                count: 2,
            }
        );
    }

    #[test]
    fn test_invalid_magic_and_truncated_headers_are_rejected() {
        assert!(XwbReader::from_bytes(b"NOPE".to_vec()).is_err());

        let mut bad_magic = vec![0u8; 128];
        bad_magic[0..4].copy_from_slice(b"RIFF");
        assert!(XwbReader::from_bytes(bad_magic).is_err());

        let mut big_endian = vec![0u8; 128];
        big_endian[0..4].copy_from_slice(b"DNBW");
        let err = XwbReader::from_bytes(big_endian).unwrap_err();
        assert!(err.contains("big-endian"));
    }

    /// Strictly read-only optional integration test against an installed Terraria `Wave Bank.xwb`.
    /// Skipped silently if the file is absent on the host machine.
    #[test]
    fn test_optional_readonly_terraria_wave_bank_header_and_adpcm_entry() {
        let path = Path::new(r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Wave Bank.xwb");
        if !path.exists() {
            return;
        }

        let reader = XwbReader::open(path).expect("Wave Bank.xwb header must parse cleanly");
        assert_eq!(reader.header().magic, *b"WBND");
        assert_eq!(reader.header().version, 46);
        assert!(
            reader.entry_count() >= 90,
            "expected >= 90 tracks in Wave Bank.xwb, got {}",
            reader.entry_count()
        );

        let entry0 = reader.entry_info(0).expect("entry 0 present");
        assert_eq!(entry0.format_tag, 2); // MS-ADPCM
        assert_eq!(entry0.channels, 2);
        assert!(entry0.sample_rate >= 44_000);
        assert!(entry0.play_region.length > 0);
        assert!(entry0.duration_samples() > 0);

        // Decode entry 0 via clean-room MS-ADPCM decoder and confirm non-silent stereo PCM16 output.
        let (sr, ch, samples) = reader
            .read_entry_pcm16(0)
            .expect("entry 0 MS-ADPCM decode succeeds");
        assert_eq!(sr, entry0.sample_rate);
        assert_eq!(ch, entry0.channels);
        assert_eq!(
            samples.len(),
            entry0.duration_samples() as usize * usize::from(ch)
        );
        assert!(
            samples.iter().any(|&s| s.abs() > 1000),
            "decoded entry 0 should contain non-silent audio"
        );
    }

    #[test]
    fn test_prefix_decode_matches_full_decode_for_pcm_and_ms_adpcm() {
        let adpcm_block =
            encode_test_ms_adpcm_stereo_block((50, 100), (-250, -200), &[(1, 2), (0x0F, 3)], 140);
        let xwb_bytes = build_synthetic_xwb_v46(
            "PrefixBank",
            &[SyntheticEntrySpec {
                name: Some("adpcm_prefix"),
                format_tag: WaveBankFormatTag::Adpcm,
                channels: 2,
                sample_rate: 44_100,
                block_align: 140,
                bits_per_sample: 4,
                duration_samples: 128,
                payload: adpcm_block,
            }],
        );
        let reader = XwbReader::from_bytes(xwb_bytes).expect("valid synthetic XWB");
        let (sr_full, ch_full, full) = reader.read_entry_pcm16(0).expect("full decode");
        let (sr_pre, ch_pre, prefix) = reader
            .read_entry_pcm16_prefix(0, 16)
            .expect("prefix decode");
        assert_eq!((sr_pre, ch_pre), (sr_full, ch_full));
        assert_eq!(prefix.len(), 16 * 2);
        assert_eq!(prefix, full[..32]);
    }

    /// Strictly read-only verification that ALL 104 / 104 entries of Terraria 1.4.5.0
    /// `Content/Wave Bank.xwb` parse cleanly and decode non-empty MS-ADPCM frames.
    /// Skipped silently if the file is absent on the host machine.
    #[test]
    fn test_optional_readonly_all_104_wave_bank_entries_decode_ms_adpcm() {
        let path = Path::new(r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Wave Bank.xwb");
        if !path.exists() {
            return;
        }

        let reader = XwbReader::open(path).expect("Wave Bank.xwb header must parse cleanly");
        assert_eq!(reader.header().magic, *b"WBND");
        assert_eq!(reader.header().version, 46);
        assert_eq!(
            reader.entry_count(),
            104,
            "Terraria 1.4.5.0 Wave Bank.xwb must contain all 104 tracks"
        );

        for idx in 0..reader.entry_count() {
            let info = reader
                .entry_info(idx)
                .unwrap_or_else(|| panic!("missing Wave Bank entry {idx}"));
            assert_eq!(
                info.format(),
                Some(WaveBankFormatTag::Adpcm),
                "entry {idx} expected MS-ADPCM format_tag=2"
            );
            assert!(info.channels == 1 || info.channels == 2);
            assert!(info.sample_rate >= 22_050);
            assert!(info.play_region.length > 0);
            assert!(info.duration_samples() > 0);

            let (sr, ch, frames) = reader
                .read_entry_pcm16_prefix(idx, 1024)
                .unwrap_or_else(|e| panic!("MS-ADPCM decode failed at entry {idx}: {e}"));
            assert_eq!(sr, info.sample_rate);
            assert_eq!(ch, info.channels);
            assert!(
                !frames.is_empty(),
                "decoded MS-ADPCM frames for entry {idx} must be non-empty"
            );
            assert_eq!(
                frames.len(),
                1024usize.min(info.duration_samples() as usize) * usize::from(ch)
            );
        }
    }
}
