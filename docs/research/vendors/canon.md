# Canon（キヤノン）

- 調査日: 2026-11-23
- 情報の断面: sane-backends master（2026-11-23 取得）、Canon オンラインマニュアル（取得日 2026-11-23、各ページの改訂日は未表示）、実機ダンプは 2015〜2023 年の投稿、LibreNMS テストデータ（2026-11-23 時点の master）
- 次回見直し目安: 2027-05-23（6か月）
- 凡例: 確認 / 二次 / 要再確認 / 未確認（protocols.md と同じ）

## 1. 世代と PDL

| 系統 | PDL / 方式 | 代表機種・年代 | 根拠 |
|---|---|---|---|
| LBP（レーザー）国内向け | LIPS（LIPS II〜IV、現行は LIPS LX） | LIPS LX ドライバは canon.jp で現行配布 | ドライバ配布ページ [確認][9]。LIPS の各世代の年代は未確認 |
| LBP 廉価機 | CAPT（ホストベース） | 機種・年代は未確認 | 未確認 |
| imageRUNNER / imageRUNNER ADVANCE / LBP / MF | UFR II（Generic Plus UFR II が現行の汎用ドライバ） | Generic Plus UFR II V3.40 の対象に iR-ADV 多数 | [確認][8] |
| imageCLASS / i-SENSYS MF（複合機） | UFR II LT など、スキャンは MFNP | MF8080Cw は MFNP でスキャン [二次][5] | [5] |
| PIXMA / MAXIFY（インクジェット） | 独自ラスタ（BJ 系）＋ BJNP | MG5700 の Device ID に `SOJ:BJNP2,BJNPe` [二次][4] | [4] |
| 現行機 | AirPrint・Mopria・IPP Everywhere（PWG Raster / PDF） | MF741C/743C は `mopria-certified=1.3`、pdl に `image/pwg-raster` `application/pdf` [二次][6] | [6] |

## 2. 独自探索: BJNP / MFNP

### 2.1 ポート [確認][1][10]

| ポート | 名前 | 用途 |
|---|---|---|
| 8610 | canon-mfnp | MFNP（imageCLASS 系のスキャン） |
| 8611 | canon-bjnp1 | BJNP 印刷 |
| 8612 | canon-bjnp2 | BJNP スキャン |
| 8613 / 8614 | canon-bjnp3 / 4 | 用途未確認（sane では予約のみ） |

### 2.2 パケット形式（sane-backends pixma_bjnp_private.h）[確認][1]

共通ヘッダ 16 バイト（数値はネットワークバイトオーダー。sane は `htons/htonl` で詰める [1]）:

| オフセット | 長さ | 内容 |
|---|---|---|
| 0 | 4 | 識別子 `BJNP`（MFNP 方式は `MFNP`） |
| 4 | 1 | dev_type: 1=印刷要求, 2=スキャン要求。応答は最上位ビットを立てて 0x81 / 0x82 |
| 5 | 1 | cmd_code |
| 6 | 2 | 不明（常に 0） |
| 8 | 2 | シーケンス番号 |
| 10 | 2 | セッション ID |
| 12 | 4 | ペイロード長 |

コマンド: 0x01 DISCOVER（UDP）、0x02 スキャンボタン押下通知（機器→224.0.0.1）、0x10 ジョブ詳細、0x11 接続終了、0x20 状態取得（UDP）/データ読み出し（TCP）、0x21 データ送信（TCP）、0x30 GET_ID（機器 ID）、0x32 ポーリング [確認][1]。

DISCOVER 応答のペイロード: 4 バイト不明（`00 01 08 00`）、MAC 長 1 バイト、アドレス長 1 バイト、MAC 6 バイト、IPv4 4 バイト（IPv6 なら 16+16）[確認][1]。

GET_ID 応答: BJNP は 2 バイトの長さ + 1284 Device ID、MFNP は長さなしで ID が直接続く [確認][1]。

探索は IPv4 ではインターフェースのブロードキャスト宛、IPv6 では ff02::1 宛に送る。2 回送信、応答待ち 500ms [確認][1]。

### 2.3 実機の応答例（モックにそのまま使える）

- MG5700 の DISCOVER 応答 [二次][4]:
  `42 4a 4e 50 82 01 00 00 00 00 00 00 00 00 00 10 | 00 01 08 00 06 04 60 12 8b 03 16 0d c0 a8 01 03`
  （"BJNP"、スキャン応答 0x82、cmd 0x01、ペイロード長 0x10、MAC 60:12:8b:03:16:0d、IP 192.168.1.3）
- MG5700 の ID: `MFG:Canon;CMD:MultiPass 2.1,IVEC;MDL:MG5700 series;CLS:IMAGE; DES:Canon MG5700 series;SOJ:BJNP2,BJNPe;`（`DES` の前に空白がある）[二次][4]
- MF8080Cw（MFNP）の応答先頭: `4d 46 4e 50 82 01 ...`（"MFNP"）、ID: `MFG:CANON;CMD:MFNP1,MultiPASS 2.1;MDL:MF8000C Series;CLS:IMG;DES:Canon MF8000C Series;`（MFG が大文字）[二次][5]

## 3. その他のポート（Canon 公式マニュアル）

- 複合機のセキュリティ情報: UDP の SNMP 161、CPCA 47545、SLP 427、WSD 3702。TCP の HTTP 80、HTTPS 443、LPD 515、IPP 631、RAW 9100、MEAP 8000/8443 [確認（検索要約経由）][11]
- 管理ソフト（Data Collection Agent）側: 47545/udp（Canon 独自、状態・カウンタ）、47546/tcp（ログ）、11427/udp（電源状態通知）、9007/tcp、DNS/NetBIOS/LLMNR による機器探索 [確認][10]
- CPCA の電文形式は未確認（公開資料なし）。`usb_CMD=LIPSLX,CPCA` のように Device ID の CMD に CPCA が出る [二次][6]

## 4. mDNS

- `ty=Canon MF741C/743C`、`product=(CNMF741C/743C)`、`usb_MFG=Canon`、`usb_MDL=MF741C/743C`、`usb_CMD=LIPSLX,CPCA`、`rp=ipp/print`、`priority=10`、`adminurl=http://Canoncd62b0.local:80/airprint.html`、`rfo=ipp/faxout`、`Fax=T`、`Scan=T`、`TLS=1.2` [二次][6]
- LBP712Cdn: `ty=Canon LBP712C`、`usb_MDL=LBP712C UFR II`、`usb_CMD=LIPSLX`、`product=(CNLBP712C)` [二次][7]
- ホスト名は `Canon` + MAC 末尾 6 桁の例あり（`Canoncd62b0`）[二次][6]。全機種共通かは未確認

## 5. SNMP

| 項目 | 値の例 | 根拠 |
|---|---|---|
| sysDescr | `Canon iR-ADV C5235 /P`、`Canon LBP6670 /P`、`Canon D1180/MF6680 /P`、`Canon TM-5300 /P`（末尾 ` /P`） | [確認][12] |
| sysObjectID | `1.3.6.1.4.1.1602.4.7`（iR-ADV・D1180）、`.1602.4.2`（LBP）、`.1602.4.3`（TM 大判） | [確認][12] |
| hrDeviceDescr.1 | `Canon LBP6670`、`Canon TM-5300`（` /P` なし） | [確認][12] |
| hrDeviceType.1 | hrDevicePrinter | [確認][12] |
| PEN | 1602 = CANON Inc.、1552 = Canon Production Printing（旧 Océ） | [確認][13] |
| 既定 community | 未確認 | — |
| v3 対応 | 未確認 | — |

LibreNMS は sysDescr の接頭辞 `Canon MF` `Canon iR` `Canon iP` `Canon TM` `Canon TX` で Canon プリンタと判定する [確認][12]。

## 6. LPD

- Windows で LPR ポートを作る場合のキュー名は `lp` [確認][14]
- iR-ADV 500iF では、手順どおりなら `LP`、ほかに SPOOL / DIRECT がある [二次][14b]
- 古い EFI Fiery 付き機は `print` など別名 [二次][15]

## 7. Windows ドライバ事情

- 汎用ドライバ: Generic Plus UFR II / LIPS LX / PCL6 / PS3（Generic Plus UFR II V3.40 は Windows 10 対応、旧 Generic UFR II からの上書き更新は不可）[確認][8]
- Canon は Generic Plus 系ドライバの一部版に CVE-2025-1268 の脆弱性があると告知している（対象版・修正版は告知ページで確認のこと）[二次][16]
- IPP クラスドライバ: Mopria 認証機（例 MF741C/743C）は Windows の IPP Class Driver で動く見込み（Microsoft の条件に基づく。実機での確認は未確認）[6][17]
- CAPT 機・PIXMA 旧機種のドライバ配布終了状況は未確認

## 8. 公式情報源

- Canon オンラインマニュアル（oip.manual.canon）— https://oip.manual.canon/
- キヤノン ソフトウェアダウンロード（日本）— https://canon.jp/support/software
- Canon Asia ドライバ — https://asia.canon/en/support

## 出典

1. sane-backends pixma_bjnp_private.h / pixma_bjnp.c — https://gitlab.com/sane-project/backends/-/blob/master/backend/pixma/pixma_bjnp_private.h , https://gitlab.com/sane-project/backends/-/blob/master/backend/pixma/pixma_bjnp.c
4. sane-devel 2015-12 Canon Pixma MG5700 — https://alioth-lists.debian.net/pipermail/sane-devel/2015-December/034153.html
5. sane-project/backends issue 268 — https://gitlab.com/sane-project/backends/-/issues/268
6. sane-devel 2020-03 Canon ImageCLASS MF743cdw — https://alioth-lists.debian.net/pipermail/sane-devel/2020-March/037697.html
7. debian-user 2023-02（Canon LBP712Cdn）— https://lists.debian.org/debian-user/2023/02/msg00541.html
8. Canon Asia, Generic Plus UFR II Printer Driver V3.40 — https://asia.canon/en/support/0101186801
9. canon.jp, Generic Plus LIPS LX ドライバ — https://canon.jp/support/software/os/select/ir/wingpluslipslxv272x6400
10. Canon, List of Port Numbers（Data Collection Agent）— https://oip.manual.canon/USRMA-9340-zz-DS-enUV/contents/cdca-110_020_000_000-apdx-port_number.html 、IANA ポート登録 — https://www.iana.org/assignments/service-names-port-numbers/service-names-port-numbers.csv
11. Canon, Security Information（ポート一覧）— https://oip.manual.canon/USRM2-6923-00-DS-enGB/contents/12_06_017-dt-admin-apdx-info_sec.html , https://oip.manual.canon/USRM2-7205-00-DS-enUS/contents/03_09_020-dt-mng_doc-apdx-prep_dmsup-struc-menu_port_list.html
12. LibreNMS canonprinter 定義・tests/snmpsim/canonprinter_*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/canonprinter.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
13. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
14. Canon, Connecting the Printer (LPD/RAW) — https://oip.manual.canon/USRMA-0201-zz-SS-enUS/contents/09030040_050.html
14b. Canon iR-ADV 500iF マニュアル — https://downloads.canon.com/iRADV_500iF_Manual_us/contents/1T0002187248.html
15. Brooks Internet Software, LPR Queue Names — https://www.brooksnet.com/lpd-queue-names-network-print-servers/
16. Canon USA, Vulnerability remediation for certain printer drivers — https://www.usa.canon.com/about-us/to-our-customers/service-notice-vulnerability-remediation-for-certain-printer-drivers-for-production-printers-office-small-office-multifunction-printers-and-laser-printers
17. Microsoft, End of Servicing Plan for Third-Party Printer Drivers — https://learn.microsoft.com/en-us/windows-hardware/drivers/print/end-of-servicing-plan-for-third-party-printer-drivers-on-windows
