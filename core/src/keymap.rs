use crate::action::Action;
use crate::action::Layer;
use crate::action::Mod;
use crate::keycode as kc;
use crate::layout::KEY_COUNT;
use crate::layout::Position;

pub const LAYER_COUNT: usize = 6;

/// 1 レイヤー分の役割。`Position::index` の順に並ぶ。
type LayerMap = [Action; KEY_COUNT];

/// 見た目どおりに書いた表 (親指以外 10 キー x 3 行 + 親指 6 キー) を 1 列に並べる。
const fn layout(fingers: [[Action; 10]; 3], thumbs: [Action; 6]) -> LayerMap {
    let mut m = [Action::No; KEY_COUNT];
    let mut i = 0;
    while i < 30 {
        m[i] = fingers[i / 10][i % 10];
        i += 1;
    }
    while i < KEY_COUNT {
        m[i] = thumbs[i - 30];
        i += 1;
    }
    m
}

/// `position` のキーの、レイヤー `layer` での役割。
pub fn action_at(layer: usize, position: Position) -> Action {
    KEYMAP[layer][position.index()]
}

const ____: Action = Action::Trans;
const XXXX: Action = Action::No;
const L1__: Action = Action::Layer(Layer::L1);
const L2__: Action = Action::Layer(Layer::L2);
const L3__: Action = Action::Layer(Layer::L3);
const L4__: Action = Action::Layer(Layer::L4);
const L5__: Action = Action::Layer(Layer::L5);
const CTL_: Action = Action::Mod(Mod::Ctl);
const SFT_: Action = Action::Mod(Mod::Sft);
const ALT_: Action = Action::Mod(Mod::Alt);
const GUI_: Action = Action::Mod(Mod::Gui);
const RST_: Action = Action::Reset;

const Q___: Action = Action::Code(kc::Q);
const W___: Action = Action::Code(kc::W);
const E___: Action = Action::Code(kc::E);
const R___: Action = Action::Code(kc::R);
const T___: Action = Action::Code(kc::T);
const Y___: Action = Action::Code(kc::Y);
const U___: Action = Action::Code(kc::U);
const I___: Action = Action::Code(kc::I);
const O___: Action = Action::Code(kc::O);
const P___: Action = Action::Code(kc::P);
const A___: Action = Action::Code(kc::A);
const S___: Action = Action::Code(kc::S);
const D___: Action = Action::Code(kc::D);
const F___: Action = Action::Code(kc::F);
const G___: Action = Action::Code(kc::G);
const H___: Action = Action::Code(kc::H);
const J___: Action = Action::Code(kc::J);
const K___: Action = Action::Code(kc::K);
const L___: Action = Action::Code(kc::L);
const Z___: Action = Action::Code(kc::Z);
const X___: Action = Action::Code(kc::X);
const C___: Action = Action::Code(kc::C);
const V___: Action = Action::Code(kc::V);
const B___: Action = Action::Code(kc::B);
const N___: Action = Action::Code(kc::N);
const M___: Action = Action::Code(kc::M);
const N1__: Action = Action::Code(kc::N1);
const N2__: Action = Action::Code(kc::N2);
const N3__: Action = Action::Code(kc::N3);
const N4__: Action = Action::Code(kc::N4);
const N5__: Action = Action::Code(kc::N5);
const N6__: Action = Action::Code(kc::N6);
const N7__: Action = Action::Code(kc::N7);
const N8__: Action = Action::Code(kc::N8);
const N9__: Action = Action::Code(kc::N9);
const N0__: Action = Action::Code(kc::N0);
const SPC_: Action = Action::Code(kc::SPACE);
const ENT_: Action = Action::Code(kc::ENTER);
const ESC_: Action = Action::Code(kc::ESCAPE);
const BSPC: Action = Action::Code(kc::BACKSPACE);
const TAB_: Action = Action::Code(kc::TAB);
const DEL_: Action = Action::Code(kc::DELETE);
const HOME: Action = Action::Code(kc::HOME);
const END_: Action = Action::Code(kc::END);
const PGUP: Action = Action::Code(kc::PAGE_UP);
const PGDN: Action = Action::Code(kc::PAGE_DOWN);
const LEFT: Action = Action::Code(kc::LEFT);
const DOWN: Action = Action::Code(kc::DOWN);
const UP__: Action = Action::Code(kc::UP);
const RGHT: Action = Action::Code(kc::RIGHT);
const COLN: Action = Action::Code(kc::JP_COLON);
const SCLN: Action = Action::Code(kc::JP_SEMICOLON);
const COMM: Action = Action::Code(kc::JP_COMMA);
const MINS: Action = Action::Code(kc::JP_MINUS);
const DOT_: Action = Action::Code(kc::JP_DOT);
const SLSH: Action = Action::Code(kc::JP_SLASH);
const AT__: Action = Action::Code(kc::JP_AT);
const LBRC: Action = Action::Code(kc::JP_LEFT_BRACKET);
const RBRC: Action = Action::Code(kc::JP_RIGHT_BRACKET);
const YEN_: Action = Action::Code(kc::JP_YEN);
const CIRC: Action = Action::Code(kc::JP_CIRCUMFLEX);
const BSLS: Action = Action::Code(kc::JP_BACKSLASH);
const EISU: Action = Action::Code(kc::EISU);
const KANA: Action = Action::Code(kc::KANA);
const F1__: Action = Action::Code(kc::F1);
const F2__: Action = Action::Code(kc::F2);
const F3__: Action = Action::Code(kc::F3);
const F4__: Action = Action::Code(kc::F4);
const F5__: Action = Action::Code(kc::F5);
const F6__: Action = Action::Code(kc::F6);
const F7__: Action = Action::Code(kc::F7);
const F8__: Action = Action::Code(kc::F8);
const F9__: Action = Action::Code(kc::F9);
const F10_: Action = Action::Code(kc::F10);
const F11_: Action = Action::Code(kc::F11);
const F12_: Action = Action::Code(kc::F12);
const F13_: Action = Action::Code(kc::F13);
const F14_: Action = Action::Code(kc::F14);
const F15_: Action = Action::Code(kc::F15);
const F16_: Action = Action::Code(kc::F16);
const F17_: Action = Action::Code(kc::F17);
const F18_: Action = Action::Code(kc::F18);
const F19_: Action = Action::Code(kc::F19);
const F20_: Action = Action::Code(kc::F20);

#[rustfmt::skip]
static KEYMAP: [LayerMap; LAYER_COUNT] = [
    // L0
    // .----------------------------------.              ,----------------------------------.
    // | Q    | W    | E    | R    | T    |              | Y    | U    | I    | O    | P    |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // | A    | S    | D    | F    | G    |              | H    | J    | K    | L    | L3   |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // | Z    | X    | C    | V    | B    |              | N    | M    | ,    | .    | /    |
    // `--------------------+------+------+------.,------+------+------+--------------------'
    //                      | L4   | L1   | SP   || L2   | L1   | L5   |
    //                      `--------------------'`--------------------'
    layout(
        [
            [Q___, W___, E___, R___, T___,    Y___, U___, I___, O___, P___],
            [A___, S___, D___, F___, G___,    H___, J___, K___, L___, L3__],
            [Z___, X___, C___, V___, B___,    N___, M___, COMM, DOT_, SLSH],
        ],
                    [L4__, L1__, SPC_,    L2__, L1__, L5__],
    ),
    // L1
    // ,----------------------------------.              ,----------------------------------.
    // | 1    | 2    | 3    | 4    | 5    |              | 6    | 7    | 8    | 9    | 0    |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // | :    | ;    | ,    | -    | .    |              | Left | Down | Up   |Right |      |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // | /    | @    | [    | \    | ]    |              | ^    | _    |      |      |      |
    // `--------------------+------+------+------.,------+------+------+--------------------'
    //                      |      |      |      ||      |      |      |
    //                      `--------------------'`--------------------'
    layout(
        [
            [N1__, N2__, N3__, N4__, N5__,    N6__, N7__, N8__, N9__, N0__],
            [COLN, SCLN, COMM, MINS, DOT_,    LEFT, DOWN, UP__, RGHT, ____],
            [SLSH, AT__, LBRC, YEN_, RBRC,    CIRC, BSLS, XXXX, XXXX, XXXX],
        ],
                    [____, ____, ____,    ____, ____, ____],
    ),
    // L2
    // ,----------------------------------.              ,----------------------------------.
    // | F1   | F2   | F3   | F4   | F5   |              | F6   | F7   | F8   | F9   | F10  |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // | F11  | F12  | F13  | F14  | F15  |              |      |      |      |      |      |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // | F16  | F17  | F18  | F19  | F20  |              |      |      |      |      |      |
    // `--------------------+------+------+------.,------+------+------+--------------------'
    //                      |      |      |      ||      |      |      |
    //                      `--------------------'`--------------------'
    layout(
        [
            [F1__, F2__, F3__, F4__, F5__,    F6__, F7__, F8__, F9__, F10_],
            [F11_, F12_, F13_, F14_, F15_,    XXXX, XXXX, XXXX, XXXX, ____],
            [F16_, F17_, F18_, F19_, F20_,    XXXX, XXXX, XXXX, XXXX, XXXX],
        ],
                    [____, ____, ____,    ____, ____, ____],
    ),
    // L3
    // ,----------------------------------.              ,----------------------------------.
    // | Esc  |      | End  |      |      |              |      |      | Tab  |      |      |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // | Home |      | Del  | PgDn |      |              | BS   |      |      |      |      |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // |      |      |      |      | PgUp |              |      |Enter |      |      |      |
    // `--------------------+------+------+------.,------+------+------+--------------------'
    //                      |      |      |      ||      |      |      |
    //                      `--------------------'`--------------------'
    layout(
        [
            [ESC_, XXXX, END_, XXXX, XXXX,    XXXX, XXXX, TAB_, XXXX, XXXX],
            [HOME, XXXX, DEL_, PGDN, XXXX,    BSPC, XXXX, XXXX, XXXX, ____],
            [XXXX, XXXX, XXXX, XXXX, PGUP,    XXXX, ENT_, XXXX, XXXX, XXXX],
        ],
                    [____, ____, ____,    ____, ____, ____],
    ),
    // L4
    // ,----------------------------------.              ,----------------------------------.
    // |      | Eisu | RST  |      |      |              |      |      |      |      |      |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // | Ctrl |Shift | Alt  | GUI  |      |              |      |      |      |      |      |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // |      |      |      |      |      |              |      |      |      |      |      |
    // `--------------------+------+------+------.,------+------+------+--------------------'
    //                      |      |      |      ||      |      |      |
    //                      `--------------------'`--------------------'
    layout(
        [
            [XXXX, EISU, RST_, XXXX, XXXX,    ____, ____, ____, ____, ____],
            [CTL_, SFT_, ALT_, GUI_, XXXX,    ____, ____, ____, ____, ____],
            [XXXX, XXXX, XXXX, XXXX, XXXX,    ____, ____, ____, ____, ____],
        ],
                    [____, ____, ____,    ____, ____, ____],
    ),
    // L5
    // ,----------------------------------.              ,----------------------------------.
    // |      |      |      |      |      |              |      |      | RST  | Kana |      |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // |      |      |      |      |      |              |      | GUI  | Alt  |Shift | Ctrl |
    // |------+------+------+------+------|              |------+------+------+------+------|
    // |      |      |      |      |      |              |      |      |      |      |      |
    // `--------------------+------+------+------.,------+------+------+--------------------'
    //                      |      |      |      ||      |      |      |
    //                      `--------------------'`--------------------'
    layout(
        [
            [____, ____, ____, ____, ____,    XXXX, XXXX, RST_, KANA, XXXX],
            [____, ____, ____, ____, ____,    XXXX, GUI_, ALT_, SFT_, CTL_],
            [____, ____, ____, ____, ____,    XXXX, XXXX, XXXX, XXXX, XXXX],
        ],
                    [____, ____, ____,    ____, ____, ____],
    ),
];
