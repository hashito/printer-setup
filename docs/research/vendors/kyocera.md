# Kyocera（京セラドキュメントソリューションズ、旧 京セラミタ）

- 調査日: 2026-11-23
- 情報の断面: LibreNMS テストデータ（2026-11-23 時点）、foomatic-db（2026-09-04 コミット）、IBM i 向け機種情報ページ（更新日不明）、Citrix Ready の KX DRIVER 情報、旧プリントサーバーマニュアル
- 次回見直し目安: 2027-05-23（6か月）

## 1. 世代と PDL

| 系統 | PDL | 根拠 |
|---|---|---|
| FS / ECOSYS / TASKalfa など | PCL5e/PCL6（カラーは PCL5c）、KPDL（PS 互換。KPDL3 = PS3、KPDL2 = PS2）、PRESCRIBE（京セラ独自のコマンド言語） | [二次][1] |
| 多くの機種 | 互換エミュレーション: Epson LQ-850、IBM Proprinter X24E、Diablo 630、ライン（テキスト）、KC-GL | [二次][1] |
| ホストベース | Copystar CS 180/220、FS-1016MFP、FS-1040、TASKalfa 180/220 など | [二次][1] |
| ブランド | Kyocera、Kyocera Mita、Copystar（米国）、TA Triumph-Adler（OEM。KX DRIVER を提供） | [二次][1][4] |

PRESCRIBE は京セラの登録商標 [二次][5]。

## 2. SNMP

| 項目 | 値の例 | 根拠 |
|---|---|---|
| sysDescr | `KYOCERA Document Solutions Printing System`（**機種名を含まない**） | [確認][2] |
| sysObjectID | `1.3.6.1.4.1.1347.41` | [確認][2] |
| PEN | 1347 = KYOCERA Corporation | [確認][3] |
| hrDeviceDescr / Device ID OID | 未確認（LibreNMS サンプルに無し） | — |
| 既定 community | 未確認 | — |

- LibreNMS は sysDescr が `KYOCERA` で始まるかで判定 [確認][2]。
- 機種名は sysDescr から取れないので hrDeviceDescr、Printer MIB の prtGeneralPrinterName、または IPP/mDNS から取る必要がある（hrDeviceDescr の実値は未確認）。
- LibreNMS には JetDirect 形式の sysDescr で sysObjectID が 1347.41 のサンプルもある（理由未確認）[2]。

## 3. 1284 Device ID（foomatic の例）[確認][6]

- `MFG:Kyocera;MDL:FS-1020D;`（CMD なし）
- `MFG:Kyocera Mita;Model:Kyocera Mita FS-1900;COMMAND SET: POSTSCRIPT,PJL,PCL`（`Model` の大小混在、`COMMAND SET:` 後の空白、末尾セミコロンなし）

## 4. LPD

- 旧プリントサーバーでは論理プリンタ `lp1`〜`lp8` [二次][7]。
- OpenVMS 利用者が FS-1020DN でキュー名 `LPR1` を使った報告（2004）[二次][8]。
- 現行内蔵 NIC の既定キュー名は未確認。

## 5. 独自探索・mDNS

- 独自探索プロトコルは未確認。mDNS の `ty` 等の実値も未確認。

## 6. Windows ドライバ事情

- KX DRIVER for Universal Printing: 1 本でほぼ全機種の MFP・プリンタに対応（版 5.3 の記述）[二次][4]。
- Kyocera classic universal driver（PCL5 / PCL6 / KPDL、ドライバ名例 `Kyocera classic universaldriver PCL6`）[二次][9]。

## 7. 公式情報源

- 京セラドキュメントソリューションズ ダウンロード — https://www.kyoceradocumentsolutions.co.jp/support/
- PRESCRIBE Technical Reference — https://downloads.kyoceradocumentsolutions.com.au/Documentation/PrescribeTech_KD_EN.pdf

## 出典

1. IBM Support, Information on Printers: Kyocera / Kyocera Mita / Copystar — https://www.ibm.com/support/pages/information-printers-kyocera-document-solutions-kyocera-mita-and-copystar
2. LibreNMS kyocera 定義・tests/snmpsim/kyocera.snmprec・jetdirect_1.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/kyocera.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
3. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
4. Citrix Ready, KX DRIVER for Universal Printing — https://citrixready.citrix.com/kyocera-document-solutions-inc/kx-driver-for-universal-printing.html , https://citrixready.citrix.com/ta-triumph-adler-gmbh/kx-driver-7-0-for-universal-printing.html
5. Kyocera PRESCRIBE Technical Reference — https://downloads.kyoceradocumentsolutions.com.au/Documentation/PrescribeTech_KD_EN.pdf
6. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
7. Kyocera Printserver Installation Manual p.179（manualshive 掲載）— https://manualshive.com/en/manual/kyocera/printserver/2016719?page=179
8. HPE Community「Printing on Kyocera FS1020 DN」— https://community.hpe.com/t5/operating-system-openvms/printing-on-kyocera-fs1020-dn/m-p/3193738/highlight/true
9. Tungsten Printix, Kyocera classic universal print driver — https://docshield.tungstenautomation.com/Printix/en_US/help/admin/Printix_admin/t_print_driver_kyocera.html
