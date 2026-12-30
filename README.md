# kbdfw

Corne Chocolate rev 2.1 (Pro Micro / ATmega32U4) 用の Rust 製キーボードファームウェア。

[bouzuya/qmk_firmware の bouzuya-crkbd ブランチ](https://github.com/bouzuya/qmk_firmware/tree/bouzuya-crkbd) の `keyboards/crkbd/keymaps/bouzuya` を、必要な機能だけに絞って移植したもの。

## 構成

- `core/`: キーボードの定義 (36 キーのレイアウト、キーマップ、ワンショットレイヤー・ワンショットモディファイアの処理)。ハードウェアに依存しないため、ホスト上でテストできる。
- `firmware/`: ATmega32U4 用のファームウェア本体 (マトリクスの読み取りとキーの位置への対応付け、左右間の通信、USB HID)。

ハードウェアの構成 (ピン配置や改造内容) は [HARDWARE.md](HARDWARE.md) にまとめている。

## QMK 版との違い

- OLED 表示、RGB LED、マウスキーはない。
- L2 の RESET (ブートローダーへ入るキー) と Mute / VolDn / VolUp はない (QMK 版でも `EXTRAKEY_ENABLE = no` のため、Mute などは効いていなかった)。
- 複数のレイヤーが有効なときは、後に押したものを優先する (QMK 版では番号の大きいものが優先されていた)。
- 左右間の通信は QMK の soft serial と互換性がない。左右とも、このファームウェアを書き込む。

## テスト

```sh
cd core
cargo test
```

## ビルドと書き込み

`gcc-avr`, `avr-libc`, `avrdude` が必要 (devcontainer では `post-create.sh` で入る)。

```sh
cd firmware
cargo build --release
# ブートローダーに入れて書き込む。左右それぞれに同じものを書き込む
cargo run --release
```

ポートは環境変数 `KBDFW_PORT` で変えられる (既定値は `/dev/ttyACM0`)。
USB を接続した側がマスター (左手) として動くため、USB ケーブルは左手側に接続する。

## ライセンス

[MIT License](LICENSE)

- 移植元のキーマップ (`keymaps/bouzuya`) は自作のもの。QMK 本体のコードは含まない。
- `firmware/src/usb.rs` は PJRC の `usb_keyboard.c` をもとにしている。その著作権表示と許諾文は、同ファイルの冒頭に記載している。
