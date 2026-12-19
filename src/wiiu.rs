//! Wii U GamePad state, as decaf's `VPADStatus`.
//!
//! Layout from decaf-emu's `vpad_controller.h` and `vpad_enum.h`: the held,
//! pressed and released button words, the left and right analog sticks as
//! float pairs, sensor and touch data, then the slide volume and battery.
//! The Wii U is big-endian, so every field is read big-endian.

pub const BUTTON_SYNC: u32 = 1 << 0;
pub const BUTTON_HOME: u32 = 1 << 1;
pub const BUTTON_MINUS: u32 = 1 << 2;
pub const BUTTON_PLUS: u32 = 1 << 3;
pub const BUTTON_R: u32 = 1 << 4;
pub const BUTTON_L: u32 = 1 << 5;
pub const BUTTON_ZR: u32 = 1 << 6;
pub const BUTTON_ZL: u32 = 1 << 7;
pub const BUTTON_DOWN: u32 = 1 << 8;
pub const BUTTON_UP: u32 = 1 << 9;
pub const BUTTON_RIGHT: u32 = 1 << 10;
pub const BUTTON_LEFT: u32 = 1 << 11;
pub const BUTTON_Y: u32 = 1 << 12;
pub const BUTTON_X: u32 = 1 << 13;
pub const BUTTON_B: u32 = 1 << 14;
pub const BUTTON_A: u32 = 1 << 15;
pub const BUTTON_STICK_R: u32 = 1 << 17;
pub const BUTTON_STICK_L: u32 = 1 << 18;

pub const STATUS_LEN: usize = 0xAC;

const LEFT_STICK_AT: usize = 0x0C;
const RIGHT_STICK_AT: usize = 0x14;
const TOUCH_AT: usize = 0x52;
const SLIDE_VOLUME_AT: usize = 0xA0;
const BATTERY_AT: usize = 0xA1;

fn be16(src: &[u8], at: usize) -> Option<u16> {
    let bytes = src.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn be32(src: &[u8], at: usize) -> Option<u32> {
    let bytes = src.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn be_f32(src: &[u8], at: usize) -> Option<f32> {
    be32(src, at).map(f32::from_bits)
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Touch {
    pub x: u16,
    pub y: u16,
    pub touched: u16,
    pub validity: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadState {
    pub hold: u32,
    pub trigger: u32,
    pub release: u32,
    pub left_stick: Vec2,
    pub right_stick: Vec2,
    pub touch: Touch,
    pub slide_volume: u8,
    pub battery: u8,
}

impl PadState {
    pub const LEN: usize = STATUS_LEN;

    pub fn parse(src: &[u8]) -> Option<Self> {
        let src = src.get(..Self::LEN)?;
        Some(Self {
            hold: be32(src, 0)?,
            trigger: be32(src, 4)?,
            release: be32(src, 8)?,
            left_stick: Vec2 {
                x: be_f32(src, LEFT_STICK_AT)?,
                y: be_f32(src, LEFT_STICK_AT + 4)?,
            },
            right_stick: Vec2 {
                x: be_f32(src, RIGHT_STICK_AT)?,
                y: be_f32(src, RIGHT_STICK_AT + 4)?,
            },
            touch: Touch {
                x: be16(src, TOUCH_AT)?,
                y: be16(src, TOUCH_AT + 2)?,
                touched: be16(src, TOUCH_AT + 4)?,
                validity: be16(src, TOUCH_AT + 6)?,
            },
            slide_volume: src[SLIDE_VOLUME_AT],
            battery: src[BATTERY_AT],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<u8> {
        let mut out = vec![0_u8; STATUS_LEN];
        out[0..4].copy_from_slice(&(BUTTON_A | BUTTON_HOME).to_be_bytes());
        out[4..8].copy_from_slice(&BUTTON_A.to_be_bytes());
        out[8..12].copy_from_slice(&BUTTON_B.to_be_bytes());
        out[LEFT_STICK_AT..LEFT_STICK_AT + 4].copy_from_slice(&(-0.5_f32).to_be_bytes());
        out[LEFT_STICK_AT + 4..LEFT_STICK_AT + 8].copy_from_slice(&0.25_f32.to_be_bytes());
        out[RIGHT_STICK_AT..RIGHT_STICK_AT + 4].copy_from_slice(&1.0_f32.to_be_bytes());
        out[TOUCH_AT..TOUCH_AT + 2].copy_from_slice(&100_u16.to_be_bytes());
        out[TOUCH_AT + 2..TOUCH_AT + 4].copy_from_slice(&200_u16.to_be_bytes());
        out[TOUCH_AT + 4..TOUCH_AT + 6].copy_from_slice(&1_u16.to_be_bytes());
        out[SLIDE_VOLUME_AT] = 5;
        out[BATTERY_AT] = 2;
        out
    }

    #[test]
    fn parses_the_status() {
        let bytes = fixture();
        let state = PadState::parse(&bytes).unwrap();
        assert_eq!(state.hold, BUTTON_A | BUTTON_HOME);
        assert_eq!(state.trigger, BUTTON_A);
        assert_eq!(state.release, BUTTON_B);
        assert_eq!(state.left_stick, Vec2 { x: -0.5, y: 0.25 });
        assert_eq!(state.right_stick, Vec2 { x: 1.0, y: 0.0 });
        assert_eq!(
            state.touch,
            Touch {
                x: 100,
                y: 200,
                touched: 1,
                validity: 0
            }
        );
        assert_eq!(state.slide_volume, 5);
        assert_eq!(state.battery, 2);
    }

    #[test]
    fn short_statuses_are_rejected() {
        assert!(PadState::parse(&[0; STATUS_LEN - 1]).is_none());
        assert!(PadState::parse(&[0; STATUS_LEN]).is_some());
    }

    #[test]
    fn button_bits_are_distinct() {
        let bits = [
            BUTTON_SYNC,
            BUTTON_HOME,
            BUTTON_MINUS,
            BUTTON_PLUS,
            BUTTON_R,
            BUTTON_L,
            BUTTON_ZR,
            BUTTON_ZL,
            BUTTON_DOWN,
            BUTTON_UP,
            BUTTON_RIGHT,
            BUTTON_LEFT,
            BUTTON_Y,
            BUTTON_X,
            BUTTON_B,
            BUTTON_A,
            BUTTON_STICK_R,
            BUTTON_STICK_L,
        ];
        let mut seen = 0_u32;
        for bit in bits {
            assert_eq!(seen & bit, 0);
            seen |= bit;
        }
    }
}
