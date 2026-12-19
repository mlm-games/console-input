//! GameCube pad state and merging.
//!
//! [`PadStatus`] mirrors the Dolphin SDK `PADStatus` layout. Merging follows
//! the hosted-pad semantics used by Aurora's pad library: virtual (host /
//! touch) input ORs buttons, takes the dominant axis per stick component
//! (larger absolute value, clamped to ±127), and takes the max trigger —
//! plus a one-shot press latch so a tap injected between polls is never
//! dropped. Clamp regions and deadzones match the SDK values.

pub const BUTTON_LEFT: u16 = 1 << 0;
pub const BUTTON_RIGHT: u16 = 1 << 1;
pub const BUTTON_DOWN: u16 = 1 << 2;
pub const BUTTON_UP: u16 = 1 << 3;
pub const TRIGGER_Z: u16 = 1 << 4;
pub const TRIGGER_R: u16 = 1 << 5;
pub const TRIGGER_L: u16 = 1 << 6;
pub const BUTTON_A: u16 = 1 << 8;
pub const BUTTON_B: u16 = 1 << 9;
pub const BUTTON_X: u16 = 1 << 10;
pub const BUTTON_Y: u16 = 1 << 11;
pub const BUTTON_START: u16 = 1 << 12;

pub const ERR_NONE: i8 = 0;
pub const ERR_NO_CONTROLLER: i8 = -1;
pub const ERR_NOT_READY: i8 = -2;
pub const ERR_TRANSFER: i8 = -3;

pub mod bindings;
pub mod n3ds;
pub mod n64;
pub mod nx;
pub mod wiiu;
pub use bindings::*;

pub const CHANNELS: usize = 4;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PadStatus {
    pub button: u16,
    pub stick_x: i8,
    pub stick_y: i8,
    pub substick_x: i8,
    pub substick_y: i8,
    pub trigger_left: u8,
    pub trigger_right: u8,
    pub analog_a: u8,
    pub analog_b: u8,
    pub err: i8,
    pub ext_button: u32,
}

const _: () = assert!(core::mem::size_of::<PadStatus>() == 16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClampRegion {
    pub min_trigger: u8,
    pub max_trigger: u8,
    pub min_stick: i8,
    pub max_stick: i8,
    pub xy_stick: i8,
    pub min_substick: i8,
    pub max_substick: i8,
    pub xy_substick: i8,
    pub rad_stick: i8,
    pub rad_substick: i8,
}

pub const CLAMP_REGION: ClampRegion = ClampRegion {
    min_trigger: 30,
    max_trigger: 180,
    min_stick: 15,
    max_stick: 72,
    xy_stick: 40,
    min_substick: 15,
    max_substick: 59,
    xy_substick: 31,
    rad_stick: 56,
    rad_substick: 44,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeadZones {
    pub use_deadzones: bool,
    pub stick_dead_zone: i16,
    pub substick_dead_zone: i16,
}

impl Default for DeadZones {
    fn default() -> Self {
        Self {
            use_deadzones: true,
            stick_dead_zone: 0,
            substick_dead_zone: 0,
        }
    }
}

fn dominant_axis(physical: i8, virtual_value: i8) -> i8 {
    let picked = if virtual_value.unsigned_abs() > physical.unsigned_abs() {
        virtual_value
    } else {
        physical
    };
    picked.clamp(-127, 127)
}

/// Merges `virtual_status` into `status` in place: buttons OR, sticks take
/// the dominant axis, triggers and analogs take the max.
pub fn merge_virtual_status(status: &mut PadStatus, virtual_status: &PadStatus) {
    status.button |= virtual_status.button;
    status.stick_x = dominant_axis(status.stick_x, virtual_status.stick_x);
    status.stick_y = dominant_axis(status.stick_y, virtual_status.stick_y);
    status.substick_x = dominant_axis(status.substick_x, virtual_status.substick_x);
    status.substick_y = dominant_axis(status.substick_y, virtual_status.substick_y);
    status.trigger_left = status.trigger_left.max(virtual_status.trigger_left);
    status.trigger_right = status.trigger_right.max(virtual_status.trigger_right);
    status.analog_a = status.analog_a.max(virtual_status.analog_a);
    status.analog_b = status.analog_b.max(virtual_status.analog_b);
    status.ext_button |= virtual_status.ext_button;
}

/// One-shot host pad latch: `set` records the current host pad and latches
/// its buttons/triggers; `sample` merges the latch into the pad once and
/// clears it, so taps between polls survive.
#[derive(Clone, Copy, Debug, Default)]
pub struct HostPadLatch {
    pad: Option<PadStatus>,
    presses: PadStatus,
}

impl HostPadLatch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, status: Option<&PadStatus>) {
        match status {
            None => {
                self.pad = None;
                self.presses = PadStatus::default();
            }
            Some(status) => {
                self.pad = Some(*status);
                self.presses.button |= status.button;
                self.presses.ext_button |= status.ext_button;
                self.presses.analog_a = self.presses.analog_a.max(status.analog_a);
                self.presses.analog_b = self.presses.analog_b.max(status.analog_b);
                self.presses.trigger_left = self.presses.trigger_left.max(status.trigger_left);
                self.presses.trigger_right = self.presses.trigger_right.max(status.trigger_right);
            }
        }
    }

    pub fn sample(&mut self) -> Option<PadStatus> {
        let mut pad = self.pad?;
        merge_virtual_status(&mut pad, &self.presses);
        self.presses = PadStatus::default();
        Some(pad)
    }

    pub fn clear(&mut self) {
        self.pad = None;
        self.presses = PadStatus::default();
    }
}

/// Zeroes an axis inside the deadzone (no rescaling), matching the SDK-style
/// treatment of polled axes.
pub fn apply_deadzone_i8(value: i8, dead_zone: i8) -> i8 {
    if value.unsigned_abs() <= dead_zone.unsigned_abs() {
        0
    } else {
        value
    }
}

pub fn apply_deadzone_f32(value: f32, dead_zone: f32) -> f32 {
    if value.abs() <= dead_zone { 0.0 } else { value }
}

pub fn axis_f32_to_i8(value: f32) -> i8 {
    (value.clamp(-1.0, 1.0) * 127.0).round() as i8
}

pub fn trigger_f32_to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn clamp_trigger(trigger: &mut u8, min: u8, max: u8) {
    if *trigger <= min {
        *trigger = 0;
    } else {
        if *trigger > max {
            *trigger = max;
        }
        *trigger -= min;
    }
}

fn clamp_circle(px: &mut i8, py: &mut i8, radius: i8, min: i8) {
    let mut x = *px as i32;
    let mut y = *py as i32;
    let min = min as i32;
    if -min < x && x < min {
        x = 0;
    } else if x > 0 {
        x -= min;
    } else {
        x += min;
    }
    if -min < y && y < min {
        y = 0;
    } else if y > 0 {
        y -= min;
    } else {
        y += min;
    }
    let squared = x * x + y * y;
    let radius = radius as i32;
    if radius * radius < squared {
        let length = (squared as f32).sqrt() as i32;
        x = x * radius / length;
        y = y * radius / length;
    }
    *px = x as i8;
    *py = y as i8;
}

fn clamp_stick(px: &mut i8, py: &mut i8, max: i8, xy: i8, min: i8) {
    let mut x = *px as i32;
    let mut y = *py as i32;
    let sign_x = if x >= 0 { 1 } else { -1 };
    if x < 0 {
        x = -x;
    }
    let sign_y = if y >= 0 { 1 } else { -1 };
    if y < 0 {
        y = -y;
    }
    let min = min as i32;
    x = if x <= min { 0 } else { x - min };
    y = if y <= min { 0 } else { y - min };
    if x == 0 && y == 0 {
        *px = 0;
        *py = 0;
        return;
    }
    let max = max as i32;
    let xy = xy as i32;
    x = x * max / (127 - min);
    y = y * max / (127 - min);
    if xy * y <= xy * x {
        let d = xy * x + (max - xy) * y;
        if xy * max < d {
            x = xy * max * x / d;
            y = xy * max * y / d;
        }
    } else {
        let d = xy * y + (max - xy) * x;
        if xy * max < d {
            x = xy * max * x / d;
            y = xy * max * y / d;
        }
    }
    *px = (sign_x * x) as i8;
    *py = (sign_y * y) as i8;
}

pub fn clamp_status(status: &mut PadStatus, region: &ClampRegion) {
    if status.err != ERR_NONE {
        return;
    }
    clamp_stick(
        &mut status.stick_x,
        &mut status.stick_y,
        region.max_stick,
        region.xy_stick,
        region.min_stick,
    );
    clamp_stick(
        &mut status.substick_x,
        &mut status.substick_y,
        region.max_substick,
        region.xy_substick,
        region.min_substick,
    );
    clamp_trigger(
        &mut status.trigger_left,
        region.min_trigger,
        region.max_trigger,
    );
    clamp_trigger(
        &mut status.trigger_right,
        region.min_trigger,
        region.max_trigger,
    );
}

pub fn clamp_status_circle(status: &mut PadStatus, region: &ClampRegion) {
    if status.err != ERR_NONE {
        return;
    }
    clamp_circle(
        &mut status.stick_x,
        &mut status.stick_y,
        region.rad_stick,
        region.min_stick,
    );
    clamp_circle(
        &mut status.substick_x,
        &mut status.substick_y,
        region.rad_substick,
        region.min_substick,
    );
    clamp_trigger(
        &mut status.trigger_left,
        region.min_trigger,
        region.max_trigger,
    );
    clamp_trigger(
        &mut status.trigger_right,
        region.min_trigger,
        region.max_trigger,
    );
}

pub fn clamp_all(statuses: &mut [PadStatus], region: &ClampRegion) {
    for status in statuses.iter_mut() {
        clamp_status(status, region);
    }
}

pub fn clamp_all_circle(statuses: &mut [PadStatus], region: &ClampRegion) {
    for status in statuses.iter_mut() {
        clamp_status_circle(status, region);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(button: u16, stick_x: i8, trigger_left: u8) -> PadStatus {
        PadStatus {
            button,
            stick_x,
            trigger_left,
            ..PadStatus::default()
        }
    }

    #[test]
    fn merge_or_and_dominant() {
        let mut status = pad(BUTTON_A, 10, 40);
        merge_virtual_status(&mut status, &pad(BUTTON_B, -80, 90));
        assert_eq!(status.button, BUTTON_A | BUTTON_B);
        assert_eq!(status.stick_x, -80);
        assert_eq!(status.trigger_left, 90);
        merge_virtual_status(&mut status, &pad(0, 30, 0));
        assert_eq!(status.stick_x, -80);
    }

    #[test]
    fn latch_preserves_tap() {
        let mut latch = HostPadLatch::new();
        latch.set(Some(&pad(BUTTON_A, 0, 0)));
        latch.set(Some(&pad(0, 0, 0)));
        let sampled = latch.sample().unwrap();
        assert_eq!(sampled.button, BUTTON_A);
        let sampled = latch.sample().unwrap();
        assert_eq!(sampled.button, 0);
    }

    #[test]
    fn clamp_matches_sdk_region() {
        let mut status = PadStatus {
            stick_x: 127,
            stick_y: 127,
            trigger_left: 255,
            trigger_right: 10,
            ..PadStatus::default()
        };
        clamp_status(&mut status, &CLAMP_REGION);
        assert_eq!(status.stick_x, 40);
        assert_eq!(status.stick_y, 40);
        assert_eq!(status.trigger_left, 180 - 30);
        assert_eq!(status.trigger_right, 0);
    }

    #[test]
    fn deadzone_zeroes_inside() {
        assert_eq!(apply_deadzone_i8(5, 15), 0);
        assert_eq!(apply_deadzone_i8(-40, 15), -40);
        assert_eq!(apply_deadzone_f32(0.1, 0.2), 0.0);
    }
}
