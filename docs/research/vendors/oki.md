# OKI（沖電気工業、旧 沖データ）

- 調査日: 2026-11-23
- 情報の断面: LibreNMS テストデータ（2026-11-23 時点、サンプルの著作権表記は 2011・2015 年）、foomatic-db（2026-09-04 コミット）、IANA PEN
- 次回見直し目安: 2027-05-23（6か月）

## PDL・Device ID

- 例（foomatic）[確認][2]:
  - `MANUFACTURER:OKI DATA CORP;COMMAND SET:PJL,PCL,IBMPPR,EPSONFX,PCLXL;MODEL:B410;CLASS:PRINTER;DESCRIPTION:OKI B410;`（**長形式キー**）
  - `MFG:OKI DATA CORP;CMD:GDI;MDL:C110;CLS:PRINTER;DES:OKI C110;`（ホストベース）
  - `MFG:Oki;MDL:C5700;`（PPD 由来の簡略値）
- PCL、IBM Proprinter・Epson FX エミュレーション、GDI 機がある [2]。国内向けドット機の PDL は未確認。

## SNMP

| 項目 | 値 | 根拠 |
|---|---|---|
| sysDescr | `OKI OkiLAN 8500e Rev.01.23 10/100BASE Ethernet PrintServer: Attached to MC342 Rev.02.70 : Copyright (c)2011 Oki Data Corporation. All rights reserved.`（内蔵 NIC 名 + `Attached to <機種>`） | [確認][1] |
| 同 | `OKI OkiLAN 9450g Rev.00.69 10/100/1000BASE Ethernet PrintServer: Attached to MC873 Rev.07.87 : ...` | [確認][1] |
| sysObjectID | `1.3.6.1.4.1.2001.1.1.1.1` | [確認][1] |
| PEN | 2001 = Oki Data Corporation（登録名は旧社名のまま） | [確認][3] |

機種名は sysDescr の `Attached to ` と ` Rev.` の間から取れる [1]。

## 未確認

LPD キュー名、独自探索、mDNS 実値、既定 community、Windows の汎用ドライバ、沖データと沖電気の統合時期。

## 公式情報源

- OKI プリンター サポート — https://www.oki.com/jp/printing/support/

## 出典

1. LibreNMS okilan 定義・tests/snmpsim/okilan*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/okilan.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
2. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
3. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
