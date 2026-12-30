//! ATmega32U4 の USB コントローラーで、ブートキーボード 1 つだけの HID デバイスになる。
//!
//! 割り込みは使わず、メインループから `poll` を呼んで処理する。
//! PJRC の usb_keyboard.c <https://www.pjrc.com/teensy/usb_keyboard.html> と同じ手順を
//! もとにしている。

// usb_keyboard.c の著作権表示と許諾文:
//
// Copyright (c) 2009 PJRC.COM, LLC
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

use avr_device::atmega32u4::PLL;
use avr_device::atmega32u4::USB_DEVICE;

// UHWCON: USB のハードウェア設定
/// 信号線用の 3.3 V を作るレギュレーターを動かす。
const UVREGE: u8 = 1 << 0;

// USBCON: USB コントローラー全体の設定
/// USB コントローラーを有効にする。
const USBE: u8 = 1 << 7;
/// クロックを止める。
const FRZCLK: u8 = 1 << 5;
/// VBUS を検出する端子を有効にする。
const OTGPADE: u8 = 1 << 4;

// USBSTA: USB コントローラーの状態
/// USB ケーブルからの給電がある。
const VBUS: u8 = 1 << 0;

// UDCON: デバイスとしての設定
/// ホストから切り離す。
const DETACH: u8 = 1 << 0;

// UDINT: デバイスとしての通知
/// バスリセットが終わった。
const EORSTI: u8 = 1 << 3;
/// SOF (ホストが動いている間 1 ms ごとに送る合図) を受信した。
const SOFI: u8 = 1 << 2;
/// ホストからの信号が 3 ms 途絶えた (サスペンド)。
const SUSPI: u8 = 1 << 0;

// UDADDR: デバイスのアドレス
/// 設定したアドレスを有効にする。
const ADDEN: u8 = 1 << 7;

// PLLCSR: PLL (USB 用の 48 MHz を作る回路) の設定と状態
/// 入力の 16 MHz を 8 MHz に分周する。
const PINDIV: u8 = 1 << 4;
/// PLL を動かす。
const PLLE: u8 = 1 << 1;
/// PLL の出力が安定した。
const PLOCK: u8 = 1 << 0;

// UEINTX: 選択中のエンドポイントの通知
/// バンクを読み書きできる。
const RWAL: u8 = 1 << 5;
/// SETUP パケットを受信した。
const RXSTPI: u8 = 1 << 3;
/// OUT パケットを受信した。
const RXOUTI: u8 = 1 << 2;
/// IN バンクが空いた。
const TXINI: u8 = 1 << 0;
/// FIFOCON, NAKINI, TXINI を 0 にして IN バンクを送る。
const UEINTX_SEND_IN: u8 = 0b0011_1010;

// UECONX: 選択中のエンドポイントの制御
/// エンドポイントを有効にする。
const EPEN: u8 = 1 << 0;
/// データトグルを初期化する。
const RSTDT: u8 = 1 << 3;
/// STALL の応答をやめる。
const STALLRQC: u8 = 1 << 4;
/// STALL (対応していない、または停止中) を応答する。
const STALLRQ: u8 = 1 << 5;

const EP0_SIZE: usize = 32;
/// コントロール、32 バイト、シングルバンク
const EP0_CFG0: u8 = 0x00;
const EP0_CFG1: u8 = 0b0010_0010;
const KEYBOARD_EP: u8 = 1;
/// インタラプト IN、8 バイト、ダブルバンク
const KEYBOARD_EP_CFG0: u8 = 0b1100_0001;
const KEYBOARD_EP_CFG1: u8 = 0b0000_0110;

const VENDOR_ID: u16 = 0xFEED;
const PRODUCT_ID: u16 = 0x3060;

static DEVICE_DESCRIPTOR: [u8; 18] = [
    18,   // bLength
    0x01, // bDescriptorType: DEVICE
    0x00,
    0x02, // bcdUSB: 2.00
    0x00, // bDeviceClass
    0x00, // bDeviceSubClass
    0x00, // bDeviceProtocol
    EP0_SIZE as u8,
    VENDOR_ID as u8,
    (VENDOR_ID >> 8) as u8,
    PRODUCT_ID as u8,
    (PRODUCT_ID >> 8) as u8,
    0x00,
    0x01, // bcdDevice: 1.00
    0,    // iManufacturer
    0,    // iProduct
    0,    // iSerialNumber
    1,    // bNumConfigurations
];

static REPORT_DESCRIPTOR: [u8; 65] = [
    0x05, 0x01, // Usage Page (Generic Desktop)
    0x09, 0x06, // Usage (Keyboard)
    0xA1, 0x01, // Collection (Application)
    0x05, 0x07, //   Usage Page (Keyboard/Keypad)
    0x19, 0xE0, //   Usage Minimum (Left Control)
    0x29, 0xE7, //   Usage Maximum (Right GUI)
    0x15, 0x00, //   Logical Minimum (0)
    0x25, 0x01, //   Logical Maximum (1)
    0x75, 0x01, //   Report Size (1)
    0x95, 0x08, //   Report Count (8)
    0x81, 0x02, //   Input (Data, Variable, Absolute): modifiers
    0x95, 0x01, //   Report Count (1)
    0x75, 0x08, //   Report Size (8)
    0x81, 0x01, //   Input (Constant): reserved
    0x95, 0x05, //   Report Count (5)
    0x75, 0x01, //   Report Size (1)
    0x05, 0x08, //   Usage Page (LEDs)
    0x19, 0x01, //   Usage Minimum (Num Lock)
    0x29, 0x05, //   Usage Maximum (Kana)
    0x91, 0x02, //   Output (Data, Variable, Absolute): LEDs
    0x95, 0x01, //   Report Count (1)
    0x75, 0x03, //   Report Size (3)
    0x91, 0x01, //   Output (Constant): padding
    0x95, 0x06, //   Report Count (6)
    0x75, 0x08, //   Report Size (8)
    0x15, 0x00, //   Logical Minimum (0)
    0x26, 0xFF, 0x00, // Logical Maximum (255)
    0x05, 0x07, //   Usage Page (Keyboard/Keypad)
    0x19, 0x00, //   Usage Minimum (0)
    0x2A, 0xFF, 0x00, // Usage Maximum (255)
    0x81, 0x00, //   Input (Data, Array): keys
    0xC0, // End Collection
];

const CONFIG_DESCRIPTOR_LEN: usize = 9 + 9 + 9 + 7;
/// 構成ディスクリプタ内での HID ディスクリプタの位置。
const HID_DESCRIPTOR_OFFSET: usize = 9 + 9;

static CONFIG_DESCRIPTOR: [u8; CONFIG_DESCRIPTOR_LEN] = [
    // Configuration
    9,    // bLength
    0x02, // bDescriptorType: CONFIGURATION
    CONFIG_DESCRIPTOR_LEN as u8,
    0,
    1,    // bNumInterfaces
    1,    // bConfigurationValue
    0,    // iConfiguration
    0x80, // bmAttributes: bus powered
    50,   // bMaxPower: 100 mA
    // Interface
    9,    // bLength
    0x04, // bDescriptorType: INTERFACE
    0,    // bInterfaceNumber
    0,    // bAlternateSetting
    1,    // bNumEndpoints
    0x03, // bInterfaceClass: HID
    0x01, // bInterfaceSubClass: Boot
    0x01, // bInterfaceProtocol: Keyboard
    0,    // iInterface
    // HID
    9,    // bLength
    0x21, // bDescriptorType: HID
    0x11,
    0x01, // bcdHID: 1.11
    0,    // bCountryCode
    1,    // bNumDescriptors
    0x22, // bDescriptorType: REPORT
    REPORT_DESCRIPTOR.len() as u8,
    0,
    // Endpoint
    7,                  // bLength
    0x05,               // bDescriptorType: ENDPOINT
    0x80 | KEYBOARD_EP, // bEndpointAddress: IN
    0x03,               // bmAttributes: Interrupt
    8,
    0, // wMaxPacketSize
    1, // bInterval: 1 ms
];

pub struct Usb<'a> {
    dev: &'a USB_DEVICE,
    configuration: u8,
    /// ホストがスリープしているか。
    suspended: bool,
    idle: u8,
    protocol: u8,
    /// 最後に送ったレポート。GET_REPORT に返す。
    report: [u8; 8],
}

impl<'a> Usb<'a> {
    /// USB コントローラーを有効にする。ホストへの接続 (`attach`) はまだしない。
    pub fn new(dev: &'a USB_DEVICE, pll: &PLL) -> Self {
        // ブートローダーが使った状態を初期化する
        write_reg!(dev.usbcon(), 0);
        write_reg!(dev.uhwcon(), UVREGE);
        write_reg!(dev.usbcon(), USBE | FRZCLK);
        // 16 MHz の水晶から 48 MHz を作る
        write_reg!(pll.pllfrq(), 0b0000_0100);
        write_reg!(pll.pllcsr(), PINDIV | PLLE);
        while read_reg!(pll.pllcsr()) & PLOCK == 0 {}
        write_reg!(dev.usbcon(), USBE | OTGPADE);
        write_reg!(dev.udcon(), DETACH);
        Self {
            dev,
            configuration: 0,
            suspended: false,
            idle: 0,
            protocol: 1,
            report: [0; 8],
        }
    }

    /// USB ケーブルからの給電があるか。
    pub fn has_vbus(&self) -> bool {
        read_reg!(self.dev.usbsta()) & VBUS != 0
    }

    /// ホストに接続する。ホストはここで初めてデバイスに気づく。
    pub fn attach(&mut self) {
        clear_bits!(self.dev.udcon(), DETACH);
    }

    /// USB を使わない側 (スレーブ) で USB コントローラーを止める。
    pub fn disable(self, pll: &PLL) {
        write_reg!(self.dev.usbcon(), 0);
        write_reg!(pll.pllcsr(), 0);
        write_reg!(self.dev.uhwcon(), 0);
    }

    fn is_reset(&self) -> bool {
        read_reg!(self.dev.udint()) & EORSTI != 0
    }

    fn select_endpoint(&self, ep: u8) {
        write_reg!(self.dev.uenum(), ep);
    }

    /// レポートを送れる状態か。ホストに認識される前とスリープ中は `false`。
    pub fn is_ready(&self) -> bool {
        self.configuration != 0 && !self.suspended
    }

    fn update_suspended(&mut self) {
        let events = read_reg!(self.dev.udint());
        if events & SUSPI != 0 {
            // SOFI も消しておき、次に SOFI が立ったら復帰したとみなす
            write_reg!(self.dev.udint(), !(SUSPI | SOFI));
            self.suspended = true;
        } else if events & SOFI != 0 {
            self.suspended = false;
        }
    }

    /// サスペンド、バスリセット、コントロール転送を処理する。メインループから繰り返し呼ぶ。
    pub fn poll(&mut self) {
        self.update_suspended();
        if self.is_reset() {
            write_reg!(self.dev.udint(), !EORSTI);
            self.select_endpoint(0);
            write_reg!(self.dev.ueconx(), EPEN);
            write_reg!(self.dev.uecfg0x(), EP0_CFG0);
            write_reg!(self.dev.uecfg1x(), EP0_CFG1);
            self.configuration = 0;
        }
        self.select_endpoint(0);
        if read_reg!(self.dev.ueintx()) & RXSTPI != 0 {
            self.handle_setup();
        }
    }

    /// キーボードのレポートを送る。送れなかった (エンドポイントが空いていない) ときは `false`。
    pub fn send(&mut self, report: [u8; 8]) -> bool {
        if !self.is_ready() {
            return false;
        }
        self.select_endpoint(KEYBOARD_EP);
        if read_reg!(self.dev.ueintx()) & RWAL == 0 {
            return false;
        }
        for b in report {
            write_reg!(self.dev.uedatx(), b);
        }
        write_reg!(self.dev.ueintx(), UEINTX_SEND_IN);
        self.report = report;
        true
    }

    /// IN バンクが空くまで待つ。バスリセットされたら `false`。
    fn wait_in_ready(&self) -> bool {
        loop {
            if read_reg!(self.dev.ueintx()) & TXINI != 0 {
                return true;
            }
            if self.is_reset() {
                return false;
            }
        }
    }

    fn send_in(&self) {
        write_reg!(self.dev.ueintx(), !TXINI);
    }

    fn stall(&self) {
        write_reg!(self.dev.ueconx(), STALLRQ | EPEN);
    }

    fn send_data(&self, data: &[u8]) {
        if self.wait_in_ready() {
            for &b in data {
                write_reg!(self.dev.uedatx(), b);
            }
            self.send_in();
        }
    }

    fn handle_setup(&mut self) {
        let mut setup = [0u8; 8];
        for b in setup.iter_mut() {
            *b = read_reg!(self.dev.uedatx());
        }
        write_reg!(self.dev.ueintx(), !(RXSTPI | RXOUTI | TXINI));
        let request_type = setup[0];
        let request = setup[1];
        let value = u16::from_le_bytes([setup[2], setup[3]]);
        let index = u16::from_le_bytes([setup[4], setup[5]]);
        let length = u16::from_le_bytes([setup[6], setup[7]]);

        match (request_type, request) {
            // GET_STATUS
            (0x80..=0x82, 0x00) => self.send_data(&[0, 0]),
            // CLEAR_FEATURE (ENDPOINT_HALT)
            (0x02, 0x01) if value == 0 && index & 0x7F == u16::from(KEYBOARD_EP) => {
                self.send_in();
                self.select_endpoint(KEYBOARD_EP);
                write_reg!(self.dev.ueconx(), STALLRQC | RSTDT | EPEN);
                write_reg!(self.dev.uerst(), 1 << KEYBOARD_EP);
                write_reg!(self.dev.uerst(), 0);
            }
            // SET_FEATURE (ENDPOINT_HALT)
            (0x02, 0x03) if value == 0 && index & 0x7F == u16::from(KEYBOARD_EP) => {
                self.send_in();
                self.select_endpoint(KEYBOARD_EP);
                write_reg!(self.dev.ueconx(), STALLRQ | EPEN);
            }
            // SET_ADDRESS
            (0x00, 0x05) => {
                write_reg!(self.dev.udaddr(), (value as u8) & 0x7F);
                self.send_in();
                if self.wait_in_ready() {
                    set_bits!(self.dev.udaddr(), ADDEN);
                }
            }
            // GET_DESCRIPTOR
            (0x80 | 0x81, 0x06) => {
                let descriptor: &[u8] = match (value, index) {
                    (0x0100, 0) => &DEVICE_DESCRIPTOR,
                    (0x0200, 0) => &CONFIG_DESCRIPTOR,
                    (0x2100, 0) => {
                        &CONFIG_DESCRIPTOR[HID_DESCRIPTOR_OFFSET..HID_DESCRIPTOR_OFFSET + 9]
                    }
                    (0x2200, 0) => &REPORT_DESCRIPTOR,
                    _ => return self.stall(),
                };
                self.send_descriptor(descriptor, usize::from(length));
            }
            // GET_CONFIGURATION
            (0x80, 0x08) => self.send_data(&[self.configuration]),
            // SET_CONFIGURATION
            (0x00, 0x09) => {
                self.configuration = value as u8;
                self.send_in();
                self.select_endpoint(KEYBOARD_EP);
                write_reg!(self.dev.ueconx(), EPEN);
                write_reg!(self.dev.uecfg0x(), KEYBOARD_EP_CFG0);
                write_reg!(self.dev.uecfg1x(), KEYBOARD_EP_CFG1);
                write_reg!(self.dev.uerst(), 0b0001_1110);
                write_reg!(self.dev.uerst(), 0);
            }
            // HID GET_REPORT
            (0xA1, 0x01) => self.send_data(&self.report),
            // HID GET_IDLE
            (0xA1, 0x02) => self.send_data(&[self.idle]),
            // HID GET_PROTOCOL
            (0xA1, 0x03) => self.send_data(&[self.protocol]),
            // HID SET_REPORT (LED の状態。使わないので読み捨てる)
            (0x21, 0x09) => {
                loop {
                    if read_reg!(self.dev.ueintx()) & RXOUTI != 0 {
                        break;
                    }
                    if self.is_reset() {
                        return;
                    }
                }
                write_reg!(self.dev.ueintx(), !RXOUTI);
                self.send_in();
            }
            // HID SET_IDLE
            (0x21, 0x0A) => {
                self.idle = (value >> 8) as u8;
                self.send_in();
            }
            // HID SET_PROTOCOL
            (0x21, 0x0B) => {
                self.protocol = value as u8;
                self.send_in();
            }
            _ => self.stall(),
        }
    }

    fn send_descriptor(&self, descriptor: &[u8], length: usize) {
        let mut rest = &descriptor[..descriptor.len().min(length)];
        loop {
            // ホストが IN を待つか、OUT (ステータスステージ) で打ち切るまで待つ
            let flags = loop {
                let flags = read_reg!(self.dev.ueintx());
                if flags & (TXINI | RXOUTI) != 0 {
                    break flags;
                }
                if self.is_reset() {
                    return;
                }
            };
            if flags & RXOUTI != 0 {
                return;
            }
            let n = rest.len().min(EP0_SIZE);
            for &b in &rest[..n] {
                write_reg!(self.dev.uedatx(), b);
            }
            rest = &rest[n..];
            self.send_in();
            // 最後のパケットがちょうど EP0_SIZE なら、続けて長さ 0 のパケットを送る
            if rest.is_empty() && n < EP0_SIZE {
                return;
            }
        }
    }
}
