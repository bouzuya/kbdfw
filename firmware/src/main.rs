//! Corne Chocolate rev 2.1 (Pro Micro / ATmega32U4) 用ファームウェア。
//!
//! 左右とも同じファームウェアを書き込む。USB が接続されている側がマスター (左手) になり、
//! もう一方 (右手) はスレーブとしてマトリクスの状態をマスターへ送るだけになる。

#![no_std]
#![no_main]

#[macro_use]
mod reg;
mod matrix;
mod pin;
mod split;
mod timer;
mod usb;

use avr_device::atmega32u4::Peripherals;
use kbdfw_core::Hand;
use kbdfw_core::Keyboard;
use kbdfw_core::Position;

use crate::pin::Pin;
use crate::timer::Duration;
use crate::usb::Usb;

/// チャタリング除去: マトリクス全体がこの時間変化しなければ確定する (QMK の DEBOUNCE 5)。
const DEBOUNCE: Duration = Duration::from_us(5000);

/// 右手との通信がこの回数続けて失敗したら、切断されたとみなす (約 10 ms)。
const MAX_REQUEST_FAILURES: u8 = 10;

/// Pro Micro の RX LED。このファームウェアでは使わない。
const RX_LED_PIN: Pin = Pin::PB0;
/// Pro Micro の TX LED。このファームウェアでは使わない。
const TX_LED_PIN: Pin = Pin::PD5;

/// 両手。マトリクスの状態をこの順に並べ、この順に処理する。
const HANDS: [Hand; 2] = [Hand::Left, Hand::Right];

#[avr_device::entry]
fn main() -> ! {
    let p = match Peripherals::take() {
        None => panic!(),
        Some(p) => p,
    };

    // ウォッチドッグを止める (ブートローダーが有効にしている場合がある)
    clear_bits!(p.CPU.mcusr(), 1 << 3); // WDRF
    write_reg!(p.WDT.wdtcsr(), 0b0001_1000); // WDCE | WDE
    write_reg!(p.WDT.wdtcsr(), 0);

    // LED を消す (リセットスイッチで起動すると、ブートローダーが点けたままのことがある)
    RX_LED_PIN.release(&p);
    TX_LED_PIN.release(&p);

    timer::init(&p);
    matrix::init(&p);
    split::init(&p);

    let usb = Usb::new(&p.USB_DEVICE, &p.PLL);
    timer::delay(&p, Duration::from_us(100));
    if usb.has_vbus() {
        run_master(&p, usb)
    } else {
        usb.disable(&p.PLL);
        run_slave(&p)
    }
}

fn run_slave(p: &Peripherals) -> ! {
    loop {
        let rows = matrix::scan(p);
        split::respond(p, rows);
    }
}

fn run_master(p: &Peripherals, mut usb: Usb) -> ! {
    usb.attach();
    let mut keyboard = Keyboard::new();
    let mut queue = ReportQueue::new();
    let mut right = [0; matrix::ROWS];
    let mut request_failures: u8 = 0;
    // 要素 0 が左手、要素 1 が右手 (`HANDS` の順)
    let mut previous = [[0; matrix::ROWS]; HANDS.len()];
    let mut confirmed = previous;
    let mut changed_at = timer::now(p);
    loop {
        usb.poll();

        let left = matrix::scan(p);
        match split::request(p) {
            None => {
                // 一時的な失敗なら前回の状態を使う。失敗が続くときは、
                // キーが押されたままにならないように、すべて離されたことにする
                request_failures = request_failures.saturating_add(1);
                if request_failures >= MAX_REQUEST_FAILURES {
                    right = [0; matrix::ROWS];
                }
            }
            Some(rows) => {
                request_failures = 0;
                right = rows;
            }
        }
        let current = [left, right];

        let now = timer::now(p);
        if current != previous {
            // 変化している間は待つ
            previous = current;
            changed_at = now;
        } else if current != confirmed && now.duration_since(changed_at) >= DEBOUNCE {
            // 変化が収まったので確定する
            process_changes(&confirmed, &current, &mut keyboard, &mut queue);
            confirmed = current;
        }

        if !usb.is_ready() {
            // 認識される前やスリープ中のキー入力が、後からまとめて送られないようにする
            queue.keep_latest();
        }
        match queue.front() {
            None => {
                // do nothing
            }
            Some(report) => {
                if usb.send(report) {
                    queue.pop();
                }
            }
        }
    }
}

/// 両手のマトリクスの状態 (`HANDS` の順) を比べ、変化したキーを処理する。
fn process_changes(
    old: &[[u8; matrix::ROWS]; HANDS.len()],
    new: &[[u8; matrix::ROWS]; HANDS.len()],
    keyboard: &mut Keyboard,
    queue: &mut ReportQueue,
) {
    for (hand, (old, new)) in HANDS.into_iter().zip(old.iter().zip(new)) {
        for (keys, (old, new)) in matrix::KEYS.iter().zip(old.iter().zip(new)) {
            for (col, key) in keys.iter().enumerate() {
                if (old ^ new) & (1 << col) == 0 {
                    continue;
                }
                match *key {
                    None => {
                        // do nothing (キーがない位置)
                    }
                    Some(key) => {
                        let pressed = new & (1 << col) != 0;
                        keyboard.process(Position { hand, key }, pressed, &mut |report| {
                            queue.push(report.to_bytes())
                        });
                    }
                }
            }
        }
    }
}

/// USB で送るのを待っているレポート。
struct ReportQueue {
    buf: [[u8; 8]; Self::CAPACITY],
    head: usize,
    len: usize,
}

impl ReportQueue {
    const CAPACITY: usize = 16;

    const fn new() -> Self {
        Self {
            buf: [[0; 8]; Self::CAPACITY],
            head: 0,
            len: 0,
        }
    }

    /// 満杯のときは最後のレポートを置き換え、最終的な状態だけは送れるようにする。
    fn push(&mut self, report: [u8; 8]) {
        if self.len == Self::CAPACITY {
            self.buf[(self.head + self.len - 1) % Self::CAPACITY] = report;
        } else {
            self.buf[(self.head + self.len) % Self::CAPACITY] = report;
            self.len += 1;
        }
    }

    /// 最後のレポート (最新の状態) だけを残す。
    fn keep_latest(&mut self) {
        while self.len > 1 {
            self.pop();
        }
    }

    fn front(&self) -> Option<[u8; 8]> {
        match self.len {
            0 => None,
            _ => Some(self.buf[self.head]),
        }
    }

    fn pop(&mut self) {
        self.head = (self.head + 1) % Self::CAPACITY;
        self.len -= 1;
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
