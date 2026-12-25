# スキャン共通プロトコル調査（eSCL / WSD Scan / WIA / TWAIN / SMB・メール送信）

- 調査日: 2026-11-25
- 情報の断面: Microsoft Learn（WIA/WSD は ms.date 2017-04-20〜2025-04-30、SMB 署名 2025-08-13、SMBv1 2026-11-18、USB IPP 複合機の既知問題 2026-07-22）、Microsoft Support KB5014666（2022-06-28）、Mopria「Scan with Windows」（2026-11 取得）、sane-airscan master（2026-11-25 取得）、HPLIP 3.22.10、LibreNMS master（2026-11-25 取得）、Exchange Online SMTP AUTH 告知（2026-01-27）、Google Workspace ヘルプ（2026-11-10 更新）、実機ダンプ 2019〜2022
- 次回見直し目安: 2027-02-25（3か月。Windows の eSCL ドライバ名・アプリからの登録方法に未確認が多いため早めに埋める）。特に KB5079473 系の既知問題の解消、Exchange Online の SMTP AUTH 最終廃止日の発表（2027 年後半予定）

凡例は README と同じ（確認 / 二次 / 要再確認 / 未確認）。各社固有の話は [scan-vendors.md](scan-vendors.md)。印刷側の mDNS/WSD/SNMP の基本は [protocols.md](protocols.md)。

---

## 0. 全体像（スキャンで何が来るか）

| 用途 | プロトコル | 転送 / ポート | 根拠 |
|---|---|---|---|
| 探索 | mDNS `_uscan._tcp`（http）/ `_uscans._tcp`（https） | UDP 5353。サービスのポートは SRV の値（既定値なし） | [確認][11] |
| 探索 | mDNS `_scanner._tcp`（Bonjour 時代の独自スキャナ。Canon BJNP・Epson など） | 同上 | [確認][11][28][30] |
| 探索のヒント | mDNS `_ipp._tcp` の TXT `Scan=T` / `Fax=T` | 同上 | [確認][11]、実機 [二次][protocols.md の 24] |
| 探索 | WS-Discovery の Types に `ScanDeviceType` | UDP 3702、239.255.255.250 | [確認][13] |
| スキャン本体 | eSCL（HTTP + XML、Mopria / AirScan） | TCP。80 / 443 / 8080 / 9095 / 60000 など機種ごと | [確認][12]、実例 [二次][15]〜[20] |
| スキャン本体 | WS-Scan（SOAP、WSD） | TCP。メタデータの Hosted に書かれた URL（例 `:5358/WSDScanner`） | [確認][13] |
| 独自 | Canon BJNP スキャン | UDP 8612 | [確認][28]、vendors/canon.md |
| 独自 | Epson ESC/I ネットワーク | TCP 1865（探索は UDP 3289） | [確認][29][30] |
| 独自 | Brother ネットワークスキャン | UDP 54925（スキャンキー通知）ほか | [確認(抜粋)][31][32] |
| 独自 | HP SOAP / SOAP-HT / LEDM / eSCL | HTTP（HPLIP の分類） | [確認][27] |
| PC へ送る | SMB（Scan to Folder） | TCP 445（古い機種は 139） | [確認][35][36] |
| PC へ送る | FTP | TCP 21 | 一般知識のため要再確認 |
| メール | SMTP（587 / 465 / 25） | — | [確認][38][39] |

---

## 1. Windows 側の受け口

### 1.1 A. eSCL（Mopria Scan）の受信箱サポート

| 項目 | 内容 | 確度 |
|---|---|---|
| 追加された更新 | Windows 10 の 2022-06-28 プレビュー更新 **KB5014666**（OS ビルド 19042.1806 / 19043.1806 / 19044.1806）の新機能に「eSCL Mopria Scan protocol - Windows now supports the eSCL Mopria Scan protocol. It can be used with Mopria certified scanner devices.」。同じ更新で IPP over USB にも対応 | 確認 [1] |
| Windows 10 | 上記のとおり 20H2〜21H2 で 2022-06 以降。Mopria も「Windows 11 and Windows 10: June 2022 Update … or greater」と書く | 確認 [1][2] |
| Windows 11 | Mopria は Windows 11 も同じ「2022-06 以降」とする。Windows 11 側の KB 番号・ビルドは未確認 | 確認 [2]・KB は未確認 |
| 対象機 | **Mopria 認証のスキャナ・複合機**。Mopria は「メーカーのドライバが Windows Update に無い場合、Windows が外部ドライバ無しで Mopria 認証機を入れる」と書く。認証の無い eSCL 機で動くかは未確認 | 確認 [2] |
| ドライバ名 | 公式資料では見つからず未確認。第三者ブログに「Microsoft eSCL Class Driver」を選ぶ手順がある | 二次（単一ブログ）[46] |
| ネットワーク | Mopria の説明は同一ネットワーク上の機器が前提 | 確認 [2] |
| USB | Microsoft は 24H2 の既知問題で「eSCL に対応した USB 接続の複合機・単体スキャナが見つからない（eSCL モードから USB モードに切り替わらず、スキャナドライバが照合できない）」と説明。USB の eSCL（IPP-USB 経由と思われる）も Windows の対象と読める。互換性ブロックがかかり、その後解消扱い | 二次（報道経由の Microsoft 声明）[4] |
| 2026 年の既知問題 | KB5079473（2026-03-10、ビルド 26200.8037 / 26100.8037）以降の Windows 11 で、IPP over USB 対応の USB 複合機のスキャナ・FAX インターフェースが「切断状態」になり、スキャナドライバが入らない。恒久策なし。暫定策は「プリンターとスキャナー」で削除→USB を抜き差し | 確認 [5] |
| 登録手順 | 設定 > Bluetooth とデバイス > プリンターとスキャナー > 「デバイスの追加」。Windows がネットワーク上のスキャナを探し、一覧から追加。USB はつなぐと自動で入るのが通常 | 確認 [6] |
| 制限 | 受信箱のスキャンは 1 ページずつの基本機能になりがち（Q&A の回答）。2022-02 時点では「Windows に汎用 eSCL ドライバが無い」という質問がある（KB5014666 以前） | 二次 [3] |
| Windows 11 on ARM | Epson UK は「ドライバが無い場合、ARM 版 Windows 11 は同じネットワーク上のスキャナに汎用ドライバを自動で入れる。基本スキャンのみ・ネットワーク接続が必須」と案内 | 確認 [48] |

**実装への含意**: eSCL を広告する機器なら「デバイスの追加」で受信箱ドライバが入る可能性が高い。ただしドライバ名・INF 名・PnP ID の形式は未確認なので、登録後は `Get-PnpDevice -Class Image` などで実際の名前を見て判定する（決め打ちしない）。

### 1.2 B. WSD Scan（WIA の WSD スキャンクラスドライバ）

| 項目 | 内容 | 確度 |
|---|---|---|
| ドライバ | 「WSD Scan driver」= 受信箱の WIA クラスドライバ。カーネル側は `WSDScan.sys`。Windows Device Protocol（WDP）準拠 | 確認 [7] |
| メーカー独自 WIA を載せる場合 | INF で `Include=sti.inf` / `Needs=STI.WSDSection`、`Class=Image`、`ClassGUID={6bdd1fc6-810f-11d0-bec7-08002be2092f}`、ハードウェア ID は `UMB\PnPX_...` 形式（PnP-X のメタデータ由来）、`DeviceType=1`（スキャナ） | 確認 [8] |
| 登録の流れ（印刷側） | 「WSD 対応のネットワークプリンタは Windows.Devices.Enumeration API で発見・ペアリングでき、ペアリングすると WSDMON ポートモニタが自動でプリンタを入れる」 | 確認 [9] |
| 登録の流れ（スキャン側） | WSD の複合機をペアリングしたとき、スキャン機能（WSDScan の Image デバイス）も同時に入るかの公式記述は見つからず未確認。メタデータの Hosted に `ScannerServiceType` があれば、PnP-X が別の子デバイスを作る仕組みと読めるが、推測なので未確認扱い | 未確認 |
| WSD Challenger | 切断した機器を呼び戻す仕組みは廃止済み（2018 年に文書削除予定と記載） | 確認 [7] |

### 1.3 B. アプリから設定画面を通さずに登録できるか

| 項目 | 内容 | 確度 |
|---|---|---|
| WinRT の列挙 | `DeviceInformation.FindAllAsync` / `CreateWatcher` を `DeviceInformationKind.AssociationEndpoint` で使い、AQS `System.Devices.Aep.ProtocolId:="{782232aa-a2f9-4993-971b-aedc551346b0}"` で WSD に絞れる | 確認 [10] |
| プロトコル ID 表 | WSD `{782232aa-a2f9-4993-971b-aedc551346b0}`、**DNS-SD `{4526e8c1-8aac-4153-9b16-55e86ada0e54}`**、UPnP `{0e261de4-12f0-46e6-91ba-428607ccef64}`、Network printers（AD プリンタ）`{37aba761-2124-454c-8d82-c42962c2de2b}`、Wi-Fi Direct `{0407d24e-53de-4c9a-9ba1-9ced54641188}`、「Wi-Fi provisioning for HP printers」`{c85ef710-f344-4792-bb6d-85a4346f1e69}` ほか | 確認 [10] |
| eSCL / IPP 機のプロトコル ID | 表に IPP 専用の ID は無い。mDNS で見つかる IPP/eSCL 機は DNS-SD の ID で出ると考えられるが、ペアリングでスキャナが入るかは未確認 | 未確認 |
| ペアリング | `DeviceInformation.Pairing.PairAsync()` で可能（API の説明）。WSD プリンタはペアリングで自動インストールされる [9] | 確認 [9][10] |
| 管理者権限 / UAC | 公式記述は見つからず未確認（設定アプリの「デバイスの追加」は標準ユーザーでも動く印象があるが、裏付けなし） | 未確認 |
| PowerShell 5.1 から | WinRT 型は 5.1 で `[Windows.Devices.Enumeration.DeviceInformation, Windows.Devices.Enumeration, ContentType=WindowsRuntime]` のように読めることが知られるが、IAsyncOperation の待ち合わせに工夫が要る。実例での確認はしていない | 要再確認 |
| `Add-Printer`（IPP）でスキャンも入るか | 公式記述なし。未確認。`Add-Printer` は印刷キューを作るだけで、Image クラスのデバイスは作らない可能性が高いが、検証していない | 未確認 |

**実装への含意**: 確実な経路は「設定 > デバイスの追加」に誘導すること [6]。WinRT の PairAsync は WSD についてはプリンタで公式に書かれている [9] ので、スキャン機能まで入るかを実機で確かめる価値がある。

### 1.4 C. WIA をアプリから使う

| 項目 | 内容 | 確度 |
|---|---|---|
| COM | WIA Automation（`WIA.DeviceManager`、wiaaut.dll）。最小要件 Windows Vista | 確認 [23] |
| 列挙 | `DeviceManager.DeviceInfos` の各要素の `Type`（WiaDeviceType: Scanner=1 / Camera=2 / Video=3）。定数ページは今回 404 で読めず | 要再確認 |
| PnP 側 | `Get-PnpDevice -Class Image`。Image クラス GUID `{6bdd1fc6-810f-11d0-bec7-08002be2092f}` | GUID は確認 [8]、コマンドは要再確認 |
| 形式 GUID | BMP `{B96B3CAB-0728-11D3-9D7B-0000F81EF32E}`、PNG `{B96B3CAF-…}`、GIF `{B96B3CB0-…}`、JPEG `{B96B3CAE-…}`、TIFF `{B96B3CB1-…}`（末尾はすべて `-0728-11D3-9D7B-0000F81EF32E`）。`Item.Transfer(FormatID)` に渡す | 確認 [23] |
| ADF / 原稿台 | WIA 1 の `WIA_DPS_DOCUMENT_HANDLING_SELECT`（FEEDER / FLATBED）は Vista 以降で廃止扱い。後継は `WIA_IPS_DOCUMENT_HANDLING_SELECT`（項目ごと）。WIA 2.0 では原稿台・フィーダーが別の子項目になる | 確認 [24]、子項目の構成は要再確認 |
| エラー | `WIA_ERROR_PAPER_EMPTY` 0x80210003（フィーダーに原稿なし）、`PAPER_JAM` 0x80210002、`BUSY` 0x80210006、`OFFLINE` 0x80210005、`WARMING_UP` 0x80210007、`DEVICE_COMMUNICATION` 0x8021000A、`COVER_OPEN` 0x80210016、`LAMP_OFF` 0x80210017、`MULTI_FEED` 0x80210020、`WIA_S_NO_DEVICE_AVAILABLE` 0x80210015 | 確認 [22] |
| 64bit | wiaaut.dll は 64bit PowerShell からも使えると広く知られるが、今回の一次確認なし | 要再確認 |

PowerShell でのテストスキャンの骨子（**未検証の雛形**。実機で確かめてから使う）:

```powershell
$dm = New-Object -ComObject WIA.DeviceManager
$info = $dm.DeviceInfos | Where-Object { $_.Type -eq 1 } | Select-Object -First 1   # 1 = Scanner
$dev  = $info.Connect()
$item = $dev.Items.Item(1)            # 原稿台。ADF 機は Items(2) などが Feeder のことがある（要再確認）
$img  = $item.Transfer('{B96B3CAE-0728-11D3-9D7B-0000F81EF32E}')   # JPEG
$img.SaveFile("$env:TEMP\scan-test.jpg")                           # 既存ファイルがあると失敗する
```

落とし穴（確認できた範囲）:
- フィーダーを選んで紙が無いと 0x80210003 [22]。ADF のみの機（ドキュメントスキャナ）では原稿台の項目が無い。
- 他のアプリが使用中なら 0x80210006 / 0x8021000D [22]。
- 受信箱 eSCL/WSD ドライバは 1 ページずつの基本機能になりがち [3]。

### 1.5 C. TWAIN / ISIS / ARM

| 項目 | 内容 | 確度 |
|---|---|---|
| DSM | 旧来の `TWAIN_32.DLL`（Windows 同梱、32bit のみ）と、TWAIN Working Group の `TWAINDSM.DLL`（32/64bit）。64bit DSM は 64bit のデータソース（`C:\Windows\twain_64`）しか見えず、32bit データソース（`twain_32`）は 32bit アプリからしか使えない | 二次 [25] |
| 32bit 専用ドライバ | Ricoh のネットワーク TWAIN は 32bit モードで動き、64bit OS でも 32bit アプリが必要 | 確認（scan-vendors.md） |
| ISIS | fi・imageFORMULA・Kodak・Panasonic など業務用ドキュメントスキャナが提供（scan-vendors.md） | 確認（各社） |
| Windows 11 on ARM | PFU は fi の ARM 対応を PaperStream IP（TWAIN/32bit 版）に限る。ScanSnap Home は対応機限定。Canon DR は原則対象外で一部機のみ。Epson は 24H2 以降で TWAIN/ISIS 対応機あり（scan-vendors.md） | 確認（各社） |

### 1.6 L. Windows 標準のスキャンアプリ

| アプリ | 内容 | 確度 |
|---|---|---|
| Windows スキャン（Windows Scan） | Microsoft Store ID `9WZDNCRFJ3PV`。検索で出なければ Store から入れる、と Microsoft が案内 | Store ID は二次（検索結果）[41]、入れ方は確認 [6] |
| Windows FAX とスキャン | Windows 11 では「オプション機能」（Print Fax Scan）として追加する、という Q&A 回答。22H2 以降のクリーンインストールで既定で入らないとの第三者情報。ARM で出ないとの報告もある | 二次 [42] |
| ペイント等 | WSD-WIA は「Windows FAX とスキャン」やペイントのような WIA アプリから使える（WIA 文書の説明） | 二次（検索要約） |

---

## 2. D. mDNS（スキャナの広告）

### 2.1 サービス種別と sane-airscan の扱い [確認][11]

- `_uscan._tcp` → `http://`、`_uscans._tcp` → `https://`。ポートは SRV のまま。
- 機器名（インスタンス名）が同じでも `_uscan` と `_uscans` は別エントリとして集め、後で重複を除く。
- `rs` からパスを作る: TXT に `rs` が無い、または空なら `/eSCL/`。前後の `/` を除いて空なら `/`。それ以外は `/<rs>/`。→ `rs=eSCL` と `rs=/eSCL` は同じ扱いにすべき。
- TXT で読むキーは `ty`（機種名）、`uuid`（重複排除）、`rs`。`_ipp._tcp`/`_ipps._tcp` では `scan` キー（値 `T`、大文字小文字無視）を見て「スキャナ候補」とし、`_uscan` が来るのを待つ。`_scanner._tcp` が見つかったら同じく候補とする。
- IPv6 リンクローカルは `%25<ifindex>` を付けて URL を作る。

### 2.2 `_uscan._tcp` TXT キー（実機で見えたもの）

| キー | 例 | 意味（実例からの解釈） | 確度 |
|---|---|---|---|
| `txtvers` | `1` | TXT の版 | 二次 [15][17][18] |
| `vers` | `2.63`、`2.8` | eSCL の版 | 二次 [15][16][17][18] |
| `rs` | `eSCL` | リソースパス（先頭スラッシュなし） | 二次 [15]〜[18]、扱いは確認 [11] |
| `ty` | `EPSON XP-4100 Series`、`HP LaserJet MFP M28-M31` | 機種名 | 二次 |
| `pdl` | `application/pdf,image/jpeg` | 出力形式 | 二次 |
| `cs` | `binary,grayscale,color` / `color,grayscale` | 色モード | 二次 |
| `is` | `platen`、`platen,adf` | 入力元（Epson XP-4100 の例には無い） | 二次 |
| `duplex` | `F` | 両面 | 二次 |
| `UUID` / `uuid` | Epson・Canon・Xerox は `UUID`、HP は小文字 `uuid` | 機器 UUID。**キー名の大小が機種で違う**（DNS-SD の TXT キーは大小区別しない） | 二次 [15][17][18] |
| `adminurl` | `http://<host>.local./`、`.../PRESENTATION/BONJOUR` | 管理画面 | 二次 |
| `representation` | `http://<host>.local./ipp/images/printer.png` | アイコン URL | 二次 |
| `note` | 空 | 設置場所 | 二次 |
| `usb_MFG` / `usb_MDL` / `mfg` / `mdl` | `HP` / `HP LaserJet MFP M28-M31` | 1284 由来の名前（HP は `mfg`/`mdl` も出す） | 二次 [17][18] |
| `mopria-certified-scan` | `1.2`、`1.3` | Mopria スキャン認証版 | 二次 [16][17] |

実機の TXT 全体（モックの雛形）:

```
# Epson XP-4100（ipp-usb 経由で localhost:60000、2020-11）[15]
_uscan._tcp port=60000
txt = "txtvers=1" "vers=2.63" "rs=eSCL" "ty=EPSON XP-4100 Series" "pdl=application/pdf,image/jpeg"
      "cs=binary,grayscale,color" "duplex=F" "adminurl=http://127.0.0.1:60000/PRESENTATION/BONJOUR"
      "UUID=cfe92100-67c4-11d4-a45f-381a52309a2b" "note=" "representation=http://127.0.0.1:60000/icon.png"

# HP LaserJet MFP M28w（ネットワーク、2019-01）[18]  ※ポート 8080・uuid は小文字
_uscan._tcp host=NPI4FA59A.local. port=8080
txt = "note=" "duplex=F" "is=platen" "cs=color,grayscale" "pdl=application/pdf,image/jpeg"
      "uuid=564e4333-4b34-3438-3737-84a93e4fa59a" "rs=eSCL"
      "representation=http://NPI4FA59A.local./ipp/images/printer.png" "vers=2.63"
      "usb_MDL=HP LaserJet MFP M28-M31" "usb_MFG=HP" "mdl=LaserJet MFP M28-M31" "mfg=HP"
      "ty=HP LaserJet MFP M28-M31" "adminurl=http://NPI4FA59A.local." "txtvers=1"

# Xerox C235（ネットワーク、2022-01）[17]  ※vers=2.8、representation と adminurl は投稿で一部省略
_uscan._tcp host=MARCO-XEROXc235.local port=80
txt = "vers=2.8" "usb_MFG=Xerox" "usb_MDL=Xerox(R) C235 Color MFP" "ty=Xerox Xerox(R) C235 Color MFP"
      "rs=eSCL" "pdl=application/pdf,image/jpeg" "note=" "mopria-certified-scan=1.3"
      "is=platen,adf" "duplex=F" "cs=color,grayscale" "UUID=3fa14fb1-bdcd-437e-ae4f-416fed012feb" "txtvers=1"

# Canon MF642C/643C/644C（ネットワーク、2020-06）[16]  ※全文は投稿参照。port=80
主なキー: "usb_MFG=Canon" "mopria-certified-scan=1.2" "duplex=F" "is=platen,adf" "cs=color,grayscale" "rs=eSCL" "vers=2.63"
```

注意:
- Mopria eSCL 仕様（TXT キーの正式定義を含むはず）は Mopria サイトでフォーム経由の配布 [21]。今回本文は取得していないので、キーの正式な意味・必須/任意は未確認。
- `_uscans._tcp` の実例は今回見つからず未確認（sane-airscan は扱う [11]）。
- `rs` が `eSCL` 以外の機種（例 `/eSCL` やルート）は sane-airscan のコードが想定しているが [11]、実例は未確認。

### 2.3 `_ipp._tcp` の `Scan=T` / `Fax=T`

- Canon MF741C/743C の `_ipp._tcp` に `Fax=T`・`Scan=T`・`rfo=ipp/faxout` [二次]（protocols.md 1.2、vendors/canon.md）。
- sane-airscan は `_ipp`/`_ipps` の `scan` が `T` なら `_uscan` を待つ [確認][11]。`Scan=T` でも `_uscan` を出さない機種がありうる（その場合 WSD・独自方式を探す）。

### 2.4 `_scanner._tcp`

- sane-airscan は `_scanner._tcp` を見つけると「スキャナがある」と見なして待つ（それ自体は使わない）[確認][11]。
- Canon は `_scanner._tcp` の 8610/8612 で BJNP/MFNP 対応機を見分けられる [確認][28]。Epson DS/ES 系（epsonds）は `_scanner._tcp` で探して TCP 1865 につなぐ [確認][30]。
- TXT の中身の実例は未確認。

---

## 3. E. eSCL 本体

### 3.1 エンドポイント [確認][12]、実例 [二次][19]

| メソッド | パス（`rs=eSCL` の場合） | 内容 |
|---|---|---|
| GET | `/eSCL/ScannerCapabilities` | 能力 XML（ルート `scan:ScannerCapabilities`） |
| GET | `/eSCL/ScannerStatus` | 状態（`pwg:State` = `Idle` / `Processing` …、`scan:AdfState`） |
| POST | `/eSCL/ScanJobs` | `scan:ScanSettings` を送る。201 Created と `Location: …/eSCL/ScanJobs/<id>` |
| GET | `<Location>/NextDocument` | 画像を 1 枚ずつ取る（無くなると 404） |
| GET | `<Location>/ScanImageInfo` | HP 477dw に存在 [19] |
| DELETE | `<Location>` | ジョブ取消・後始末 |
| GET | `/eSCL/eSclManifest.xml` | HP の LEDM 風マニフェスト（HP 477dw）[19] |

`scan:AdfState` の値: `ScannerAdfLoaded` / `ScannerAdfJam` / `ScannerAdfDoorOpen` / `ScannerAdfProcessing` / `ScannerAdfEmpty` [確認][12]。

### 3.2 XML 名前空間 [確認][12]

- `pwg` = `http://www.pwg.org/schemas/2010/12/sm`
- `scan` = `http://schemas.hp.com/imaging/escl/2011/05/03`（eSCL は HP 由来のため HP のドメイン）

### 3.3 主な要素 [確認][12]、実例 [二次][19][20]

`pwg:Version`、`pwg:MakeAndModel`、`pwg:SerialNumber`、`scan:UUID`、`scan:AdminURI`、`scan:IconURI`、`scan:Manufacturer`、`scan:Platen/scan:PlatenInputCaps`、`scan:Adf/scan:AdfSimplexInputCaps`・`scan:AdfDuplexInputCaps`・`scan:FeederCapacity`・`scan:AdfOptions`（`DetectPaperLoaded`、`Duplex`）、`scan:SettingProfiles/scan:SettingProfile` の中に `scan:ColorModes`（`BlackAndWhite1` / `Grayscale8` / `RGB24`）・`scan:DocumentFormats`（`pwg:DocumentFormat` と `scan:DocumentFormatExt`）・`scan:SupportedResolutions`（`scan:DiscreteResolutions` か `scan:ResolutionRange`）、`scan:SupportedIntents`（`Document` / `Photo` / `Preview` / `TextAndGraphic`）、`scan:MaxWidth` 等（単位は 1/300 インチ。HP 477dw の原稿台 MaxWidth 2550 = 8.5 インチ）、`scan:CompressionFactorSupport`、`scan:BrightnessSupport` ほか。

見えた `pwg:Version`: `2.5`（HP PageWide Pro 477dw）[19]、`2.62`（Kyocera ECOSYS M2040dn）[20]。TXT の `vers` は `2.63`・`2.8` [15]〜[18]。

### 3.4 ScannerCapabilities の実例（抜粋。シリアルは伏せた）

HP PageWide Pro 477dw MFP（ファーム 2021-10、`Server: HP HTTP Server; HP PageWide Pro 477dw MFP - D3Q20B; …`）[二次][19]:

```xml
<scan:ScannerCapabilities xmlns:scan="http://schemas.hp.com/imaging/escl/2011/05/03"
    xmlns:pwg="http://www.pwg.org/schemas/2010/12/sm">
  <pwg:Version>2.5</pwg:Version>
  <pwg:MakeAndModel>HP PageWide Pro 477dw MFP</pwg:MakeAndModel>
  <pwg:SerialNumber>CN**********</pwg:SerialNumber>
  <scan:Platen><scan:PlatenInputCaps>
    <scan:MinWidth>8</scan:MinWidth><scan:MaxWidth>2550</scan:MaxWidth>
    <scan:MinHeight>8</scan:MinHeight><scan:MaxHeight>4201</scan:MaxHeight>
    <scan:MaxScanRegions>1</scan:MaxScanRegions>
    <scan:SettingProfiles><scan:SettingProfile>
      <scan:ColorModes><scan:ColorMode>Grayscale8</scan:ColorMode><scan:ColorMode>RGB24</scan:ColorMode></scan:ColorModes>
      <scan:DocumentFormats>
        <pwg:DocumentFormat>application/octet-stream</pwg:DocumentFormat>
        <pwg:DocumentFormat>image/jpeg</pwg:DocumentFormat>
        <pwg:DocumentFormat>application/pdf</pwg:DocumentFormat>
        <scan:DocumentFormatExt>image/jpeg</scan:DocumentFormatExt>
      </scan:DocumentFormats>
      <scan:SupportedResolutions><scan:DiscreteResolutions>
        <scan:DiscreteResolution><scan:XResolution>75</scan:XResolution><scan:YResolution>75</scan:YResolution></scan:DiscreteResolution>
        <!-- 100,150,200,300,400,600,1200 -->
      </scan:DiscreteResolutions></scan:SupportedResolutions>
    </scan:SettingProfile></scan:SettingProfiles>
    <scan:SupportedIntents><scan:Intent>Document</scan:Intent><scan:Intent>Photo</scan:Intent>
      <scan:Intent>Preview</scan:Intent><scan:Intent>TextAndGraphic</scan:Intent></scan:SupportedIntents>
    <scan:MaxOpticalXResolution>1200</scan:MaxOpticalXResolution>
  </scan:PlatenInputCaps></scan:Platen>
  <scan:Adf>
    <scan:AdfSimplexInputCaps><!-- MaxHeight 4200、MinPageWidth 1200 ほか、解像度・色は同様 --></scan:AdfSimplexInputCaps>
    <scan:AdfDuplexInputCaps><!-- 同上 --></scan:AdfDuplexInputCaps>
    <scan:FeederCapacity>50</scan:FeederCapacity>
    <scan:AdfOptions><scan:AdfOption>DetectPaperLoaded</scan:AdfOption><scan:AdfOption>Duplex</scan:AdfOption></scan:AdfOptions>
  </scan:Adf>
  <scan:eSCLConfigCap><scan:StateSupport><scan:State>disabled</scan:State><scan:State>enabled</scan:State></scan:StateSupport></scan:eSCLConfigCap>
  <scan:JobSourceInfoSupport>true</scan:JobSourceInfoSupport>
</scan:ScannerCapabilities>
```

同機の ScannerStatus（抜粋）: `<pwg:Version>2.5</pwg:Version><pwg:State>Idle</pwg:State><scan:AdfState>ScannerAdfLoaded</scan:AdfState><scan:Jobs><scan:JobInfo><pwg:JobUri>/eSCL/ScanJobs/1c98…</pwg:JobUri>…<pwg:JobState>Completed</pwg:JobState>` [19]。HP のジョブ ID は UUID 形式。

Kyocera ECOSYS M2040dn（OpenPrinting go-mfp のモデル化データ。Python 表記を XML 要素名に読み替え）[二次][20]: `Version=2.62`、`MakeAndModel=Kyocera ECOSYS M2040dn`、`Uuid=4509a320-00a0-008f-00b6-002507510eca`、**`AdminUri=https://KM7B6A91.local/airprint`・`IconUri=https://…/printer-icon/machine_128.png`（https）**、原稿台 `MinWidth=118 MaxWidth=2551 MaxHeight=3508`、色 `BlackAndWhite1/Grayscale8/RGB24`、形式 `image/jpeg, application/pdf`（octet-stream なし）、解像度は `200x100` `200x200` `200x400` `300x300` `400x400` `600x600`（**縦横が違う解像度がある**）、ADF 単面 `MinWidth=591 MaxHeight=4205`。

- sane-airscan の WSD 処理のコメントに出てくる WSD スキャナの例 `http://192.168.1.102:5358/WSDScanner`・`ServiceId uri:4509a320-00a0-008f-00b6-002507510eca/WSDScanner` [13] と、上の Kyocera の eSCL UUID が同じ値。同一機（または同系列の固定値）の可能性があるが、未確認。**WSD と eSCL を UUID で突き合わせて同一機と判定できる可能性**があるので、モックでは同じ UUID を両方に出すケースを作る価値がある。

### 3.5 ポート・パスの実例と機種別の癖

| 機種 | ポート / スキーム | 根拠 |
|---|---|---|
| HP LaserJet MFP M28w | 8080 / http | 二次 [18] |
| Canon MF642C、Xerox C235 | 80 / http | 二次 [16][17] |
| Kyocera（手動設定例） | `http://<ip>:9095/eSCL`、WSD は `http://<ip>:5358/WSDScanner` | 確認(抜粋)（sane-airscan man） |
| Kyocera ECOSYS M2040dn | AdminURI が https | 二次 [20] |
| Kyocera ECOSYS M6526cdn | TLS で ScanJobs 応答直後に切断する（応答本文を無視する対処） | 確認 [12] |
| ipp-usb 経由の USB 機 | localhost の 60000 番台 | 二次 [15]、protocols.md |

sane-airscan の機種別対処 [確認][12]（モックで再現すべき癖）: HP M630 等と `Server: HP_Compact_Server` は `Host: localhost` が必要 / Epson は Host ヘッダにポート必須 / Ricoh は NextDocument の前に ScannerStatus 必須 / Brother MFC-L2710DW は次の LOAD を遅らせる / Xerox B205・B215 は 404・410 を一時エラーとしてリトライ、IPv6 の Location が壊れる / Xerox WorkCentre 3345・Canon MF410 は ADF 状態が当てにならない / Canon iR2625/2630 は 600dpi を広告するが実際は 300dpi まで / HP M630 はウォームアップ中に `Testing` を返す。

---

## 4. F. WS-Scan（WSD スキャン）

| 項目 | 内容 | 確度 |
|---|---|---|
| Probe | sane-airscan は Types=`wsdp:Device` で Probe し、ProbeMatch の `d:Types` に `ScanDeviceType` があればスキャナ、`PrintDeviceType` があればプリンタと判定（**複合機は両方入る**） | 確認 [13] |
| メタデータ | WS-Transfer Get の応答の `devprof:Hosted` を見て、`devprof:Types` が `scan:ScannerServiceType` のものだけ使う。例: `wsa:Address`=`http://192.168.1.102:5358/WSDScanner`、`pnpx:CompatibleId`=`http://schemas.microsoft.com/windows/2006/08/wdp/scan/ScannerServiceType`、`pnpx:HardwareId`=`VEN_0103&DEV_069D` | 確認 [13] |
| 名前空間 | scan = `http://schemas.microsoft.com/windows/2006/08/wdp/scan`、devprof = `http://schemas.xmlsoap.org/ws/2006/02/devprof`、pnpx = `http://schemas.microsoft.com/windows/pnpx/2005/10` | 確認 [13] |
| 主な操作 | `GetScannerElements`（`ScannerConfiguration` の `DeviceSettings/FormatsSupported`・`ContentTypesSupported`、`Platen`、`ADF/ADFFront`・`ADFBack`・`ADFSupportsDuplex`）、`CreateScanJob`→`JobId` | 確認 [13] |
| ジョブ作成のリトライ | sane-airscan は CreateScanJob を 1 秒間隔で最大 30 回リトライ（機器が忙しい場合） | 確認 [13] |
| スリープ時の挙動 | 公式資料で確認できず未確認。WSD 既定オフの機種が多い（Ricoh MP C3003、Xerox B215、Epson L3250・ES-580W 等）のは確認（scan-vendors.md） | 未確認 / 確認 |

---

## 5. G. SNMP からスキャナ・複合機を見分ける

hrDeviceType の値（`1.3.6.1.2.1.25.3.1.x`）: 1=other、3=processor、4=network、5=printer、6=diskStorage。**スキャナ専用の値は無く、スキャナは hrDeviceOther（.1）で出る**。実機データ [確認][26]:

| 機器 | sysDescr | hrDevice の並び |
|---|---|---|
| Epson DS-860 + ネットワークインターフェースユニット | `EPSON 10/100/1000 Ethernet USB Ext. Scan Server` | 1 件だけ。Type=.1（other）、Descr=`DS-860`、DeviceID OID `1.3.6.1.4.1.1248.1.2.1.6.68.83.45.56.54.48`（末尾は "DS-860" の ASCII） |
| 同上 | sysObjectID `1.3.6.1.4.1.1248.1.1.2.1.3.22.78.101.116.119.111.114.107.32.73.110.116.101.114.102.97.99.101.32.85.110.105.116`（末尾 22 文字は "Network Interface Unit"） | LibreNMS は これで `epson-scanner` と判定 |
| Epson WF-C5790BA（複合機） | `EPSON Built-in` | .1 printer、.2〜.4 other（Descr はすべて機種名） |
| RICOH Aficio MP C3002 | `RICOH Aficio MP C3002 2.20 / RICOH Network Printer C model / RICOH Network Scanner C model / RICOH Network Facsimile C model`（**sysDescr にスキャナ・FAX が並ぶ**） | .1 printer、.2〜.5 other（Descr はすべて機種名） |
| SHARP MX-M266NV | `SHARP MX-M266NV` | printer、`USB Port`、`Ethernet Port`、`Copier`（Sharp 独自型 `1.3.6.1.4.1.2385.1.1.3.1.3`）、`Multi-Functional Device`（other）、`Scanner Unit`（`…2385.1.1.3.1.1`）、`Reversing Single Pass Feeder`、`Network Scanner`（`…2385.1.1.3.1.2`） |
| KONICA MINOLTA bizhub C250i | `KONICA MINOLTA bizhub C250i` | printer、other（機種名）、network、diskStorage |

- 複合機は hrDeviceOther の行を追加で出すことが多いが、Descr が機種名の繰り返しでスキャナかどうかは決められない（Sharp だけ `Scanner Unit` と明記）[26]。
- Printer-MIB（prt*）はスキャナには無関係。スキャナ専用機は Printer-MIB を持たないはず（Epson DS-860 のデータに prt* 行が無いかは今回未確認）。
- ScanSnap iX・fi-7300NX・Brother ADS・Epson DS-xxxWN（内蔵無線）の sysDescr 実例は見つからず未確認。

---

## 6. H. 独自のネットワークスキャン方式（概要）

| メーカー | 方式 | 要点 | 確度 |
|---|---|---|---|
| Canon | BJNP（UDP 8612）/ MFNP（8610） | ブロードキャストで探し、応答は PC の 8612 へ。「最近の機種ではサポートを打ち切りつつある」 | 確認 [28] |
| Epson | ESC/I・ESC/I-2 over TCP 1865 | epson2 は UDP 3289 で探索、epsonds は `_scanner._tcp`。Network Push Scan は TCP 2968 | 確認 [29][30] |
| Brother | brscan（UDP 54925「Brother NetScan」）、ADS は TCP 5566・54921 | 54926 は PC-FAX 受信 | 確認(抜粋) [31]、確認 [32] |
| HP | SCL / PML / SOAP / SOAP-HT / Marvell / LEDM / eSCL / ORBLITE | HPLIP 3.22.10 の機種表で eSCL 181・LEDM 139・SCL 157・SOAP-HT 112 機種 | 確認 [27] |
| Ricoh / Kyocera / Konica / Sharp / Toshiba / Xerox / FUJIFILM | 各社のネットワーク TWAIN / 独自ユーティリティ | scan-vendors.md | — |

---

## 7. I. USB スキャナの見え方

| 項目 | 内容 | 確度 |
|---|---|---|
| PnP クラス | Image、GUID `{6bdd1fc6-810f-11d0-bec7-08002be2092f}` | 確認 [8] |
| USB クラス | 06h/01h/01h = Still Imaging（PTP。主にカメラ）、07h = Printer、0Eh = Video（Web カメラ）、FFh = Vendor specific | 確認 [33] |
| スキャナの実態 | 多くの USB スキャナはベンダー固有（FF）で、ドライバ INF が VID/PID で照合する、というのが一般的理解。今回一次資料での確認なし | 要再確認 |
| 複合機 | 複合デバイスのインターフェースごとに `USB\VID_xxxx&PID_xxxx&MI_xx` の子ができ、スキャナ用インターフェースが Image クラスの子になる、と理解されている。IPP-USB 対応機は 07/01/04 のインターフェースを持つ（protocols.md）。KB5079473 以降、その非印刷インターフェースが切断状態になる問題あり [5] | MI_xx は要再確認、問題は確認 [5] |
| Code 28 | 「このデバイスのドライバーがインストールされていない」= ドライバ未導入 | 要再確認 |
| カメラとの区別 | WIA の Type（Scanner=1 / Camera=2 / Video=3）と、INF の `DeviceType=1`（スキャナ）。Web カメラは Video クラス（0Eh）で Camera クラスに入るのが現行 | DeviceType=1 は確認 [8]、他は要再確認 |

USB VID（usb.ids 2026.06.26 で確認 [34]。詳細と PID は scan-vendors.md）: Epson `04B8`、Canon `04A9`、Canon Electronics `1083`（現行 imageFORMULA）、Fujitsu `04C5`（fi・ScanSnap）、**Ricoh `05CA`（リコー移行後の PFU 新機種）**、Brother `04F9`、HP `03F0`、Plustek `07B3`、Avision `0638`、Visioneer `04A7`（Xerox ブランドの DocuMate も）、Xerox `0924`、Kodak `040A`（旧 Kodak 機）、Panasonic `04DA`。Kodak Alaris の `29CC` は usb.ids に無く二次情報のみ。`0620`「Alaris, Inc.」は別会社。

---

## 8. J. スキャン to フォルダー（SMB）

### 8.1 Windows 側の変化

| 変化 | 内容 | 確度 |
|---|---|---|
| SMBv1 の既定撤去 | Windows 10 1709 から既定で入らない。Windows 10 Home/Pro の 1709 クリーンインストールは SMBv1 クライアントだけ残り、15 日使わないと自動削除。Windows 10 Home/Pro は**SMBv1 サーバーが既定で無い**。Windows 11 はクライアントもサーバーも既定で無い。Windows 10 Pro は 1809 からクライアントも既定で無い | 確認 [35] |
| 複合機への影響 | SMBv1 しか話せない複合機は、Windows 10 1709 以降 / Windows 11 の共有フォルダーに送れない（PC 側 SMBv1 サーバーが無いため）。エラー例「指定されたネットワーク名は利用できません」・Error 58・0x80004005 など（PC が接続側の場合の表示） | 確認 [35] |
| SMB 署名の既定（24H2） | Windows 11 24H2 Enterprise / Pro / Education は**送信・受信の両方**で署名必須。Home はどちらも不要。Windows Server 2025 は送信のみ必須。**署名必須にするとゲストアクセスも無効** | 確認 [36] |
| 複合機への影響 | Scan to Folder では複合機が SMB クライアント、PC がサーバー。24H2 Pro の PC へ送るには、複合機が SMB 署名に対応し、ゲストではなくユーザー認証で接続する必要がある。サーバー側の署名必須を外す `Set-SmbServerConfiguration -RequireSecuritySignature $false` は Microsoft が非推奨 | 確認 [36] |
| ゲストログオン（クライアント側） | 24H2 Pro は「安全でないゲストログオン」既定無効（Home は有効のまま）。これは PC→NAS 方向の話で、複合機→PC には直接関係しない | 二次 [37] |
| Windows Server 2028 Preview | SMBv1 が無くなり有効化もできない | 確認 [35] |

### 8.2 PC 側の推奨設定（ヘルパーが案内すべき項目）

| 項目 | 内容 | 確度 |
|---|---|---|
| 専用ローカルユーザー | スキャン受け取り専用のローカルアカウント（パスワード付き）を作り、複合機に登録。ゲスト不可 [36] を前提にする | 方針は確認 [36]、手順は要再確認 |
| 共有権限と NTFS 権限 | 共有フォルダーの共有アクセス許可と NTFS のアクセス許可の両方でそのユーザーに書き込み（変更）を与える | 要再確認 |
| ファイアウォール | 規則グループ「ファイルとプリンターの共有」を許可 | 要再確認 |
| ネットワークプロファイル | 「プライベート」（パブリックではファイル共有の規則が効かない） | 要再確認 |
| Microsoft アカウント / PIN | Microsoft アカウントで使う場合、SMB 認証には PIN ではなくアカウントのパスワード（ユーザー名はメールアドレス）が要る、パスワードレス設定だと使えない、という問題が知られる。一次資料未確認 | 未確認 |
| 名前で指定 | 署名を有効に働かせるため IP ではなく名前で接続を推奨（Microsoft の推奨。複合機は IP 指定が多い点に注意） | 確認 [36] |
| 時刻 | Kerberos/NTLMv2 認証で時刻ずれが問題になる（Brother は SNTP か正しい時刻設定を求める） | 確認(抜粋)（scan-vendors.md） |
| 代替 | 複合機内ボックス保存、FTP 送信、USB メモリ。FUJIFILM は SMBv1 旧機種にボックス保存を勧める | 確認（scan-vendors.md） |

---

## 9. K. スキャン to メール（SMTP）

| 事業者 | 日程・内容 | 確度 |
|---|---|---|
| Exchange Online（Microsoft 365） | 2024-04 告知の「2026-03-01 開始・04-30 完了」は改訂。2026-01-27 の改訂告知: **2026 年 12 月末に既存テナントで SMTP AUTH の基本認証を既定で無効**（管理者は再有効化可）、**2026 年 12 月以降に作られる新テナントでは既定で使えない**、**最終廃止日は 2027 年後半に発表**。OAuth は引き続き使える | 確認 [38] |
| Google（Gmail / Workspace） | 2024 年夏から新規の「安全性の低いアプリ」接続不可、**2025-03-14 にすべての Google アカウントで安全性の低いアプリへのアクセスを停止**（IMAP/SMTP/POP 等のパスワード認証）。スキャナ等は OAuth 化・アプリパスワード・別手段を案内 | 確認 [39]。Konica Minolta の資料は「2025-05-01 終了」と書いており日付が食い違う [40] |
| 古い複合機の TLS | Ricoh は Microsoft 365 の暗号スイート変更で、対応表に無い機種は OAuth 対応でも送受信できなくなると告知（2026-01） | 確認（記事経由。scan-vendors.md） |

各社の OAuth 対応状況は scan-vendors.md。ヘルパーとしては「Gmail はアプリパスワード（2 段階認証が前提）」「Microsoft 365 は OAuth 対応ファームか、SMTP AUTH を使わない経路」を案内するのが現実的（各社 FAQ の方針。確度は scan-vendors.md）。

---

## 10. モック・フィクスチャを作るときの要点

1. mDNS: 同じ機器が `_ipp._tcp`（`Scan=T` `Fax=T`）と `_uscan._tcp`（`rs=eSCL`）を出すケース、`_uscan` が 8080 のケース（HP）、ipp-usb 風に `127.0.0.1:60000` のケース、`uuid` が小文字のケース、`is` が無いケース（Epson）を用意 [15]〜[18]。
2. `rs` は `eSCL`・`/eSCL`・空・キー無しを試す（すべて `/eSCL/` 相当にするのが sane-airscan の挙動。空・無しは `/eSCL/`）[11]。
3. eSCL の ScannerCapabilities は 3.4 の HP（ADF 両面あり・octet-stream あり）と Kyocera（縦横違いの解像度・https の AdminURI）の 2 種。原稿台だけ（HP M28w の `is=platen`）も作る。
4. ScannerStatus は `Idle`＋`ScannerAdfEmpty`（紙なし）と `Processing` を返せるように。NextDocument の終わりは 404。
5. WSD: ProbeMatch の Types に `wscn`/`wprt` 系を併記（印刷+スキャン）、メタデータの Hosted に `:5358/WSDScanner` と `ScannerServiceType` [13]。eSCL と同じ UUID を使う変種も用意。
6. SNMP: スキャナ専用機は hrDeviceType=.1（other）の 1 行だけ、sysDescr `EPSON 10/100/1000 Ethernet USB Ext. Scan Server` [26]。複合機は printer の後に other が並ぶ。Ricoh 型 sysDescr（`… / RICOH Network Scanner C model / …`）。
7. 機種別の癖（Host ヘッダ、ScannerStatus 先行要求、TLS 即切断、300dpi 上限）は 3.5 の一覧から選んで再現する [12]。

---

## 未確認（次回の調査対象）

1. Windows の受信箱 eSCL ドライバの正式名・INF 名・PnP ハードウェア ID の形式、Windows 11 側で追加された KB。
2. WinRT `PairAsync` で WSD / DNS-SD（eSCL）の複合機を登録したときにスキャン機能まで入るか、必要な権限（UAC）、PowerShell 5.1 からの呼び出しの実例。
3. `Add-Printer`（IPP）でスキャン機能が作られるか。
4. Mopria eSCL 仕様本文（TXT キーの正式定義、必須要素）。`_uscans._tcp` の実例。
5. WS-Scan のスリープ時挙動（Hello/Bye、復帰時のメタデータ）。
6. ScanSnap iX・fi-7300NX・Brother ADS・Epson DS-xxxWN の sysDescr。
7. USB スキャナの互換 ID・MI_xx の実例、Web カメラとの判定方法の一次資料。
8. Microsoft アカウント / PIN と SMB 認証の関係の一次資料、ファイアウォール規則グループ名の一次資料。
9. Windows Protected Print モードがスキャンに与える影響（OpenPrinting は 24H2 でスキャンが壊れた報告を紹介しているが [44]、Microsoft の公式記述は未取得）。

## 出典

1. Microsoft Support, June 28, 2022—KB5014666 (OS Builds 19042.1806, 19043.1806, and 19044.1806) Preview — https://support.microsoft.com/en-us/servicing/os/windows-10/2022/06/june-28-2022-kb5014666-os-builds-19042-1806-19043-1806-and-19044-1806-preview
2. Mopria Alliance, Scan With Windows — https://mopria.org/scan-with-windows
3. Microsoft Q&A, Why is there no generic eSCL image/document Scanner driver for Windows?（2022-02-13）— https://learn.microsoft.com/en-us/answers/questions/733265/why-is-there-no-generic-escl-image-document-scanne
4. The Register, 2024-11-26（Windows 11 24H2 の eSCL USB 機の互換性ブロック）— https://www.theregister.com/2024/11/26/microsoft_escl_issue/
5. Microsoft Learn, USB IPP Multifunction Printer Drivers Fail in Windows 11（ms.date 2026-07-22）— https://learn.microsoft.com/en-us/troubleshoot/windows-hardware/drivers/known-issues-third-party-drivers
6. Microsoft Support, Install and use a scanner in Windows — https://support.microsoft.com/en-us/help/14088
7. Microsoft Learn, WIA with Web Services for Devices（ms.date 2017-04-20）— https://learn.microsoft.com/en-us/windows-hardware/drivers/image/wia-with-web-services-for-devices
8. Microsoft Learn, Sample INF File for a Web Services Scanner（ms.date 2023-05-08）— https://learn.microsoft.com/en-us/windows-hardware/drivers/image/sample-inf-file-for-a-web-services-scanner
9. Microsoft Learn, Installing Printers that Support Web Services for Devices（ms.date 2025-04-30）— https://learn.microsoft.com/en-us/windows-hardware/drivers/print/web-services-device-installation
10. Microsoft Learn, Enumerate devices over a network（ms.date 2023-05-04）— https://learn.microsoft.com/en-us/windows/apps/develop/devices-sensors/enumerate-devices-over-a-network
11. sane-airscan airscan-mdns.c（master, 2026-11-25 取得）— https://github.com/alexpevzner/sane-airscan/blob/master/airscan-mdns.c
12. sane-airscan airscan-escl.c（同上）— https://github.com/alexpevzner/sane-airscan/blob/master/airscan-escl.c
13. sane-airscan airscan-wsdd.c / airscan-wsd.c（同上）— https://github.com/alexpevzner/sane-airscan/blob/master/airscan-wsdd.c , https://github.com/alexpevzner/sane-airscan/blob/master/airscan-wsd.c
14. sane-airscan README（動作確認表）— https://github.com/alexpevzner/sane-airscan/blob/master/README.md
15. sane-devel 2020-11-04（Epson XP-4100 の avahi-browse）— https://www.mail-archive.com/sane-devel@alioth-lists.debian.net/msg02304.html
16. Linux Mint Forums 2020-06-29（Canon MF642C の avahi-browse）— https://forums.linuxmint.com/viewtopic.php?t=322031
17. Linux Mint Forums 2022-01-03（Xerox C235 の avahi-browse）— https://forums.linuxmint.com/viewtopic.php?t=364633
18. Launchpad hplip bug 1811504 comment 7（2019-01-12、HP LaserJet MFP M28w）— https://answers.launchpad.net/ubuntu/+source/hplip/+bug/1811504/comments/7
19. manuc66/node-hp-scan-to protocol_doc「HP PageWide Pro 477dw MFP.md」（実機の eSCL 応答）— https://github.com/manuc66/node-hp-scan-to/blob/master/protocol_doc/HP%20PageWide%20Pro%20477dw%20MFP.md
20. OpenPrinting go-mfp modeling/examples/Kyocera-ECOSYS-M2040dn.py — https://github.com/OpenPrinting/go-mfp/blob/master/modeling/examples/Kyocera-ECOSYS-M2040dn.py
21. Mopria eSCL Specification（配布ページ。本文未取得）— https://mopria.org/MopriaeSCLSpecDownload.php
22. Microsoft Learn, Error Codes (WIA)（ms.date 2018-05-31）— https://learn.microsoft.com/en-us/previous-versions/windows/desktop/wia/-wia-error-codes
23. Microsoft Learn, FormatID Constants（WIA Automation）— https://learn.microsoft.com/en-us/previous-versions/windows/desktop/wiaaut/-wiaaut-consts-formatid
24. Microsoft Learn, WIA_DPS_DOCUMENT_HANDLING_SELECT（ms.date 2021-09-30）— https://learn.microsoft.com/en-us/windows-hardware/drivers/image/wia-dps-document-handling-select
25. TWAIN DSM（GitHub）と TWAIN.org フォーラム「64 bit twain only sees 64 bit twain drivers」— https://github.com/twain/twain-dsm , https://twain.org/forums/topic/64-bit-twain-only-sees-64-bit-twain-drivers/
26. LibreNMS tests/snmpsim（epson-scanner_ds-860 / epson / ricoh_mpc3002 / sharp_mxm266nv / konica_c250i）と os_detection/epson-scanner.yaml — https://github.com/librenms/librenms/tree/master/tests/snmpsim , https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/epson-scanner.yaml
27. HPLIP 3.22.10 io/hpmud/hpmud.h（HPMUD_SCANTYPE）・data/models/models.dat — https://sources.debian.org/src/hplip/3.22.10+dfsg0-2/io/hpmud/hpmud.h , https://sources.debian.org/src/hplip/3.22.10+dfsg0-2/data/models/models.dat
28. sane-pixma(5) man page — https://manpages.debian.org/testing/libsane-common/sane-pixma.5.en.html
29. Epson, What are the port numbers for Epson network printers? — https://epson.com/faq/SPT_C11CK18201~faq-0000525-shared
30. sane-backends backend/epsonds-net.c・epson2_net.c — https://gitlab.com/sane-project/backends/-/blob/master/backend/epsonds-net.c , https://gitlab.com/sane-project/backends/-/blob/master/backend/epson2_net.c
31. Brother オンラインユーザーズガイド（ネットワークスキャンのポート UDP 54925）— https://support.brother.com/g/s/id/htmldoc/mfc/mfcl8395cdw/use/html/GUID-9BE6EB6D-E57E-4E81-A2E4-2E4205064410_1.html
32. Brother ADS-4300N/4700W/4900W オンラインユーザーズガイド（使用ポート）— https://support.brother.com/g/s/id/htmldoc/ads/cv_ads4300n/use/html/GUID-78664BF7-D3F6-4C09-9086-31437E12EEBF_185.html
33. USB-IF, Defined Class Codes — https://www.usb.org/defined-class-codes
34. linux-usb.org usb.ids（Version 2026.06.26）— http://www.linux-usb.org/usb.ids
35. Microsoft Learn, SMBv1 Availability: Windows Server and Windows（ms.date 2026-11-18）— https://learn.microsoft.com/en-us/windows-server/storage/file-server/troubleshoot/smbv1-not-installed-by-default-in-windows
36. Microsoft Learn, Control SMB signing behavior（ms.date 2025-08-13）— https://learn.microsoft.com/en-us/windows-server/storage/file-server/smb-signing
37. Microsoft Learn, Enable insecure guest logons in SMB2 and SMB3 / Storage at Microsoft blog「Accessing a third-party NAS with SMB in Windows 11 24H2 may fail」— https://learn.microsoft.com/en-us/windows-server/storage/file-server/enable-insecure-guest-logons-smb2-and-smb3 , https://techcommunity.microsoft.com/blog/filecab/accessing-a-third-party-nas-with-smb-in-windows-11-24h2-may-fail/4154300
38. Exchange Team Blog, Updated Exchange Online SMTP AUTH Basic Authentication Deprecation Timeline（2026-01-27）— https://techcommunity.microsoft.com/blog/exchange/updated-exchange-online-smtp-auth-basic-authentication-deprecation-timeline/4489835
39. Google Workspace ヘルプ, Transition from less secure apps to OAuth（2026-11-10 更新）— https://knowledge.workspace.google.com/admin/sync/transition-from-less-secure-apps-to-oauth
40. Konica Minolta, OAuth2.0 support notice for SMTP authentication（PDF）— https://www.konicaminolta.com/global-en/security/notices/pdf/OAuth2.0_support_notice_for_SMTP_authentication.pdf
41. Microsoft Store, Windows Scan（9WZDNCRFJ3PV）— https://www.microsoft.com/p/windows-scan/9wzdncrfj3pv
42. Microsoft Q&A, Install Windows Fax and Scan on my computer — https://learn.microsoft.com/en-us/answers/questions/5626184/install-windows-fax-and-scan-on-my-computer
44. OpenPrinting News, Windows Protected Print vs. Scanning under Windows（2025-01-20）— https://openprinting.github.io/OpenPrinting-News-Windows-Protected-Print-vs.-Scanning-under-Windows
46. ittrip「Fix Windows 11 24H2 Brother Scanner Driver Error (eSCL Class Solution)」（第三者ブログ）— https://en.ittrip.xyz/windows11/windows11-24h2-scanner-bug
48. Epson UK FAQ KA-01734（Windows 11 on ARM の汎用スキャナドライバ）— https://www.epson.co.uk/en_GB/faq/KA-01734
