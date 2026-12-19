# console-input

GameCube pad state in pure Rust: `PADStatus` layout, virtual/host pad
merging (buttons OR, dominant axis, max triggers, one-shot press latch),
deadzone handling, and the SDK clamp regions. The `n3ds`, `n64`, `nx` and
`wiiu` modules add the 3DS HID shared memory, the Nintendo 64 joybus response,
the Switch `HidNpadCommonState` and the Wii U `VPADStatus`.

Part of the `console-*` family alongside `console-formats` (file-format
parsers) and `console-save-systems` (memory-card backends).
