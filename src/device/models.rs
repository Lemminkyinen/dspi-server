//! Packed Data Structures

use serde::{Deserialize, Serialize};

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterType {
    Flat = 0,
    Peak = 1,
    LowShelf = 2,
    HighShelf = 3,
    LowPass = 4,
    HighPass = 5,
    Unknown = u8::MAX,
}

impl FilterType {
    fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Flat,
            1 => Self::Peak,
            2 => Self::LowShelf,
            3 => Self::HighShelf,
            4 => Self::LowPass,
            5 => Self::HighPass,
            _ => Self::Unknown,
        }
    }
}

/// Filter Packet (16 bytes)
/// Used for REQ_SET_EQ_PARAM and REQ_GET_EQ_PARAM
#[repr(C, packed)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct FilterPacket {
    /// RP2350: 0-10, RP2040: 0-6
    pub channel: u8,
    /// 0-9
    pub band: u8,
    pub filter_type: FilterType,
    pub reserved: u8,
    /// Frequency in Hz
    pub freq: f32,
    pub q: f32,
    pub gain_db: f32,
}

impl FilterPacket {
    /// Safely serializes the struct into a 16-byte array for USB OUT requests
    pub fn as_bytes(&self) -> [u8; 16] {
        let mut buf = [0u8; 16];
        buf[0] = self.channel;
        buf[1] = self.band;
        buf[2] = self.filter_type as u8;
        buf[3] = self.reserved;
        buf[4..8].copy_from_slice(&self.freq.to_le_bytes());
        buf[8..12].copy_from_slice(&self.q.to_le_bytes());
        buf[12..16].copy_from_slice(&self.gain_db.to_le_bytes());
        buf
    }

    /// Safely deserializes a 16-byte array from USB IN requests into the struct
    pub fn from_bytes(buf: &[u8; 16]) -> Self {
        Self {
            channel: buf[0],
            band: buf[1],
            filter_type: FilterType::from_u8(buf[2]),
            reserved: buf[3],
            freq: f32::from_le_bytes(buf[4..8].try_into().unwrap()),
            q: f32::from_le_bytes(buf[8..12].try_into().unwrap()),
            gain_db: f32::from_le_bytes(buf[12..16].try_into().unwrap()),
        }
    }
}

/// Matrix Route Packet (8 bytes)
/// Used for REQ_SET_MATRIX_ROUTE and REQ_GET_MATRIX_ROUTE
#[repr(C, packed)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct MatrixRoutePacket {
    /// 0-1 (USB L/R)
    pub input: u8,
    /// RP2350: 0-8, RP2040: 0-4
    pub output: u8,
    /// 0 or 1
    pub enabled: u8,
    /// 0 or 1
    pub phase_invert: u8,
    /// -inf to +12dB
    pub gain_db: f32,
}

impl MatrixRoutePacket {
    /// Safely serializes the struct into a 8-byte array for USB OUT requests
    pub fn as_bytes(&self) -> [u8; 8] {
        let mut buf = [0u8; 8];
        buf[0] = self.input;
        buf[1] = self.output;
        buf[2] = self.enabled;
        buf[3] = self.phase_invert;
        buf[4..8].copy_from_slice(&self.gain_db.to_le_bytes());
        buf
    }

    /// Safely deserializes a 8-byte array from USB IN requests into the struct
    pub fn from_bytes(buf: &[u8; 8]) -> Self {
        Self {
            input: buf[0],
            output: buf[1],
            enabled: buf[2],
            phase_invert: buf[3],
            gain_db: f32::from_le_bytes(buf[4..8].try_into().unwrap()),
        }
    }
}
