//! Telecommand addressing, following the primary header layout of the CCSDS TC Space Data
//! Link Protocol (CCSDS 232.0-B). A receiver discards a frame carrying another spacecraft's
//! identifier, and a discarded frame produces no reply.
//!
//! This is a teaching example, not the protocol of any particular satellite.

/// Spacecraft identifier: a 10-bit field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpacecraftId(u16);

/// Virtual channel identifier: a 6-bit field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannel(u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    IdentifierOutOfRange,
    ChannelOutOfRange,
    PayloadTooLong,
    TooShort,
    BadLength,
    BadCheck,
    WrongSpacecraft,
}

impl SpacecraftId {
    pub fn new(v: u16) -> Result<Self, CommandError> {
        if v < 1024 {
            Ok(Self(v))
        } else {
            Err(CommandError::IdentifierOutOfRange)
        }
    }
    pub fn get(self) -> u16 {
        self.0
    }
}

impl VirtualChannel {
    pub fn new(v: u8) -> Result<Self, CommandError> {
        if v < 64 {
            Ok(Self(v))
        } else {
            Err(CommandError::ChannelOutOfRange)
        }
    }
}

/// CRC-16 with polynomial 0x1021 and all-ones preset, as used for the frame error control field.
pub fn crc16(data: &[u8]) -> u16 {
    data.iter().fold(0xFFFF, |mut crc, &byte| {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
        crc
    })
}

const HEADER: usize = 5;
const CHECK: usize = 2;
const MAX_FRAME: usize = 1024;

/// Builds a frame: 5-byte primary header, data, 2-byte check.
pub fn build_frame(
    id: SpacecraftId,
    vc: VirtualChannel,
    sequence: u8,
    data: &[u8],
) -> Result<Vec<u8>, CommandError> {
    let total = HEADER + data.len() + CHECK;
    if total > MAX_FRAME {
        return Err(CommandError::PayloadTooLong);
    }
    // Version 00, bypass 0, control 0, spare 00, then the 10-bit spacecraft identifier.
    let first = id.0.to_be_bytes();
    // 6-bit virtual channel, then the 10-bit frame length (total octets minus one).
    let second = ((u16::from(vc.0) << 10) | (total as u16 - 1)).to_be_bytes();
    let mut f = vec![first[0], first[1], second[0], second[1], sequence];
    f.extend_from_slice(data);
    let check = crc16(&f).to_be_bytes();
    f.extend_from_slice(&check);
    Ok(f)
}

/// What the receiver on board does: check integrity, length and address, in that order.
pub fn accept(mine: SpacecraftId, frame: &[u8]) -> Result<&[u8], CommandError> {
    if frame.len() < HEADER + CHECK {
        return Err(CommandError::TooShort);
    }
    let (body, check) = frame.split_at(frame.len() - CHECK);
    if crc16(body).to_be_bytes() != check {
        return Err(CommandError::BadCheck);
    }
    let length = usize::from(u16::from_be_bytes([body[2], body[3]]) & 0x03FF) + 1;
    if length != frame.len() {
        return Err(CommandError::BadLength);
    }
    let id = u16::from_be_bytes([body[0], body[1]]) & 0x03FF;
    if id != mine.0 {
        return Err(CommandError::WrongSpacecraft);
    }
    Ok(&body[HEADER..])
}

/// End-to-end check before flight: the ground software's configuration builds a frame and
/// the flight software's configuration must accept it.
pub fn preflight(ground: SpacecraftId, flight: SpacecraftId) -> Result<(), CommandError> {
    let frame = build_frame(ground, VirtualChannel(0), 0, b"PING")?;
    accept(flight, &frame).map(|_| ())
}


