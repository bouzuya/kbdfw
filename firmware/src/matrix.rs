//! 片手分 (4 行 x 6 列) のキーマトリクスの読み取り。
//!
//! 行ピンを Low にして、プルアップした列ピンを読む (Low なら押下)。

use avr_device::atmega32u4::Peripherals;
use kbdfw_core::Column;
use kbdfw_core::FingerKey;
use kbdfw_core::HandKey;
use kbdfw_core::Row;
use kbdfw_core::ThumbKey;

use crate::pin::Level;
use crate::pin::Pin;
use crate::timer;
use crate::timer::Duration;

pub const ROWS: usize = 4;
const COLS: usize = 6;

/// マトリクスの位置にあるキー。基板が左右共通なので、左右とも同じ対応になる。
///
/// 列 0 が外側、列 5 が内側。外側の列は切断したため、キーがない。
pub const KEYS: [[Option<HandKey>; COLS]; ROWS] = [
    finger_row(Row::Top),
    finger_row(Row::Home),
    finger_row(Row::Bottom),
    [
        None,
        None,
        None,
        Some(HandKey::Thumb(ThumbKey::Outer)),
        Some(HandKey::Thumb(ThumbKey::Middle)),
        Some(HandKey::Thumb(ThumbKey::Inner)),
    ],
];

/// 親指以外の 1 行分。
const fn finger_row(row: Row) -> [Option<HandKey>; COLS] {
    [
        None,
        Some(HandKey::Finger(FingerKey(row, Column::Pinky))),
        Some(HandKey::Finger(FingerKey(row, Column::Ring))),
        Some(HandKey::Finger(FingerKey(row, Column::Middle))),
        Some(HandKey::Finger(FingerKey(row, Column::Index))),
        Some(HandKey::Finger(FingerKey(row, Column::IndexInner))),
    ]
}

// 片手の 18 キーが `KEYS` にちょうど 1 回ずつ現れることを確かめる
const _: () = {
    let mut seen: u32 = 0;
    let mut i = 0;
    while i < ROWS * COLS {
        match KEYS[i / COLS][i % COLS] {
            None => {
                // do nothing
            }
            Some(key) => {
                // キーごとに重ならない番号 (0..=17) を振る。`as u32` の値は enum の宣言順で
                // 決まるが、重ならなければよいので、順序が変わっても問題ない
                let bit = 1
                    << match key {
                        HandKey::Finger(FingerKey(row, column)) => row as u32 * 5 + column as u32,
                        HandKey::Thumb(thumb) => 15 + thumb as u32,
                    };
                assert!(seen & bit == 0, "KEYS に同じキーが 2 回ある");
                seen |= bit;
            }
        }
        i += 1;
    }
    assert!(seen == (1 << 18) - 1, "KEYS にないキーがある");
};

/// 行ピン。行 0 から順に並べる。
const ROW_PINS: [Pin; ROWS] = [Pin::PD4, Pin::PC6, Pin::PD7, Pin::PE6];

/// 列ピン。列 0 から順に並べる。
const COL_PINS: [Pin; COLS] = [Pin::PF4, Pin::PF5, Pin::PF6, Pin::PF7, Pin::PB1, Pin::PB3];

pub fn init(p: &Peripherals) {
    // PF4..PF7 は JTAG と兼用なので、JTAG を止めて GPIO として使えるようにする。
    // JTD は 4 サイクル以内に 2 回書かないと変わらない
    write_reg!(p.CPU.mcucr(), 1 << 7); // JTD
    write_reg!(p.CPU.mcucr(), 1 << 7); // JTD
    for pin in COL_PINS {
        pin.release(p);
    }
    for pin in ROW_PINS {
        pin.release(p);
    }
}

/// 押されている列をビットで返す (ビット n が列 n)。
///
/// ピンが実行時に決まるループでは 1 行あたり数十 us 遅くなるため、並べて書く。
fn read_cols(p: &Peripherals) -> u8 {
    let [c0, c1, c2, c3, c4, c5] = COL_PINS;
    // 押されている列は Low になる
    let pressed = |pin: Pin| u8::from(pin.read(p) == Level::Low);
    pressed(c0)
        | pressed(c1) << 1
        | pressed(c2) << 2
        | pressed(c3) << 3
        | pressed(c4) << 4
        | pressed(c5) << 5
}

/// マトリクスを読む。要素 n が行 n。
pub fn scan(p: &Peripherals) -> [u8; ROWS] {
    let mut rows = [0; ROWS];
    for (row, pin) in rows.iter_mut().zip(ROW_PINS) {
        pin.drive(p, Level::Low);
        timer::delay(p, Duration::from_us(30));
        *row = read_cols(p);
        pin.release(p);
    }
    rows
}
