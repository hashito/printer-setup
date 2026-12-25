# スキャナ・複合機スキャン機能のメーカー別調査

- 調査日: 2026-11-25
- 情報の断面: sane-airscan README・airscan-escl.c（master, 2026-11-25 取得。動作確認表はコミュニティ報告の集積で、各行の報告年は不明）、ipp-usb quirks（同）、sane-backends doc/descriptions（同）、usb.ids Version 2026.06.26、各社公式ページ（2026-11 取得。各ページの更新日は行ごとに記載）、Konica Minolta OAuth 告知 PDF、Sharp Exchange Online 告知（2025-10）、FUJIFILM 告知（2025-02-21 / 2025-07-18）
- 次回見直し目安: 2027-02-25（3か月。未確認が多いのと、Exchange Online の SMTP AUTH 基本認証が 2026 年 12 月末に既定無効になり各社 FAQ が動くため）

凡例は README と同じ。加えて「確認(抜粋)」= 公式ページだが本文全体は読めず、検索結果の抜粋で確認したもの（扱いは二次と同等に慎重に）。共通プロトコルは [scan-protocols.md](scan-protocols.md)。

**sane-airscan の動作確認表について**: 「eSCL」「WSD」の可否は利用者の報告で、ファームウェアや設定（既定オフ）で変わる。同じ系列でも型番末尾で違う（Brother MFC-L2710DN は WSD のみ、L2710DW は両対応）[1]。以下ではこの表を [1] として引く。

---

## 0. 早見表（ネットワークスキャンの方式）

| メーカー | eSCL | WSD Scan | 独自 | Windows の主なソフト |
|---|---|---|---|---|
| Canon（PIXMA/MAXIFY/Satera/iR） | 多くの新しめの機種 [1] | 一部 [1] | BJNP UDP 8612 / MFNP 8610 [3] | IJ Scan Utility、MF Scan Utility、Color Network ScanGear 2 |
| Epson | 機種ごとに分かれる [1] | 一部（既定オフあり）[1] | ESC/I TCP 1865、ENPC UDP 3289、Push Scan TCP 2968 [6] | Epson Scan 2、Epson ScanSmart、Document Capture Pro |
| Brother | 新しめの機種 [1] | 古い世代も [1] | UDP 54925（スキャンキー）、ADS は TCP 5566 / 54921 [9][27] | iPrint&Scan、ControlCenter4 |
| HP | 多数 [1][12] | 一部 | SCL/PML/SOAP/SOAP-HT/LEDM（HPLIP 分類）[13] | HP Smart、HP Scan |
| Ricoh | 一部（IM 系で AirPrint スキャン）[1] | MP 系（既定オフ）[1] | ネットワーク TWAIN（32bit）[17] | — |
| Kyocera | 一部（9095 番の例）[1][2] | 一部 [1] | TWAIN/WIA ドライバ | — |
| FUJIFILM BI | 未確認 | 未確認 | Network Scanner Utility 3 | — |
| Sharp | MX-3060N [1] | 未確認 | ネットワークスキャナーツール Lite | — |
| Konica Minolta | 未確認 | 未確認 | TWAIN | — |
| Toshiba TEC | 未確認 | 未確認 | 未確認 | — |
| Xerox | B205/B215 等 [1] | 一部（既定オフ）[1] | TWAIN/WIA Scan Driver | — |
| Lexmark | MB/MC 系 [1] | CX 系 [1] | ScanBack Utility | — |
| OKI | MC853 [1] | MB471 等 [1] | ActKey | — |
| Samsung（HP 継承） | 未確認 | M2070 等 [1] | Easy Document Creator | — |
| Pantum | BM5100ADW 等 [1] | BM5100ADW [1] | TWAIN/WIA | — |
| PFU ScanSnap | 未確認 | 未確認 | 独自（起動通知 TCP 53220 ほか）[30] | ScanSnap Home |
| PFU fi | 未確認 | 未確認 | PaperStream NX Manager（fi-7300NX） | PaperStream IP / Capture |
| Canon DR | 未確認 | 未確認 | 未確認 | CaptureOnTouch |
| Brother ADS | ADS-4300N [1] | ADS-2700W・4300N [1] | TCP 5566 / 54921 [27] | iPrint&Scan |

---

## 1. Canon（PIXMA / MAXIFY / Satera / imageRUNNER）

### 1.1 方式

- BJNP（UDP 8612）・MFNP（8610）。各サブネットへブロードキャストし、応答は PC の 8612 へ戻る。`_scanner._tcp` の 8610/8612 で対応機を見分けられる。「最近の機種ではこれらのサポートを打ち切りつつある」[確認][3]。BJNP の詳細は vendors/canon.md。
- eSCL / WSD の実例 [確認][1]:
  - eSCL のみ: PIXMA G4010 / MG3600 / MG7700 / TS5000 / TS9550
  - WSD のみ: G3000 / MG5500
  - 両対応: TR4500、imageRUNNER 2625/2630、ADV 4545/4551、C3120L
  - eSCL: ADV C5550/5560
  - 設定で有効化が必要: MF743cdw（Web 管理画面で AirPrint スキャン）、MF641C（WSD のみで手動有効化）、MF270 系（eSCL を手動有効化、WSD 既定オフ）
- Satera の AirPrint スキャンは本体の「Network Link Scan」設定と IPP に依存し、無効にすると AirPrint が使えない [確認][4]。
- WSD スキャン: 本体の TCP/IP 設定 > WSD 設定 >「WSD スキャンを使用」を ON。部門 ID 管理は OFF が必要、Access Management System・imagePASS 使用時は不可 [確認(抜粋)][5]。
- eSCL の癖: iR2625/2630 は 600dpi を広告するが 300dpi まで。MF410 は ADF 状態が当てにならない。TR4500 は紙なしを `ScannerAdfEmpty` で返す [確認][2]。
- 実機 TXT: MF642C は `_uscan._tcp` port 80・`mopria-certified-scan=1.2`・`is=platen,adf`（scan-protocols.md 2.2）。

### 1.2 Windows のソフトと配布

| ソフト | 内容 | 確度 |
|---|---|---|
| IJ Scan Utility（インクジェット） | MP Drivers に同梱。Ver.1.1.2〜1.5.0 に脆弱性、1.6.0 以降で修正（対象 PIXUS MG/TS/XK/TR、G7030/G6030/G3310、GM4030、MAXIFY MB5430 ほか）。入手は canon.jp の /support/software | 確認 [7] |
| MF Scan Utility（Satera MF） | Ver.1.21.0.2（2023-11-09 更新）。Windows 11 64bit / Windows 10。7/8.1 は対象外。.NET 必須 | 確認 [8] |
| Color Network ScanGear 2（imageRUNNER ADVANCE） | TWAIN/WIA。日本の配布ページあり | 確認(抜粋) [8b] |

### 1.3 SMB / メール

- キヤノン法人向け FAQ（24H2）: 原因は「接続先との認証の制限」。推奨は接続先にユーザーを作ること。回避策の「安全でないゲストログオンを有効にする」は次回更新で戻ることがある。NAS・共有一般の話で複合機に限らない [確認][10]。
- iR-ADV でサーバー側の SMB 署名必須化・NTLMv2 強制の後にエラー #801 [二次][11]。
- iR-ADV Gen3 / DX はプラットフォーム Ver.3.18 以降で OAuth 2.0（Exchange Online / Google Workspace）に対応。リモート UI の［送信］→［OAuth 2.0(Microsoft)の設定］[確認(抜粋)][14]。Satera の OAuth 対応は未確認。

---

## 2. Epson（EW / EP / PX / EcoTank / WorkForce）

### 2.1 方式

- Epson 公式のポート表: Network Scan TCP 1865（Document Capture (Pro) 向け）、ENPC UDP 3289（機器検索）、Network Push Scan TCP 2968、WSD TCP 5357・WS-Discovery UDP 3702、SNMP UDP 161。表に eSCL の行は無い [確認][6]。
- sane の epson2 は UDP 3289 ブロードキャストで探索し TCP 1865 へ接続。epsonds（DS/ES 系）は mDNS `_scanner._tcp` で探し TCP 1865 [確認][15]（ただし epsonds の man ではネットワークは「not yet supported」）。
- eSCL / WSD の実例 [確認][1]:
  - eSCL: ET-2750 / 2760 / 2850 / 3750 / 4850 / M2170、XP-340 / 442 / 5100 / 6100 / 7100 / 8600
  - WSD のみ: ET-2710 / 2810 / 4750、EW-M752T、XP-2100、WF-3620 / 7710
  - WSD 既定オフ: L3250、ES-580W
- eSCL の癖: Host ヘッダにポート番号必須。XP-7100 は紙なしを `ScannerAdfEmpty` で返す [確認][2]。
- 実機 TXT: XP-4100（ipp-usb 経由）`vers=2.63`・`UUID=`・`is` なし（scan-protocols.md 2.2）。
- SNMP: 複合機 WF-C5790BA は sysDescr `EPSON Built-in`、hrDevice は printer + other×3。DS-860 用ネットワークインターフェースユニットは `EPSON 10/100/1000 Ethernet USB Ext. Scan Server`（scan-protocols.md 5）[確認][16]。

### 2.2 ソフト

- Epson ScanSmart は「ドライバー・ユーティリティー コンボパッケージ」から（米国）[確認(抜粋)][18]。日本語マニュアルにも ScanSmart と EPSON Software Updater の記載 [確認(抜粋)][19]。
- 日本の配布: https://www.epson.jp/dl_soft/（今回 403 で中身未確認）、OS 対応表 https://www.epson.jp/support/taiou/os/ [確認（200 応答のみ）]。

### 2.3 SMB / メール

- ビジネス機の日本語マニュアルに Exchange Online の SMTP AUTH 無効化に伴う OAuth 2.0 設定（Web Config）の記載 [確認(抜粋)][20]。
- SMB の対応版・24H2 FAQ は未確認。

---

## 3. Brother（DCP / MFC）

### 3.1 方式

- ネットワークスキャン UDP 54925（「Brother NetScan」）、Network PC-FAX 受信 UDP 54926 [確認(抜粋)][9]（日本語版 [9b]）。
- eSCL / WSD の実例 [確認][1]:
  - WSD のみ（古い世代）: DCP-7055W / 7070DW / 9020CDW / J552DW、MFC-7360N / 8710DW / J4410DW / J470DW / L2700DW / L2720DW / L3750CDW / L3780CDW
  - eSCL 対応: DCP-L2530DW / L2550DW / L2660DW、MFC-J1012DW / J1300DW / J4540DW / J485DW / J5730DW / L2710DW / L2750DW / L3740CDWE / T910DW
- eSCL の癖: MFC-L2710DW で次の LOAD を遅らせる必要（最大 1000ms、前回 LOAD 時間の半分以内）[確認][2]。
- eSCL 対応が始まった世代・年は未確認。

### 3.2 ソフト

- Brother iPrint&Scan（Windows/Mac）と ControlCenter4（Full Driver & Software Package に同梱）[確認(抜粋)][21]。Windows 版は機種ごとのダウンロードページから入れる、と Brother のガイドが案内 [二次（検索要約）]。
- 日本のサポート: https://support.brother.co.jp/j/b/ → https://www.brother.co.jp/support/index.aspx [確認（200 応答のみ）]。iPrint&Scan 専用ページの URL は未確認。

### 3.3 SMB / メール

- Scan to Network Folder は TCP 139/445、認証は NTLM / Kerberos [確認][22]。日本語マニュアルでは CIFS 認証を「自動 / Kerberos / NTLMv2」から選び、認証には SNTP か正しい時刻設定が必要 [確認(抜粋)][23]。
- 24H2 でスキャンできない件（米国 FAQ）: KB5052093 / KB5055523 を当てて Brother ソフトを入れ直す。SMB 署名には触れていない [確認][24]。SMB の対応版は未確認。
- Exchange Online: 「OAuth 2.0 Product Support List」掲載機はファーム更新のうえ Web Based Management の「Third party (OAuth2) → Outlook」で設定、非掲載機は非対応 [確認(抜粋)][25]。Gmail は 2 段階認証＋アプリパスワードを案内 [確認(抜粋)][26]。

---

## 4. HP（OfficeJet / LaserJet MFP / DeskJet / ScanJet）

### 4.1 方式

- HPLIP 3.22.10 の機種表の scan-type: SCL 157、PML 20、SOAP 2（例 LaserJet CM1017）、Marvell 4、**SOAP-HT 112（例 LaserJet M1522、LaserJet 100 colorMFP M175）**、SCL 両面 5、**LEDM 139（例 DeskJet 2130、OfficeJet 4630）**、Marvell2 15、**eSCL 181（例 ScanJet Pro 3500 f1 / 4500 fn1 / 3000 s3、ScanJet Flow 5000 s4 / 7000 s3、Color LaserJet MFP E77830）**、ORBLITE 1 [確認][13]。
- eSCL の実例: DeskJet 2540 / 2600 / 2700 / 3520 / 3700 / 4100 / 5000 / 5200、OfficeJet 3830 / 4630 / 5740 / Pro 6970 / 7740 / 8010 / 8020 / 8730 / 9010（ほぼ eSCL のみ）。LaserJet Pro M329 / M428dw はリモートスキャン既定無効 [確認][1]。
- 実機: LaserJet MFP M28w は `_uscan._tcp` が **8080**・`uuid` 小文字 [二次][12]。PageWide Pro 477dw の eSCL 応答一式（`/eSCL/eSclManifest.xml` あり）は scan-protocols.md 3.4。
- eSCL の癖: LaserJet MFP M630 / Color LaserJet FlowMFP M578・`Server: HP_Compact_Server` は `Host: localhost` が必要、M630 はウォームアップ中 `Testing`、M28w はリトライ調整 [確認][2]。
- ipp-usb の癖: ScanJet Pro 4500 fn1 は USB インターフェースを 1 本に制限（2 本で eSCL が固まる）、LaserJet M406 は disable-scan（スキャンを誤報告）、Color LaserJet Flow は初期化タイムアウト延長 [確認][28]。
- Webscan（EWS からのスキャン）は既定オフ。EWS の 設定 > セキュリティ > 管理者設定 で有効化（PageWide Pro 750/772/777）[確認(抜粋)][29]。
- 「コンピュータへスキャン」はプリンタソフトの「Manage Scan to Computer」で有効化、HP Smart は Scan to PC 非対応 [二次][29b]。

### 4.2 ソフト

- HP Smart は 123.hp.com/jp/ja から [確認][31]。HP Scan はフル機能ドライバに同梱され HP Printer Assistant から起動。HP ソリューションセンターは 2010 年以前の機種向け [確認(抜粋)][32]。日本のドライバ: https://support.hp.com/jp-ja/drivers [確認（200 応答のみ）]。

### 4.3 SMB / メール

- 一部の HP 機は SMB 1.0 のみ。OfficeJet Pro 8630 / 8725 などで SMB1 が必要という報告、サーバー側の署名を必須から自動にして直った報告 [二次][33]。
- FutureSmart 5.7 以降で Office 365 の OAuth v2.0 に対応 [二次][34]。「LaserJet Pro MFP は SMTP の OAuth 2.0 非対応（2026 春時点）」とする HP 文書 [確認(抜粋)][35]。

### 4.4 ScanJet（スキャナ専用）

- VID 03F0。sane の avision が ScanJet Pro 3000 s2 などに対応 [確認][36]。ScanJet Pro 2000 s2・3500 fn1 は IPP-over-USB 経由で eSCL、4500 fn1 は eSCL [確認][1]。
- N4600 fnw1 は WIA / ISIS / TWAIN（TWAIN 2.4）[二次][37]。第三者 DB に arm64 版 `hpesclscan.inf` と WSD の HWID [二次][38]。
- Windows 11 ARM 向けの完全な Scan-to-PC は未提供（別製品の HP コミュニティ回答）、Enterprise Flow 7000 s3 の TWAIN は 2022-09 以降更新なし [二次]。

---

## 5. Ricoh

- MP C3003 は WSD のみ（WS-Scan 既定オフ）[確認][1]。eSCL では NextDocument の前に ScannerStatus が必要な機種がある [確認][2]。IM 系は macOS から AirPrint スキャン可（SSL/TLS 証明書の設定が前提）[二次][39]。
- SNMP: Aficio MP C3002 の sysDescr は `RICOH Aficio MP C3002 2.20 / RICOH Network Printer C model / RICOH Network Scanner C model / RICOH Network Facsimile C model` [確認][16]。
- TWAIN ドライバ（Network Connection Tool 同梱）は 32bit モードで動作し、64bit OS では 32bit アプリが必要 [確認][17]。
- SMB: IM C530 系 v2.11 は SMBv3.0.2 / 3.1.1 に対応し安全なものを自動選択。v2.0 以前は SMBv3 まで。SMBv2/v3 を無効にすると SMBv1 を選べる。「SMBv3 拡張機能」は出荷時オフで変更後に再起動。署名の記述なし [確認][40]。
- メール: Microsoft 365 の TLS 暗号スイート変更で、対応表に無い機種は OAuth 2.0 対応でも Exchange Online で送受信できなくなる（2026-01-21 発表、対策ファームは順次）。原文 https://jp.ricoh.com/info/notice/2025/1024_1 [確認（記事経由）][41]。
- PFU（ScanSnap・fi）は 2022 年からリコーグループ → 13 章。
- 未確認: 24H2 の SMB FAQ、日本のドライバ配布ページ。

## 6. Kyocera

- eSCL と WSD 両対応: ECOSYS M2040dn / M2640idw / M5521cdw。eSCL のみ: M5526cdw。WSD のみ: M2035dn / FS-1028MFP / TASKalfa 3051ci（WSD スキャンは操作パネルから開始）[確認][1]。
- 手動設定例 `http://<ip>:9095/eSCL`、WSD `http://<ip>:5358/WSDScanner` [確認(抜粋)][42]。M6526cdn は eSCL を TLS で出し、ScanJobs 応答直後に TLS を切る [確認][2]。M2040dn は AdminURI が https（scan-protocols.md 3.4）[二次][43]。紙なしで `ScannerAdfProcessing` を返す機種あり [確認][2]。
- ソフト: 機種ページの「TWAIN & WIA Scanner Driver」（豪州サイト）[確認(抜粋)][44]。日本のページは未確認。
- SMB: 第三者のまとめで、SMB1 のみは TASKalfa 3050ci / 3550ci / 4550ci / 5550ci / 1800 / 2200、FS-1220MFP / 1320MFP / 6025MFP / C8020MFP 系など。多くの ECOSYS / TASKalfa は SMB2/3 にファーム 5 以上・6 以上が必要 [二次][45]。
- メール: 豪州の M365 ガイドは専用メールボックスと Authenticated SMTP の有効化を案内（機種・ファームの記載なし）[確認][46]。

## 7. FUJIFILM Business Innovation（旧 Fuji Xerox）

- SMB: **SMBv1 でしか送れない旧機種（2013 年 10 月以前に発売）**: ApeosPort IV / III / II、DocuCentre IV / III / II、D110 / D95、Able 1407λ など。PC 側で SMB1 が無効だとスキャナ（PC 保存）は使えず、ボックス保存を勧める [確認][47]。
- 24H2: SMB 署名必須化でゲスト・パスワードなしが不可に。対象はホットフォルダー（Revoria Flow 等のプリントサーバー）で**複合機は対象外**と明記 [確認][48]。DocuWorks 側にも同種の案内 [確認(抜粋)][49]。
- メール: 対策ファームで SMTP の OAuth 2.0 に対応（1 台につきメールアカウント 1 つ）。カテゴリ②（ApeosPort-IV/V、DocuCentre-IV/V など）は対策なしで Exchange Online 以外を使う。エラーコード 027-779 / 016-781 [確認][50]。
- ソフト: Network Scanner Utility 3 [確認(抜粋)][51]。
- eSCL / WSD: 未確認（sane-airscan の表に行なし）。

## 8. Sharp

- MX-3060N は eSCL、リモートスキャン既定無効 [確認][1]。
- SNMP: MX-M266NV は hrDevice に `Scanner Unit`・`Network Scanner`（Sharp 独自型 OID `1.3.6.1.4.1.2385.1.1.3.1.x`）を出す（scan-protocols.md 5）[確認][16]。
- ソフト: ネットワークスキャナーツール Lite（.NET 4.6 以上、PC ごとに導入）[確認(抜粋)][52]、Ver.2.0 公開と旧版提供終了 [確認(抜粋)][53]。
- SMB: FAQ No.02282「Windows Update 後に共有フォルダーのスキャン送信ができなくなった」（BP 系 36 機種）。対処は Windows にユーザーとパスワードを設定し複合機のアドレス帳に登録。24H2・署名・ゲストの明記なし [確認][54]。MX 系は No.02280 [確認(抜粋)][55]。
- メール: Exchange Online の基本認証停止は 2026 年 12 月以降。OAuth 2.0 対応済み: BP-71C/61C/51C/41C 系、BP-71M 系、BP-C533WD/WR。ファーム更新が必要: BP-70C/60C/50C/40C、MX-6171 系など多数。非対応機は Scan to E-mail・I-FAX 送信不可に [確認][56]。

## 9. Konica Minolta

- SNMP: bizhub C250i は sysDescr `KONICA MINOLTA bizhub C250i`、hrDevice は printer・other・network・diskStorage [確認][16]。
- SMB: bizhub の SMB 署名設定は「No Limit（無効）/ Only when Requested（既定）/ Required」[確認][57]。Windows 更新でパスワード保護共有が ON になる件の FAQ [確認(抜粋)][58]。
- ソフト: TWAIN ドライバ（Windows 10/11）[確認(抜粋)][59]、APAC 向け Real Time Mode TWAIN [確認(抜粋)][60]。
- メール: OAuth 2.0 対策ファーム。グループ#1（i 系の多く）は F233-G00-T8(00)、2026 年 3 月。#2（bizhub 367/287/227、C368/C308 など）は公開済み。リフレッシュトークンは本体パネルからのみ取得。Gmail も対象 [確認][61]。
- eSCL / WSD・日本の 24H2 FAQ: 未確認。

## 10. Toshiba TEC（e-STUDIO）

- 24H2 Pro（ワークグループ）で Scan to File が失敗する件: TopAccess の「SMB Server の認証」でゲストを無効にしてユーザー名・パスワードを設定 [二次（フォーラム、本文は 403 で読めず抜粋のみ）][62]。
- TWAIN / WIA の配布ページ、eSCL、OAuth: 未確認。

## 11. Xerox

- B215 / WorkCentre 6027 は WSD 既定オフ [確認][1]。B205 / B215 は eSCL で 404・410 を一時エラー扱い、IPv6 の Location が壊れる、WorkCentre 3345 は ADF 状態が当てにならない [確認][2]。B205/B210/B215 は ipp-usb で省電力中に機種名も返せないことがある [確認][28]。
- 実機 TXT: C235 `_uscan._tcp` port 80・`vers=2.8`・`mopria-certified-scan=1.3`（scan-protocols.md 2.2）[二次]。
- ソフト: TWAIN/WIA Scan Driver Installer 7.8.31.0（2024-08、Windows 10 x64 / 11）。本体側でリモートの TWAIN スキャンを有効にする必要 [確認(抜粋)][63]。
- Xerox ブランドの DocuMate 等のスキャナは Visioneer 製（VID 04A7）→ 18 章。

## 12. Lexmark / OKI / Samsung / Pantum

- Lexmark: CX317dn は両対応（メモリ不足時 400dpi）、MB2236adw / MC2535adwe / MC3224adwe / MC3326adwe は eSCL、CX310dn は WSD のみ [確認][1]。Windows では ScanBack Utility か「Windows FAX とスキャン」[確認(抜粋)][64]。
- OKI: MB471 / MC332dn / MC362dn は WSD のみ、MC853 は eSCL [確認][1]。ActKey 1.12.0（USB/ネットワーク、Windows 11 対応）[確認(抜粋)][65]、日本の機種ページ例（MC361DN）[確認(抜粋)][66]。
- Samsung（HP が継承）: M2070 / M267x / M288x / M337x / SCX-3400 は WSD のみ。M337x は古いファームで ADF スキャン中に再起動 [確認][1]。Easy Document Creator / Easy Printer Manager は HP サポートで配布、EDC は内部で TWAIN [確認(抜粋)][67]。
- Pantum: BM5100ADW は eSCL・WSD、M6500W は eSCL [確認][1]。ipp-usb で IPP 応答の符号化を補正（ネットワーク接続では別問題が残る）[確認][28]。TWAIN / WIA と Pantum Scan（M6200 マニュアル）[二次][68]。

## 13. NEC / RISO / Muratec / Panasonic（複合機）

- NEC: MultiWriter 200F / Color 400F / 600F は販売終了 [確認(抜粋)][69]、ページプリンタ販売終了のお知らせ（2026-05-29）[二次（抜粋のみ）][70]。スキャン方式は未確認。
- RISO（スキャン方式・ドライバ）、Muratec（MFX の TWAIN・Windows 11 対応）、Panasonic 複合機（KX-MB / DP-MB の現状）: すべて未確認。

---

## 14. PFU（Fujitsu → RICOH ブランド）: ScanSnap・fi・SP

### 14.1 ブランドと VID

- 2022-09-01 に PFU 株式の譲渡が成立しリコーグループ入り。2023 年 4 月から順次、fi・SP・ScanSnap をリコーブランドで販売。型名・仕様は変わらず、ロゴだけ変わる [確認][71]。
- USB VID: 従来機は `04C5`（Fujitsu）。iX1300=162c、iX1400=1630、iX1500=159f、iX1600=1632、fi-7300NX=1575、fi-8170=15ff、fi-8190=15fd、S1300i=128d、S1500=11a2、S500=10fe。**リコー移行後の新機種は `05CA`（Ricoh）**: fi-8040=0307、ScanSnap iX2400=03e3、fi-70F=0308 [確認][72][36]。**PFU は 04C5 と 05CA の両方を見る**。iX2500 の PID は未確認。

### 14.2 ScanSnap

- TWAIN にも ISIS にも非対応で ScanSnap Home 専用。TWAIN/ISIS アプリのスキャナ一覧には出ない [二次][73]。→ Image クラス・WIA 前提の検出では見えない可能性（WIA 対応の記述は見つからず未確認）。
- ScanSnap Home（PC）対応機: iX2500、iX2400、iX1600、iX1400、iX1300、iX110、iX100、SV600、S1300i、S1100。**iX1500・iX500 は表に無い** [確認][74]。iX500 は 2024-03-31 で修理・ソフトサポート終了 [二次]。
- ScanSnap Manager はサポートとソフト提供を 2024-11-07 に終了 [確認][75]。S1500・S500 は ScanSnap Home 対象外 → Windows 11 で公式サポートなし [確認][74][75]。
- ARM: ScanSnap Home の ARM 対応は iX2500/iX2400/iX1600/iX1400/iX1300/iX110/iX100。ARM 版 Windows 10 では不可 [確認][74]。
- ネットワーク（iX）: 独自方式。ScanSnap の電源投入を「起動通知」として ScanSnap Home が受け取り、登録できる PC は 1 台。AP 接続とダイレクト接続がある [確認][76]。ScanSnap Home 2.xx のファイアウォール許可ポート: **TCP 52217（取得）、53220（起動通知・変更可）、55265（Scan ボタン通知、使用中なら 55266〜55274）、445（ネットワークフォルダ保存）** [確認][30]。3.x のポートは未確認。eSCL / WSD 対応は未確認。
- 配布: https://www.pfu.ricoh.com/scansnap/dl/ [確認（200 応答）]。

### 14.3 fi / SP

- PaperStream IP（TWAIN / ISIS）。対応 OS は Windows 11、Windows 10（32/64bit）、Server 2016〜2025。対応機に fi-7300NX、fi-8950/8930/8820/8700/8700S/8600/8290/8270/8250/8190/8170/8150/8040、SP-2240、SP-1425（SP-1425 は「PaperStream IP for SP Series」）[確認][77]。WIA の有無は未確認。
- ARM: Windows 11 のみ。対応は fi-8190/8290/8170/8270/8040 で、**PaperStream IP（TWAIN/32bit 版）だけ**（ISIS・TWAIN x64 は対象外）[確認][77]。
- fi-7300NX は PaperStream NX Manager（サーバー）と組む PC レス運用。IPv4・TCP・UDP・ICMP・DHCP・HTTP/HTTPS・DNS、IPv6 非対応 [二次][78]。fi-8xxx の有線 LAN は Network Setup Tool for fi Series で設定 [二次][79]。探索方式・ポートは未確認。
- 配布: https://www.pfu.ricoh.com/fi/dl/ → https://www.pfu.ricoh.com/fisp/dl/ [確認（200 応答）]。
- sane: fujitsu（fi、iX500/1500/1600/1300 を「USB WiFi」と記載、S1500/S500。N1800/N7100/fi-6010N は unsupported）、epjitsu（S1300/S1300i/S1100/S300/fi-60F/65F/70F）[確認][36]。

## 15. Canon imageFORMULA DR（キヤノン電子）

- VID: 現行機は **`1083`（Canon Electronics）**（DR-C225/C130/M160/G1100/P-215 など 49 件）、旧機（DR-2050C/2580C/5010C/6080/7580/9080C、CR-180 など）は `04A9` [確認][36][72]。**1083 と 04A9 の両方を見る**。
- ドライバ: canon.jp の対応 OS 表は ISIS/TWAIN のみ（WIA の記述なし）[確認][80]。Canon Asia の DR-C230 ページは「ISIS / TWAIN / WIA 準拠」、V1.1.11801.30001 SP5（2024-12）、Windows 11/10/Server 2016–2022 [確認][81]。地域で WIA の表記が割れる。
- ARM: canon.jp は原則対象外、例外は DR-C350/C340（DR-C300 Series ドライバ V.1.0.12506.9001SP2）と DR-C225II [確認][80]。DR-S350NW は V.1.0.12406.20001 SP3 で Windows on ARM 対応 [確認][82]。
- DR-S150（ネットワーク機）: USB3.2 Gen1・無線 LAN（802.11b/g/n）・有線 LAN（1000BASE-T）。ISIS/TWAIN、CaptureOnTouch V.4.2.3019 以降推奨。Chrome OS・Android も対応 OS に含む [確認][83]。Mopria / eSCL の明記は canon.jp に無し（米国ページに「Mopria Scan」の記述があるとの検索要約のみ）[二次]。探索方式・ポートは未確認。
- 配布: ドライバ https://canon.jp/support/software?gr=6、ソフト https://canon.jp/biz/product/office-device/imageformula/software [確認]。
- sane: canon_dr（DR-C225 basic、DR-M260 untested。DR-C230 / DR-S150 は記載なし）[確認][36]。

## 16. Epson DS / ES / GT / Perfection

- ソフト: Epson Scan 2、Document Capture Pro、EpsonNet Config（DS-900WN の FAQ）[確認][84]。
- ARM: Windows 11 24H2 以降が必要。DS-785W・DS-530X は TWAIN・ISIS とも ARM 完全対応（2026-06-26 の記事）。WIA の言及なし [確認][85]。ドライバが無い場合、ARM 版 Windows 11 は同一ネットワークのスキャナに汎用ドライバを自動導入（基本スキャンのみ、ネットワーク必須）[確認][86]。
- ネットワーク: epsonds は `_scanner._tcp` → TCP 1865（ESC/I-2）[確認][15]。ES-580W は eSCL 非対応・WSD 対応（既定無効）[確認][1]。DS-xxxWN の eSCL / AirPrint は未確認（マニュアルに「Setting Up AirPrint」のページはあるが 403 で読めず）。
- SNMP: DS-860 + ネットワークインターフェースユニットの実機値（scan-protocols.md 5）[確認][16]。
- USB PID: DS-530II=0182、DS-570WII=0186、ES-580W=017f、DS-1630=015c、DS-70=0160 ほか（VID 04B8）[確認][36]。

## 17. Brother ADS

- ドライバ: ADS-2700W は TWAIN と WIA [二次][87]。ISIS は ADS-3600W 向けの記載のみ確認、ADS-2700W は未確認。
- 使用ポート（ADS-4300N/4700W/4900W マニュアル）: ネットワークスキャン **TCP 5566**、iPrint&Scan のネットワークスキャン **TCP 54921**、BRAdmin Light UDP 161。Windows のトラブル対処で UDP 54925 の許可を案内 [確認][27]。
- eSCL / WSD: ADS-2700W は WSD のみ、ADS-4300N は両対応 [確認][1]。
- USB: VID 04F9、ADS-2700W=03fd。ADS-1700W / 4700W の PID は usb.ids に無し [確認][72]。
- ARM: ADS-4700W は Windows 11 Arm 対応表で注記扱い、USB 接続では Brother のスキャナドライバも iPrint&Scan も使えない [二次（本文取得できず）][88]。
- sane: 専用バックエンドなし（brscan は sane 外）。genesys が DSmobile 600 のみ [確認][36]。

## 18. Panasonic KV-S / Kodak Alaris / Plustek / Avision / Visioneer / Canon CanoScan LiDE

| メーカー | 要点 | 確度 |
|---|---|---|
| Panasonic KV-S | VID 04DA（KV-S1025C=1006、KV-S2048C=1009、KV-S4085C=100c）[36][72]。ソフト一覧は Image Capture Plus・Device Driver・TWAIN・ISIS・User Utility（WIA・ARM の記載なし）。Scanner Software Download Tool は Windows 7〜11（11 は 64bit）[89]。KV-S1058Y はソフトサポート 2021-10-31 終了 [二次][90]、eSCL 非対応・WSD 対応 [1]。ネットワーク機 KV-S1057C-N2 / KV-S1027C-N2 [二次][91]。sane は kvs1025/kvs20xx/kvs40xx（unmaintained）。日本のスキャナ事業の現状は未確認 | 確認 / 二次 |
| Kodak Alaris | 旧 Kodak 機は VID 040A（確認）[72]、Alaris 世代（S2040/S2050/S2070/S3000）は Windows の HWID が VID_29CC（usb.ids に無し、二次）[92]。S2000w 系に TWAIN 19.8・ISIS・WIA 11.8、S2000f/S3000 は Windows 10/11 x64 のみ [二次]。S2000w の Connect Scanner 接続は所有者 PC 1 台 [二次]。2025 年も新製品を出し事業継続 [二次][93]。日本: https://www.kodakalaris.com/ja/scanners [確認（200 応答）]。ネットワーク探索・ARM は未確認。注意: usb.ids の `0620 Alaris, Inc.` は別会社 | 確認 / 二次 |
| Plustek | VID 07B3。sane は plustek（OpticPro）・genesys（OpticFilm/OpticBook）[36]。ソフト PlustekCapture / DocAction、ネットワークスキャナのカテゴリあり [二次][94]。日本サイト https://plustek.com/jpn/。ドライバ方式・ARM は未確認 | 確認 / 二次 |
| Avision | VID 0638。sane avision（HP ScanJet Pro 3000 s2、Visioneer、Kodak i30〜i80、fi-4010CU/fi-5015C の OEM 機を含む）[36]。AN 系ネットワーク機は TWAIN/ISIS、Button Manager / AVScan X、Virtual Scanner Link で探索（別セグメントは IP 手入力）[二次][95]。WIA・eSCL・ARM・日本ページは未確認 | 確認 / 二次 |
| Visioneer（Xerox ブランド含む） | VID 04A7。usb.ids に「Xerox DocuMate 510/520/250/252/262」が 04A7 で載る [確認][72]。DriverPLUS は TWAIN 2.x と WIA、画像処理 Acuity [二次][96]。xeroxscanners.com は TWAIN / WIA / ISIS / OneTouch 4.x（Windows 11/10/8/7、ISIS は別配布）[二次][97]。ARM は未確認 | 確認 / 二次 |
| Canon CanoScan LiDE | VID 04A9。旧機（LiDE 35〜220、700F など）は sane genesys、**LiDE 300（PID 1913）・LiDE 400（1912）は pixma** [確認][36]。LiDE 300/400 は USB 専用だが IPP-over-USB 経由で eSCL が使える [確認][1] → Windows の eSCL/IPP-USB 系の受信箱ドライバで扱える可能性（未検証）。Windows 11 の公式ドライバが無い: LiDE 25、LiDE 210、LiDE 500F。LiDE 400 は ARM64 ドライバなし [二次][98]。64bit ドライバが無い機種の公式一覧は未確認 | 確認 / 二次 |

---

## 19. USB VID 一覧（usb.ids 2026.06.26 [72]）

| VID | usb.ids の表記 | 該当 |
|---|---|---|
| 04B8 | Seiko Epson Corp. | Epson 全般 |
| 04A9 | Canon, Inc. | PIXMA・Satera・CanoScan LiDE・旧 DR |
| 1083 | Canon Electronics, Inc. | 現行 imageFORMULA DR/P |
| 04C5 | Fujitsu, Ltd | fi・ScanSnap（従来機） |
| 05CA | Ricoh Co., Ltd | リコー複合機と、リコー移行後の PFU 新機種 |
| 04F9 | Brother Industries, Ltd | DCP/MFC・ADS |
| 03F0 | HP, Inc | 複合機・ScanJet |
| 07B3 | Plustek, Inc. | Plustek |
| 0638 | Avision, Inc. | Avision（OEM 多数） |
| 04A7 | Visioneer | Visioneer・Xerox DocuMate |
| 0924 | Xerox | Xerox 複合機 |
| 040A | Kodak Co. | 旧 Kodak i 系 |
| 29CC | （usb.ids に無し） | Kodak Alaris（二次）[92] |
| 04DA | Panasonic (Matsushita) | KV-S |

VID だけでは複合機かスキャナ専用機か決まらない（Epson・Canon・Brother・HP・Ricoh は両方）。PID と USB のインターフェース構成（07 があれば複合機の印刷部）で見分ける（scan-protocols.md 7）。

---

## 未確認（次回の調査対象）

1. 各社の eSCL 既定ポート（HP 8080 は 1 例、Kyocera 9095 が広告値か手動設定例か）。
2. Epson Scan 2 / Brother iPrint&Scan の日本の配布ページ URL、Kyocera / Ricoh / Konica Minolta / Toshiba の日本のドライバ配布ページ。
3. 日本語の「24H2 で複合機の SMB 送信不可」FAQ（Brother / Ricoh / Kyocera / FUJIFILM 複合機 / Konica Minolta）。見つかったのは Canon（一般向け）、FUJIFILM（ホットフォルダー、複合機は対象外）、Sharp（24H2 の明記なし）のみ。
4. HP の SOAP-HT / LEDM / eSCL の世代の年代、HP Scan の終了時期。
5. Canon の BJNP/MFNP 廃止の境目の機種・年、Satera の OAuth 対応。
6. Brother の SMB 対応版、eSCL 対応が始まった世代。
7. Ricoh / Kyocera / Konica Minolta / Toshiba / FUJIFILM の eSCL 対応範囲。Mopria のスキャン認定機種リストは未参照。
8. Toshiba・Xerox・Lexmark・OKI・Epson ビジネス機の SMB 署名対応。
9. RISO / Muratec / Panasonic 複合機の全項目、NEC のスキャン方式。
10. ScanSnap Home 3.x のポート、ScanSnap iX の eSCL/WSD・WIA、iX2500 の PID。
11. fi-7300NX / fi-8xxx の LAN 探索方式とポート、PaperStream IP の WIA。
12. DR-S150 の eSCL/Mopria の一次確認、探索方式・SNMP。
13. Epson DS-xxxWN の eSCL/AirPrint、Brother ADS の ISIS 対応機種・ARM 表本文。
14. Kodak Alaris VID 29CC の一次資料、ネットワーク探索、ARM。
15. スキャナ専用ネットワーク機（ScanSnap iX・fi-7300NX・ADS・DS-xxxWN）の SNMP sysDescr。
16. CanoScan LiDE で 64bit ドライバが無い機種の公式一覧。

## 出典

1. sane-airscan README（動作確認表、2026-11-25 取得）— https://github.com/alexpevzner/sane-airscan/blob/master/README.md
2. sane-airscan airscan-escl.c（機種別の対処）— https://github.com/alexpevzner/sane-airscan/blob/master/airscan-escl.c
3. sane-pixma(5) — https://manpages.debian.org/testing/libsane-common/sane-pixma.5.en.html
4. Canon Satera オンラインマニュアル（AirPrint が使えない）— https://oip.manual.canon/USRMA-7881-zz-SSM-270-jaJP/contents/devu-trb-nw-no_aap.html
5. Canon オンラインマニュアル（WSD スキャン設定）— https://oip.manual.canon/USRMA-0078-zz-CS-enUS/contents/1T0001882468.html
6. Epson, What are the port numbers for Epson network printers? — https://epson.com/faq/SPT_C11CK18201~faq-0000525-shared
7. キヤノン, IJ Scan Utility の脆弱性対応（2026-02-26）— https://canon.jp/support/support-info/260226vulnerability-response
8. キヤノン, MF Scan Utility Ver.1.21.0.2 — https://canon.jp/support/software/os/select/color-ir/winmfscanutilityv12102
8b. キヤノン, Color Network ScanGear 2 — https://canon.jp/support/software/os/select/ir/win-cnsg2-v231-1
9. Brother オンラインユーザーズガイド（ポート UDP 54925/54926）— https://support.brother.com/g/s/id/htmldoc/mfc/mfcl8395cdw/use/html/GUID-9BE6EB6D-E57E-4E81-A2E4-2E4205064410_1.html
9b. 同 日本語版 — https://support.brother.co.jp/j/s/support/html/mfcl3780cdw_jpn/doc/html/GUID-9BE6EB6D-E57E-4E81-A2E4-2E4205064410_1.html
10. キヤノン法人向け, Windows 11 24H2 で共有フォルダーに接続できない（2025-02-07）— https://canon.jp/biz/solution/smb/info/re-250207
11. Canon USA Community, iR-ADV C5250 no longer scans to SMB after NTLMv2 only — https://community.usa.canon.com/t5/Production-Printing/iR-ADV-C5250-no-longer-scans-to-SMB-after-NTLMv2-only-is/m-p/428805
12. Launchpad hplip bug 1811504 comment 7（HP M28w）— https://answers.launchpad.net/ubuntu/+source/hplip/+bug/1811504/comments/7
13. HPLIP 3.22.10 io/hpmud/hpmud.h・data/models/models.dat — https://sources.debian.org/src/hplip/3.22.10+dfsg0-2/io/hpmud/hpmud.h , https://sources.debian.org/src/hplip/3.22.10+dfsg0-2/data/models/models.dat
14. キヤノン FAQ（iR-ADV の OAuth 2.0）— https://faq.canon.jp/app/answers/detail/a_id/104800/ 、関連 https://faq.canon.jp/app/answers/detail/a_id/103358/ , https://faq.canon.jp/app/answers/detail/a_id/103523/
15. sane-backends backend/epsonds-net.c・epsonds.c・epson2_net.c — https://gitlab.com/sane-project/backends/-/blob/master/backend/epsonds-net.c , https://gitlab.com/sane-project/backends/-/blob/master/backend/epson2_net.c
16. LibreNMS tests/snmpsim（epson-scanner_ds-860 / epson / ricoh_mpc3002 / sharp_mxm266nv / konica_c250i）— https://github.com/librenms/librenms/tree/master/tests/snmpsim
17. Ricoh IM 7000/8000/9000 マニュアル（TWAIN）— https://support.ricoh.com/services/device/ccmanual/IM_7000_8000_9000/en-GB/scanner/int/twain.htm
18. Epson, Epson ScanSmart Downloads — https://epson.com/support/epson-scansmart-downloads
19. エプソン 日本語マニュアル NPD7061 — https://www2.epson.jp/support/manual/NPD7061_02.PDF
20. エプソン 日本語マニュアル NPD7717（OAuth 2.0）— https://www2.epson.jp/support/manual/NPD7717-02-UG-JA.PDF
21. Brother USA, ControlCenter4 — https://www.brother-usa.com/cc4
22. Brother, Scan to Network（SMB）— https://support.brother.com/g/s/id/smb/stn/stn-a-scan.html
23. ブラザー 日本語マニュアル（CIFS 認証）— https://support.brother.co.jp/j/s/support/html/mfc9340cdw_jp/doc/html/sug/5300.htm
24. Brother USA FAQ 187053（24H2）— https://help.brother-usa.com/app/answers/detail/a_id/187053/
25. Brother FAQ faq00100853（Exchange Online OAuth）・OAuth 対応表 — https://support.brother.com/g/b/faqend.aspx?c=gb&lang=en&prod=mfcl3740cdw_eu&faqid=faq00100853_000 , https://support.brother.com/g/b/oscontents.aspx?c=gb&lang=en&ossid=42
26. Brother FAQ faq00100772（Gmail）— https://support.brother.com/g/b/faqend.aspx?c=us&lang=en&prod=dcpj140w_all&faqid=faq00100772_000
27. Brother ADS-4300N/4700W/4900W オンラインユーザーズガイド（使用ポート）— https://support.brother.com/g/s/id/htmldoc/ads/cv_ads4300n/use/html/GUID-78664BF7-D3F6-4C09-9086-31437E12EEBF_185.html
28. OpenPrinting ipp-usb ipp-usb-quirks（HP.conf / Pantum.conf / Xerox.conf）— https://github.com/OpenPrinting/ipp-usb/tree/master/ipp-usb-quirks
29. HP サポート c05500735（Webscan）— https://support.hp.com/id-en/document/c05500735
29b. HP Community（Scan to computer disabled, OfficeJet 8030）— https://h30434.www3.hp.com/t5/Printers-Archive-Read-Only/Scan-to-computer-disabled-OfficeJet-8030/td-p/8135890
30. PFU, ScanSnap Home ヘルプ（ファイアウォール）— https://www.pfu.ricoh.com/imaging/downloads/manual/ss_webhelp/en/help/webhelp/topic/refer_firewall.html
31. 日本 HP FAQ（HP Smart の入手先）— https://jp.ext.hp.com/v-ivr/faq/cons_printer/scan/01/
32. 日本 HP FAQ（HP Scan）— https://jp.ext.hp.com/v-ivr/faq/cons_printer/scan/03/
33. HP Community（Scan to Network Folder と SMB1）— https://h30434.www3.hp.com/t5/Scanning-Faxing-Copying/Scan-to-Network-Folder-does-not-work-without-enabling-SMB-1/m-p/7157812
34. HP, Setting Up Scan To Email OAuth v2.0（販売店掲載 PDF）— https://www.loffler.com/hubfs/Microsoft%20365%20Training/HP%20Setting%20Up%20Scan%20To%20Email%20OAuth%20v2.0%20Authentication.pdf
35. HP 文書（LaserJet Pro MFP と OAuth 2.0）— https://kaas.hpcloud.hp.com/pdf-public/pdf_14857364_en-US-1.pdf
36. sane-backends doc/descriptions/*.desc（fujitsu / epjitsu / canon_dr / epsonds / avision / genesys / pixma / kvs* / plustek / kodak）— https://gitlab.com/sane-project/backends/-/tree/master/doc/descriptions
37. HP, ScanJet Pro N4600 fnw1 製品ページ — https://www.hp.com/us-en/shop/pdp/hp-scanjet-pro-n4600-fnw1
38. Driver Fusion データベース（N4600 fnw1）— https://treexy.com/products/driver-fusion/database/imaging-and-cameras/hewlett-packard-hp/scanjet-pro-n4600-fnw1/
39. Ricoh IM C400SRF マニュアル（manualowl 掲載）— https://www.manualowl.com/m/Ricoh/IM-C400SRF/Manual/586338
40. Ricoh IM C530 マニュアル（SMB プロトコル）— https://support.ricoh.com/services/device/ccmanual/IM_C530-re/en-GB/act/int/smbprotocol.htm
41. ScanNetSecurity 2026-01-27（リコー告知の記事）— https://scan.netsecurity.ne.jp/article/2026/01/27/54481.html
42. sane-airscan(5) man page — https://manpages.ubuntu.com/manpages/noble/man5/sane-airscan.5.html
43. OpenPrinting go-mfp modeling/examples/Kyocera-ECOSYS-M2040dn.py — https://github.com/OpenPrinting/go-mfp/blob/master/modeling/examples/Kyocera-ECOSYS-M2040dn.py
44. Kyocera Australia, TWAIN scanning — https://kyoceradocumentsolutions.com.au/knowledge/twain-scanning
45. How-to guides for Kyocera printers, SMB support（第三者まとめ）— https://sites.google.com/view/howtoguidesforkyoceraprinters/smb-support
46. Kyocera Australia, Scan to email using a business Microsoft 365 account — https://kyoceradocumentsolutions.com.au/knowledge/scan-to-email-using-a-business-microsoft-365-account
47. 富士フイルムビジネスイノベーション FAQ（SMBv1 の旧機種）— https://www.fujifilm.com/fb/ja/support/callcenter/ccfaq/ccfaq0093
48. 富士フイルムビジネスイノベーション, Windows 11 24H2 とホットフォルダー（2025-07-18）— https://www.fujifilm.com/fb/ja/support/defacto/notes/20250718-win11-hf
49. 富士フイルムビジネスイノベーション, DocuWorks の案内 — https://www.fujifilm.com/fb/ja/support/software/document-management/docuworks/info/dw91/039
50. 富士フイルムビジネスイノベーション, Exchange Online の基本認証廃止への対応（2025-02-21）— https://www.fujifilm.com/fb/company/news/notice/2025/0221_announce.html
51. 富士フイルムビジネスイノベーション, Network Scanner Utility 3 — https://fujifilm.com/fb/download/apeos/c7070/win11_64e/nsu3
52. シャープ FAQ 01633（ネットワークスキャナーツール Lite）— https://jp.sharp/business/print/support/faq/answer/faq01633.html
53. シャープ, ネットワークスキャナーツール Lite Ver.2.0 — https://jp.sharp/business/print/information/note_nstlite_20181227.html
54. シャープ FAQ No.02282 — https://global.sharp/restricted/print/faqs/search/detail/2282/index.html?region=12&view=1&lang=1
55. シャープ FAQ No.02280 — https://jp.sharp/business/print/support/faq/answer/faq02280.html
56. シャープ, Exchange Online の基本認証停止について（2025-10）— https://jp.sharp/business/print/information/info_mso-basic-authentication_2025-10.html
57. Konica Minolta bizhub 367/287/227 マニュアル（SMB 署名）— https://manuals.konicaminolta.eu/bizhub-367-287-227/EN/contents/opkey_638_S.html
58. Konica Minolta Asia FAQ（Scan to SMB）— https://assist.plus.konicaminolta.asia/?p=768
59. Konica Minolta bizhub 751i マニュアル（TWAIN）— https://manuals.konicaminolta.eu/bizhub-751i/EN/contents/AF_10_02_02.html
60. Konica Minolta APAC ユーティリティ — https://www.btapac.konicaminolta.com/utilities/index.html
61. Konica Minolta, OAuth2.0 support notice for SMTP authentication（PDF）— https://www.konicaminolta.com/global-en/security/notices/pdf/OAuth2.0_support_notice_for_SMTP_authentication.pdf
62. CopyTechNet（Toshiba と 24H2）— https://www.copytechnet.com/forum/technical-forums/copier-technical-discussion/toshiba/1588146-windows-11-update-24h2-breaking-scan-to-fileshare
63. Xerox, TWAIN/WIA Scan Driver Installer — https://support.xerox.com/en-us/content/157395
64. Lexmark ユーザーガイド（コンピュータへのスキャン）— https://publications.lexmark.com/publications/lexmark_hardware/CX421_CX522_CX622_CX625_MC2325_MC2425_MC2535_MC2640_XC2235_XC4240/UG/html/en/scanning-to-computer-topic.html
65. OKI, ActKey（ドイツ）— https://www.oki.com/de/printing/support/drivers-and-utilities/colour-multifunction/09006252/
66. OKI 日本, MC361DN ドライバ — https://www.oki.com/jp/printing/support/drivers-and-utilities/colormfp/MC361DN
67. HP サポート c05587875（Samsung Easy Document Creator）— https://support.hp.com/gb-en/document/c05587875
68. Pantum M6200 マニュアル（manualslib 掲載）— https://www.manualslib.com/manual/1145793/Pantum-M6200.html?page=96
69. NEC MultiWriter 600F — https://jpn.nec.com/printer/laser/mfp/600f/
70. NEC プリンタの歩み — https://jpn.nec.com/printer/laser/history.html
71. PFU ニュース 2023-01-24（リコーブランド化）— https://www.pfu.ricoh.com/news/2023/news230124.html
72. linux-usb.org usb.ids（Version 2026.06.26）— http://www.linux-usb.org/usb.ids
73. ScanSnap FAQ（TWAIN/ISIS 非対応）— https://scansnap-faq.pfu.ricoh.com/hc/en-us/articles/27610858674713-Does-the-ScanSnap-Series-support-TWAIN-or-ISIS
74. PFU, ScanSnap Home 動作環境 — https://www.pfu.ricoh.com/scansnap/software/sshome/requirement.html
75. PFU, ScanSnap OS 対応状況 — https://www.pfu.ricoh.com/scansnap/dl/os.html
76. PFU, ScanSnap Home ヘルプ（Wi-Fi で PC と接続）— https://www.pfu.ricoh.com/imaging/downloads/manual/ss_webhelp/en/help/webhelp/topic/tb_wifi_pc.html
77. PFU, PaperStream IP 動作環境 — https://www.pfu.ricoh.com/fi/software/paperstream-ip/environment.html
78. PFU, PaperStream NX Manager 動作環境 — https://www.pfu.ricoh.com/fi/software/nxmanager/environment.html
79. PFU, Network Setup Tool for fi Series 更新履歴（PDF）— https://www.pfu.ricoh.com/fi/dl/setup/history/w-nwsetup-dl-history.pdf
80. キヤノン, imageFORMULA 対応 OS — https://canon.jp/biz/product/office-device/imageformula/os
81. Canon Asia, DR-C230 ドライバ — https://asia.canon/en/support/0100979818?model=DR-C230
82. Canon Asia, DR-S350NW ドライバ — https://asia.canon/en/support/0101234805?model=DR-S350NW
83. キヤノン, DR-S150 仕様 — https://canon.jp/biz/product/office-device/imageformula/lineup/dr-s150/spec
84. Epson FAQ（DS-800WN/900WN）— https://epson.com/faq/SPT_B11B276201~faq-0000bfb-ds800wn_900wn
85. Epson blog, Why your next scanner better speak ARM（2026-06-26）— https://blog.epson.com/why-your-next-scanner-better-speak-arm/
86. Epson UK FAQ KA-01734 — https://www.epson.co.uk/en_GB/faq/KA-01734
87. Brother UK, Scanning solutions drivers — https://brother.co.uk/business-solutions/scanning-solutions/drivers
88. Brother, Windows 11 Arm 対応表 — https://support.brother.com/g/b/midlink.aspx?lang=en&ossid=48
89. Panasonic, スキャナソフトウェアダウンロード — https://docs.connect.panasonic.com/pcc/support/scanner/webdl.html
90. Panasonic, KV-S1058Y — https://docs.connect.panasonic.com/pcc/support/scanner/s1058/index.html
91. Panasonic ニュース 2017-08-28 — https://news.panasonic.com/jp/press/jn170828-4
92. DriverMax（Alaris S2070, USB VID_29CC）— https://www.drivermax.com/Alaris-S2070-Scanner-Kodak-Alaris-Inc_USB-VID-29cc-PID-101A-3_1_0_0-2019-05-29-4445362-driver.htm
93. Kodak Alaris newsroom 2025 — https://www.kodakalaris.com/en/about-us/newsroom/2025/kodak-alaris-expands-capabilities-its-popular-scanner-series
94. Plustek 日本 — https://plustek.com/jp/
95. Avision（AN 系ネットワークスキャナ）— https://www.avision.com/en/?p=7840
96. Visioneer DriverPLUS — https://www.visioneer.com/?p=5946
97. Xerox Scanners, drivers（DocuMate）— https://www.xeroxscanners.com/en/us/products/drivers.asp?PN=XDPS
98. Canon USA Community（LiDE 25 と Windows 11）・Microsoft Q&A — https://community.usa.canon.com/t5/Scanners/CanoScan-LiDE-25-Windows-11-Driver-Availability/m-p/437689 , https://learn.microsoft.com/en-us/answers/a/12219451
