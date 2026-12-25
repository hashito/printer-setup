# Xerox（ゼロックス。日本の旧 富士ゼロックスは fujifilm.md）

- 調査日: 2026-11-23
- 情報の断面: CUPS master（2026-11-23）、LibreNMS テストデータ、foomatic-db（2026-09-04 コミット）、ipp-usb quirks
- 次回見直し目安: 2027-05-23（6か月）

## SNMP

| 機種 | sysDescr | sysObjectID | 根拠 |
|---|---|---|---|
| AltaLink C8045 | `Xerox AltaLink C8045; SS 100.002.057.09608, NC 100.002.09608, UI ..., ME ..., CC ..., DF ..., FI ------, FA ..., ...` | `1.3.6.1.4.1.253.8.62.1.35.2.3.1.1` | [確認][1] |
| Color 570 | `Xerox Color 570;System 55.40.61,ESS1.208.6,IOT 64.24.0,...`（富士ゼロックス製造機と同書式） | `1.3.6.1.4.1.253.8.62.1.20.7.1.1.1` | [確認][1] |
| Phaser 4600 | `Xerox Phaser 4600; System 35.004.32.000, MCB 2.50.04.32, Network 4.02.02.08, IOT 0.03.48, IP Core 6.6.3.P` | `…253.8.62.1.19.1.24.2.1` | [確認][1] |
| WorkCentre 6605DN | `Xerox WorkCentre 6605DN; Network 90.66, Controller 201305012030, Engine 02.00.01, Boot ..., PCL5 ..., PCL6 ..., PostScript ..., PDF ...` | `…253.8.62.1.20.6.34.2.1` | [確認][1] |

- Device ID OID: `1.3.6.1.4.1.253.8.51.1.2.1.20.1`。値 `MFG:Xerox; CMD:PCL, PJL, PostScript, XPS; MDL:AltaLink C8045; CLS:Printer; DES:Xerox AltaLink C8045; CID:XR_PS_Office_Color`（**`; ` と `, ` で空白入り、CLS が `Printer`**）[確認][1]
- 製品名 OID（CUPS が問い合わせ）: `1.3.6.1.4.1.128.2.1.3.1.2.0`（128 は Tektronix の PEN。Phaser の旧 Tektronix 系）[確認][2][3]
- PEN 253 = Xerox [確認][3]
- foomatic の例: `MFG:Xerox;CMD:Adobe PostScript 3, PCL, PJL;MDL:Phaser 6200N;CLS:Printer;DES:Tektronix Phaser 6200 by Xerox, ...`（CMD に人間向けの名前）[確認][4]

## LPD（旧機種）[二次][5]

DocuPrint N17/N24/N32 は `RAW`、4900/4915/4925/C55 は `PS`、4505〜4520 は `PASSTHRU`、Tektronix Phaser 560 は `PS` `AUTO` `HPGL` `PCL`。

## IPP-USB の癖

Xerox B205 / B210 / B215（USB ID 0924:42e8 / 42ea / 42e9）は初期化時にハードリセットが必要 [確認][6]。

## 未確認

現行機の mDNS 実値、既定 community、Global Print Driver の現行版。

## 公式情報源

- Xerox Support — https://www.support.xerox.com/

## 出典

1. LibreNMS xerox 定義・tests/snmpsim/xerox*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/xerox.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
2. CUPS backend/snmp.c — https://github.com/OpenPrinting/cups/blob/master/backend/snmp.c
3. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
4. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
5. Brooks Internet Software, LPR Queue Names — https://www.brooksnet.com/lpd-queue-names-network-print-servers/
6. OpenPrinting ipp-usb quirks Xerox.conf — https://github.com/OpenPrinting/ipp-usb/blob/master/ipp-usb-quirks/Xerox.conf
