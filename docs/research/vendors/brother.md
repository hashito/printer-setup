# Brother（ブラザー工業）

- 調査日: 2026-11-23
- 情報の断面: Brother ネットワークユーザーズガイド（旧版 PDF、発行年は資料ごとに異なり未確認）、Brother の受信箱ドライバ一覧 PDF（Windows 8 / RT 時代）、実機ダンプ（2016 年投稿）、LibreNMS・brlaser・ipp-usb（2026-11-23 時点）
- 次回見直し目安: 2027-05-23（6か月）

## 1. 世代と PDL

| 系統 | PDL / CMD | 例 | 根拠 |
|---|---|---|---|
| 古いレーザー（HL-1xxx 等） | HBP（Brother ホストベース） | `MFG:Brother;CMD:HBP,PJL,PCL,PCLXL,POSTSCRIPT;MDL:MFC-8440;CLS:PRINTER;` | [確認][4] |
| 中位レーザー | PCL / PCL XL / BR-Script（PS 互換） | `CMD:PJL,PCL,PCLXL,POSTSCRIPT;MDL:HL-5370DW series` | [確認][4] |
| 廉価レーザー（DCP-1600 系など） | 独自ラスタ。Device ID に `CID:Brother Laser Type1` | brlaser の対応表に多数 | [二次][5] |
| AirPrint 対応世代 | CMD に `URF` | `usb_CMD=PJL,PCL,PCLXL,URF`（HL-3170CDW） | [二次][3] |
| ラベル（QL / P-touch） | 独自ラスタ | QL-810W は IPP-USB でインターフェース 1 本のみ使う癖 | [確認][6] |
| インクジェット（MFC-J / DCP-J） | 独自 | 未確認 | — |

## 2. 探索

- mDNS: 同一機が `_ipp`（priority 25）・`_printer`（priority 50）・`_pdl-datastream`（priority 75）を出す [二次][3]。
- ホスト名は `BRN` + MAC（例 `BRN001BA9E3811F`、MAC 00:1b:a9:e3:81:1f）。UUID にも MAC が埋まる（`e3248000-80ce-11db-8000-001ba9e3811f`）[二次][3]。無線は `BRW` との情報があるが未確認。
- BRAdmin などの独自 SNMP 探索の詳細（ブロードキャストする OID）は未確認。
- スキャン用ポート（brscan / brscan-skey）は未確認。

## 3. SNMP

| 項目 | 値の例 | 根拠 |
|---|---|---|
| sysDescr | `Brother NC-8300h, Firmware Ver.1.14  (14.11.06),MID 8C5-F01,FID 2`、`Brother NC-6800h, Firmware Ver.1.01  (08.12.12),MID 84UB05`（**機種名ではなく内蔵 NIC 名**。`Ver.x.xx` の後は空白 2 つ） | [確認][4] |
| sysObjectID | `1.3.6.1.4.1.2435.2.3.9.1` | [確認][4][7] |
| hrDeviceDescr.1 | `Brother HL-5370DW series`、`Brother MFC-L2710DW series` | [確認][4] |
| Device ID OID | `1.3.6.1.4.1.2435.2.3.9.1.1.7.0`（brieee1284id） | [確認][4][7] |
| PEN | 2435 = Brother Industries, Ltd. | [確認][8] |
| 既定 community | 未確認 | — |

注意: LibreNMS のテストデータ `brother.snmprec` は sysDescr が NC-8300h、Device ID が MFC-8440、hrDeviceDescr が MFC-L2710DW と食い違っている（テスト用に複数機を合成した可能性。原因は未確認）[4]。モックでも「3 つの値が一致しない」ケースを試す価値がある。

LibreNMS の判定正規表現は `/Brother NC-.*(h|w),/` [確認][4]。

## 4. mDNS（実機例 HL-3170CDW）[二次][3]

```
ty=Brother HL-3170CDW series
product=(Brother HL-3170CDW series)
usb_MFG=Brother  usb_MDL=HL-3170CDW series  usb_CMD=PJL,PCL,PCLXL,URF
pdl=application/octet-stream,image/urf
adminurl=http://BRN001BA9E3811F.local./net/net/airprint.html
_ipp: rp=ipp/printer  priority=25  URF=SRGB24,W8,CP1,IS1-4,MT1-3-4-5-8-11,OB10,PQ4-5,RS600,DM1
_printer: rp=duerqxesz5090  priority=50
_pdl-datastream: priority=75  TBCP=T
```

- IPP のパスが `ipp/printer`（`ipp/print` ではない）。
- LPD の rp が `duerqxesz5090` という固定的な文字列（この 1 例のみ確認。全機種共通かは未確認）。

## 5. LPD キュー名 [二次][2]

| キュー名 | 動作 |
|---|---|
| `BINARY_P1` | バイナリ（無加工）。推奨 |
| `TEXT_P1` | 改行の後に CR を付加 |
| `POSTSCRIPT_P1` | PJL 対応機を PS モードへ |
| `PCL_P1` | PJL 対応機を PCL モードへ |
| `BRN_xxxxxx_P1`（`xxxxxx` は MAC 末尾 6 桁）、`BRN_xxxxxx_P1_AT` | 機種により |

出典は古い機種のガイド。現行機で同じかは未確認。

## 6. Windows ドライバ事情

- Brother Universal Printer Driver: BR-Script 用・PCL 用・インクジェット用の 3 種 [二次][9]。対応機種は各機種のダウンロードページに掲載 [9]。
- Windows 受信箱の「Brother Laser Type1 Class Driver」が多数の廉価レーザー（DCP-1512、HL-2240 等）を担当 [二次][10]。Device ID の `CID:Brother Laser Type1` と対応する（CID がクラスドライバの照合キー）[5][10]。
- IPP クラスドライバ対応機の範囲は未確認。

## 7. 公式情報源

- Brother サポート（日本）— https://support.brother.co.jp/
- Brother Solutions Center — https://support.brother.com/

## 出典

2. Brother Network User's Guide（ALL_EngNet.pdf ほか旧版）— https://download.brother.com/welcome/doc000389/ALL_EngNet.pdf
3. debian-user 2016-03（HL-3170CDW の avahi-browse）— https://lists.debian.org/debian-user/2016/03/msg00617.html
4. LibreNMS brother 定義・tests/snmpsim/brother*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/brother.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
5. brlaser brlaser.drv.in（ミラー）— https://git.iohub.dev/dany/brlaser/src/commit/0fc99bbf80bba99e81e2dd92a2018d21117c4829/brlaser.drv.in
6. OpenPrinting ipp-usb quirks Brother.conf — https://github.com/OpenPrinting/ipp-usb/blob/master/ipp-usb-quirks/Brother.conf
7. Observium BROTHER-MIB — https://mibs.observium.org/mib/BROTHER-MIB
8. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
9. Brother FAQ「Supported models of Universal Printer Driver」— https://www.brother.com.ph/en/support/hl-l2460dw/faqs/faq00002747_001
10. Brother, builtin driver name list — https://support.brother.com/g/s/id/pdf_pub/win8_winRT/builtin_driver_name_list.pdf
