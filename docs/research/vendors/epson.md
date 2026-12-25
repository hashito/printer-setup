# Epson（セイコーエプソン）

- 調査日: 2026-11-23
- 情報の断面: Epson US サポート FAQ（ポート表、2026-11-23 取得、改訂日表示なし）、Epson 技術資料（ET-7750 系 Chapter 8、発行年未確認）、IANA 登録（2026-11-23 取得）、epson_print_conf（2026-11-23 時点）、LibreNMS・foomatic-db（2026-11-23 時点の master）
- 次回見直し目安: 2027-05-23（6か月）

## 1. 世代と PDL

| 系統 | PDL | 備考 | 根拠 |
|---|---|---|---|
| ドットインパクト | ESC/P、ESC/P2 | 1284 の CMD に `EPSONLQ2` 等。EPL-6200 系の資料で ESCP2 ↔ ESCPL2 の対応表あり | [二次][7] |
| インクジェット（Stylus / Colorio / EcoTank / WorkForce） | ESC/P Raster（CMD `ESCPL2`）、ESC/P-R（CMD `ESCPR1`/`ESCPR2`…） | foomatic の実例: `CMD:ESCPL2,BDC,D4,D4PX,ESCPR2` | [確認][6] |
| ページプリンタ（LP / AcuLaser） | ESC/Page、一部 PS/PCL | foomatic に `MFG:Epson;MDL:LP-9800C` など（CMD なし） | [確認][6] |
| POS（TM シリーズ） | ESC/POS | 別資料（vendors には含めず。必要なら追加調査） | 未確認 |
| ラベル（ColorWorks） | ESC/Label | Epson の公開リファレンスあり | [二次][8] |
| 現行機 | AirPrint・Mopria・IPP | CMD に `END4`、`GENEP` が加わる | [二次][4] |

## 2. 独自探索・独自ポート

Epson 公式のポート表 [確認][1]（IANA の登録者名も確認 [2]）:

| サービス | 転送 | ポート | 用途 |
|---|---|---|---|
| ENPC | UDP | 3289 | ドライバ・スキャナドライバ・EpsonNet Config からの機器検索（IANA 登録者 SEIKO_EPSON） |
| SNMP | UDP | 161 | MIB の取得・設定 |
| LPR | TCP | 515 | |
| RAW | TCP | 9100 | |
| IPP/IPPS | TCP | 631 | AirPrint |
| WSD | TCP | プリンタ any → 相手 5357 | |
| WS-Discovery | UDP | 3702 | |
| Network Scan | TCP | 1865 | Document Capture (Pro) へのスキャン（IANA 名 entp、登録者 Seiko_Epson） |
| Network Push Scan | TCP / UDP | 2968 | プッシュスキャン（IANA 名 enpp） |
| HTTP/HTTPS | TCP | 80/443 | Web Config、Epson Connect |

ENPC のパケット形式（要求・応答のバイト列）は公開資料・OSS 実装とも見つからず **未確認**。モックは「3289/udp で何かを受けたら記録する」だけにとどめ、推測した応答は返さないこと。

### 2.1 SNMP 経由の独自コマンド（EPSON-CTRL）[二次][3]

- OID `1.3.6.1.4.1.1248.1.2.2.44.1.1.2.1.` の後ろに、2 文字のコマンド名を ASCII 値で（例 `||` = 124.124）、2 バイトのリトルエンディアン長、ペイロードを続けて GET する。
- `di` で 1284 Device ID、`st` で状態（`@BDC ST2` 形式）。未対応コマンドは `<コマンド>:;` を返す。
- 状態の簡易取得は `1.3.6.1.4.1.1248.1.2.2.1.1.1.4.1`。
- 同ツールの例は SNMP v1・community `public`。

## 3. SNMP

| 項目 | 値の例 | 根拠 |
|---|---|---|
| sysDescr | `EPSON Built-in`（機種名を含まない） | [確認][5] |
| sysObjectID | `1.3.6.1.4.1.1248.1.1.2.1.3.5.69.69.80.83.50`（末尾は長さ 5 + ASCII「EEPS2」） | [確認][5] |
| hrDeviceDescr.1 | `EPSON WF-C5790BA`（機種名はここで取る） | [確認][5] |
| hrDeviceType.1 | hrDevicePrinter | [確認][5] |
| スキャンサーバー | sysDescr `EPSON 10/100/1000 Ethernet USB Ext. Scan Server`、sysObjectID 末尾は ASCII「Network Interface Unit」、hrDeviceType は `.25.3.1.1` | [確認][5] |
| PEN | 1248 = SEIKO EPSON CORPORATION | [確認][9] |
| 既定 community | 未確認（epson_print_conf の例は `public`）[3] | — |

LibreNMS は sysDescr `EPSON Built-in` で判定 [確認][5]。

## 4. 1284 Device ID

技術資料の例（IEEE1284.4 有効時）[二次][4]:

```
MFG:EPSON;
CMD:ESCPL2,BDC,D4,D4PX,ESCPR2,END4,GENEP;
MDL:Model Name;
CLS:PRINTER;
DES:EPSON Model Name;
CID:EpsonRGB;
FID: FXN,DPA,WFA,ETA,AFN,DAN,WRA;
RID:region ID;
DDS:<size>;
ELG: 0D05;
SN:<serial number>;
```

- IEEE1284.4 無効時は CMD から `D4,D4PX` が消える [4]。
- 要求は `@EJL ID<CR><LF>`（プリンタ言語経由）[4]。
- `FID:` `ELG:` の後に空白がある（パーサが値の先頭空白を許容すること）[4]。
- 実例: `MFG:EPSON;CMD:ESCPL2,BDC,D4,D4PX,ESCPR2;MDL:Stylus NX410;CLS:PRINTER;DES:Epson Stylus NX410`、国内機 `MDL:EP-705A Series` [確認][6]。`MFG:EPSON` と `MFG:Epson`（ページプリンタ）が混在 [確認][6]。

## 5. mDNS

- `ty`・`product`・`adminurl` の実機値は今回の調査で一次資料を見つけられず **未確認**（CUPS が共有したキューの例しか得られなかった [10]）。

## 6. LPD

- 古い Epson インターフェースカードの例として `LPB` 等の記載あり [二次・旧機種][11]。現行内蔵 NIC のキュー名は未確認。

## 7. Windows ドライバ事情

- 機種別の ESC/P-R・ESC/Page ドライバが中心。汎用ドライバ（Epson Universal Print Driver）の対応機種・現行版は今回確認できず **未確認**。
- IPP クラスドライバ: Mopria 認証機は Windows の IPP Class Driver の対象（Microsoft の条件）[12]。個別機種の動作は未確認。

## 8. 公式情報源

- Epson ポート番号 FAQ — https://epson.com/faq/SPT_C11CJ60202~faq-0000525-shared
- エプソン ドライバ・ソフトウェアダウンロード（日本）— https://www.epson.jp/download/
- ESC/POS コマンドリファレンス — https://download4.epson.biz/sec_pubs/pos/reference_en/escpos

## 出典

1. Epson, What are the port numbers for Epson network printers? — https://epson.com/faq/SPT_C11CJ60202~faq-0000525-shared
2. IANA ポート登録 — https://www.iana.org/assignments/service-names-port-numbers/service-names-port-numbers.csv
3. Ircama/epson_print_conf — https://github.com/Ircama/epson_print_conf
4. Epson ET-7750/L7180/EW-M970A3T 技術資料 Chapter 8 Device ID（manualslib 掲載）— https://www.manualslib.com/manual/2263162/Epson-Et-7750.html?page=94
5. LibreNMS epson 定義・tests/snmpsim/epson*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/epson.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
6. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
7. Epson EPL-6200 資料（manualsonline 掲載）— https://auto.manualsonline.com/manuals/mfg/epson/epl6200.html?p=40
8. Epson ESC/Label Command Reference — https://download4.epson.biz/sec_pubs/bs/pdf/Esclabel_crg_en_11.pdf
9. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
10. debian-user 2016-03 — https://lists.debian.org/debian-user/2016/03/msg00617.html
11. Brooks Internet Software, LPR Queue Names — https://www.brooksnet.com/lpd-queue-names-network-print-servers/
12. Microsoft, End of Servicing Plan for Third-Party Printer Drivers — https://learn.microsoft.com/en-us/windows-hardware/drivers/print/end-of-servicing-plan-for-third-party-printer-drivers-on-windows
