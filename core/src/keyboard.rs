//! ワンショットレイヤーとワンショットモディファイアの処理。
//!
//! # レイヤー
//!
//! - レイヤーキーを押すと有効になり、離した後も、次のキーを 1 回使うまで有効なまま残る。
//! - 押している間は何度でも使える。その間に 1 回でも使っていれば、離したときに無効になる。
//! - 「使う」とは、文字などのキー ([`Action::Code`]) かモディファイアを押すこと。
//!   何も割り当てていないキーとレイヤーキーは、使ったことにならない。
//! - 複数のレイヤーが有効なときは、後に押したものを優先する。
//!   それを使い終わると、その前に押したレイヤーに戻る。
//! - 透過 ([`Action::Trans`]) のキーは、その前に押した有効なレイヤー、最後は L0 の役割になる。
//!
//! # モディファイア
//!
//! - 押した時点で PC に送り、次の文字などのキー 1 つに付ける。そのキーを押した直後に離したことを送る。
//! - 複数のモディファイアを重ねられる。間にレイヤーキーを挟んでもよい。
//! - レイヤーキーとモディファイアの両方を押している間は、続けて何度でも付く。
//!   モディファイアだけを押し続けても、付くのは 1 回だけ。
//!
//! # 解除
//!
//! - 時間が経っても、同じキーをもう一度押しても解除しない。
//!   使わずに取り消すには、明示的に [`Action::Reset`] のキーを押す。
//! - マウスの操作はこのファームウェアからは見えないため、解除の要因にならない。
//!   たとえば Ctrl を押した後は、次のキーを使うまで何度クリックしても Ctrl が付く。
//! - [`Action::Reset`] は、押している文字などのキーは離さない。
//!
//! # キーを離したとき
//!
//! - 押したときの役割で処理する。途中でレイヤーが変わっても、押したままにならない。
//!
//! # 移植元
//!
//! <https://github.com/bouzuya/qmk_firmware/> の `bouzuya-crkbd` ブランチにある
//! `keyboards/crkbd/keymaps/bouzuya` (b_layer / b_mod) の挙動を移植している。
//! ただし移植元では、後に押したレイヤーではなく番号の大きいレイヤーが優先されていた。

use crate::action::Action;
use crate::action::Layer;
use crate::action::Mod;
use crate::keymap::action_at;
use crate::layout::KEY_COUNT;
use crate::layout::Position;
use crate::report::Report;

/// キーボードの状態。
///
/// どの位置のキーが押されたか・離されたかを受け取り、PC へ送るレポートを返す。
/// 入力はチャタリングを除去した後のもので、PC 側は JIS 配列に設定されている前提。
pub struct Keyboard {
    /// レイヤーを最後に押した順。先頭ほど新しい。有効でないレイヤーも含む。
    layer_order: [Layer; 5],
    /// ワンショットで有効なレイヤーのビット集合。
    layer_oneshot: u8,
    /// 押されているレイヤーのビット集合。
    layer_pressed: u8,
    /// ワンショットで有効なモディファイアのビット集合。
    mod_oneshot: u8,
    /// 押されているモディファイアのビット集合。
    mod_pressed: u8,
    report: Report,
    sent: Report,
    /// 押したときに決まった役割 (`Position::index` の順)。離したときは押したときの役割を使う。
    pressed: [Action; KEY_COUNT],
}

impl Default for Keyboard {
    fn default() -> Self {
        Self::new()
    }
}

impl Keyboard {
    pub const fn new() -> Self {
        Self {
            layer_order: [Layer::L1, Layer::L2, Layer::L3, Layer::L4, Layer::L5],
            layer_oneshot: 0,
            layer_pressed: 0,
            mod_oneshot: 0,
            mod_pressed: 0,
            report: Report {
                modifiers: 0,
                keys: [0; 6],
            },
            sent: Report {
                modifiers: 0,
                keys: [0; 6],
            },
            pressed: [Action::No; KEY_COUNT],
        }
    }

    /// `position` のキーの押下・解放を処理する。送るべきレポートを順に `send` へ渡す。
    pub fn process(&mut self, position: Position, pressed: bool, send: &mut impl FnMut(Report)) {
        if pressed {
            let action = self.resolve(position);
            self.pressed[position.index()] = action;
            match action {
                Action::No | Action::Trans => {
                    // do nothing
                }
                Action::Code(code) => self.code_down(code, send),
                Action::Layer(layer) => self.layer_down(layer),
                Action::Mod(m) => self.mod_down(m, send),
                Action::Reset => self.reset_down(send),
            }
        } else {
            let action = core::mem::replace(&mut self.pressed[position.index()], Action::No);
            match action {
                Action::No | Action::Trans | Action::Reset => {
                    // do nothing
                }
                Action::Code(code) => self.code_up(code, send),
                Action::Layer(layer) => self.layer_up(layer),
                Action::Mod(m) => self.mod_up(m, send),
            }
        }
    }

    /// 有効なレイヤーのうち後に押したものから順に調べて、役割を決める。
    fn resolve(&self, position: Position) -> Action {
        for layer in self.layer_order {
            if !self.layer_is_on(layer) {
                continue;
            }
            let action = action_at(layer.index(), position);
            match action {
                Action::Trans => {
                    // 下のレイヤーを見る
                }
                Action::No
                | Action::Code(_)
                | Action::Layer(_)
                | Action::Mod(_)
                | Action::Reset => return action,
            }
        }
        action_at(0, position)
    }

    fn flush(&mut self, send: &mut impl FnMut(Report)) {
        if self.report != self.sent {
            self.sent = self.report;
            send(self.report);
        }
    }

    fn layer_is_on(&self, layer: Layer) -> bool {
        (self.layer_oneshot | self.layer_pressed) & layer.bit() != 0
    }

    fn mod_is_on(&self, m: Mod) -> bool {
        (self.mod_oneshot | self.mod_pressed) & m.bit() != 0
    }

    fn unregister_mod_if_off(&mut self, m: Mod, send: &mut impl FnMut(Report)) {
        if self.mod_is_on(m) {
            return;
        }
        self.report.modifiers &= !m.bit();
        self.flush(send);
    }

    fn unregister_mods_if_off(&mut self, send: &mut impl FnMut(Report)) {
        for m in [Mod::Gui, Mod::Alt, Mod::Sft, Mod::Ctl] {
            self.unregister_mod_if_off(m, send);
        }
    }

    /// 一番上のレイヤーを 1 回使ったことにする (移植元の `b_layer_update`)。
    ///
    /// 押されていなければ無効になり、その前に押したレイヤーに戻る。
    fn use_layer(&mut self, send: &mut impl FnMut(Report)) {
        match self
            .layer_order
            .into_iter()
            .find(|layer| self.layer_is_on(*layer))
        {
            None => {
                // do nothing
            }
            Some(layer) => {
                self.layer_oneshot &= !layer.bit();
                if self.layer_is_on(layer) {
                    return;
                }
            }
        }
        self.mod_pressed = 0;
        self.unregister_mods_if_off(send);
    }

    fn reset_down(&mut self, send: &mut impl FnMut(Report)) {
        self.layer_oneshot = 0;
        self.layer_pressed = 0;
        self.mod_oneshot = 0;
        self.mod_pressed = 0;
        self.unregister_mods_if_off(send);
    }

    fn layer_down(&mut self, layer: Layer) {
        self.layer_oneshot |= layer.bit();
        self.layer_pressed |= layer.bit();
        // `layer` を先頭へ移し、それより前にあったものを 1 つずつ後ろへずらす
        let mut previous = layer;
        for slot in self.layer_order.iter_mut() {
            core::mem::swap(slot, &mut previous);
            if previous == layer {
                break;
            }
        }
    }

    fn layer_up(&mut self, layer: Layer) {
        self.layer_pressed &= !layer.bit();
    }

    fn mod_down(&mut self, m: Mod, send: &mut impl FnMut(Report)) {
        self.mod_oneshot |= m.bit();
        self.mod_pressed |= m.bit();
        self.report.modifiers |= m.bit();
        self.flush(send);
        self.use_layer(send);
    }

    fn mod_up(&mut self, m: Mod, send: &mut impl FnMut(Report)) {
        self.mod_pressed &= !m.bit();
        self.unregister_mod_if_off(m, send);
    }

    fn code_down(&mut self, code: u8, send: &mut impl FnMut(Report)) {
        self.report.add_key(code);
        self.flush(send);
        self.mod_oneshot = 0;
        self.unregister_mods_if_off(send);
        self.use_layer(send);
    }

    fn code_up(&mut self, code: u8, send: &mut impl FnMut(Report)) {
        self.report.remove_key(code);
        self.flush(send);
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::vec::Vec;

    use super::*;
    use crate::keycode as kc;
    use crate::layout::Column;
    use crate::layout::FingerKey;
    use crate::layout::Hand;
    use crate::layout::HandKey;
    use crate::layout::Row;
    use crate::layout::ThumbKey;

    const fn finger(hand: Hand, row: Row, column: Column) -> Position {
        Position {
            hand,
            key: HandKey::Finger(FingerKey(row, column)),
        }
    }

    const fn thumb(hand: Hand, key: ThumbKey) -> Position {
        Position {
            hand,
            key: HandKey::Thumb(key),
        }
    }

    const Q: Position = finger(Hand::Left, Row::Top, Column::Pinky);
    const W: Position = finger(Hand::Left, Row::Top, Column::Ring);
    const Y: Position = finger(Hand::Right, Row::Top, Column::IndexInner);
    const P: Position = finger(Hand::Right, Row::Top, Column::Pinky);
    const C: Position = finger(Hand::Left, Row::Bottom, Column::Middle);
    const SLASH: Position = finger(Hand::Right, Row::Bottom, Column::Pinky);
    const L3_KEY: Position = finger(Hand::Right, Row::Home, Column::Pinky);
    const L4_KEY: Position = thumb(Hand::Left, ThumbKey::Outer);
    const L1_KEY: Position = thumb(Hand::Left, ThumbKey::Middle);
    const SPACE: Position = thumb(Hand::Left, ThumbKey::Inner);
    const L1_RIGHT_KEY: Position = thumb(Hand::Right, ThumbKey::Middle);
    /// L4 の Ctrl
    const L4_CTL: Position = finger(Hand::Left, Row::Home, Column::Pinky);
    /// L4 の Shift
    const L4_SFT: Position = finger(Hand::Left, Row::Home, Column::Ring);
    /// L4 の RST
    const L4_RST: Position = finger(Hand::Left, Row::Top, Column::Middle);

    enum Ev {
        Down(Position),
        Up(Position),
    }

    fn tap(p: Position) -> [Ev; 2] {
        [Ev::Down(p), Ev::Up(p)]
    }

    fn run(kb: &mut Keyboard, events: impl IntoIterator<Item = Ev>) -> Vec<Report> {
        let mut reports = Vec::new();
        for ev in events {
            let (p, pressed) = match ev {
                Ev::Down(p) => (p, true),
                Ev::Up(p) => (p, false),
            };
            kb.process(p, pressed, &mut |r| reports.push(r));
        }
        reports
    }

    fn r(modifiers: u8, keys: &[u8]) -> Report {
        let mut report = Report {
            modifiers,
            keys: [0; 6],
        };
        report.keys[..keys.len()].copy_from_slice(keys);
        report
    }

    const CTL: u8 = 0b0001;
    const SFT: u8 = 0b0010;

    #[test]
    fn base_layer_follows_layout() {
        let mut kb = Keyboard::new();
        assert_eq!(run(&mut kb, tap(Q)), [r(0, &[kc::Q]), r(0, &[])]);
        assert_eq!(run(&mut kb, tap(Y)), [r(0, &[kc::Y]), r(0, &[])]);
        assert_eq!(run(&mut kb, tap(P)), [r(0, &[kc::P]), r(0, &[])]);
        assert_eq!(run(&mut kb, tap(SPACE)), [r(0, &[kc::SPACE]), r(0, &[])]);
        assert_eq!(run(&mut kb, tap(SLASH)), [r(0, &[kc::JP_SLASH]), r(0, &[])]);
    }

    #[test]
    fn position_index_is_unique() {
        let mut seen = [false; KEY_COUNT];
        for hand in [Hand::Left, Hand::Right] {
            for row in [Row::Top, Row::Home, Row::Bottom] {
                for column in [
                    Column::Pinky,
                    Column::Ring,
                    Column::Middle,
                    Column::Index,
                    Column::IndexInner,
                ] {
                    let i = finger(hand, row, column).index();
                    assert!(!core::mem::replace(&mut seen[i], true));
                }
            }
            for key in [ThumbKey::Outer, ThumbKey::Middle, ThumbKey::Inner] {
                let i = thumb(hand, key).index();
                assert!(!core::mem::replace(&mut seen[i], true));
            }
        }
        assert_eq!(seen, [true; KEY_COUNT]);
    }

    #[test]
    fn oneshot_layer_applies_to_next_key_only() {
        let mut kb = Keyboard::new();
        assert_eq!(run(&mut kb, tap(L1_KEY)), []);
        assert_eq!(run(&mut kb, tap(Q)), [r(0, &[kc::N1]), r(0, &[])]);
        assert_eq!(run(&mut kb, tap(Q)), [r(0, &[kc::Q]), r(0, &[])]);
    }

    #[test]
    fn held_layer_stays_while_pressed() {
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            [Ev::Down(L1_KEY)]
                .into_iter()
                .chain(tap(Q))
                .chain(tap(W))
                .chain([Ev::Up(L1_KEY)])
                .chain(tap(W)),
        );
        assert_eq!(
            reports,
            [
                r(0, &[kc::N1]),
                r(0, &[]),
                r(0, &[kc::N2]),
                r(0, &[]),
                r(0, &[kc::W]),
                r(0, &[]),
            ]
        );
    }

    #[test]
    fn release_uses_key_resolved_on_press() {
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            [Ev::Down(L1_KEY), Ev::Down(Q), Ev::Up(L1_KEY), Ev::Up(Q)],
        );
        assert_eq!(reports, [r(0, &[kc::N1]), r(0, &[])]);
    }

    #[test]
    fn either_l1_key_works() {
        let mut kb = Keyboard::new();
        let reports = run(&mut kb, tap(L1_RIGHT_KEY).into_iter().chain(tap(W)));
        assert_eq!(reports, [r(0, &[kc::N2]), r(0, &[])]);
    }

    #[test]
    fn oneshot_mod_applies_to_next_key_only() {
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            tap(L4_KEY)
                .into_iter()
                .chain(tap(L4_CTL))
                .chain(tap(C))
                .chain(tap(C)),
        );
        assert_eq!(
            reports,
            [
                r(CTL, &[]),
                r(CTL, &[kc::C]),
                r(0, &[kc::C]),
                r(0, &[]),
                r(0, &[kc::C]),
                r(0, &[]),
            ]
        );
    }

    #[test]
    fn oneshot_mod_combines_with_oneshot_layer() {
        // Shift + L1 の 1 で `!`
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            tap(L4_KEY)
                .into_iter()
                .chain(tap(L4_SFT))
                .chain(tap(L1_KEY))
                .chain(tap(Q))
                .chain(tap(Q)),
        );
        assert_eq!(
            reports,
            [
                r(SFT, &[]),
                r(SFT, &[kc::N1]),
                r(0, &[kc::N1]),
                r(0, &[]),
                r(0, &[kc::Q]),
                r(0, &[]),
            ]
        );
    }

    #[test]
    fn multiple_oneshot_mods_stack() {
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            tap(L4_KEY)
                .into_iter()
                .chain(tap(L4_CTL))
                .chain(tap(L4_KEY))
                .chain(tap(L4_SFT))
                .chain(tap(C)),
        );
        assert_eq!(
            reports,
            [
                r(CTL, &[]),
                r(CTL | SFT, &[]),
                r(CTL | SFT, &[kc::C]),
                // QMK と同じく GUI, Alt, Shift, Ctrl の順に 1 つずつ解除する
                r(CTL, &[kc::C]),
                r(0, &[kc::C]),
                r(0, &[]),
            ]
        );
    }

    #[test]
    fn transparent_key_falls_through() {
        // L4 の右手は透過
        let mut kb = Keyboard::new();
        let reports = run(&mut kb, tap(L4_KEY).into_iter().chain(tap(Y)).chain(tap(Y)));
        assert_eq!(
            reports,
            [r(0, &[kc::Y]), r(0, &[]), r(0, &[kc::Y]), r(0, &[]),]
        );
    }

    #[test]
    fn layer_chain_returns_to_base() {
        // L0 -> L1 -> L3 (L1 で透過している L3 キー) -> Esc で L1 に戻る -> 1 で L0 に戻る
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            tap(L1_KEY)
                .into_iter()
                .chain(tap(L3_KEY))
                .chain(tap(Q))
                .chain(tap(Q))
                .chain(tap(Q)),
        );
        assert_eq!(
            reports,
            [
                r(0, &[kc::ESCAPE]),
                r(0, &[]),
                r(0, &[kc::N1]),
                r(0, &[]),
                r(0, &[kc::Q]),
                r(0, &[]),
            ]
        );
    }

    #[test]
    fn later_layer_takes_precedence() {
        // L0 -> L3 -> L1 -> 1 で L3 に戻る -> Esc で L0 に戻る
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            tap(L3_KEY)
                .into_iter()
                .chain(tap(L1_KEY))
                .chain(tap(Q))
                .chain(tap(Q))
                .chain(tap(Q)),
        );
        assert_eq!(
            reports,
            [
                r(0, &[kc::N1]),
                r(0, &[]),
                r(0, &[kc::ESCAPE]),
                r(0, &[]),
                r(0, &[kc::Q]),
                r(0, &[]),
            ]
        );
    }

    #[test]
    fn repeated_layer_moves_to_top_without_duplication() {
        // L0 -> L1 -> L3 -> L1 -> 1 で L3 に戻る -> Esc で L0 に戻る
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            tap(L1_KEY)
                .into_iter()
                .chain(tap(L3_KEY))
                .chain(tap(L1_KEY))
                .chain(tap(Q))
                .chain(tap(Q))
                .chain(tap(Q)),
        );
        assert_eq!(
            reports,
            [
                r(0, &[kc::N1]),
                r(0, &[]),
                r(0, &[kc::ESCAPE]),
                r(0, &[]),
                r(0, &[kc::Q]),
                r(0, &[]),
            ]
        );
    }

    #[test]
    fn held_layer_survives_release_of_other_layer() {
        // L3 と L1 を押したまま両方使い、L3 を離しても L1 は有効なまま
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            [Ev::Down(L3_KEY), Ev::Down(L1_KEY)]
                .into_iter()
                .chain(tap(Q))
                .chain([Ev::Up(L3_KEY)])
                .chain(tap(W)),
        );
        assert_eq!(
            reports,
            [r(0, &[kc::N1]), r(0, &[]), r(0, &[kc::N2]), r(0, &[]),]
        );
    }

    #[test]
    fn unassigned_key_does_not_use_layer() {
        // L3 の W には何も割り当てていない
        let mut kb = Keyboard::new();
        let reports = run(&mut kb, tap(L3_KEY).into_iter().chain(tap(W)).chain(tap(Q)));
        assert_eq!(reports, [r(0, &[kc::ESCAPE]), r(0, &[])]);
    }

    #[test]
    fn held_mod_with_held_layer_applies_repeatedly() {
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            [Ev::Down(L4_KEY), Ev::Down(L4_SFT)]
                .into_iter()
                .chain(tap(Y))
                .chain(tap(Y))
                .chain([Ev::Up(L4_SFT), Ev::Up(L4_KEY)]),
        );
        assert_eq!(
            reports,
            [
                r(SFT, &[]),
                r(SFT, &[kc::Y]),
                r(SFT, &[]),
                r(SFT, &[kc::Y]),
                r(SFT, &[]),
                r(0, &[]),
            ]
        );
    }

    #[test]
    fn held_mod_without_held_layer_applies_once() {
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            tap(L4_KEY)
                .into_iter()
                .chain([Ev::Down(L4_SFT)])
                .chain(tap(Y))
                .chain(tap(Y))
                .chain([Ev::Up(L4_SFT)]),
        );
        assert_eq!(
            reports,
            [
                r(SFT, &[]),
                r(SFT, &[kc::Y]),
                r(0, &[kc::Y]),
                r(0, &[]),
                r(0, &[kc::Y]),
                r(0, &[]),
            ]
        );
    }

    #[test]
    fn repeated_mod_is_not_released() {
        // 同じモディファイアをもう一度押しても解除されず、次のキーに付く
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            tap(L4_KEY)
                .into_iter()
                .chain(tap(L4_SFT))
                .chain(tap(L4_KEY))
                .chain(tap(L4_SFT))
                .chain(tap(Y)),
        );
        assert_eq!(
            reports,
            [r(SFT, &[]), r(SFT, &[kc::Y]), r(0, &[kc::Y]), r(0, &[]),]
        );
    }

    #[test]
    fn reset_keeps_pressed_codes() {
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            [Ev::Down(Q)]
                .into_iter()
                .chain(tap(L4_KEY))
                .chain(tap(L4_RST))
                .chain([Ev::Up(Q)]),
        );
        assert_eq!(reports, [r(0, &[kc::Q]), r(0, &[])]);
    }

    #[test]
    fn reset_clears_layers_and_mods() {
        let mut kb = Keyboard::new();
        let reports = run(
            &mut kb,
            [Ev::Down(L4_KEY), Ev::Down(L4_CTL), Ev::Down(L4_RST)]
                .into_iter()
                .chain(tap(Q)),
        );
        assert_eq!(
            reports,
            [r(CTL, &[]), r(0, &[]), r(0, &[kc::Q]), r(0, &[]),]
        );
    }
}
