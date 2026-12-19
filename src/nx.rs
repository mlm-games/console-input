//! Nintendo Switch pad state, as libnx's `HidNpadCommonState`.
//!
//! Layout from libnx's `hid.h`: a sampling number, the 64-bit button bitfield,
//! the left and right analog sticks (s32 x and y, range ±0x7FFF), attributes
//! and a reserved word. Button bits are libnx's `HidNpadButton` values.

pub const BUTTON_A: u64 = 1 << 0;
pub const BUTTON_B: u64 = 1 << 1;
pub const BUTTON_X: u64 = 1 << 2;
pub const BUTTON_Y: u64 = 1 << 3;
pub const BUTTON_STICK_L: u64 = 1 << 4;
pub const BUTTON_STICK_R: u64 = 1 << 5;
pub const BUTTON_L: u64 = 1 << 6;
pub const BUTTON_R: u64 = 1 << 7;
pub const BUTTON_ZL: u64 = 1 << 8;
pub const BUTTON_ZR: u64 = 1 << 9;
pub const BUTTON_PLUS: u64 = 1 << 10;
pub const BUTTON_MINUS: u64 = 1 << 11;
pub const BUTTON_LEFT: u64 = 1 << 12;
pub const BUTTON_UP: u64 = 1 << 13;
pub const BUTTON_RIGHT: u64 = 1 << 14;
pub const BUTTON_DOWN: u64 = 1 << 15;
pub const BUTTON_STICK_L_LEFT: u64 = 1 << 16;
pub const BUTTON_STICK_L_UP: u64 = 1 << 17;
pub const BUTTON_STICK_L_RIGHT: u64 = 1 << 18;
pub const BUTTON_STICK_L_DOWN: u64 = 1 << 19;
pub const BUTTON_STICK_R_LEFT: u64 = 1 << 20;
pub const BUTTON_STICK_R_UP: u64 = 1 << 21;
pub const BUTTON_STICK_R_RIGHT: u64 = 1 << 22;
pub const BUTTON_STICK_R_DOWN: u64 = 1 << 23;
pub const BUTTON_LEFT_SL: u64 = 1 << 24;
pub const BUTTON_LEFT_SR: u64 = 1 << 25;
pub const BUTTON_RIGHT_SL: u64 = 1 << 26;
pub const BUTTON_RIGHT_SR: u64 = 1 << 27;

pub const JOYSTICK_MAX: i32 = 0x7FFF;
pub const JOYSTICK_MIN: i32 = -0x7FFF;

pub const STATE_LEN: usize = 0x28;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stick {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PadState {
    pub sampling_number: u64,
    pub buttons: u64,
    pub left: Stick,
    pub right: Stick,
    pub attributes: u32,
}

impl PadState {
    pub const LEN: usize = STATE_LEN;

    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let bytes = bytes.get(..Self::LEN)?;
        let word = |at: usize| {
            u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
        };
        Some(Self {
            sampling_number: u64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]),
            buttons: u64::from_le_bytes([
                bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14],
                bytes[15],
            ]),
            left: Stick {
                x: word(0x10) as i32,
                y: word(0x14) as i32,
            },
            right: Stick {
                x: word(0x18) as i32,
                y: word(0x1C) as i32,
            },
            attributes: word(0x20),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<u8> {
        let mut out = vec![0_u8; STATE_LEN];
        out[0..8].copy_from_slice(&7_u64.to_le_bytes());
        out[8..16].copy_from_slice(&(BUTTON_A | BUTTON_PLUS).to_le_bytes());
        out[0x10..0x14].copy_from_slice(&(-100_i32).to_le_bytes());
        out[0x14..0x18].copy_from_slice(&(200_i32).to_le_bytes());
        out[0x18..0x1C].copy_from_slice(&JOYSTICK_MAX.to_le_bytes());
        out[0x1C..0x20].copy_from_slice(&JOYSTICK_MIN.to_le_bytes());
        out[0x20..0x24].copy_from_slice(&1_u32.to_le_bytes());
        out
    }

    #[test]
    fn parses_the_state() {
        let bytes = fixture();
        let state = PadState::parse(&bytes).unwrap();
        assert_eq!(state.sampling_number, 7);
        assert_eq!(state.buttons, BUTTON_A | BUTTON_PLUS);
        assert_eq!(state.left, Stick { x: -100, y: 200 });
        assert_eq!(
            state.right,
            Stick {
                x: JOYSTICK_MAX,
                y: JOYSTICK_MIN
            }
        );
        assert_eq!(state.attributes, 1);
    }

    #[test]
    fn short_states_are_rejected() {
        assert!(PadState::parse(&[0; STATE_LEN - 1]).is_none());
        assert!(PadState::parse(&[0; STATE_LEN]).is_some());
    }

    #[test]
    fn button_bits_are_distinct() {
        let bits = [
            BUTTON_A,
            BUTTON_B,
            BUTTON_X,
            BUTTON_Y,
            BUTTON_STICK_L,
            BUTTON_STICK_R,
            BUTTON_L,
            BUTTON_R,
            BUTTON_ZL,
            BUTTON_ZR,
            BUTTON_PLUS,
            BUTTON_MINUS,
            BUTTON_LEFT,
            BUTTON_UP,
            BUTTON_RIGHT,
            BUTTON_DOWN,
            BUTTON_STICK_L_LEFT,
            BUTTON_STICK_L_UP,
            BUTTON_STICK_L_RIGHT,
            BUTTON_STICK_L_DOWN,
            BUTTON_STICK_R_LEFT,
            BUTTON_STICK_R_UP,
            BUTTON_STICK_R_RIGHT,
            BUTTON_STICK_R_DOWN,
            BUTTON_LEFT_SL,
            BUTTON_LEFT_SR,
            BUTTON_RIGHT_SL,
            BUTTON_RIGHT_SR,
        ];
        let mut seen = 0_u64;
        for bit in bits {
            assert_eq!(seen & bit, 0);
            seen |= bit;
        }
    }
}
