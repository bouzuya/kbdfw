//! PC へ送る HID レポート。

/// USB HID のブートキーボードのレポート。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Report {
    pub modifiers: u8,
    pub keys: [u8; 6],
}

impl Report {
    pub const fn to_bytes(self) -> [u8; 8] {
        let k = self.keys;
        [self.modifiers, 0, k[0], k[1], k[2], k[3], k[4], k[5]]
    }

    pub(crate) fn add_key(&mut self, code: u8) {
        if self.keys.contains(&code) {
            return;
        }
        match self.keys.iter_mut().find(|k| **k == 0) {
            None => {
                // 6 キーを超えた分は無視する
            }
            Some(slot) => *slot = code,
        }
    }

    pub(crate) fn remove_key(&mut self, code: u8) {
        for k in self.keys.iter_mut() {
            if *k == code {
                *k = 0;
            }
        }
    }
}
