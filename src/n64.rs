//! Nintendo 64 controller state.
//!
//! The joybus read command returns four bytes: the button word, then the
//! stick's x and y axes as signed bytes. Button bits follow libdragon's
//! `controller.h`; the response layout follows the N64brew Controller page.

/// A, the primary button.
pub const BUTTON_A: u16 = 1 << 15;
pub const BUTTON_B: u16 = 1 << 14;
pub const BUTTON_Z: u16 = 1 << 13;
pub const BUTTON_START: u16 = 1 << 12;
pub const BUTTON_UP: u16 = 1 << 11;
pub const BUTTON_DOWN: u16 = 1 << 10;
pub const BUTTON_LEFT: u16 = 1 << 9;
pub const BUTTON_RIGHT: u16 = 1 << 8;
pub const BUTTON_L: u16 = 1 << 5;
pub const BUTTON_R: u16 = 1 << 4;
pub const BUTTON_C_UP: u16 = 1 << 3;
pub const BUTTON_C_DOWN: u16 = 1 << 2;
pub const BUTTON_C_LEFT: u16 = 1 << 1;
pub const BUTTON_C_RIGHT: u16 = 1 << 0;

/// One controller's state as the joybus read returns it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PadState {
    pub buttons: u16,
    pub stick_x: i8,
    pub stick_y: i8,
}

impl PadState {
    pub const LEN: usize = 4;

    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let bytes = bytes.get(..Self::LEN)?;
        Some(Self {
            buttons: u16::from_be_bytes([bytes[0], bytes[1]]),
            stick_x: bytes[2] as i8,
            stick_y: bytes[3] as i8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_joybus_response() {
        let state = PadState::parse(&[0x80, 0x01, 0xFF, 0x80]).unwrap();
        assert_eq!(state.buttons, BUTTON_A | BUTTON_C_RIGHT);
        assert_eq!(state.stick_x, -1);
        assert_eq!(state.stick_y, -128);
    }

    #[test]
    fn short_responses_are_rejected() {
        assert!(PadState::parse(&[0, 0, 0]).is_none());
        assert!(PadState::parse(&[0, 0, 0, 0]).is_some());
    }

    #[test]
    fn button_bits_are_distinct() {
        let bits = [
            BUTTON_A,
            BUTTON_B,
            BUTTON_Z,
            BUTTON_START,
            BUTTON_UP,
            BUTTON_DOWN,
            BUTTON_LEFT,
            BUTTON_RIGHT,
            BUTTON_L,
            BUTTON_R,
            BUTTON_C_UP,
            BUTTON_C_DOWN,
            BUTTON_C_LEFT,
            BUTTON_C_RIGHT,
        ];
        let mut seen = 0_u16;
        for bit in bits {
            assert_eq!(seen & bit, 0);
            seen |= bit;
        }
    }
}
