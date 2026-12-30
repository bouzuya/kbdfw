//! ピン 1 本ごとの操作。
//!
//! ポートごとに 3 つのレジスタがあり、ビット n が Pxn に対応する。
//!
//! - DDR: 出力なら 1、入力なら 0
//! - PORT: 出力なら High (1) / Low (0)、入力ならプルアップの有無
//! - PIN: 今の状態

use avr_device::atmega32u4::Peripherals;

#[derive(Clone, Copy)]
enum Port {
    B,
    C,
    D,
    E,
    F,
}

/// ピンの電圧。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Level {
    High,
    Low,
}

/// ピン。名前はデータシートのもの。使うものだけを定義する。
#[derive(Clone, Copy)]
pub struct Pin {
    port: Port,
    mask: u8,
}

impl Pin {
    pub const PB0: Self = Self::new(Port::B, 0);
    pub const PB1: Self = Self::new(Port::B, 1);
    pub const PB3: Self = Self::new(Port::B, 3);
    pub const PC6: Self = Self::new(Port::C, 6);
    pub const PD2: Self = Self::new(Port::D, 2);
    pub const PD4: Self = Self::new(Port::D, 4);
    pub const PD5: Self = Self::new(Port::D, 5);
    pub const PD7: Self = Self::new(Port::D, 7);
    pub const PE6: Self = Self::new(Port::E, 6);
    pub const PF4: Self = Self::new(Port::F, 4);
    pub const PF5: Self = Self::new(Port::F, 5);
    pub const PF6: Self = Self::new(Port::F, 6);
    pub const PF7: Self = Self::new(Port::F, 7);

    const fn new(port: Port, bit: u8) -> Self {
        Self {
            port,
            mask: 1 << bit,
        }
    }

    /// 離す (入力、プルアップあり)。ほかに駆動するものがなければ High になる。
    ///
    /// 先に DDR を 0 にしてから PORT を 1 にする。逆にすると、Low を出力していたときに、
    /// 途中で High を出力してしまう。
    #[inline(always)]
    pub fn release(self, p: &Peripherals) {
        self.write_ddr(p, false);
        self.write_port(p, true);
    }

    /// `level` に駆動する (出力)。
    ///
    /// 先に PORT を決めてから DDR を 1 にする。逆にすると、離していたときに、
    /// 途中で High を出力してしまう。
    #[inline(always)]
    pub fn drive(self, p: &Peripherals, level: Level) {
        self.write_port(p, level == Level::High);
        self.write_ddr(p, true);
    }

    /// 今の電圧を読む。
    #[inline(always)]
    pub fn read(self, p: &Peripherals) -> Level {
        let pin = match self.port {
            Port::B => read_reg!(p.PORTB.pinb()),
            Port::C => read_reg!(p.PORTC.pinc()),
            Port::D => read_reg!(p.PORTD.pind()),
            Port::E => read_reg!(p.PORTE.pine()),
            Port::F => read_reg!(p.PORTF.pinf()),
        };
        if pin & self.mask != 0 {
            Level::High
        } else {
            Level::Low
        }
    }

    #[inline(always)]
    fn write_ddr(self, p: &Peripherals, value: bool) {
        match self.port {
            Port::B => write_bits!(p.PORTB.ddrb(), self.mask, value),
            Port::C => write_bits!(p.PORTC.ddrc(), self.mask, value),
            Port::D => write_bits!(p.PORTD.ddrd(), self.mask, value),
            Port::E => write_bits!(p.PORTE.ddre(), self.mask, value),
            Port::F => write_bits!(p.PORTF.ddrf(), self.mask, value),
        }
    }

    #[inline(always)]
    fn write_port(self, p: &Peripherals, value: bool) {
        match self.port {
            Port::B => write_bits!(p.PORTB.portb(), self.mask, value),
            Port::C => write_bits!(p.PORTC.portc(), self.mask, value),
            Port::D => write_bits!(p.PORTD.portd(), self.mask, value),
            Port::E => write_bits!(p.PORTE.porte(), self.mask, value),
            Port::F => write_bits!(p.PORTF.portf(), self.mask, value),
        }
    }
}
