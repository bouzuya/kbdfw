//! キーの役割。

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Layer {
    L1,
    L2,
    L3,
    L4,
    L5,
}

impl Layer {
    pub(crate) const fn index(self) -> usize {
        match self {
            Layer::L1 => 1,
            Layer::L2 => 2,
            Layer::L3 => 3,
            Layer::L4 => 4,
            Layer::L5 => 5,
        }
    }

    /// レイヤーの集合の中でのビット。
    pub(crate) const fn bit(self) -> u8 {
        1 << self.index()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mod {
    Ctl,
    Sft,
    Alt,
    Gui,
}

impl Mod {
    /// HID レポートの modifier のビット (左側のキー)。
    pub(crate) const fn bit(self) -> u8 {
        match self {
            Mod::Ctl => 0b0001,
            Mod::Sft => 0b0010,
            Mod::Alt => 0b0100,
            Mod::Gui => 0b1000,
        }
    }
}

/// キーの役割。押したときに何をするか。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    /// 何もしない。
    No,
    /// 下のレイヤーのキーを使う。
    Trans,
    /// HID の usage ID を送る。
    Code(u8),
    /// ワンショットレイヤー。押している間と、次のキーを 1 つ押すまで有効。
    Layer(Layer),
    /// ワンショットモディファイア。押している間と、次のキーを 1 つ押すまで有効。
    Mod(Mod),
    /// レイヤーとモディファイアの状態をすべて解除する。
    Reset,
}
