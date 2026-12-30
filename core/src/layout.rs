//! キーボードのレイアウト (キーの並び)。
//!
//! 片手は 3 行 x 5 列と親指キー 3 つの 18 キーで、両手で 36 キー。
//! キーがマイコンにどうつながっているか (マトリクス) は、ここでは扱わない。

/// 両手のキーの数。
pub(crate) const KEY_COUNT: usize = 36;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Hand {
    Left,
    Right,
}

/// 親指以外の指で押すキーの行。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Row {
    Top,
    /// 指を置いておく行 (ホームポジション)。
    Home,
    Bottom,
}

/// 親指以外の指で押すキーの列。標準的に担当する指で呼ぶ。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Column {
    Pinky,
    Ring,
    Middle,
    Index,
    /// 人差し指を内側 (もう一方の手の側) へ伸ばして押す列。
    IndexInner,
}

/// 親指以外の指で押すキー。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FingerKey(pub Row, pub Column);

/// 親指で押すキー。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThumbKey {
    /// 外側 (小指の側)。
    Outer,
    Middle,
    /// 内側 (もう一方の手の側)。
    Inner,
}

/// 片手の中のキー。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HandKey {
    Finger(FingerKey),
    Thumb(ThumbKey),
}

/// キーボード全体の中でのキーの位置。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    pub hand: Hand,
    pub key: HandKey,
}

impl Position {
    /// 見た目どおりに左上から数えた番号 (0..[`KEY_COUNT`])。
    ///
    /// 0..30 が親指以外 (10 キー x 3 行)、30..36 が親指キー。
    /// 並びが変わると番号も変わるため、crate の外には見せない。
    pub(crate) const fn index(self) -> usize {
        match self.key {
            HandKey::Finger(FingerKey(row, column)) => {
                let row = match row {
                    Row::Top => 0,
                    Row::Home => 1,
                    Row::Bottom => 2,
                };
                let from_outer = match column {
                    Column::Pinky => 0,
                    Column::Ring => 1,
                    Column::Middle => 2,
                    Column::Index => 3,
                    Column::IndexInner => 4,
                };
                let from_left = match self.hand {
                    Hand::Left => from_outer,
                    Hand::Right => 9 - from_outer,
                };
                row * 10 + from_left
            }
            HandKey::Thumb(thumb) => {
                let from_outer = match thumb {
                    ThumbKey::Outer => 0,
                    ThumbKey::Middle => 1,
                    ThumbKey::Inner => 2,
                };
                let from_left = match self.hand {
                    Hand::Left => from_outer,
                    Hand::Right => 5 - from_outer,
                };
                30 + from_left
            }
        }
    }
}
