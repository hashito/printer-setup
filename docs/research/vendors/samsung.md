# Samsung（サムスン電子。プリンタ事業は HP へ移管）

- 調査日: 2026-11-23
- 情報の断面: LibreNMS テストデータ（サンプルのファーム日付は 2010〜2017 年）、foomatic-db（2026-09-04 コミット）、IANA PEN
- 次回見直し目安: 2027-11-23（12か月。新機種が出ないため）

## 事業の断面

- HP によるプリンタ事業買収（2017 年とされる）は今回一次資料を確認しておらず [要再確認]。現行の「HP Laser」系の一部は旧 Samsung 系と言われるが未確認。

## PDL・Device ID（foomatic）[確認][2]

- `MFG:Samsung;CMD:SPL,PCL5E,PCL6,EXT,FWV,PIC;MDL:K2200 Series;`（SPL = Samsung Printer Language）
- `MFG:Samsung;CMD:SPLC,PCL5E,PCL6,POSTSCRIPT,PDF,TIFF,JPEG,FAX,FWV,PIC,EXT;MDL:CLX-4190 Series;CLS:PRINTER;MODE:FAX2,SCN,SPL7,R000203;`（独自キー `MODE:`）
- `MFG:Samsung;CMD:PCL5E,PCL6,POSTSCRIPT,PDF,FWV;MDL:C4820 Series;CLS:PRINTER;MODE:PCL;`

## SNMP [確認][1]

| 機種 | sysDescr | sysObjectID |
|---|---|---|
| CLX-3170 | `Samsung CLX-3170 Series;V1.00.01.64 Sep-27-2010;Engine 1.77.81;NIC V4.01.20(CLX-3170) 02-05-2010;S/N AAAAAAA000AAAA000` | （記録なし） |
| ML-2850 | `Samsung ML-2850 Series OS 1.01.15.47 02-10-2010;Engine 1.01.25;NIC V4.01.09(ML-285x)` | `1.3.6.1.4.1.236.11.5.1` |
| M4080FX | `Samsung M4080FX; V11.01.03.04_02-27-2017;Engine V1.00.06 01-19-2017_V1.00;NIC ;S/N `（空欄の項目あり） | `1.3.6.1.4.1.236.11.5.11.62.1` |

- hrDeviceDescr は `Samsung M408x Series` のように**シリーズ名**（M4080FX の場合）[確認][1]。
- PEN 236 = Samsung Electronics Co., LTD. [確認][3]

## 未確認

LPD キュー名、独自探索、mDNS、既定 community、Windows ドライバ（Samsung Universal Print Driver の配布元が HP に移った経緯と現状）。

## 出典

1. LibreNMS samsungprinter 定義・tests/snmpsim/samsungprinter_*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/samsungprinter.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
2. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
3. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
