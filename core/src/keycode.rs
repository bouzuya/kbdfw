//! USB HID Keyboard/Keypad Page (0x07) の usage ID。
//!
//! JIS 配列の OS 設定で使う前提のため、記号は JIS 配列で入力される文字を名前にしている。
//! `JP_*` のコメントには、JIS 配列と US 配列それぞれで入力される文字 (シフトなし / シフトあり) を書いている。

pub const A: u8 = 0x04;
pub const B: u8 = 0x05;
pub const C: u8 = 0x06;
pub const D: u8 = 0x07;
pub const E: u8 = 0x08;
pub const F: u8 = 0x09;
pub const G: u8 = 0x0A;
pub const H: u8 = 0x0B;
pub const I: u8 = 0x0C;
pub const J: u8 = 0x0D;
pub const K: u8 = 0x0E;
pub const L: u8 = 0x0F;
pub const M: u8 = 0x10;
pub const N: u8 = 0x11;
pub const O: u8 = 0x12;
pub const P: u8 = 0x13;
pub const Q: u8 = 0x14;
pub const R: u8 = 0x15;
pub const S: u8 = 0x16;
pub const T: u8 = 0x17;
pub const U: u8 = 0x18;
pub const V: u8 = 0x19;
pub const W: u8 = 0x1A;
pub const X: u8 = 0x1B;
pub const Y: u8 = 0x1C;
pub const Z: u8 = 0x1D;
pub const N1: u8 = 0x1E;
pub const N2: u8 = 0x1F;
pub const N3: u8 = 0x20;
pub const N4: u8 = 0x21;
pub const N5: u8 = 0x22;
pub const N6: u8 = 0x23;
pub const N7: u8 = 0x24;
pub const N8: u8 = 0x25;
pub const N9: u8 = 0x26;
pub const N0: u8 = 0x27;
pub const ENTER: u8 = 0x28;
pub const ESCAPE: u8 = 0x29;
pub const BACKSPACE: u8 = 0x2A;
pub const TAB: u8 = 0x2B;
pub const SPACE: u8 = 0x2C;
/// JIS: `-` / `=`、US: `-` / `_`
pub const JP_MINUS: u8 = 0x2D;
/// JIS: `^` / `~`、US: `=` / `+`
pub const JP_CIRCUMFLEX: u8 = 0x2E;
/// JIS: `@` / `` ` ``、US: `[` / `{`
pub const JP_AT: u8 = 0x2F;
/// JIS: `[` / `{`、US: `]` / `}`
pub const JP_LEFT_BRACKET: u8 = 0x30;
/// JIS: `]` / `}`、US: Non-US `#` / `~` (US 配列には対応するキーがない。OS によっては `\` / `|` になる)
pub const JP_RIGHT_BRACKET: u8 = 0x32;
/// JIS: `;` / `+`、US: `;` / `:`
pub const JP_SEMICOLON: u8 = 0x33;
/// JIS: `:` / `*`、US: `'` / `"`
pub const JP_COLON: u8 = 0x34;
/// JIS: `,` / `<`、US: `,` / `<`
pub const JP_COMMA: u8 = 0x36;
/// JIS: `.` / `>`、US: `.` / `>`
pub const JP_DOT: u8 = 0x37;
/// JIS: `/` / `?`、US: `/` / `?`
pub const JP_SLASH: u8 = 0x38;
pub const F1: u8 = 0x3A;
pub const F2: u8 = 0x3B;
pub const F3: u8 = 0x3C;
pub const F4: u8 = 0x3D;
pub const F5: u8 = 0x3E;
pub const F6: u8 = 0x3F;
pub const F7: u8 = 0x40;
pub const F8: u8 = 0x41;
pub const F9: u8 = 0x42;
pub const F10: u8 = 0x43;
pub const F11: u8 = 0x44;
pub const F12: u8 = 0x45;
pub const HOME: u8 = 0x4A;
pub const PAGE_UP: u8 = 0x4B;
pub const DELETE: u8 = 0x4C;
pub const END: u8 = 0x4D;
pub const PAGE_DOWN: u8 = 0x4E;
pub const RIGHT: u8 = 0x4F;
pub const LEFT: u8 = 0x50;
pub const DOWN: u8 = 0x51;
pub const UP: u8 = 0x52;
pub const F13: u8 = 0x68;
pub const F14: u8 = 0x69;
pub const F15: u8 = 0x6A;
pub const F16: u8 = 0x6B;
pub const F17: u8 = 0x6C;
pub const F18: u8 = 0x6D;
pub const F19: u8 = 0x6E;
pub const F20: u8 = 0x6F;
/// International1。JIS: `\` / `_`、US: 対応するキーがない
pub const JP_BACKSLASH: u8 = 0x87;
/// International3。JIS: `¥` / `|`、US: 対応するキーがない
pub const JP_YEN: u8 = 0x89;
/// LANG1: かな
pub const KANA: u8 = 0x90;
/// LANG2: 英数
pub const EISU: u8 = 0x91;
