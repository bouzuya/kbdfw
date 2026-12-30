//! PAC のレジスタをビット値で読み書きするためのマクロ。

macro_rules! read_reg {
    ($reg:expr) => {
        $reg.read().bits()
    };
}

macro_rules! write_reg {
    ($reg:expr, $value:expr) => {
        $reg.write(|w| unsafe { w.bits($value) })
    };
}

macro_rules! set_bits {
    ($reg:expr, $mask:expr) => {
        $reg.modify(|r, w| unsafe { w.bits(r.bits() | $mask) })
    };
}

macro_rules! clear_bits {
    ($reg:expr, $mask:expr) => {
        $reg.modify(|r, w| unsafe { w.bits(r.bits() & !$mask) })
    };
}

/// `$mask` のビットを、`$value` が `true` なら 1、`false` なら 0 にする。
macro_rules! write_bits {
    ($reg:expr, $mask:expr, $value:expr) => {
        if $value {
            set_bits!($reg, $mask);
        } else {
            clear_bits!($reg, $mask);
        }
    };
}
