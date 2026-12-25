# Dell（デル。プリンタは他社 OEM）

- 調査日: 2026-11-23
- 情報の断面: CUPS master（2026-11-23）、LibreNMS テストデータ、foomatic-db（2026-09-04 コミット）
- 次回見直し目安: 2027-11-23（12か月）

## OEM 元の見分け方

| 系統 | sysDescr の例 | 見分け | 根拠 |
|---|---|---|---|
| Lexmark 系 | `Dell B3460dn Laser Printer version NH5.CY.N543 kernel 3.0.0 All-N-1`、`Dell S5830dn version NH62.YS.N636 kernel 3.0.0 All-N-1` | `version … kernel … All-N-1` は Lexmark と同書式 | [確認][1] |
| 富士ゼロックス系と同書式 | `Dell MFP Laser 3115cn; Net 9.26, Controller 200709110910, Engine 05.09.00` | Xerox WorkCentre 6605DN と同じ `Net/Network, Controller, Engine` 形式（OEM 元の公式確認は未確認） | [確認（書式の一致のみ）][1] |

- sysObjectID: `1.3.6.1.4.1.674.10898.10.52.1094473223`、`1.3.6.1.4.1.674.10898.2.100.100.51.1094474004` [確認][1]
- hrDeviceDescr にシリアル・FW が混ざる: `Dell S5830dn 7XQ1R92 LW62.DN4.P636` [確認][1]
- 製品名 OID（Lexmark 系 OEM）: `1.3.6.1.4.1.674.10898.100.2.1.2.1.2.1` [確認][2]
- PEN 674 = Dell Inc. [確認][3]

## Device ID（foomatic）[確認][4]

- `MFG:Dell;CMD:PJL,RASTER,DOWNLOAD,PCLXL,PCL,POSTSCRIPT;MDL:Laser Printer 3100cn;DES:Dell Laser Printer 3100cn;CLS:PRINTER;`
- `MFG:Dell;CMD:GDI;MDL:Laser Printer 1110;CLS:PRINTER;MODE:GDI;STATUS:IDLE;`
- `MFG:Dell;CMD:PJL,RASTER,DOWNLOAD,DPL;MDL:Color Laser 3010cn;...;STS:AAAMAwAAAAAAAgJ/...;`（状態を Base64 で埋め込む `STS:`）

## 未確認

Dell のプリンタ事業終了時期、ドライバ配布の現状、mDNS、LPD。

## 出典

1. LibreNMS dell-laser 定義・tests/snmpsim/dell-laser*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/dell-laser.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
2. CUPS backend/snmp.c — https://github.com/OpenPrinting/cups/blob/master/backend/snmp.c
3. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
4. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
