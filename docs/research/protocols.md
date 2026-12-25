# 共通プロトコル調査（探索・印刷・識別）

- 調査日: 2026-11-23
- 情報の断面: RFC・PWG 仕様は記載の版（最新は PWG 5100.14-2020 / Bonjour Printing 1.2.1 (2015)）。Microsoft のドライバ方針は 2025-05-09 改訂版（ページ更新 2025-07-18）。CUPS・sane-backends・ipp-usb・LibreNMS・foomatic-db は 2026-11-23 時点の master（foomatic-db の最終コミットは 2026-09-04）。
- 次回見直し目安: 2027-05-23（調査日から6か月）。特に「Windows の IPP クラスドライバ優先化（2026-07-01）」「サードパーティドライバ更新停止（2027-07-01）」の実施状況。

## 凡例

- 各記述末尾の `[番号]` は本文末「出典」の番号。
- **確認**: 出典の本文（ソースコード・仕様書・実機ダンプ）を今回直接読んで確認した。
- **二次**: フォーラム・第三者マニュアル掲載サイト・単一サンプルなど。傾向として扱う。
- **要再確認**: 一般に知られた仕様で出典 URL は付けたが、今回その本文を取得して読んではいない。
- **未確認**: 調べたが確かめられなかった。推測で埋めていない。

---

## 0. 全体像（どのポートで何が来るか）

| 用途 | プロトコル | 転送 | ポート / 宛先 | 備考 |
|---|---|---|---|---|
| 探索 | mDNS / DNS-SD | UDP | 5353、224.0.0.251 / ff02::fb | IANA 登録「mdns」確認 [21]。マルチキャストアドレスは RFC 6762 [要再確認][1] |
| 探索 | WS-Discovery | UDP | 3702、239.255.255.250 / ff02::c | IANA 登録「ws-discovery」確認 [21]。アドレスは WS-Discovery 仕様 [要再確認][8] |
| メタデータ | WSD（DPWS） | TCP/HTTP | ProbeMatch の XAddrs に書かれた URL（任意ポート） | 5357 は IANA「wsdapi」 [21] |
| 探索/管理 | SNMP | UDP | 161（trap 162） | [21] |
| 探索 | SSDP/UPnP | UDP | 1900、239.255.255.250 | IANA「ssdp」確認 [21] |
| 探索 | SLP | UDP | 427（svrloc）。SLPv1 224.0.1.22、HP 独自 224.0.1.60 | IANA で確認 [21][22] |
| 名前解決 | LLMNR / NetBIOS-NS | UDP | 5355 / 137 | Canon の管理ソフトが機器探索に使う [30] |
| 印刷 | IPP / IPPS | TCP/HTTP | 631 | IANA で ipp/ipps とも 631/tcp [21] |
| 印刷 | RAW（AppSocket/JetDirect） | TCP | 9100 | IANA「pdl-datastream」「hp-pdl-datastr」 [21] |
| 印刷 | LPR/LPD | TCP | 515 | RFC 1179 [確認][5] |
| 独自探索 | Canon BJNP/MFNP | UDP/TCP | 8610〜8614 | IANA 登録あり [21]、詳細は vendors/canon.md |
| 独自探索 | Epson ENPC | UDP | 3289 | IANA 登録者 SEIKO EPSON [21]、詳細は vendors/epson.md |
| 独自探索 | Zebra | UDP | 4201 | vendors/zebra.md |

---

## 1. mDNS / DNS-SD

### 1.1 サービス種別

| サービス種別 | 意味 | 根拠 |
|---|---|---|
| `_printer._tcp` | LPD（Bonjour 印刷仕様では「フラッグシップ」） | [確認][2] |
| `_ipp._tcp` | IPP | [確認][2] |
| `_ipps._tcp` | IPP over TLS | [確認][2] |
| `_pdl-datastream._tcp` | RAW 9100（仕様上の名称は Socket） | [確認][2] |
| `_print._sub._ipp._tcp` / `_print._sub._ipps._tcp` | IPP Everywhere 対応を示すサブタイプ | [確認][3] |
| `_universal._sub._ipp._tcp` | AirPrint 対応を示すサブタイプ | [二次] AirPrint 仕様は非公開（Apple MFi）。公開資料での確認は未確認 |
| `_uscan._tcp` / `_uscans._tcp` | eSCL（AirScan）スキャナ | ipp-usb が広告するサービス一覧に `_uscan._tcp` あり [確認][15]。`_uscans` は未確認 |
| `_http._tcp,_printer` | 内蔵 Web サーバをプリンタのサブタイプで広告 | [確認][2] |
| `_ipp-usb._tcp` | ipp-usb が USB 接続機を中継するときに広告 | [確認][15] |

**フラッグシップ規則**: IPP しか持たない機器でも `_printer._tcp` をポート 0 で登録して名前を「防衛」しなければならない（MUST）[確認][2]。→ モックは「`_printer._tcp` が port 0」のケースを作ること。アプリ側は port 0 の LPD を「LPD 非対応」と解釈する必要がある。

### 1.2 TXT レコードのキー

形式: 長さ 1 バイト + `key=value`（最大 255 バイト）。キーは大文字小文字を区別しない。値は最初の `=` 以降すべて。前後の空白や引用符も値の一部 [確認][2]。推奨サイズは Bonjour 仕様で 512 バイト以下 [確認][2]、IPP Everywhere では合計 400 バイト以下を推奨し、`rp` は先頭 400 バイト以内に必須。途中で切れた末尾の組は捨てる [確認][3]。

| キー | 意味 | 既定値 | 根拠 |
|---|---|---|---|
| `txtvers` | TXT の版。`1` | `1` | [確認][2][3] |
| `qtotal` | キュー数（LPD のみ意味あり） | `1` | [確認][2] |
| `rp` | キュー名またはリソースパス（先頭スラッシュなし）。IPP Everywhere は `ipp/print` か `ipp/print/<queue>` を推奨 | `""` | [確認][2][3] |
| `ty` | メーカー・機種名（IPP の printer-make-and-model） | `""` | [確認][2][3] |
| `product` | PostScript の Product 文字列。**丸括弧込み**（例 `(LaserWriter 12/640 PS)`） | `()` | [確認][2] |
| `pdl` | 対応 MIME 型のカンマ区切り。末尾カンマ禁止。`application/octet-stream` を載せてはならない（IPP Everywhere） | Bonjour: `application/postscript` / IPP Everywhere: `""` | [確認][2][3] |
| `adminurl` | 管理画面 URL | `""` | [確認][2][3] |
| `note` | 設置場所（printer-location） | `""` | [確認][2][3] |
| `priority` | 0（最優先）〜99 | `50` | [確認][2][3] |
| `usb_MFG` / `usb_MDL` / `usb_CMD` | 1284 Device ID の MFG/MDL/CMD。Device ID を持つなら USB 非対応機でも MUST | `""` | [確認][2] |
| `UUID` | printer-uuid（`urn:uuid:` を除く） | `""` | [確認][2][3] |
| `DUUID` | device-uuid | `""` | [確認][3] |
| `air` | 認証種別 `none` / `certificate` / `username,password` / `negotiate` / `oauth` | `none` | [確認][2][3] |
| `TLS` | 最高 TLS 版（`1.2` など）。IPPS 対応機は必須 | `none` | [確認][3] |
| `Color` `Duplex` `Copies` `Collate` `Bind` `Punch` `Sort` `Staple` `PaperCustom` | `T` / `F` / `U` | `U` | [確認][2][3] |
| `PaperMax` | `<legal-A4` / `legal-A4` / `isoC-A2` / `>isoC-A2` | `legal-A4` | [確認][3] |
| `Transparent` `Binary` `TBCP` | LPD/Socket 向けの能力（T/F） | `F` | [確認][2] |
| `kind` | `document,envelope,photo,postcard,label,receipt,roll,disc,large-format` | — | [確認][2] |
| `Fax` `Scan` | 複合機の機能 | — | 実機ダンプに出現 [二次][24] |
| `URF` | AirPrint の Apple Raster 能力（例 `SRGB24,W8,CP1,IS1-4,MT1-3-4-5-8-11,OB10,PQ4-5,RS600,DM1`） | — | 実機ダンプ [二次][24][25]。各トークンの正式な意味は AirPrint 仕様（非公開）のため未確認 |
| `mopria-certified` | Mopria 認証版（例 `1.3`） | — | 実機ダンプ [二次][24] |
| `print_wfds` | Wi-Fi Direct Services 印刷 | — | 実機ダンプ [二次][24]。意味の公式定義は未確認 |
| `rfo` | IPP FaxOut のパス（例 `ipp/faxout`） | — | 実機ダンプ [二次][24] |

### 1.3 実機の TXT 例（モックの雛形に使える）

Brother HL-3170CDW（ホスト名 `BRN001BA9E3811F.local`）は同じ TXT をサービスごとに `priority` と `rp` だけ変えて出している: `_ipp` は priority=25・rp=`ipp/printer`、`_printer` は priority=50・rp=`duerqxesz5090`、`_pdl-datastream` は priority=75・rp なし。`ty=Brother HL-3170CDW series`、`product=(Brother HL-3170CDW series)`、`usb_CMD=PJL,PCL,PCLXL,URF`、`pdl=application/octet-stream,image/urf` [二次・単一サンプル][25]。

Canon MF741C/743C: `rp=ipp/print`、`ty=Canon MF741C/743C`、`product=(CNMF741C/743C)`、`usb_MDL=MF741C/743C`、`usb_CMD=LIPSLX,CPCA`、`priority=10`、`mopria-certified=1.3`、`rfo=ipp/faxout`、`pdl=application/octet-stream,image/urf,image/pwg-raster,image/jpeg,application/pdf`、`adminurl=http://Canoncd62b0.local:80/airprint.html` [二次][24]。

注意点:
- `product` は機種名そのものとは限らない（Canon は `CN` 接頭辞付きの PPD 名）[24]。
- `ty` と `usb_MDL` が一致しない（Canon LBP712C: `ty=Canon LBP712C`、`usb_MDL=LBP712C UFR II`）[二次][26]。
- Brother の IPP は `ipp/print` ではなく `ipp/printer` の例がある [25]。リソースパスを決め打ちしないこと。
- `pdl` に `application/octet-stream` を載せる実機が多い（IPP Everywhere では MUST NOT だが実在する）[24][25]。
- CUPS が共有したプリンタも `_ipp._tcp` で見える（`rp=printers/<名前>`、`ty` にドライバ名が付く）[25]。実機と CUPS 共有を区別する必要がある。
- HPLIP は `ty` の有無や行の順序で検出に失敗した報告がある。`ty` が無い HP 機もある [二次][27]。

---

## 2. WS-Discovery と WSD Print

### 2.1 流れ

1. クライアントが UDP マルチキャスト 239.255.255.250:3702（IPv6 は ff02::c）へ SOAP の `Probe` を送る（Types に `wprt:PrintDeviceType` などを指定）[要再確認][8]。
2. 機器はユニキャストで `ProbeMatches` を返す。ProbeMatches は Probe への応答メッセージ（WS-Discovery 5.3 節）[確認][9]。
3. 機器は起動時に `Hello`、停止時に `Bye` をマルチキャストする。
4. クライアントは `XAddrs` の HTTP URL に WS-Transfer `Get` を送り、メタデータ（ThisModel / ThisDevice / Relationship）を受け取る [要再確認][10]。

### 2.2 印刷機の型

Microsoft の Print Device Definition V1.0（2007-01-29）で、ターゲット名前空間は `http://schemas.microsoft.com/windows/2006/08/wdp/print`、型は `PrintDeviceType`。Hello の例 [確認][10]:

```xml
<wsdisco:Hello>
  <wsa:EndpointReference>
    <wsa:Address>uuid:D10000D1-ca45-5fee-a376-112233445555</wsa:Address>
  </wsa:EndpointReference>
  <wsdisco:Types>wsdp:Device wprt:PrintDeviceType</wsdisco:Types>
  <wsdisco:XAddrs>http://157.56.91.133:80/TestDevice</wsdisco:XAddrs>
  <wsdisco:MetadataVersion>1</wsdisco:MetadataVersion>
</wsdisco:Hello>
```

使われる名前空間（同資料内で確認）[10]:
- `wsdisco` = `http://schemas.xmlsoap.org/ws/2005/04/discovery`（Action は `.../discovery/Hello` 等、`wsa:To` は `urn:schemas-xmlsoap-org:ws:2005:04:discovery`）
- `wsa` = `http://schemas.xmlsoap.org/ws/2004/08/addressing`
- `wsdp` = `http://schemas.xmlsoap.org/ws/2006/02/devprof`（DPWS 2006/02）
- SOAP 1.2 `http://www.w3.org/2003/05/soap-envelope`

WS-Print の版: Vista で v1.0、Windows 8.1 で v1.2（`SupportsWSPrintV12`、`SetPrinterElements`）、Windows 10 で v2.0（`PrepareToPrint`、`CreatePrintJob2`、`GetPrintDeviceCapabilities` など）[確認][11]。

スキャナ側の Scan Device Definition もあるが、名前空間（`.../wdp/scan` と思われる）は今回未確認 [11]。

### 2.3 ポートの注意

- 5357/tcp は IANA 登録「wsdapi」（Windows の WSDAPI が使う）、5358 は「wsdapi-s」[確認][21]。
- Epson のポート表では WSD 制御が「プリンタ側 any → 相手側 5357」となっている（プリンタが PC の 5357 へ接続＝イベント通知方向）[確認][31]。
- プリンタのメタデータ URL のポートは機種依存で、XAddrs を必ず使うこと（Microsoft の例は 80）[10]。

### 2.4 モックで再現すべき点

- Probe に対する ProbeMatches は**ユニキャストで送信元ポートへ**返す。
- `Types` の接頭辞は応答側の xmlns 宣言に依存する。接頭辞名でなく「名前空間 URI + ローカル名」で照合すること。
- PnP-X の `pnpx:HardwareId` / `pnpx:CompatibleId` / `DeviceCategory` がメタデータに入る機種がある（Windows がドライバ照合に使う）— 名前空間と必須性は未確認。

---

## 3. SNMP

### 3.1 版と community

- CUPS の snmp バックエンドは **SNMPv1 だけ**を使い、既定 community は `public`、ブロードキャストで GET を投げる [確認][12]。
- Windows の Standard TCP/IP Port の SNMP 状態取得は、既定でデバイスインデックス 1 を使う（単一ポート機向け。マルチポートのプリントサーバーは 9100→1、9101→2…のように対応表がある）[二次][32]。community の既定値 `public` は Microsoft の公式記述を確認できず未確認。
- Windows のロゴ試験は、Standard TCP/IP Port Monitor が状態取得に使う Host Resources MIB と Printer MIB の最小部分、およびポート設定に使う Printer Port Monitor MIB 1.0 への対応を要求していた [確認][13]。
- SNMPv3 対応は機種・ファームウェア依存。各社の対応状況は vendors/ に記載（多くは未確認）。

### 3.2 主要 OID（CUPS の定義で確認）[12]

| 名前 | OID | 備考 |
|---|---|---|
| sysDescr | 1.3.6.1.2.1.1.1.0 | 各社の書式は vendors/ |
| sysObjectID | 1.3.6.1.2.1.1.2.0 | 企業番号（PEN）でメーカー判別 [20] |
| sysLocation | 1.3.6.1.2.1.1.6.0 | |
| hrDeviceType.1 | 1.3.6.1.2.1.25.3.2.1.2.1 | プリンタなら値は `1.3.6.1.2.1.25.3.1.5`（hrDevicePrinter）。LibreNMS の実機データで Brother/Canon/Dell/Epson/HP が該当 [確認][19]。Epson のスキャンサーバーは `.25.3.1.1` [19] |
| hrDeviceDescr.1 | 1.3.6.1.2.1.25.3.2.1.3.1 | 機種名が入ることが多い |
| hrPrinterStatus / DetectedErrorState | 1.3.6.1.2.1.25.3.5.1.1 / .2 | |
| prtGeneralPrinterName / SerialNumber | 1.3.6.1.2.1.43.5.1.1.16 / .17 | Printer MIB（RFC 3805）[要再確認][6] |
| prtMarkerSupplies* | 1.3.6.1.2.1.43.11.1.1.* | 消耗品 |
| prtInterpreterLangFamily | 1.3.6.1.2.1.43.15.1.1.2 | PDL 判定に使える |
| ppmPrinterIEEE1284DeviceId | 1.3.6.1.4.1.2699.1.2.1.2.1.1.3 | PWG Port Monitor MIB [確認][12] |
| ppmPortServiceNameOrURI | 1.3.6.1.4.1.2699.1.2.1.3.1.1.4 | `lpr:` で始まる値を CUPS は `lpd:` に直す [確認][12] |

### 3.3 各社 private MIB の 1284 Device ID / 製品名 OID

| メーカー | OID | 根拠 |
|---|---|---|
| HP | 1.3.6.1.4.1.11.2.3.9.1.1.7.0 | CUPS [確認][12]、実機値 [確認][19] |
| Brother | 1.3.6.1.4.1.2435.2.3.9.1.1.7.0（brieee1284id） | MIB [二次][33]、実機値 [確認][19] |
| Ricoh | 1.3.6.1.4.1.367.3.2.1.1.1.11.0 | CUPS [確認][12] |
| Lexmark | 1.3.6.1.4.1.641.2.1.2.1.3.1（Device ID）、…641.2.1.2.1.2.1（製品名） | CUPS [確認][12] |
| Dell（Lexmark OEM） | 1.3.6.1.4.1.674.10898.100.2.1.2.1.2.1（製品名） | CUPS [確認][12] |
| Xerox | 1.3.6.1.4.1.128.2.1.3.1.2.0（製品名、128 は Tektronix の PEN）、1.3.6.1.4.1.253.8.51.1.2.1.20.1（Device ID） | CUPS [確認][12]、実機値 [確認][19] |
| Epson | 1.3.6.1.4.1.1248.1.2.2.44.1.1.2.1.<コマンド> の独自方式（`di` で Device ID） | [二次][34] |

### 3.4 CUPS の探索手順（モックが受ける順番）[確認][12]

1. 全アドレスへ hrDeviceType.1 を v1 GET（ブロードキャスト）。
2. 応答した機器に、hrDeviceDescr.1・ppmPrinterIEEE1284DeviceId・ppmPortServiceNameOrURI・sysLocation・Lexmark 製品名×2・Lexmark Device ID・Ricoh Device ID・Xerox 製品名・HP Device ID を**1 OID ずつ別々のリクエストで**送る。
3. error-status 付き応答は DEVICE_TYPE 以外なら無視。
4. URI が得られなければ 9100、だめなら 515 に TCP 接続を試して `socket://` か `lpd://` を作る。

→ モックは「1 リクエスト 1 varbind」「存在しない OID には v1 の noSuchName(2)」を正しく返すこと。v1 で複数 varbind を投げて 1 つでも無いと全体がエラーになるため、本アプリも OID ごとに分けて投げるのが安全。

### 3.5 セキュリティ上の注意

古い HP JetDirect は管理パスワードを SNMP 変数に保持し、community を知っていれば誰でも読めた（CERT VU#377003）[二次][35]。本アプリは書き込み（SET）をしない・private 枝を無差別に walk しない方針が望ましい。

---

## 4. SSDP / UPnP

- M-SEARCH を 239.255.255.250:1900 へ送る（IANA「ssdp」1900 確認 [21]）。
- UPnP の印刷デバイス型 `urn:schemas-upnp-org:device:Printer:1`、サービス `PrintBasic` [要再確認][7]。特許文献に、プリンタの type タグとして「PrintBasic」を記述する例がある [二次][36]。
- 家庭用インクジェットの一部が SSDP に応答することはあるが、各社の現行機での実装状況は未確認。

## 5. SLP

- SLPv2（RFC 2608）の既定マルチキャストは 239.255.255.253 [要再確認][4]。SLPv1 の SVRLOC は 224.0.1.22、DA は 224.0.1.35（IANA で確認）[22]。
- **HP 独自**: HPLIP は SLPv1 の AttrRqst（version=1, function=6）を **224.0.1.60:427**（IANA 名「hp-device-disc」）へ送り、サービス `service:x-hpnp-discover:` を問い合わせる。応答の属性 `x-hp-p1`/`x-hp-p2`/`x-hp-p3`（ポートごとの機器情報）、`x-hp-num_port`、`x-hp-hn`（ホスト名）、`x-hp-ip`、`x-hp-mac`、`x-hp-prod_id` を正規表現で抜き出す [確認][37][22]。TCP/UDP 3329 も「hp-device-disc」で登録 [21]。
- Canon の複合機も SLP（UDP 427）を使う [確認][30]。

## 6. LLMNR / NetBIOS

- Canon の管理ソフトは機器探索に NetBIOS 名前解決（UDP 137）と LLMNR（5355）を使う [確認][30]。
- Epson は NetBIOS 137/138/139 を共有フォルダ・スキャン送信用に使う [確認][31]。
- Brother の既定 NetBIOS/ホスト名は `BRN` + MAC 末尾（例 `BRN001BA9E3811F`）[二次][25]。

---

## 7. IPP / IPPS

### 7.1 基本

- RFC 8011（IPP/1.1 モデル）、HTTP POST、`Content-Type: application/ipp`、ポート 631 [要再確認][14]（ポートは IANA で確認 [21]）。
- リクエスト形式: version（2 バイト。IPP Everywhere は 2.0）、operation-id（2 バイト）、request-id（4 バイト）、属性グループ（operation-attributes-tag 0x01 に attributes-charset・attributes-natural-language・printer-uri・requested-attributes）、end-of-attributes-tag 0x03 [要再確認][14]。
- IPP Everywhere の必須操作: Print-Job 0x0002、Validate-Job 0x0004、Create-Job 0x0005、Send-Document 0x0006、Cancel-Job 0x0008、Get-Job-Attributes 0x0009、Get-Jobs 0x000A、Get-Printer-Attributes 0x000B、Cancel-My-Jobs 0x0039、Close-Job 0x003B、Identify-Printer 0x003C [確認][3]。
- 必須文書形式: `image/pwg-raster` は MUST、`image/jpeg` はカラー機 MUST・モノクロ SHOULD、`application/pdf` は SHOULD [確認][3]。
- printer-uri は絶対 URI で返し、リンクローカルを含めてはならない（例 `ipp://hostname.local/ipp/print`）[確認][3]。

### 7.2 Get-Printer-Attributes で見る主要属性（IPP Everywhere Table 5 などから）

printer-make-and-model（= TXT ty）、printer-device-id（1284 Device ID）、printer-uuid、printer-uri-supported、uri-security-supported、uri-authentication-supported、document-format-supported、color-supported、sides-supported、media-supported / media-col-database / media-ready、printer-state / printer-state-reasons、printer-more-info（= adminurl）、printer-location（= note）、ipp-versions-supported、operations-supported、urf-supported（AirPrint）、pwg-raster-document-resolution-supported / -type-supported / -sheet-back、printer-firmware-* [確認（属性名の一部）][3]。

### 7.3 Mopria と Windows

- Windows 10 21H2 から、Mopria 準拠機はネットワーク・USB とも Microsoft IPP Class Driver で動く [確認][16]。
- 複合機は IPP で印刷、IPP Fax Out で FAX、スキャンは WS-Scan か eSCL。USB は IPP over USB モードのときのみで、スキャンは eSCL のみ [確認][16]。

### 7.4 IPP over USB（IPP-USB）

- USB インターフェース記述子が class 7 / subclass 1 / protocol 4 のものを IPP-USB として扱う（ipp-usb の実装で確認）[確認][38]。
- Linux の ipp-usb は機器ごとに localhost の 60000〜65535 番台へ HTTP を出し、`_ipp._tcp`・`_uscan._tcp` などを DNS-SD で広告、名前に「 (USB)」を付ける [確認][15]。
- 機種固有の癖（quirks）の実例: HP LaserJet MFP M28-M31 は keep-alive 必須、HP OfficeJet Pro 8730 は close 必須、HP Laser MFP 135a / 107a はブラックリスト、Pantum 全機は「壊れた IPP 応答の補正」、Canon SELPHY CP1500 は IPP status を無視、Brother QL-810W はインターフェース 1 本だけ使う、Xerox B205/B210/B215 は初期化時にハードリセット [確認][39]。

---

## 8. RAW 9100（AppSocket / JetDirect）

- TCP 9100 に PDL をそのまま流す。IANA では `pdl-datastream` と `hp-pdl-datastr` [確認][21]。
- マルチポートのプリントサーバーは 9100/9101/9102… をポートごとに割り当てる [二次][32]。
- 双方向: PJL（`@PJL INFO ID`、`@PJL USTATUS`）で機種や状態を返す機種がある（HP 系・PJL 対応機）。応答書式は機種依存で、今回は一次資料を確認していない [未確認]。
- CUPS は SNMP で URI が取れないとき 9100 → 515 の順に TCP 接続を試す [確認][12]。

## 9. LPR / LPD（RFC 1179）

- TCP 515。送信元ポートは 721〜731（RFC 上の要件。実機の多くは緩いが、未確認）[確認][5]。
- コマンド: 01 待機ジョブ印刷、02 ジョブ受信（サブコマンド 01 中止 / 02 制御ファイル `cfA` + 3 桁ジョブ番号 + ホスト名 / 03 データファイル `dfA`…）、03 短い状態、04 長い状態、05 ジョブ削除 [確認][5]。
- 制御ファイル: `H` ホスト（必須）、`P` ユーザー（必須）、`J` ジョブ名、`N` ファイル名、`l` 制御文字そのまま印刷、`f` テキスト印刷 など。大文字小文字を区別 [確認][5]。
- 「多くの LPD 対応機はキュー名に関係なく 515 で受け付ける」との記述あり [二次][40]。

### 9.1 各社の既定キュー名（詳細は vendors/）

| メーカー/機器 | キュー名 | 根拠 |
|---|---|---|
| HP JetDirect（内蔵） | `raw` `text` `auto` `binps`（外付けは `raw1`〜`raw3` など）。不明な名前は `raw1` 扱い | [二次][41] |
| Brother | `BINARY_P1` `TEXT_P1` `POSTSCRIPT_P1` `PCL_P1`、`BRN_xxxxxx_P1` | [二次][42] |
| Canon（imageRUNNER 等） | `lp`（ほか機種により SPOOL / DIRECT） | [確認][43] |
| Kyocera（プリントサーバー） | `lp1`〜`lp8` | [二次][44] |
| Lexmark MarkNet | `printer` `printer_cr`（ポート 2 は `printer2`…） | [二次][45] |
| Xerox DocuCentre / 富士ゼロックス | `lp`（古い機種の例） | [二次][45] |
| Brother の mDNS `_printer._tcp` の rp | `duerqxesz5090`（1 サンプル） | [二次][25] |

---

## 10. IEEE 1284 Device ID

### 10.1 書式

- `KEY:value;` の並び。キーは長形式と短形式がある: `MANUFACTURER`/`MFG`、`MODEL`/`MDL`、`COMMAND SET`/`CMD`、`CLASS`/`CLS`、`DESCRIPTION`/`DES`。CUPS は `MANUFACTURER` → `MFG`、`MODEL` → `MDL` の順で探す [確認][17]。
- USB/パラレルで取得すると先頭 2 バイトが長さ。仕様上は **MSB 先（ビッグエンディアン）かつ長さ 2 バイト自身を含む**。CUPS は、値が大きすぎるか 14 未満ならリトルエンディアンと見なして読み直す（実装を誤った機種への対処）。有効な最小長は 14 バイト [確認][17]。
- `CMD` の値の標準語彙は PWG 5107.2（1284 Device ID の Command Set）[二次][46]。

### 10.2 実例に見るばらつき（モックのテストケースに必須）

- 同じ HP でも `MFG:Hewlett-Packard`（古い機種・一部現行機）、`MFG:HP`、`MFG:hp` が混在 [確認][18][19]。
- 末尾に空白: `MFG:Lexmark ;`、`MFG:Lexmark International ;`、値の前に空白 `MFG: Lexmark International ;` [確認][18]。
- 長形式・空白入りキー: `MANUFACTURER:OKI DATA CORP;COMMAND SET:PJL,PCL,...;MODEL:B410;CLASS:PRINTER;DESCRIPTION:OKI B410;`、`MFG:Kyocera Mita;Model:...;COMMAND SET: POSTSCRIPT,PJL,PCL`（`Model` は大文字小文字混在、`: ` の後に空白）[確認][18]。
- 大文字の MFG: `MFG:CANON;CMD:MFNP1,MultiPASS 2.1;MDL:MF8000C Series;CLS:IMG;DES:Canon MF8000C Series;` [二次][29]。
- CLS がプリンタ以外: `CLS:IMAGE`（Canon スキャナ部）、`CLS:IMG` [二次][28][29]。
- Xerox は `; ` 区切りで空白入り: `MFG:Xerox; CMD:PCL, PJL, PostScript, XPS; MDL:AltaLink C8045; CLS:Printer; ...` [確認][19]。
- 独自拡張キーが多い: HP の `CID:HPLJPDLV1;MEM:...;LEDMDIS:USB#ff#04#01;IPP-E:...;eSCL:...;MCT:..;MCL:..;MCV:..;1284.4DL:...` [確認][19]、Epson の `FID`・`RID`・`DDS`・`ELG`・`SN` [二次][47]、Canon の `SOJ:BJNP2,BJNPe` [二次][28]、Samsung の `MODE:` [確認][18]、Dell の `STS:`（Base64）[確認][18]。
- foomatic-db の `<ieee1284>` には `MFG` と `MDL` しか無い不完全なものが多い（実機ダンプではなく推定で入れたものと思われる。経緯は未確認）[18]。照合ロジックのテストに使うのはよいが「実機の完全な値」としては使わない。

---

## 11. USB プリンタクラス

- 基底クラス 07h（インターフェース記述子でのみ使う）。サブクラス・プロトコルの値は USB Printer Class 仕様で定義される [確認][23]。
- サブクラス 01。プロトコル 01 単方向、02 双方向、03 IEEE 1284.4 互換双方向 [要再確認][48]、04 IPP over USB [確認][38]。
- Windows: usbprint.inf の互換 ID は `USB\CLASS_07`。usbprint.sys が 1284 Device ID から `USBPRINT\<メーカー名+機種名を20文字で切り詰め><CRC 4文字>` のハードウェア ID を作る（空白は `_`）。例 `USBPRINT\Hewlett-PackardHP_Co3115`。CRC は OS 実装と一致しないことがあるので setupapi.dev.log を見よ、と Microsoft 自身が注記 [確認][49]。

## 12. パラレル（LPT）・Bluetooth・ネットワークポートの Windows での見え方

- パラレルは `LPTENUM\` で始まる ID（プリンタ INF の PnP ID）[二次][50]。
- Bluetooth プリンタ（HCRP / SPP）の Windows での列挙 ID・ポート名は未確認。
- Windows のポート種別: Standard TCP/IP Port（RAW/LPR、SNMP 状態取得あり）、WSD ポート、IPP（Microsoft IPP Class Driver）。ポート名の既定書式（`IP_<アドレス>` など）は今回 Microsoft 資料で未確認。

## 13. Windows のドライバ方針（2025-05 改訂版）[確認][16]

| 日付 | 内容 |
|---|---|
| 2023-09 | サードパーティ（v3/v4）プリンタドライバの提供終了計画を発表 |
| 2026-01-15 | Windows 11 以降・Server 2025 以降向けに新規ドライバを Windows Update で公開しない（既存の更新は個別審査） |
| 2026-07-01 | ドライバの順位付けを変更し、常に Windows IPP 受信箱クラスドライバを優先 |
| 2027-07-01 | セキュリティ修正以外のサードパーティドライバ更新を受け付けない。既存ドライバは引き続きインストール可能 |

署名が続く例外: Mopria 認証できないプリンタ、上限を Windows 10 以下に指定したパッケージ、ARM64 ネイティブドライバ [確認][16]。

---

## 14. モック（模擬プリンタ）を作るときの要点まとめ

1. SNMP は **v1 + community `public`** を最低限受ける。1 varbind ずつ、無い OID は noSuchName。hrDeviceType.1 = hrDevicePrinter を返す [12][19]。
2. sysObjectID の PEN でメーカーを判別できるようにする（vendors/ の表）。OEM 機は sysDescr と PEN が食い違う（例: TOSHIBA e-STUDIO305CS が Lexmark の PEN 641 で sysDescr も Lexmark 形式）[19]。LibreNMS のテストデータには、JetDirect EX の sysDescr なのに sysObjectID が 1.3.6.1.4.1.1347.41（Kyocera）という組み合わせもある（外付けプリントサーバー経由か等、原因は未確認）[19]。sysDescr だけ・PEN だけで決め打ちしないこと。
3. 1284 Device ID はキー名の揺れ・空白・大文字小文字・長さバイトのエンディアンをテストする [17][18]。
4. mDNS は同じ機器が `_ipp`/`_ipps`/`_printer`/`_pdl-datastream`/`_uscan` を出し、`priority`・`rp` だけ違う。`_printer._tcp` port 0 のケースも用意 [2][25]。
5. WSD は Probe → ProbeMatches（ユニキャスト）→ HTTP Get。Types は名前空間 URI で照合 [10]。
6. LPD は任意のキュー名を受け付け、受け取った名前を記録する（各社既定名でのテスト）[40]。
7. IPP は `/ipp/print` と `/ipp/printer` の両方、Get-Printer-Attributes に printer-device-id と printer-make-and-model を返す [3][25]。
8. 独自探索（BJNP 8611/8612、ENPC 3289、HP SLP 224.0.1.60:427、Zebra 4201）は vendors/ の形式に従う。

---

## 出典

1. RFC 6762 Multicast DNS / RFC 6763 DNS-SD — https://www.rfc-editor.org/rfc/rfc6762 , https://www.rfc-editor.org/rfc/rfc6763
2. Apple, Bonjour Printing Specification Version 1.2.1（© 2003-2015）— https://developer.apple.com/bonjour/printing-specification/bonjourprinting-1.2.1.pdf
3. PWG 5100.14-2020 IPP Everywhere v1.1（2020-05-15）— https://ftp.pwg.org/pub/pwg/candidates/cs-ippeve11-20200515-5100.14.pdf
4. RFC 2608 SLPv2 — https://www.rfc-editor.org/rfc/rfc2608
5. RFC 1179 Line Printer Daemon Protocol — https://www.rfc-editor.org/rfc/rfc1179
6. RFC 3805 Printer MIB v2 / RFC 2790 Host Resources MIB — https://www.rfc-editor.org/rfc/rfc3805 , https://www.rfc-editor.org/rfc/rfc2790
7. UPnP Printer Device / PrintBasic — https://openconnectivity.org/developer/specifications/upnp-resources/upnp/
8. WS-Discovery (2005/04) — http://specs.xmlsoap.org/ws/2005/04/discovery/ws-discovery.pdf
9. Microsoft Learn, ProbeMatches message — https://learn.microsoft.com/en-us/windows/win32/wsdapi/probematches-message
10. Microsoft, Print Device Definition V1.0 for Web Services on Devices（PrintDevice.zip、2007-01-29）— https://download.microsoft.com/download/9/c/5/9c5b2167-8017-4bae-9fde-d599bac8184a/PrintDevice.zip
11. Microsoft Learn, Implementing Web Services on Devices for Printing（2015-04-29）— https://learn.microsoft.com/en-us/windows-hardware/design/whitepapers/implementing-web-services-on-devices-for-printing
12. OpenPrinting CUPS backend/snmp.c・backend/backend-private.h（master, 2026-11-23 取得）— https://github.com/OpenPrinting/cups/blob/master/backend/snmp.c , https://github.com/OpenPrinting/cups/blob/master/backend/backend-private.h
13. Microsoft, Printer Port Monitor MIB Verification Test（HCK）— https://learn.microsoft.com/en-us/previous-versions/windows/hardware/hck/jj125101(v=vs.85)
14. RFC 8011 IPP/1.1 Model and Semantics — https://www.rfc-editor.org/rfc/rfc8011
15. ipp-usb(8) man page — https://manpages.debian.org/man/ipp-usb
16. Microsoft Learn, End of Servicing Plan for Third-Party Printer Drivers on Windows（ms.date 2025-05-09）— https://learn.microsoft.com/en-us/windows-hardware/drivers/print/end-of-servicing-plan-for-third-party-printer-drivers-on-windows
17. OpenPrinting CUPS backend/ieee1284.c — https://github.com/OpenPrinting/cups/blob/master/backend/ieee1284.c
18. OpenPrinting foomatic-db db/source/printer（最終コミット 2026-09-04）— https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
19. LibreNMS tests/snmpsim（実機 SNMP ダンプ）と os_detection 定義 — https://github.com/librenms/librenms/tree/master/tests/snmpsim , https://github.com/librenms/librenms/tree/master/resources/definitions/os_detection
20. IANA Private Enterprise Numbers — https://www.iana.org/assignments/enterprise-numbers.txt
21. IANA Service Name and Transport Protocol Port Number Registry — https://www.iana.org/assignments/service-names-port-numbers/service-names-port-numbers.csv
22. IANA IPv4 Multicast Address Space Registry — https://www.iana.org/assignments/multicast-addresses/multicast-addresses.txt
23. USB-IF, Defined Class Codes（Base Class 07h）— https://www.usb.org/defined-class-codes
24. sane-devel 2020-03「Canon ImageCLASS MF743cdw」（avahi-browse 出力）— https://alioth-lists.debian.net/pipermail/sane-devel/2020-March/037697.html
25. debian-user 2016-03（Brother HL-3170CDW の avahi-browse 出力）— https://lists.debian.org/debian-user/2016/03/msg00617.html
26. debian-user 2023-02（Canon LBP712Cdn の avahi-browse 出力）— https://lists.debian.org/debian-user/2023/02/msg00541.html
27. Launchpad HPLIP bug 1502632 / 1797501 / question 705156 — https://bugs.launchpad.net/hplip/+bug/1502632 , https://bugs.launchpad.net/bugs/1797501 , https://answers.launchpad.net/hplip/+question/705156
28. sane-devel 2015-12「Canon Pixma MG5700 series」— https://alioth-lists.debian.net/pipermail/sane-devel/2015-December/034153.html
29. sane-project/backends issue 268（Canon MF8080Cw, MFNP）— https://gitlab.com/sane-project/backends/-/issues/268
30. Canon, List of Port Numbers（Data Collection Agent / CDCA）— https://oip.manual.canon/USRMA-9340-zz-DS-enUV/contents/cdca-110_020_000_000-apdx-port_number.html
31. Epson, What are the port numbers for Epson network printers? — https://epson.com/faq/SPT_C11CJ60202~faq-0000525-shared
32. Axis 5900 マニュアル「SNMP Device Index」— https://www.manualslib.com/manual/501300/Axis-Axis-5900.html?page=147
33. Observium MIB, BROTHER-MIB brieee1284id — https://mibs.observium.org/object/BROTHER-MIB/brieee1284id
34. Ircama/epson_print_conf — https://github.com/Ircama/epson_print_conf
35. CERT VU#377003（HP JetDirect の SNMP でパスワード露出）— https://kb.cert.org/vuls/id/377003
36. 米国特許 7908609（WSD/PrintBasic に関する記述）— https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7908609
37. HPLIP base/slp.py（Debian 3.22.10）— https://sources.debian.org/src/hplip/3.22.10+dfsg0-2/base/slp.py
38. OpenPrinting ipp-usb usbio_libusb.go — https://github.com/OpenPrinting/ipp-usb/blob/master/usbio_libusb.go
39. OpenPrinting ipp-usb ipp-usb-quirks/ — https://github.com/OpenPrinting/ipp-usb/tree/master/ipp-usb-quirks
40. IBM Support, Information on Printers: Ricoh（他社版も同形式）— https://www.ibm.com/support/pages/information-printers-ricoh
41. HP Jetdirect Print Servers Administrator's Guide（manualowl 掲載）— https://www.manualowl.com/m/Hewlett-Packard/3500/Manual/10334?page=160
42. Brother Network User's Guide（ALL_EngNet.pdf）— https://download.brother.com/welcome/doc000389/ALL_EngNet.pdf
43. Canon, Connecting the Printer (LPD/RAW) — https://oip.manual.canon/USRMA-0201-zz-SS-enUS/contents/09030040_050.html
44. Kyocera Printserver Installation Manual p.179（manualshive 掲載）— https://manualshive.com/en/manual/kyocera/printserver/2016719?page=179
45. Brooks Internet Software, Network Printer LPR Queue Names — https://www.brooksnet.com/lpd-queue-names-network-print-servers/
46. PWG Candidate Standard 5107.2-2010 Command Set for IEEE 1284 Device ID（告知）— https://pwg.org/archives/pwg-announce/2010/003272.html
47. Epson ET-7750 等 技術資料 Chapter 8 Device ID（manualslib 掲載）— https://www.manualslib.com/manual/2263162/Epson-Et-7750.html?page=94
48. USB Device Class Definition for Printing Devices 1.1 — https://www.usb.org/document-library/printer-device-class-document-11
49. Microsoft Learn, Identifiers Generated by USBPRINT.SYS — https://learn.microsoft.com/en-us/windows-hardware/drivers/install/identifiers-generated-by-usbprint-sys
50. Microsoft Learn, Plug and Play IDs for Printer INF Files — https://learn.microsoft.com/en-us/windows-hardware/drivers/print/plug-and-play-ids-for-printer-inf-files
