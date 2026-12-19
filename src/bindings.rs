use crate::{
    BUTTON_A, BUTTON_B, BUTTON_DOWN, BUTTON_LEFT, BUTTON_RIGHT, BUTTON_START, BUTTON_UP, BUTTON_X,
    BUTTON_Y, PadStatus, TRIGGER_L, TRIGGER_R, TRIGGER_Z,
};

pub const PAD_KEY_INVALID: i32 = -1;
pub const PAD_KEY_MOUSE_LEFT: i32 = -2;
pub const PAD_KEY_MOUSE_MIDDLE: i32 = -3;
pub const PAD_KEY_MOUSE_RIGHT: i32 = -4;
pub const PAD_KEY_MOUSE_X1: i32 = -5;
pub const PAD_KEY_MOUSE_X2: i32 = -6;
pub const PAD_NATIVE_BUTTON_INVALID: u32 = 0xFFFF_FFFF;
pub const AXIS_SIGN_NEGATIVE: i32 = -1;
pub const AXIS_SIGN_POSITIVE: i32 = 1;

pub const PAD_AXIS_LEFT_X_POS: u16 = 0;
pub const PAD_AXIS_LEFT_X_NEG: u16 = 1;
pub const PAD_AXIS_LEFT_Y_POS: u16 = 2;
pub const PAD_AXIS_LEFT_Y_NEG: u16 = 3;
pub const PAD_AXIS_RIGHT_X_POS: u16 = 4;
pub const PAD_AXIS_RIGHT_X_NEG: u16 = 5;
pub const PAD_AXIS_RIGHT_Y_POS: u16 = 6;
pub const PAD_AXIS_RIGHT_Y_NEG: u16 = 7;
pub const PAD_AXIS_TRIGGER_L: u16 = 8;
pub const PAD_AXIS_TRIGGER_R: u16 = 9;
pub const PAD_BUTTON_COUNT: usize = 12;
pub const PAD_AXIS_COUNT: usize = 10;

pub const BUTTON_ORDER: [u16; PAD_BUTTON_COUNT] = [
    BUTTON_A,
    BUTTON_B,
    BUTTON_X,
    BUTTON_Y,
    BUTTON_START,
    TRIGGER_Z,
    TRIGGER_L,
    TRIGGER_R,
    BUTTON_UP,
    BUTTON_DOWN,
    BUTTON_LEFT,
    BUTTON_RIGHT,
];

pub const AXIS_ORDER: [u16; PAD_AXIS_COUNT] = [
    PAD_AXIS_LEFT_X_POS,
    PAD_AXIS_LEFT_X_NEG,
    PAD_AXIS_LEFT_Y_POS,
    PAD_AXIS_LEFT_Y_NEG,
    PAD_AXIS_RIGHT_X_POS,
    PAD_AXIS_RIGHT_X_NEG,
    PAD_AXIS_RIGHT_Y_POS,
    PAD_AXIS_RIGHT_Y_NEG,
    PAD_AXIS_TRIGGER_L,
    PAD_AXIS_TRIGGER_R,
];

pub const PAD_BUTTON_NAMES: [&str; PAD_BUTTON_COUNT] = [
    "A", "B", "X", "Y", "Start", "Z", "L", "R", "Up", "Down", "Left", "Right",
];

pub const PAD_AXIS_NAMES: [&str; PAD_AXIS_COUNT] = [
    "Left X+",
    "Left X-",
    "Left Y+",
    "Left Y-",
    "Right X+",
    "Right X-",
    "Right Y+",
    "Right Y-",
    "Trigger L",
    "Trigger R",
];

pub const PAD_AXIS_DIRECTIONS: [&str; PAD_AXIS_COUNT] = [
    "Right", "Left", "Up", "Down", "Right", "Left", "Up", "Down", "N/A", "N/A",
];

pub const SDL_BUTTON_NAMES: [&str; 26] = [
    "South",
    "East",
    "West",
    "North",
    "Back",
    "Guide",
    "Start",
    "Left Stick",
    "Right Stick",
    "Left Shoulder",
    "Right Shoulder",
    "D-Pad Up",
    "D-Pad Down",
    "D-Pad Left",
    "D-Pad Right",
    "Misc 1",
    "Right Paddle 1",
    "Left Paddle 1",
    "Right Paddle 2",
    "Left Paddle 2",
    "Touchpad",
    "Misc 2",
    "Misc 3",
    "Misc 4",
    "Misc 5",
    "Misc 6",
];

pub const SDL_AXIS_NAMES: [&str; 6] = [
    "Left X",
    "Left Y",
    "Right X",
    "Right Y",
    "Left Trigger",
    "Right Trigger",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeadZones {
    pub emulate_triggers: bool,
    pub use_deadzones: bool,
    pub stick_dead_zone: u16,
    pub substick_dead_zone: u16,
    pub left_trigger_activation_zone: u16,
    pub right_trigger_activation_zone: u16,
}

impl Default for DeadZones {
    fn default() -> Self {
        Self {
            emulate_triggers: true,
            use_deadzones: true,
            stick_dead_zone: 8000,
            substick_dead_zone: 8000,
            left_trigger_activation_zone: 31150,
            right_trigger_activation_zone: 31150,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonMapping {
    pub native_button: u32,
    pub pad_button: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxisMapping {
    pub native_axis: i32,
    pub sign: i32,
    pub native_button: i32,
    pub pad_axis: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyButtonBinding {
    pub scancode: i32,
    pub pad_button: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyAxisBinding {
    pub scancode: i32,
    pub pad_axis: u16,
    pub influence: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceMapping {
    pub dead_zones: DeadZones,
    pub buttons: [ButtonMapping; PAD_BUTTON_COUNT],
    pub axes: [AxisMapping; PAD_AXIS_COUNT],
    pub rumble_low: u16,
    pub rumble_high: u16,
    pub force_device_rumble: bool,
}

pub fn default_axis_mappings() -> [AxisMapping; PAD_AXIS_COUNT] {
    [
        AxisMapping {
            native_axis: 0,
            sign: AXIS_SIGN_POSITIVE,
            native_button: -1,
            pad_axis: 0,
        },
        AxisMapping {
            native_axis: 0,
            sign: AXIS_SIGN_NEGATIVE,
            native_button: -1,
            pad_axis: 1,
        },
        AxisMapping {
            native_axis: 1,
            sign: AXIS_SIGN_NEGATIVE,
            native_button: -1,
            pad_axis: 2,
        },
        AxisMapping {
            native_axis: 1,
            sign: AXIS_SIGN_POSITIVE,
            native_button: -1,
            pad_axis: 3,
        },
        AxisMapping {
            native_axis: 2,
            sign: AXIS_SIGN_POSITIVE,
            native_button: -1,
            pad_axis: 4,
        },
        AxisMapping {
            native_axis: 2,
            sign: AXIS_SIGN_NEGATIVE,
            native_button: -1,
            pad_axis: 5,
        },
        AxisMapping {
            native_axis: 3,
            sign: AXIS_SIGN_NEGATIVE,
            native_button: -1,
            pad_axis: 6,
        },
        AxisMapping {
            native_axis: 3,
            sign: AXIS_SIGN_POSITIVE,
            native_button: -1,
            pad_axis: 7,
        },
        AxisMapping {
            native_axis: 4,
            sign: AXIS_SIGN_POSITIVE,
            native_button: -1,
            pad_axis: 8,
        },
        AxisMapping {
            native_axis: 5,
            sign: AXIS_SIGN_POSITIVE,
            native_button: -1,
            pad_axis: 9,
        },
    ]
}

fn button_mappings(entries: [(u32, u16); PAD_BUTTON_COUNT]) -> [ButtonMapping; PAD_BUTTON_COUNT] {
    entries.map(|(native_button, pad_button)| ButtonMapping {
        native_button,
        pad_button,
    })
}

pub fn standard_button_mappings() -> [ButtonMapping; PAD_BUTTON_COUNT] {
    button_mappings([
        (0, BUTTON_A),
        (1, BUTTON_B),
        (2, BUTTON_X),
        (3, BUTTON_Y),
        (6, BUTTON_START),
        (10, TRIGGER_Z),
        (PAD_NATIVE_BUTTON_INVALID, TRIGGER_L),
        (PAD_NATIVE_BUTTON_INVALID, TRIGGER_R),
        (11, BUTTON_UP),
        (12, BUTTON_DOWN),
        (13, BUTTON_LEFT),
        (14, BUTTON_RIGHT),
    ])
}

fn xbox_button_mappings() -> [ButtonMapping; PAD_BUTTON_COUNT] {
    button_mappings([
        (0, BUTTON_A),
        (1, BUTTON_X),
        (2, BUTTON_B),
        (3, BUTTON_Y),
        (6, BUTTON_START),
        (10, TRIGGER_Z),
        (PAD_NATIVE_BUTTON_INVALID, TRIGGER_L),
        (PAD_NATIVE_BUTTON_INVALID, TRIGGER_R),
        (11, BUTTON_UP),
        (12, BUTTON_DOWN),
        (13, BUTTON_LEFT),
        (14, BUTTON_RIGHT),
    ])
}

fn gamecube_button_mappings() -> [ButtonMapping; PAD_BUTTON_COUNT] {
    button_mappings([
        (0, BUTTON_A),
        (1, BUTTON_X),
        (2, BUTTON_B),
        (3, BUTTON_Y),
        (6, BUTTON_START),
        (10, TRIGGER_Z),
        (22, TRIGGER_L),
        (23, TRIGGER_R),
        (11, BUTTON_UP),
        (12, BUTTON_DOWN),
        (13, BUTTON_LEFT),
        (14, BUTTON_RIGHT),
    ])
}

fn nso_gamecube_button_mappings() -> [ButtonMapping; PAD_BUTTON_COUNT] {
    button_mappings([
        (0, BUTTON_A),
        (1, BUTTON_X),
        (2, BUTTON_B),
        (3, BUTTON_Y),
        (6, BUTTON_START),
        (4, TRIGGER_Z),
        (9, TRIGGER_L),
        (10, TRIGGER_R),
        (11, BUTTON_UP),
        (12, BUTTON_DOWN),
        (13, BUTTON_LEFT),
        (14, BUTTON_RIGHT),
    ])
}

fn is_xbox(vendor: u16, product: u16) -> bool {
    vendor == 0x045e
        || matches!(
            product,
            0x028e
                | 0x02d1
                | 0x02dd
                | 0x02e3
                | 0x0b00
                | 0x0b05
                | 0x0b12
                | 0x0b13
                | 0x0b20
                | 0x0f0d
                | 0x0f0e
                | 0x0f0f
                | 0x0f10
        )
}

impl DeviceMapping {
    pub fn for_device(vendor: u16, product: u16, _name: &str) -> Self {
        let gamecube = vendor == 0x057e && product == 0x0337;
        let nso_gamecube = vendor == 0x057e && product == 0x2073;
        let mut dead_zones = DeadZones::default();
        if gamecube || nso_gamecube {
            dead_zones.emulate_triggers = false;
        }
        let buttons = if gamecube {
            gamecube_button_mappings()
        } else if nso_gamecube {
            nso_gamecube_button_mappings()
        } else if is_xbox(vendor, product) {
            xbox_button_mappings()
        } else {
            standard_button_mappings()
        };
        Self {
            dead_zones,
            buttons,
            axes: default_axis_mappings(),
            rumble_low: 0x7fff,
            rumble_high: 0x7fff,
            force_device_rumble: false,
        }
    }

    pub fn is_gamecube(&self, vendor: u16, product: u16) -> bool {
        vendor == 0x057e && product == 0x0337
    }

    pub fn button_value(&self, pad_button: u16) -> Option<ButtonMapping> {
        self.buttons
            .iter()
            .copied()
            .find(|mapping| mapping.pad_button == pad_button)
    }

    pub fn set_button(&mut self, pad_button: u16, native_button: u32) {
        if let Some(mapping) = self.buttons.iter_mut().find(|m| m.pad_button == pad_button) {
            mapping.native_button = native_button;
        }
    }

    pub fn axis_mapping(&self, pad_axis: u16) -> Option<&AxisMapping> {
        self.axes
            .iter()
            .find(|mapping| mapping.pad_axis == pad_axis)
    }

    pub fn set_axis(&mut self, pad_axis: u16, native_axis: i32, sign: i32, native_button: i32) {
        if let Some(mapping) = self.axes.iter_mut().find(|m| m.pad_axis == pad_axis) {
            mapping.native_axis = native_axis;
            mapping.sign = sign;
            mapping.native_button = native_button;
        }
    }

    pub fn reset(&mut self) {
        *self = Self::for_device(0, 0, "");
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePadState {
    pub buttons: u32,
    pub axes: [f32; 6],
}

impl NativePadState {
    pub fn button(&self, id: u32) -> bool {
        id < 32 && self.buttons & (1 << id) != 0
    }
}

fn axis_value(state: &NativePadState, mapping: &AxisMapping) -> i32 {
    if mapping.native_axis >= 0 {
        let axis = mapping.native_axis as usize;
        let raw = if axis < state.axes.len() {
            (state.axes[axis].clamp(-1.0, 1.0) * 32767.0) as i32
        } else {
            0
        };
        return (raw * mapping.sign).min(32767);
    }
    if mapping.native_button >= 0 && state.button(mapping.native_button as u32) {
        return 32767;
    }
    0
}

fn finish_stick(raw: i32, dead_zone: u16, use_deadzone: bool, invert_negative: bool) -> i8 {
    let mut value = raw as i16;
    if use_deadzone && (value as i32).abs() <= dead_zone as i32 {
        value = 0;
    } else if invert_negative {
        value = (((-(value as i32 + 1)) as u32) / 256) as u16 as i16;
    } else {
        value /= 256;
    }
    value as i8
}

pub fn map_gamepad(mapping: &DeviceMapping, state: &NativePadState) -> PadStatus {
    let mut status = PadStatus {
        err: 0,
        ..PadStatus::default()
    };
    for (bit, native) in [4, 5, 15, 21, 22, 23, 24, 25, 16, 17, 18, 19, 8, 7, 20]
        .into_iter()
        .enumerate()
    {
        if state.button(native) {
            status.ext_button |= 1 << (13 + bit);
        }
    }
    let mut left_trigger_set = false;
    let mut right_trigger_set = false;
    for button in &mapping.buttons {
        if button.native_button != PAD_NATIVE_BUTTON_INVALID && state.button(button.native_button) {
            status.button |= button.pad_button;
        }
        if button.pad_button == TRIGGER_L && button.native_button != PAD_NATIVE_BUTTON_INVALID {
            left_trigger_set = true;
        }
        if button.pad_button == TRIGGER_R && button.native_button != PAD_NATIVE_BUTTON_INVALID {
            right_trigger_set = true;
        }
    }
    let ax = |axis: u16| -> i32 {
        mapping
            .axes
            .iter()
            .find(|entry| entry.pad_axis == axis)
            .map_or(0, |entry| axis_value(state, entry))
    };
    let dz = &mapping.dead_zones;
    let xl = (ax(PAD_AXIS_LEFT_X_POS) - ax(PAD_AXIS_LEFT_X_NEG)) / 2;
    let yl = (-ax(PAD_AXIS_LEFT_Y_POS) + ax(PAD_AXIS_LEFT_Y_NEG)) / 2;
    status.stick_x = finish_stick(xl, dz.stick_dead_zone, dz.use_deadzones, false);
    status.stick_y = finish_stick(yl, dz.stick_dead_zone, dz.use_deadzones, true);
    let xr = (ax(PAD_AXIS_RIGHT_X_POS) - ax(PAD_AXIS_RIGHT_X_NEG)) / 2;
    let yr = (-ax(PAD_AXIS_RIGHT_Y_POS) + ax(PAD_AXIS_RIGHT_Y_NEG)) / 2;
    status.substick_x = finish_stick(xr, dz.substick_dead_zone, dz.use_deadzones, false);
    status.substick_y = finish_stick(yr, dz.substick_dead_zone, dz.use_deadzones, true);
    let tl = ax(PAD_AXIS_TRIGGER_L).max(0);
    let tr = ax(PAD_AXIS_TRIGGER_R).max(0);
    if dz.emulate_triggers {
        if !left_trigger_set && tl > dz.left_trigger_activation_zone as i32 {
            status.button |= TRIGGER_L;
        }
        if !right_trigger_set && tr > dz.right_trigger_activation_zone as i32 {
            status.button |= TRIGGER_R;
        }
    }
    status.trigger_left = (tl / 128) as u8;
    status.trigger_right = (tr / 128) as u8;
    if status.button & TRIGGER_L != 0 {
        status.trigger_left = 180;
    }
    if status.button & TRIGGER_R != 0 {
        status.trigger_right = 180;
    }
    status
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyboardPort {
    pub active: bool,
    pub buttons: [KeyButtonBinding; PAD_BUTTON_COUNT],
    pub axes: [KeyAxisBinding; PAD_AXIS_COUNT],
}

impl Default for KeyboardPort {
    fn default() -> Self {
        Self {
            active: false,
            buttons: BUTTON_ORDER.map(|pad_button| KeyButtonBinding {
                scancode: PAD_KEY_INVALID,
                pad_button,
            }),
            axes: AXIS_ORDER.map(|pad_axis| KeyAxisBinding {
                scancode: PAD_KEY_INVALID,
                pad_axis,
                influence: 0,
            }),
        }
    }
}

impl KeyboardPort {
    pub fn button_scancode(&self, pad_button: u16) -> i32 {
        self.buttons
            .iter()
            .find(|entry| entry.pad_button == pad_button)
            .map_or(PAD_KEY_INVALID, |entry| entry.scancode)
    }

    pub fn axis_scancode(&self, pad_axis: u16) -> i32 {
        self.axes
            .iter()
            .find(|entry| entry.pad_axis == pad_axis)
            .map_or(PAD_KEY_INVALID, |entry| entry.scancode)
    }

    pub fn set_button(&mut self, pad_button: u16, scancode: i32) {
        if let Some(entry) = self
            .buttons
            .iter_mut()
            .find(|entry| entry.pad_button == pad_button)
        {
            entry.scancode = scancode;
        }
    }

    pub fn set_axis(&mut self, pad_axis: u16, scancode: i32) {
        if let Some(entry) = self
            .axes
            .iter_mut()
            .find(|entry| entry.pad_axis == pad_axis)
        {
            entry.scancode = scancode;
            entry.influence = 0;
        }
    }

    pub fn has_bindings(&self) -> bool {
        self.buttons
            .iter()
            .any(|entry| entry.scancode != PAD_KEY_INVALID)
            || self
                .axes
                .iter()
                .any(|entry| entry.scancode != PAD_KEY_INVALID)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyboardBindings {
    pub ports: [KeyboardPort; 4],
}

pub fn map_keyboard(port: &KeyboardPort, pressed: impl Fn(i32) -> bool) -> PadStatus {
    let mut status = PadStatus {
        err: 0,
        ..PadStatus::default()
    };
    if !port.active {
        return status;
    }
    for binding in &port.buttons {
        if binding.scancode != PAD_KEY_INVALID && pressed(binding.scancode) {
            status.button |= binding.pad_button;
        }
    }
    let mut lx = 0i32;
    let mut ly = 0i32;
    let mut rx = 0i32;
    let mut ry = 0i32;
    let mut tl = 0i32;
    let mut tr = 0i32;
    for binding in &port.axes {
        if binding.scancode == PAD_KEY_INVALID || !pressed(binding.scancode) {
            continue;
        }
        match binding.pad_axis {
            PAD_AXIS_LEFT_X_POS => lx += 127,
            PAD_AXIS_LEFT_X_NEG => lx -= 127,
            PAD_AXIS_LEFT_Y_POS => ly += 127,
            PAD_AXIS_LEFT_Y_NEG => ly -= 127,
            PAD_AXIS_RIGHT_X_POS => rx += 127,
            PAD_AXIS_RIGHT_X_NEG => rx -= 127,
            PAD_AXIS_RIGHT_Y_POS => ry += 127,
            PAD_AXIS_RIGHT_Y_NEG => ry -= 127,
            PAD_AXIS_TRIGGER_L => tl += 255,
            PAD_AXIS_TRIGGER_R => tr += 255,
            _ => {}
        }
    }
    status.stick_x = (status.stick_x as i32 + lx).clamp(-127, 127) as i8;
    status.stick_y = (status.stick_y as i32 + ly).clamp(-127, 127) as i8;
    status.substick_x = (status.substick_x as i32 + rx).clamp(-127, 127) as i8;
    status.substick_y = (status.substick_y as i32 + ry).clamp(-127, 127) as i8;
    status.trigger_left = (status.trigger_left as i32 + tl).min(255) as u8;
    status.trigger_right = (status.trigger_right as i32 + tr).min(255) as u8;
    status
}

pub fn parse_keyboard_bindings(bytes: &[u8]) -> Option<KeyboardBindings> {
    if bytes.len() < 32 || &bytes[..4] != b"KBND" || read_u32(bytes, 4)? != 3 {
        return None;
    }
    let mut pos = 32;
    let mut result = KeyboardBindings::default();
    for port in &mut result.ports {
        let mut candidate = KeyboardPort::default();
        candidate.active = *bytes.get(pos)? != 0;
        pos += 1;
        for index in 0..PAD_BUTTON_COUNT {
            let scancode = read_i32(bytes, pos)?;
            let pad_button = read_u16(bytes, pos + 4)?;
            pos += 8;
            candidate.buttons[index] = KeyButtonBinding {
                scancode,
                pad_button,
            };
        }
        for index in 0..PAD_AXIS_COUNT {
            let scancode = read_i32(bytes, pos)?;
            let pad_axis = read_u16(bytes, pos + 4)?;
            let influence = read_i16(bytes, pos + 6)?;
            pos += 8;
            candidate.axes[index] = KeyAxisBinding {
                scancode,
                pad_axis,
                influence,
            };
        }
        if candidate
            .buttons
            .iter()
            .zip(BUTTON_ORDER)
            .any(|(binding, pad_button)| binding.pad_button != pad_button)
        {
            candidate.buttons = KeyboardPort::default().buttons;
        }
        if candidate
            .axes
            .iter()
            .zip(AXIS_ORDER)
            .any(|(binding, pad_axis)| binding.pad_axis != pad_axis)
        {
            candidate.axes = KeyboardPort::default().axes;
        }
        if candidate.active && !candidate.has_bindings() {
            candidate.active = false;
        }
        *port = candidate;
    }
    Some(result)
}

pub fn encode_keyboard_bindings(bindings: &KeyboardBindings) -> Vec<u8> {
    let mut bytes = vec![0u8; 32 + 4 * 177];
    bytes[..4].copy_from_slice(b"KBND");
    bytes[4..8].copy_from_slice(&3u32.to_le_bytes());
    let mut pos = 32;
    for port in &bindings.ports {
        bytes[pos] = u8::from(port.active);
        pos += 1;
        for binding in &port.buttons {
            bytes[pos..pos + 4].copy_from_slice(&binding.scancode.to_le_bytes());
            bytes[pos + 4..pos + 6].copy_from_slice(&binding.pad_button.to_le_bytes());
            pos += 8;
        }
        for binding in &port.axes {
            bytes[pos..pos + 4].copy_from_slice(&binding.scancode.to_le_bytes());
            bytes[pos + 4..pos + 6].copy_from_slice(&binding.pad_axis.to_le_bytes());
            bytes[pos + 6..pos + 8].copy_from_slice(&binding.influence.to_le_bytes());
            pos += 8;
        }
    }
    bytes
}

fn parse_dead_zones(bytes: &[u8], pos: usize) -> Option<DeadZones> {
    Some(DeadZones {
        emulate_triggers: *bytes.get(pos)? != 0,
        use_deadzones: *bytes.get(pos + 1)? != 0,
        stick_dead_zone: read_u16(bytes, pos + 2)?,
        substick_dead_zone: read_u16(bytes, pos + 4)?,
        left_trigger_activation_zone: read_u16(bytes, pos + 6)?,
        right_trigger_activation_zone: read_u16(bytes, pos + 8)?,
    })
}

fn encode_dead_zones(bytes: &mut [u8], pos: usize, zones: &DeadZones) {
    bytes[pos] = u8::from(zones.emulate_triggers);
    bytes[pos + 1] = u8::from(zones.use_deadzones);
    bytes[pos + 2..pos + 4].copy_from_slice(&zones.stick_dead_zone.to_le_bytes());
    bytes[pos + 4..pos + 6].copy_from_slice(&zones.substick_dead_zone.to_le_bytes());
    bytes[pos + 6..pos + 8].copy_from_slice(&zones.left_trigger_activation_zone.to_le_bytes());
    bytes[pos + 8..pos + 10].copy_from_slice(&zones.right_trigger_activation_zone.to_le_bytes());
}

pub fn parse_device_mapping(bytes: &[u8], port: usize) -> Option<DeviceMapping> {
    if bytes.len() < 32 || &bytes[..4] != b"CTRL" {
        return None;
    }
    let version = read_u32(bytes, 4)?;
    if !(3..=4).contains(&version) {
        return None;
    }
    let gamecube = *bytes.get(8)? != 0;
    let header_len = 32usize;
    let section_len = 10 + PAD_BUTTON_COUNT * 8 + PAD_AXIS_COUNT * 16;
    let pos = if gamecube {
        header_len + section_len * port
    } else {
        header_len
    };
    let mut mapping = DeviceMapping::for_device(0, 0, "");
    mapping.dead_zones = parse_dead_zones(bytes, pos)?;
    let mut buttons = [ButtonMapping {
        native_button: 0,
        pad_button: 0,
    }; PAD_BUTTON_COUNT];
    let mut cursor = pos + 10;
    for entry in &mut buttons {
        entry.native_button = read_u32(bytes, cursor)?;
        entry.pad_button = read_u16(bytes, cursor + 4)?;
        cursor += 8;
    }
    let mut axes = [AxisMapping {
        native_axis: 0,
        sign: 0,
        native_button: 0,
        pad_axis: 0,
    }; PAD_AXIS_COUNT];
    for entry in &mut axes {
        entry.native_axis = read_i32(bytes, cursor)?;
        entry.sign = read_i32(bytes, cursor + 4)?;
        entry.native_button = read_i32(bytes, cursor + 8)?;
        entry.pad_axis = read_u16(bytes, cursor + 12)?;
        cursor += 16;
    }
    mapping.buttons = buttons;
    mapping.axes = axes;
    if !gamecube {
        mapping.rumble_low = read_u16(bytes, cursor)?;
        mapping.rumble_high = read_u16(bytes, cursor + 2)?;
        if version >= 4 {
            mapping.force_device_rumble = *bytes.get(cursor + 4)? != 0;
        }
    }
    if mapping
        .axes
        .iter()
        .enumerate()
        .any(|(index, axis)| axis.pad_axis != index as u16)
    {
        mapping.axes = default_axis_mappings();
    }
    if mapping.buttons.iter().any(|button| button.pad_button == 0) {
        mapping.buttons = standard_button_mappings();
    }
    Some(mapping)
}

pub fn encode_device_mapping(
    existing: Option<&[u8]>,
    mapping: &DeviceMapping,
    gamecube: bool,
    port: usize,
) -> Vec<u8> {
    let section_len = 10 + PAD_BUTTON_COUNT * 8 + PAD_AXIS_COUNT * 16;
    let needed =
        32 + section_len * if gamecube { port + 1 } else { 1 } + if gamecube { 0 } else { 5 };
    let valid_existing = existing.filter(|bytes| {
        bytes.len() >= 32
            && &bytes[..4] == b"CTRL"
            && bytes.get(8).map(|value| *value != 0) == Some(gamecube)
    });
    let mut bytes = valid_existing
        .map(|bytes| bytes.to_vec())
        .unwrap_or_else(|| vec![0u8; 32]);
    if bytes.len() < 32 {
        bytes.resize(32, 0);
    }
    bytes[..4].copy_from_slice(b"CTRL");
    bytes[4..8].copy_from_slice(&4u32.to_le_bytes());
    bytes[8] = u8::from(gamecube);
    if bytes.len() < needed {
        bytes.resize(needed, 0);
    }
    let pos = if gamecube {
        32 + section_len * port
    } else {
        32
    };
    encode_dead_zones(&mut bytes, pos, &mapping.dead_zones);
    let mut cursor = pos + 10;
    for button in &mapping.buttons {
        bytes[cursor..cursor + 4].copy_from_slice(&button.native_button.to_le_bytes());
        bytes[cursor + 4..cursor + 6].copy_from_slice(&button.pad_button.to_le_bytes());
        bytes[cursor + 6..cursor + 8].fill(0);
        cursor += 8;
    }
    for axis in &mapping.axes {
        bytes[cursor..cursor + 4].copy_from_slice(&axis.native_axis.to_le_bytes());
        bytes[cursor + 4..cursor + 8].copy_from_slice(&axis.sign.to_le_bytes());
        bytes[cursor + 8..cursor + 12].copy_from_slice(&axis.native_button.to_le_bytes());
        bytes[cursor + 12..cursor + 14].copy_from_slice(&axis.pad_axis.to_le_bytes());
        bytes[cursor + 14..cursor + 16].fill(0);
        cursor += 16;
    }
    if !gamecube {
        bytes[cursor..cursor + 2].copy_from_slice(&mapping.rumble_low.to_le_bytes());
        bytes[cursor + 2..cursor + 4].copy_from_slice(&mapping.rumble_high.to_le_bytes());
        bytes[cursor + 4] = u8::from(mapping.force_device_rumble);
    }
    bytes
}

pub const PORT_UNSET: u8 = 0;
pub const PORT_NONE: u8 = 1;
pub const PORT_CONTROLLER: u8 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PortPreference {
    pub state: u8,
    pub guid: String,
    pub serial: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortPreferences {
    pub ports: [PortPreference; 4],
    pub device_rumble_low: u16,
    pub device_rumble_high: u16,
}

impl Default for PortPreferences {
    fn default() -> Self {
        Self {
            ports: std::array::from_fn(|_| PortPreference::default()),
            device_rumble_low: 0x8000,
            device_rumble_high: 0x8000,
        }
    }
}

fn read_string(bytes: &[u8], pos: &mut usize) -> Option<String> {
    let len = read_u32(bytes, *pos)? as usize;
    if len > 256 {
        return None;
    }
    let start = *pos + 4;
    let end = start.checked_add(len)?;
    let text = std::str::from_utf8(bytes.get(start..end)?).ok()?.to_owned();
    *pos = end;
    Some(text)
}

fn write_string(bytes: &mut Vec<u8>, value: &str) {
    let raw = value.as_bytes();
    let len = raw.len().min(256) as u32;
    bytes.extend_from_slice(&len.to_le_bytes());
    bytes.extend_from_slice(&raw[..len as usize]);
}

pub fn parse_port_preferences(bytes: &[u8]) -> Option<PortPreferences> {
    if bytes.len() < 8 || &bytes[..4] != b"CPRT" {
        return None;
    }
    let version = read_u32(bytes, 4)?;
    if version != 2 && version != 3 {
        return None;
    }
    let mut pos = 8;
    let mut prefs = PortPreferences::default();
    for port in &mut prefs.ports {
        let state = *bytes.get(pos)?;
        pos += 1;
        if state > PORT_CONTROLLER {
            return None;
        }
        let guid = read_string(bytes, &mut pos)?;
        let serial = read_string(bytes, &mut pos)?;
        *port = PortPreference {
            state,
            guid,
            serial,
        };
    }
    if version >= 3 {
        prefs.device_rumble_low = read_u16(bytes, pos)?;
        prefs.device_rumble_high = read_u16(bytes, pos + 2)?;
    }
    Some(prefs)
}

pub fn encode_port_preferences(prefs: &PortPreferences) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"CPRT");
    bytes.extend_from_slice(&3u32.to_le_bytes());
    for port in &prefs.ports {
        bytes.push(port.state);
        write_string(&mut bytes, &port.guid);
        write_string(&mut bytes, &port.serial);
    }
    bytes.extend_from_slice(&prefs.device_rumble_low.to_le_bytes());
    bytes.extend_from_slice(&prefs.device_rumble_high.to_le_bytes());
    bytes
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn guid_vendor_product(guid: &str) -> Option<(u16, u16)> {
    if guid.len() < 20 || !guid.is_ascii() {
        return None;
    }
    let bytes: Vec<u8> = guid.as_bytes()[..guid.len().min(32)]
        .chunks_exact(2)
        .map(|pair| Some(hex_value(pair[0])? << 4 | hex_value(pair[1])?))
        .collect::<Option<_>>()?;
    if bytes.len() < 10 {
        return None;
    }
    let vendor = u16::from_le_bytes([bytes[4], bytes[5]]);
    let product = u16::from_le_bytes([bytes[8], bytes[9]]);
    Some((vendor, product))
}

pub fn synthetic_guid(vendor: u16, product: u16) -> String {
    let mut bytes = [0u8; 16];
    bytes[4..6].copy_from_slice(&vendor.to_le_bytes());
    bytes[8..10].copy_from_slice(&product.to_le_bytes());
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn normalize_serial(value: &str) -> String {
    value
        .chars()
        .filter(|ch| *ch != ':' && *ch != '-')
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn device_file_name(name: &str, vendor: u16, product: u16) -> String {
    let safe: String = name
        .chars()
        .map(|ch| if ch == '/' || ch == '\\' { '_' } else { ch })
        .collect();
    format!("{safe}_{vendor:04X}_{product:04X}.controller")
}

pub fn read_u16(bytes: &[u8], pos: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(pos..pos + 2)?.try_into().ok()?,
    ))
}

pub fn read_i16(bytes: &[u8], pos: usize) -> Option<i16> {
    Some(i16::from_le_bytes(
        bytes.get(pos..pos + 2)?.try_into().ok()?,
    ))
}

pub fn read_u32(bytes: &[u8], pos: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(pos..pos + 4)?.try_into().ok()?,
    ))
}

pub fn read_i32(bytes: &[u8], pos: usize) -> Option<i32> {
    Some(i32::from_le_bytes(
        bytes.get(pos..pos + 4)?.try_into().ok()?,
    ))
}

pub fn button_name(pad_button: u16) -> &'static str {
    BUTTON_ORDER
        .iter()
        .position(|button| *button == pad_button)
        .map_or("Unknown", |index| PAD_BUTTON_NAMES[index])
}

pub fn axis_name(pad_axis: u16) -> &'static str {
    AXIS_ORDER
        .iter()
        .position(|axis| *axis == pad_axis)
        .map_or("Unknown", |index| PAD_AXIS_NAMES[index])
}

pub fn axis_direction(pad_axis: u16) -> &'static str {
    AXIS_ORDER
        .iter()
        .position(|axis| *axis == pad_axis)
        .map_or("Unknown", |index| PAD_AXIS_DIRECTIONS[index])
}

pub fn sdl_button_name(button: u32) -> &'static str {
    if button == PAD_NATIVE_BUTTON_INVALID {
        return "Not Bound";
    }
    SDL_BUTTON_NAMES
        .get(button as usize)
        .copied()
        .unwrap_or("Unknown")
}

pub fn sdl_axis_name(mapping: &AxisMapping) -> &'static str {
    if mapping.native_axis >= 0 {
        return SDL_AXIS_NAMES
            .get(mapping.native_axis as usize)
            .copied()
            .unwrap_or("Unknown");
    }
    if mapping.native_button >= 0 {
        return sdl_button_name(mapping.native_button as u32);
    }
    "Not Bound"
}

pub fn key_name(scancode: i32) -> &'static str {
    match scancode {
        PAD_KEY_INVALID => "Not Bound",
        PAD_KEY_MOUSE_LEFT => "Mouse Left",
        PAD_KEY_MOUSE_MIDDLE => "Mouse Middle",
        PAD_KEY_MOUSE_RIGHT => "Mouse Right",
        PAD_KEY_MOUSE_X1 => "Mouse X1",
        PAD_KEY_MOUSE_X2 => "Mouse X2",
        4 => "A",
        5 => "B",
        6 => "C",
        7 => "D",
        8 => "E",
        9 => "F",
        10 => "G",
        11 => "H",
        12 => "I",
        13 => "J",
        14 => "K",
        15 => "L",
        16 => "M",
        17 => "N",
        18 => "O",
        19 => "P",
        20 => "Q",
        21 => "R",
        22 => "S",
        23 => "T",
        24 => "U",
        25 => "V",
        26 => "W",
        27 => "X",
        28 => "Y",
        29 => "Z",
        30 => "1",
        31 => "2",
        32 => "3",
        33 => "4",
        34 => "5",
        35 => "6",
        36 => "7",
        37 => "8",
        38 => "9",
        39 => "0",
        40 => "Return",
        41 => "Escape",
        42 => "Backspace",
        43 => "Tab",
        44 => "Space",
        45 => "-",
        46 => "=",
        47 => "[",
        48 => "]",
        49 => "\\",
        50 => "NonUS #",
        51 => ";",
        52 => "'",
        53 => "`",
        54 => ",",
        55 => ".",
        56 => "/",
        57 => "Caps Lock",
        58 => "F1",
        59 => "F2",
        60 => "F3",
        61 => "F4",
        62 => "F5",
        63 => "F6",
        64 => "F7",
        65 => "F8",
        66 => "F9",
        67 => "F10",
        68 => "F11",
        69 => "F12",
        70 => "Print Screen",
        71 => "Scroll Lock",
        72 => "Pause",
        73 => "Insert",
        74 => "Home",
        75 => "Page Up",
        76 => "Delete",
        77 => "End",
        78 => "Page Down",
        79 => "Right",
        80 => "Left",
        81 => "Down",
        82 => "Up",
        83 => "Num Lock",
        84 => "Keypad /",
        85 => "Keypad *",
        86 => "Keypad -",
        87 => "Keypad +",
        88 => "Keypad Enter",
        89 => "Keypad 1",
        90 => "Keypad 2",
        91 => "Keypad 3",
        92 => "Keypad 4",
        93 => "Keypad 5",
        94 => "Keypad 6",
        95 => "Keypad 7",
        96 => "Keypad 8",
        97 => "Keypad 9",
        98 => "Keypad 0",
        99 => "Keypad .",
        100 => "NonUS Backslash",
        101 => "Application",
        135 => "International 1",
        137 => "International 3",
        224 => "Left Ctrl",
        225 => "Left Shift",
        226 => "Left Alt",
        227 => "Left GUI",
        228 => "Right Ctrl",
        229 => "Right Shift",
        230 => "Right Alt",
        231 => "Right GUI",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_round_trip() {
        let mut bindings = KeyboardBindings::default();
        bindings.ports[0].active = true;
        bindings.ports[0].set_button(BUTTON_A, 44);
        let bytes = encode_keyboard_bindings(&bindings);
        assert_eq!(bytes.len(), 32 + 4 * 177);
        let parsed = parse_keyboard_bindings(&bytes).unwrap();
        assert!(parsed.ports[0].active);
        assert_eq!(parsed.ports[0].button_scancode(BUTTON_A), 44);
    }

    #[test]
    fn device_mapping_round_trip() {
        let mut mapping = DeviceMapping::for_device(0, 0, "");
        mapping.set_button(TRIGGER_L, 9);
        mapping.dead_zones.stick_dead_zone = 1234;
        let bytes = encode_device_mapping(None, &mapping, false, 0);
        let parsed = parse_device_mapping(&bytes, 0).unwrap();
        assert_eq!(parsed.dead_zones.stick_dead_zone, 1234);
        assert_eq!(parsed.button_value(TRIGGER_L).unwrap().native_button, 9);
    }

    #[test]
    fn port_preferences_round_trip() {
        let mut prefs = PortPreferences::default();
        prefs.ports[0] = PortPreference {
            state: PORT_CONTROLLER,
            guid: synthetic_guid(0x045e, 0x028e),
            serial: "pad".into(),
        };
        prefs.device_rumble_low = 1000;
        let bytes = encode_port_preferences(&prefs);
        assert_eq!(parse_port_preferences(&bytes).unwrap(), prefs);
    }
}
