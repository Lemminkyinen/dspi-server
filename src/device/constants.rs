#![allow(dead_code)]
//! DSPi USB Control Request (REQ) Constants

// EQ Parameters
pub const REQ_SET_EQ_PARAM: u8 = 0x42;
pub const REQ_GET_EQ_PARAM: u8 = 0x43;
pub const REQ_SET_PREAMP: u8 = 0x44;
pub const REQ_GET_PREAMP: u8 = 0x45;
pub const REQ_SET_BYPASS: u8 = 0x46;
pub const REQ_GET_BYPASS: u8 = 0x47;
pub const REQ_SET_DELAY: u8 = 0x48;
pub const REQ_GET_DELAY: u8 = 0x49;

// System & Status
pub const REQ_GET_STATUS: u8 = 0x50;
pub const REQ_SAVE_PARAMS: u8 = 0x51;
pub const REQ_LOAD_PARAMS: u8 = 0x52;
pub const REQ_FACTORY_RESET: u8 = 0x53;

// Channel Gain & Mute
pub const REQ_SET_CHANNEL_GAIN: u8 = 0x54;
pub const REQ_GET_CHANNEL_GAIN: u8 = 0x55;
pub const REQ_SET_CHANNEL_MUTE: u8 = 0x56;
pub const REQ_GET_CHANNEL_MUTE: u8 = 0x57;

// Loudness (Fletcher-Munson)
pub const REQ_SET_LOUDNESS: u8 = 0x58;
pub const REQ_GET_LOUDNESS: u8 = 0x59;
pub const REQ_SET_LOUDNESS_REF: u8 = 0x5A;
pub const REQ_GET_LOUDNESS_REF: u8 = 0x5B;
pub const REQ_SET_LOUDNESS_INTENSITY: u8 = 0x5C;
pub const REQ_GET_LOUDNESS_INTENSITY: u8 = 0x5D;

// Crossfeed
pub const REQ_SET_CROSSFEED: u8 = 0x5E;
pub const REQ_GET_CROSSFEED: u8 = 0x5F;
pub const REQ_SET_CROSSFEED_PRESET: u8 = 0x60;
pub const REQ_GET_CROSSFEED_PRESET: u8 = 0x61;
pub const REQ_SET_CROSSFEED_FREQ: u8 = 0x62;
pub const REQ_GET_CROSSFEED_FREQ: u8 = 0x63;
pub const REQ_SET_CROSSFEED_FEED: u8 = 0x64;
pub const REQ_GET_CROSSFEED_FEED: u8 = 0x65;
pub const REQ_SET_CROSSFEED_ITD: u8 = 0x66;
pub const REQ_GET_CROSSFEED_ITD: u8 = 0x67;

// Matrix Mixer & Outputs
pub const REQ_SET_MATRIX_ROUTE: u8 = 0x70;
pub const REQ_GET_MATRIX_ROUTE: u8 = 0x71;
pub const REQ_SET_OUTPUT_ENABLE: u8 = 0x72;
pub const REQ_GET_OUTPUT_ENABLE: u8 = 0x73;
pub const REQ_SET_OUTPUT_GAIN: u8 = 0x74;
pub const REQ_GET_OUTPUT_GAIN: u8 = 0x75;
pub const REQ_SET_OUTPUT_MUTE: u8 = 0x76;
pub const REQ_GET_OUTPUT_MUTE: u8 = 0x77;
pub const REQ_SET_OUTPUT_DELAY: u8 = 0x78;
pub const REQ_GET_OUTPUT_DELAY: u8 = 0x79;

// Core & Hardware Info
pub const REQ_GET_CORE1_MODE: u8 = 0x7A;
pub const REQ_GET_CORE1_CONFLICT: u8 = 0x7B;
pub const REQ_SET_OUTPUT_PIN: u8 = 0x7C;
pub const REQ_GET_OUTPUT_PIN: u8 = 0x7D;
pub const REQ_GET_SERIAL: u8 = 0x7E;
pub const REQ_GET_PLATFORM: u8 = 0x7F;

// Utility
pub const REQ_CLEAR_CLIPS: u8 = 0x83;

// Presets Management
pub const REQ_PRESET_SAVE: u8 = 0x90;
pub const REQ_PRESET_LOAD: u8 = 0x91;
pub const REQ_PRESET_DELETE: u8 = 0x92;
pub const REQ_PRESET_GET_NAME: u8 = 0x93;
pub const REQ_PRESET_SET_NAME: u8 = 0x94;
pub const REQ_PRESET_GET_DIR: u8 = 0x95;
pub const REQ_PRESET_SET_STARTUP: u8 = 0x96;
pub const REQ_PRESET_GET_STARTUP: u8 = 0x97;
pub const REQ_PRESET_SET_INCLUDE_PINS: u8 = 0x98;
pub const REQ_PRESET_GET_INCLUDE_PINS: u8 = 0x99;
pub const REQ_PRESET_GET_ACTIVE: u8 = 0x9A;
pub const REQ_SET_CHANNEL_NAME: u8 = 0x9B;
pub const REQ_GET_CHANNEL_NAME: u8 = 0x9C;

// Bulk Transfer
pub const REQ_GET_ALL_PARAMS: u8 = 0xA0;
pub const REQ_SET_ALL_PARAMS: u8 = 0xA1;

// Buffer & USB Stats
pub const REQ_GET_BUFFER_STATS: u8 = 0xB0;
pub const REQ_RESET_BUFFER_STATS: u8 = 0xB1;
pub const REQ_GET_USB_ERROR_STATS: u8 = 0xB2;
pub const REQ_RESET_USB_ERROR_STATS: u8 = 0xB3;

// Volume Leveller
pub const REQ_SET_LEVELLER_ENABLE: u8 = 0xB4;
pub const REQ_GET_LEVELLER_ENABLE: u8 = 0xB5;
pub const REQ_SET_LEVELLER_AMOUNT: u8 = 0xB6;
pub const REQ_GET_LEVELLER_AMOUNT: u8 = 0xB7;
pub const REQ_SET_LEVELLER_SPEED: u8 = 0xB8;
pub const REQ_GET_LEVELLER_SPEED: u8 = 0xB9;
pub const REQ_SET_LEVELLER_MAX_GAIN: u8 = 0xBA;
pub const REQ_GET_LEVELLER_MAX_GAIN: u8 = 0xBB;
pub const REQ_SET_LEVELLER_LOOKAHEAD: u8 = 0xBC;
pub const REQ_GET_LEVELLER_LOOKAHEAD: u8 = 0xBD;
pub const REQ_SET_LEVELLER_GATE: u8 = 0xBE;
pub const REQ_GET_LEVELLER_GATE: u8 = 0xBF;

// I2S / S/PDIF Output Config
pub const REQ_SET_OUTPUT_TYPE: u8 = 0xC0;
pub const REQ_GET_OUTPUT_TYPE: u8 = 0xC1;
pub const REQ_SET_I2S_BCK_PIN: u8 = 0xC2;
pub const REQ_GET_I2S_BCK_PIN: u8 = 0xC3;
pub const REQ_SET_MCK_ENABLE: u8 = 0xC4;
pub const REQ_GET_MCK_ENABLE: u8 = 0xC5;
pub const REQ_SET_MCK_PIN: u8 = 0xC6;
pub const REQ_GET_MCK_PIN: u8 = 0xC7;
pub const REQ_SET_MCK_MULTIPLIER: u8 = 0xC8;
pub const REQ_GET_MCK_MULTIPLIER: u8 = 0xC9;

// Preamp & Master Volume
pub const REQ_SET_PREAMP_CH: u8 = 0xD0;
pub const REQ_GET_PREAMP_CH: u8 = 0xD1;
pub const REQ_SET_MASTER_VOLUME: u8 = 0xD2;
pub const REQ_GET_MASTER_VOLUME: u8 = 0xD3;
pub const REQ_SET_MASTER_VOLUME_MODE: u8 = 0xD4;
pub const REQ_GET_MASTER_VOLUME_MODE: u8 = 0xD5;
pub const REQ_SAVE_MASTER_VOLUME: u8 = 0xD6;
pub const REQ_GET_SAVED_MASTER_VOLUME: u8 = 0xD7;

// Bootloader
pub const REQ_ENTER_BOOTLOADER: u8 = 0xF0;

// REQ_GET_STATUS (0x50) wValue Constants
pub const STATUS_PEAKS_CH_0_1: u16 = 0;
pub const STATUS_PEAKS_CH_2_3: u16 = 1;
pub const STATUS_PEAKS_CH_4_AND_CPU: u16 = 2;
pub const STATUS_PDM_OVERRUNS: u16 = 3;
pub const STATUS_PDM_UNDERRUNS: u16 = 4;
pub const STATUS_PDM_DMA_OVERRUNS: u16 = 5;
pub const STATUS_PDM_DMA_UNDERRUNS: u16 = 6;
pub const STATUS_SPDIF_OVERRUNS: u16 = 7;
pub const STATUS_SPDIF_UNDERRUNS: u16 = 8;
pub const STATUS_COMBINED_PEAKS_CPU: u16 = 9;
pub const STATUS_USB_AUDIO_PACKETS: u16 = 10;
pub const STATUS_USB_ALT_SETTING: u16 = 11;
pub const STATUS_USB_MOUNTED: u16 = 12;
pub const STATUS_SYS_CLOCK_FREQ: u16 = 13;
pub const STATUS_CORE_VOLTAGE: u16 = 14;
pub const STATUS_SAMPLE_RATE: u16 = 15;
pub const STATUS_SYS_TEMP: u16 = 16;
pub const STATUS_SPDIF_DMA_STARVATIONS_TOTAL: u16 = 17;
pub const STATUS_SPDIF_SLOT_0_STARVATIONS: u16 = 18;
pub const STATUS_SPDIF_SLOT_1_STARVATIONS: u16 = 19;
pub const STATUS_SPDIF_SLOT_2_STARVATIONS: u16 = 20; // RP2350 only
pub const STATUS_SPDIF_SLOT_3_STARVATIONS: u16 = 21; // RP2350 only
