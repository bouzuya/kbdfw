//! Timer/Counter1 を 2 MHz (0.5 us 刻み) で回しっぱなしにして時間を測る。
//!
//! カウンターは約 32.8 ms で一周するため、それ以上の時間は測れない。

use avr_device::atmega32u4::Peripherals;

/// 1 us あたりのカウント数。
const TICKS_PER_US: u16 = 2;

pub fn init(p: &Peripherals) {
    write_reg!(p.TC1.tccr1a(), 0);
    // CS11: clk / 8
    write_reg!(p.TC1.tccr1b(), 0b010);
}

/// 時刻。約 32.8 ms で一周するため、それ以上離れた時刻との差は求められない。
#[derive(Clone, Copy)]
pub struct Instant(u16);

impl Instant {
    /// `earlier` からこの時刻までの長さ。
    pub fn duration_since(self, earlier: Instant) -> Duration {
        // カウンターが一周していても、差は正しく求まる
        Duration(self.0.wrapping_sub(earlier.0))
    }
}

/// 時間の長さ。約 32.8 ms 未満に限る。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Duration(u16);

impl Duration {
    pub const fn from_us(us: u16) -> Self {
        Self(us * TICKS_PER_US)
    }

    /// `n` 倍の長さ。
    ///
    /// `Mul` を実装した `*` は定数の計算に使えないため、`const fn` にしている。
    pub const fn times(self, n: u16) -> Self {
        Self(self.0 * n)
    }

    /// `other` を足した長さ。`times` と書き方をそろえる。
    pub const fn plus(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

pub fn now(p: &Peripherals) -> Instant {
    Instant(read_reg!(p.TC1.tcnt1()))
}

/// `start` から `duration` 経過するまで待つ。
pub fn wait_until(p: &Peripherals, start: Instant, duration: Duration) {
    while now(p).duration_since(start) < duration {}
}

pub fn delay(p: &Peripherals, duration: Duration) {
    wait_until(p, now(p), duration);
}
