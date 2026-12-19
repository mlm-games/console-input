# console-input

GameCube pad state in pure Rust: `PADStatus` layout, virtual/host pad
merging (buttons OR, dominant axis, max triggers, one-shot press latch),
deadzone handling, and the SDK clamp regions. The `n64` module adds the
Nintendo 64 controller's joybus response (button word and stick axes).

Part of the `console-*` family alongside `console-formats` (file-format
parsers) and `console-save-systems` (memory-card backends).
