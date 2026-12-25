# Sharp（シャープ）

- 調査日: 2026-11-23
- 情報の断面: LibreNMS テストデータ（2026-11-23 時点）、foomatic-db（2026-09-04 コミット）、IANA PEN（2026-11-23）
- 次回見直し目安: 2027-05-23（6か月）

## 1. 世代と PDL

| 系統 | 例 | 根拠 |
|---|---|---|
| AR シリーズ（旧複合機） | `MFG:Sharp;MDL:Sharp AR-PK4;` | [確認][2] |
| MX シリーズ | `MFG:Sharp;MDL:Sharp MX-2614N;`、`Sharp MX-C250FR` | [確認][2] |
| BP シリーズ（新しい複合機） | LibreNMS の判定正規表現に `BP-` | [確認][1] |
| PDL | PCL6、PostScript 3（オプション機あり）、廉価機は SPLC（Sharp 独自のホストベース）とされる | 未確認（一次資料未取得） |

foomatic の値は PPD 由来で `MDL` に `Sharp ` が重複して入っている（`MDL:Sharp MX-2614N`）[2]。実機の Device ID がこの形かは未確認。

## 2. SNMP

| 項目 | 値の例 | 根拠 |
|---|---|---|
| sysDescr | `SHARP MX-3570N`、`SHARP MX-2614N`、`SHARP MX-C301W`、`SHARP MX-M266NV`（`SHARP ` + 機種名のみ） | [確認][1] |
| sysObjectID | `1.3.6.1.4.1.2385.3.1.112.1.2`（MX-3570N）、`1.3.6.1.4.1.2385.3.1.111.1.26`（MX-M266NV） | [確認][1] |
| hrDeviceDescr.1 | `SHARP MX-3570N` | [確認][1] |
| PEN | 2385 = SHARP Corporation | [確認][3] |
| Device ID OID・既定 community | 未確認 | — |

LibreNMS の判定は `/SHARP (BP|MX)-/` [確認][1]。

## 3. LPD・探索・mDNS

- LPD キュー名、独自探索、mDNS の実値はいずれも未確認。
- 古い EFI Fiery 付き AR-C860 は `print_r` [二次][4]。

## 4. Windows ドライバ事情

- 汎用ドライバの有無・名称は今回確認できず未確認。

## 5. 公式情報源

- シャープ 複合機ドライバダウンロード — https://jp.sharp/business/print/support/
- Sharp Global — https://global.sharp/

## 出典

1. LibreNMS sharp 定義・tests/snmpsim/sharp*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/sharp.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
2. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
3. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
4. Brooks Internet Software, LPR Queue Names — https://www.brooksnet.com/lpd-queue-names-network-print-servers/
