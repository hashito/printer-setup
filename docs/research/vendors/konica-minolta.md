# Konica Minolta（コニカミノルタ）

- 調査日: 2026-11-23
- 情報の断面: LibreNMS テストデータ（2026-11-23 時点）、foomatic-db（2026-09-04 コミット）、IANA PEN
- 次回見直し目安: 2027-05-23（6か月）

## PDL・Device ID

- magicolor / mc 系（旧 Minolta-QMS 系の廉価機）: ZjStream（`ZJS`）、`LAVAFLOW` [確認][2]
  - `MFG:KONICA MINOLTA;CMD:ZJS,PJL,LAVAFLOW;MDL:mc5440DL;CLS:PRINTER;DES:KONICA MINOLTA mc5440DL;`
  - `CLASS:PRINTER;MODEL:magicolor 2480 MF;MANUFACTURER:KONICA MINOLTA;COMMAND SET:ZJS,PJL;`（**長形式キー・順序が CLASS から**）
- bizhub（複合機）: PCL・PS・XPS が一般的とされるが Device ID の実値は未確認。
- 旧ブランド MFG 値: `MINOLTA-QMS` [確認][2]。OEM: Develop（ineo）[確認][1]。

## SNMP

| 項目 | 値 | 根拠 |
|---|---|---|
| sysDescr | `KONICA MINOLTA bizhub C3110`、`KONICA MINOLTA bizhub C250i`、`Konica Minolta bizhub 25e`（大文字小文字が機種で違う） | [確認][1] |
| sysObjectID | `1.3.6.1.4.1.18334.1.1.1.2.1.<機種>…`（例 `.117.2.2`、`.181.2.4`、`.10008.1.1`） | [確認][1] |
| hrDeviceDescr.1 | `KONICA MINOLTA bizhub C250i`、**`Generic 28C-1`**（bizhub C3110。機種名でない汎用名が入る） | [確認][1] |
| Develop | sysDescr `Develop ineo  280`（空白 2 つ）、sysObjectID `1.3.6.1.4.1.18334.1.2.1.2.1.50.2.2` | [確認][1] |
| PEN | 18334 = KONICA MINOLTA HOLDINGS, INC.（旧 Minolta 2590、Konica 2364、Konica Business Technologies 9514） | [確認][3] |

hrDeviceDescr を機種名として信用しないケースの好例。

## 未確認

LPD キュー名（Minolta QMS magicolor 330 は「IP アドレスと同じ」または `raw` との古い記述あり [二次][4]）、独自探索、mDNS 実値、既定 community、Windows 汎用ドライバ（Universal Printer Driver の名称・範囲）。

## 公式情報源

- コニカミノルタ ドライバダウンロード — https://www.konicaminolta.jp/business/download/

## 出典

1. LibreNMS konica / developprinter 定義・tests/snmpsim — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/konica.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
2. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
3. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
4. Brooks Internet Software, LPR Queue Names — https://www.brooksnet.com/lpd-queue-names-network-print-servers/
