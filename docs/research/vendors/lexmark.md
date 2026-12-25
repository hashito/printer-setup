# Lexmark（レックスマーク）

- 調査日: 2026-11-23
- 情報の断面: CUPS master（2026-11-23）、LibreNMS テストデータ、foomatic-db（2026-09-04 コミット）、旧 MarkNet のキュー名資料
- 次回見直し目安: 2027-05-23（6か月）

## SNMP

| 項目 | 値 | 根拠 |
|---|---|---|
| sysDescr | `Lexmark T640 version NS.NP.N219 kernel 2.6.6 All-N-1`（`<機種> version <FW> kernel <版> All-N-1`） | [確認][1] |
| sysObjectID | `1.3.6.1.4.1.641.1.71106749`、OEM 機では `1.3.6.1.4.1.641.2.<数値>` | [確認][1] |
| Device ID OID | `1.3.6.1.4.1.641.2.1.2.1.3.1` | [確認][2] |
| 製品名 OID | `1.3.6.1.4.1.641.2.1.2.1.2.1`（Dell OEM 版は `1.3.6.1.4.1.674.10898.100.2.1.2.1.2.1`） | [確認][2] |
| PEN | 641 = Lexmark International | [確認][3] |

同じ sysDescr 書式が Dell（`Dell B3460dn Laser Printer version NH5.CY.N543 kernel 3.0.0 All-N-1`）と Toshiba e-STUDIO305CS にも現れる＝Lexmark OEM [確認][1]。

## Device ID（foomatic）[確認][4]

`MFG:Lexmark;MDL:Lexmark CS310n;`、`MFG:Lexmark ;MDL:Lexmark MC2600 Series;`、`MFG:Lexmark International ;MDL:Lexmark CX860dtpe;`、`MFG: Lexmark International ;MDL: Lexmark E460dn` — MFG 値に末尾空白・先頭空白、`Lexmark` と `Lexmark International` の 2 系統。

## LPD（MarkNet、旧）[二次][5]

`printer` / `printer_cr`（パラレル 1）、`printer2` / `printer2_cr`（パラレル 2）、`printer9` / `printer9_cr`（シリアル）。Optra S 1855 は `PASS`。

## 未確認

現行機の探索、mDNS 実値、既定 community、Windows の Universal Print Driver の現行版。

## 公式情報源

- Lexmark サポート — https://support.lexmark.com/

## 出典

1. LibreNMS lexmarkprinter / dell-laser / toshiba-tec 定義・tests/snmpsim — https://github.com/librenms/librenms/tree/master/resources/definitions/os_detection , https://github.com/librenms/librenms/tree/master/tests/snmpsim
2. CUPS backend/snmp.c — https://github.com/OpenPrinting/cups/blob/master/backend/snmp.c
3. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
4. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
5. Brooks Internet Software, LPR Queue Names — https://www.brooksnet.com/lpd-queue-names-network-print-servers/
