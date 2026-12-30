#!/bin/bash
# cargo run の runner。ELF を Intel HEX に変換し、Caterina ブートローダーへ書き込む。
set -euo pipefail

elf="$1"
hex="${elf%.elf}.hex"
port="${KBDFW_PORT:-/dev/ttyACM0}"

avr-objcopy -O ihex -R .eeprom "$elf" "$hex"
echo "リセットスイッチを押してブートローダーに入れてください ($port を待っています)"
while [ ! -e "$port" ]; do
  sleep 0.2
done
sleep 0.5
avrdude -p atmega32u4 -c avr109 -P "$port" -U flash:w:"$hex":i
