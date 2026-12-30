//! 左右間の通信。TRRS ケーブルの 1 本の信号線 (PD2) を使う。
//!
//! 1. マスター (左手) が信号線を `REQUEST_TIME` の間 Low にして要求を出す。
//! 2. スレーブ (右手) は信号線が High に戻ったのを見て、マトリクスの 4 行とチェックサムの
//!    5 バイトを送る。各バイトは UART と同じ形式 (スタートビット Low、LSB から 8 ビット、
//!    ストップビット High) で、送信中はスレーブが信号線を High/Low の両方に駆動する。
//!
//! 待っている間は双方とも入力 (プルアップ) にしておく。割り込みは使わず、Timer1 で時間を測る。

use avr_device::atmega32u4::Peripherals;

use crate::matrix;
use crate::pin::Level;
use crate::pin::Pin;
use crate::timer;
use crate::timer::Duration;
use crate::timer::Instant;

/// 信号線。左右が同時に駆動しないようにする。
const LINE_PIN: Pin = Pin::PD2;
/// 1 ビットの長さ。
const BIT_TIME: Duration = Duration::from_us(10);
/// 半ビットの長さ。ビットの中央で読むために使う。
const HALF_BIT_TIME: Duration = Duration::from_us(5);
/// 要求のパルスの長さ。スレーブがマトリクスを読む時間 (約 130 us) より長くする。
const REQUEST_TIME: Duration = Duration::from_us(200);
/// 要求のパルスが終わってから、返事を送り始めるまでの時間。
const RESPONSE_DELAY: Duration = Duration::from_us(10);
/// 信号線を離してから High に戻るまでの待ち時間の上限。
const RELEASE_TIMEOUT: Duration = Duration::from_us(50);
/// 要求を出してから最初のスタートビットまでの待ち時間の上限。
const FIRST_START_TIMEOUT: Duration = Duration::from_us(100);
/// 2 バイト目以降のスタートビットまでの待ち時間の上限。
const NEXT_START_TIMEOUT: Duration = Duration::from_us(30);
/// 要求のパルスが終わるまでの待ち時間の上限。
const REQUEST_END_TIMEOUT: Duration = REQUEST_TIME.times(2);

/// 要求のパルスが終わってから、返事が終わるまでの時間 (実際は約 510 us)。
///
/// マスターが受信をあきらめても、スレーブはパケットの最後まで送り続ける。その間に次の要求を
/// 出すと左右が同時に駆動してしまうため、受信に失敗したときはこの時間が過ぎるまで待つ。
const RESPONSE_TIME: Duration = Duration::from_us(700);

/// パケット (1 回の返事) の長さ。マトリクスの 4 行、チェックサムの順に並ぶ。
const PACKET_LEN: usize = matrix::ROWS + 1;

pub fn init(p: &Peripherals) {
    LINE_PIN.release(p);
}

/// 信号線が `level` になるまで待ち、そのときの時刻を返す。
fn wait_level(p: &Peripherals, level: Level, timeout: Duration) -> Option<Instant> {
    let start = timer::now(p);
    loop {
        let now = timer::now(p);
        if LINE_PIN.read(p) == level {
            return Some(now);
        }
        if now.duration_since(start) >= timeout {
            return None;
        }
    }
}

/// 4 行分のチェックサム。
///
/// 0 から始めると、信号線が Low のままで全部 0 と読めたときに正しいデータとみなしてしまうため、
/// 0xA5 から始める。
fn checksum(rows: &[u8]) -> u8 {
    rows.iter().fold(0xA5, |acc, row| acc ^ row)
}

/// マスター側: スレーブにマトリクスの状態を要求する。受信できなければ `None`。
pub fn request(p: &Peripherals) -> Option<[u8; matrix::ROWS]> {
    LINE_PIN.drive(p, Level::Low);
    timer::delay(p, REQUEST_TIME);
    LINE_PIN.release(p);

    let start = timer::now(p);
    match receive(p) {
        None => {
            timer::wait_until(p, start, RESPONSE_TIME);
            None
        }
        Some(rows) => Some(rows),
    }
}

/// マスター側: 要求への返事を受信する。
fn receive(p: &Peripherals) -> Option<[u8; matrix::ROWS]> {
    wait_level(p, Level::High, RELEASE_TIMEOUT)?;

    // パケット (4 行とチェックサム) を 1 バイトずつ受け取る
    let mut packet = [0; PACKET_LEN];
    for (i, byte) in packet.iter_mut().enumerate() {
        let timeout = if i == 0 {
            FIRST_START_TIMEOUT
        } else {
            NEXT_START_TIMEOUT
        };
        // スタートビット (1)
        let start = wait_level(p, Level::Low, timeout)?;
        // データ (8): 送信側が値を切り替えてから半ビット後 (ビットの中央) に読む
        let mut value = 0;
        for bit in 0..8 {
            timer::wait_until(p, start, BIT_TIME.times(1 + bit).plus(HALF_BIT_TIME));
            if LINE_PIN.read(p) == Level::High {
                value |= 1 << bit;
            }
        }
        // ストップビット (1)
        timer::wait_until(p, start, BIT_TIME.times(1 + 8).plus(HALF_BIT_TIME));
        if LINE_PIN.read(p) != Level::High {
            return None;
        }
        *byte = value;
    }

    let (rows, sum) = packet.split_at(matrix::ROWS);
    if checksum(rows) != sum[0] {
        return None;
    }
    let mut result = [0; matrix::ROWS];
    result.copy_from_slice(rows);
    Some(result)
}

/// スレーブ側: マスターの要求を待ち、マトリクスの状態を送る。
pub fn respond(p: &Peripherals, rows: [u8; matrix::ROWS]) {
    while LINE_PIN.read(p) == Level::High {}
    match wait_level(p, Level::High, REQUEST_END_TIMEOUT) {
        None => return,
        Some(_) => {
            // do nothing
        }
    }
    timer::delay(p, RESPONSE_DELAY);

    // パケット (4 行とチェックサム) を作る
    let mut packet = [0; PACKET_LEN];
    packet[..matrix::ROWS].copy_from_slice(&rows);
    packet[matrix::ROWS] = checksum(&rows);

    LINE_PIN.drive(p, Level::High);
    for byte in packet {
        // スタートビット (1)
        let start = timer::now(p);
        LINE_PIN.drive(p, Level::Low);
        // データ (8)
        for bit in 0..8 {
            timer::wait_until(p, start, BIT_TIME.times(1 + bit));
            let level = if byte & (1 << bit) != 0 {
                Level::High
            } else {
                Level::Low
            };
            LINE_PIN.drive(p, level);
        }
        // ストップビット (1)
        timer::wait_until(p, start, BIT_TIME.times(1 + 8));
        LINE_PIN.drive(p, Level::High);
        timer::wait_until(p, start, BIT_TIME.times(1 + 8 + 1));
    }
    LINE_PIN.release(p);
}
