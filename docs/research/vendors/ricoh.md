# Ricoh（リコー）

- 調査日: 2026-11-23
- 情報の断面: CUPS master（2026-11-23）、LibreNMS テストデータ（2026-11-23 時点）、foomatic-db（2026-09-04 コミット）、IBM i 向け機種情報ページ（更新日不明）、Printix のドライバ資料（2026-11-23 取得）
- 次回見直し目安: 2027-05-23（6か月）

## 1. 世代と PDL

| 系統 | PDL | 根拠 |
|---|---|---|
| Aficio（2000 年代〜）、MP、IM（現行） | PCL5e/PCL6、PostScript 3（多くはオプション）、RPCS（リコー独自ラスタ） | [二次][1] |
| カラー機の一部 | IPDL-C | [二次][1] |
| 廉価機（SP 100 系、AP204/206 など） | DDST（ホストベース） | [二次][1] |
| 一部 | PDF、XPS、AFP/IPDS（オプション） | [二次][1] |
| OEM ブランド | NRG、LANIER、SAVIN、GESTETNER、infotec（foomatic の MFG 値として多数存在） | [確認][2] |

foomatic の Device ID 例: `MFG:RICOH;MDL:IM C8000;CMD:POSTSCRIPT,PDF;`、`MFG:RICOH;MDL:Aficio AP2600N;CMD:POSTSCRIPT;` [確認][2]（PS PPD 由来の値で、実機の完全な ID ではない可能性がある）。

## 2. SNMP

| 項目 | 値の例 | 根拠 |
|---|---|---|
| sysDescr | `RICOH MP C2503 1.35 / RICOH Network Printer C model / RICOH Network Scanner C model / RICOH Network Facsimile C model`（`機種名 版 / ...` の 4 区切り） | [確認][3] |
| 同 Aficio | `RICOH Aficio MP C3002 2.20 / RICOH Network Printer C model / ...` | [確認][3] |
| sysObjectID | `1.3.6.1.4.1.367.1.1`（機種を問わず同じ） | [確認][3] |
| hrDeviceDescr.1 | `RICOH Aficio MP C3002` | [確認][3] |
| Device ID OID | `1.3.6.1.4.1.367.3.2.1.1.1.11.0` | [確認][4] |
| PEN | 367 = RICOH Co. Ltd. | [確認][5] |
| 既定 community | 未確認 | — |

- sysObjectID で機種が判別できないので、sysDescr の先頭（`/` まで）か hrDeviceDescr を使う。
- LibreNMS の判定は sysDescr `RICOH Aficio` / `RICOH Network Printer` [確認][3]。

## 3. 独自探索

- Ricoh 独自の探索プロトコルは今回見つからず未確認。SNMP と mDNS/WSD が中心と思われるが根拠なし。

## 4. ポート・LPD

- 双方向 PJL を使う場合、NIC の Base Port Number を 9099 に変えると 9100 で PJL 双方向が使える（IBM i の手順）[二次][1]。
- 9100 以外（10000/10001）で RAW を受ける機体があるという利用者報告 [二次][6]。
- LPD キュー名の既定値は未確認。

## 5. mDNS

- `ty` / `product` の実機値は未確認。

## 6. Windows ドライバ事情

- 汎用ドライバ「PCL6 Driver for Universal Print」（ドライバ名 `RICOH PCL6 UniversalDriver` または版番号付きの名前）。版番号付きの名前なら複数版が共存できる [二次][7]。PS 版（PS Driver for Universal Print）もある [二次][8]。
- RPCS ドライバ・DDST 機のサポート状況は未確認。

## 7. 公式情報源

- リコー ドライバ・ユーティリティ — https://support.ricoh.com/
- Ricoh Universal Print Driver 情報 — https://support.ricoh.com/html_gen/util/PDP/PDP.html

## 出典

1. IBM Support, Information on Printers: Ricoh — https://www.ibm.com/support/pages/information-printers-ricoh
2. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
3. LibreNMS ricoh 定義・tests/snmpsim/ricoh*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/ricoh.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
4. CUPS backend/snmp.c（RicohDeviceIdOID）— https://github.com/OpenPrinting/cups/blob/master/backend/snmp.c
5. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
6. HPE Community「Ricoh printers」— https://community.hpe.com/t5/operating-system-openvms/ricoh-printers/m-p/3532528
7. Tungsten Printix, Ricoh universal print driver — https://docshield.tungstenautomation.com/Printix/en_US/help/admin/Printix_admin/t_print_driver_ricoh.html
8. Citrix Ready, Ricoh PS Driver for Universal Print — https://citrixready.citrix.com/ricoh/ps-driver-for-universal-print.html
