//! Nintendo 3DS pad state from the HID shared memory.
//!
//! The first 0xA8 bytes of the shared memory hold the 3D slider, the current
//! PAD state and raw circle-pad word, and an array of eight 0x10-byte entries
//! (updated round-robin) with the held, pressed and released buttons plus the
//! circle pad. Layout and button bits from the 3dbrew HID Shared Memory page;
//! everything is little-endian.

pub const BUTTON_A: u32 = 1 << 0;
pub const BUTTON_B: u32 = 1 << 1;
pub const BUTTON_SELECT: u32 = 1 << 2;
pub const BUTTON_START: u32 = 1 << 3;
pub const BUTTON_RIGHT: u32 = 1 << 4;
pub const BUTTON_LEFT: u32 = 1 << 5;
pub const BUTTON_UP: u32 = 1 << 6;
pub const BUTTON_DOWN: u32 = 1 << 7;
pub const BUTTON_R: u32 = 1 << 8;
pub const BUTTON_L: u32 = 1 << 9;
pub const BUTTON_X: u32 = 1 << 10;
pub const BUTTON_Y: u32 = 1 << 11;
pub const CIRCLE_RIGHT: u32 = 1 << 28;
pub const CIRCLE_LEFT: u32 = 1 << 29;
pub const CIRCLE_UP: u32 = 1 << 30;
pub const CIRCLE_DOWN: u32 = 1 << 31;

pub const ENTRY_COUNT: usize = 8;
pub const ENTRY_LEN: usize = 0x10;
pub const ENTRIES_AT: usize = 0x28;
pub const THREE_D_SLIDER_AT: usize = 0x18;
pub const PAD_STATE_AT: usize = 0x1C;
pub const CIRCLE_PAD_AT: usize = 0x20;
pub const SHARED_LEN: usize = ENTRIES_AT + ENTRY_COUNT * ENTRY_LEN;

/// One HID update: held, pressed and released buttons and the circle pad.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PadEntry {
    pub buttons: u32,
    pub pressed: u32,
    pub released: u32,
    pub circle_x: i16,
    pub circle_y: i16,
}

impl PadEntry {
    pub const LEN: usize = ENTRY_LEN;

    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let bytes = bytes.get(..Self::LEN)?;
        Some(Self {
            buttons: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            pressed: u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            released: u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            circle_x: i16::from_le_bytes([bytes[12], bytes[13]]),
            circle_y: i16::from_le_bytes([bytes[14], bytes[15]]),
        })
    }
}

/// The pad region of the HID shared memory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SharedMemory {
    pub three_d_slider: f32,
    pub pad_state: u32,
    pub circle_pad_raw: u32,
    pub entries: [PadEntry; ENTRY_COUNT],
}

impl SharedMemory {
    pub const LEN: usize = SHARED_LEN;

    pub fn parse(src: &[u8]) -> Option<Self> {
        let src = src.get(..Self::LEN)?;
        let three_d_slider = f32::from_le_bytes([
            src[THREE_D_SLIDER_AT],
            src[THREE_D_SLIDER_AT + 1],
            src[THREE_D_SLIDER_AT + 2],
            src[THREE_D_SLIDER_AT + 3],
        ]);
        let pad_state = u32::from_le_bytes([
            src[PAD_STATE_AT],
            src[PAD_STATE_AT + 1],
            src[PAD_STATE_AT + 2],
            src[PAD_STATE_AT + 3],
        ]);
        let circle_pad_raw = u32::from_le_bytes([
            src[CIRCLE_PAD_AT],
            src[CIRCLE_PAD_AT + 1],
            src[CIRCLE_PAD_AT + 2],
            src[CIRCLE_PAD_AT + 3],
        ]);
        let mut entries = [PadEntry::default(); ENTRY_COUNT];
        for (index, entry) in entries.iter_mut().enumerate() {
            *entry = PadEntry::parse(&src[ENTRIES_AT + index * ENTRY_LEN..])?;
        }
        Some(Self {
            three_d_slider,
            pad_state,
            circle_pad_raw,
            entries,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<u8> {
        let mut out = vec![0_u8; SHARED_LEN];
        out[THREE_D_SLIDER_AT..THREE_D_SLIDER_AT + 4].copy_from_slice(&0.5_f32.to_le_bytes());
        out[PAD_STATE_AT..PAD_STATE_AT + 4].copy_from_slice(&(BUTTON_A | BUTTON_B).to_le_bytes());
        out[CIRCLE_PAD_AT..CIRCLE_PAD_AT + 4].copy_from_slice(&0x1234_5678_u32.to_le_bytes());
        let entry = ENTRIES_AT;
        out[entry..entry + 4].copy_from_slice(&BUTTON_START.to_le_bytes());
        out[entry + 4..entry + 8].copy_from_slice(&BUTTON_START.to_le_bytes());
        out[entry + 8..entry + 12].copy_from_slice(&BUTTON_X.to_le_bytes());
        out[entry + 12..entry + 14].copy_from_slice(&(-40_i16).to_le_bytes());
        out[entry + 14..entry + 16].copy_from_slice(&(41_i16).to_le_bytes());
        out
    }

    #[test]
    fn parses_the_pad_region() {
        let bytes = fixture();
        let shared = SharedMemory::parse(&bytes).unwrap();
        assert_eq!(shared.three_d_slider, 0.5);
        assert_eq!(shared.pad_state, BUTTON_A | BUTTON_B);
        assert_eq!(shared.circle_pad_raw, 0x1234_5678);
        assert_eq!(shared.entries[0].buttons, BUTTON_START);
        assert_eq!(shared.entries[0].pressed, BUTTON_START);
        assert_eq!(shared.entries[0].released, BUTTON_X);
        assert_eq!(shared.entries[0].circle_x, -40);
        assert_eq!(shared.entries[0].circle_y, 41);
        assert_eq!(shared.entries[1], PadEntry::default());
    }

    #[test]
    fn short_buffers_are_rejected() {
        assert!(SharedMemory::parse(&[0; SHARED_LEN - 1]).is_none());
        assert!(SharedMemory::parse(&[0; SHARED_LEN]).is_some());
        assert!(PadEntry::parse(&[0; ENTRY_LEN - 1]).is_none());
    }

    #[test]
    fn button_bits_are_distinct() {
        let bits = [
            BUTTON_A,
            BUTTON_B,
            BUTTON_SELECT,
            BUTTON_START,
            BUTTON_RIGHT,
            BUTTON_LEFT,
            BUTTON_UP,
            BUTTON_DOWN,
            BUTTON_R,
            BUTTON_L,
            BUTTON_X,
            BUTTON_Y,
            CIRCLE_RIGHT,
            CIRCLE_LEFT,
            CIRCLE_UP,
            CIRCLE_DOWN,
        ];
        let mut seen = 0_u32;
        for bit in bits {
            assert_eq!(seen & bit, 0);
            seen |= bit;
        }
    }
}
