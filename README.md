# プリンタかんたん接続（printer-setup）

ネットワーク・USB のプリンタ・スキャナ・複合機を自動で探して、Windows への登録（ポート・ドライバ・プリンタ追加、スキャナの追加の案内、テスト印刷・テストスキャン）までアシストする Windows アプリ。
Microsoft Store で公開しています。

## できること（v0.1）

| 区分 | 内容 |
|---|---|
| 探索（ネットワーク） | mDNS/Bonjour（`_ipp` `_ipps` `_pdl-datastream` `_printer`）、WS-Discovery（Probe＋メタデータ Get）、SNMP v2c/v1（hrDeviceType・Printer-MIB）、ポート確認（631/9100/515・同じ /24 だけ） |
| 探索（USB） | `USBPRINT\*`・USB クラス 07・IPP over USB（Prot_04）。ドライバ未導入（コード 28）も判定 |
| 判定 | IPP Get-Printer-Attributes で IPP Everywhere / Mopria / AirPrint を判定 → ドライバなし（Microsoft IPP Class Driver） |
| 接続 | IPP（`Add-Printer -IppURL`）、RAW 9100 / LPR 515 ＋ 入っているドライバ or Microsoft PCL6/PS クラスドライバ |
| ドライバ | 同梱しない。メーカー公式ページへのリンク（`src-tauri/catalog/vendors.json`） |
| スキャン（探索） | mDNS `_uscan` `_uscans` `_scanner`・`_ipp` の `Scan=T`、WSD の `wscn:ScanDeviceType`、SNMP の sysDescr（Scan Server・Network Scanner）、USB の Image クラス・コード 28＋スキャナのベンダー ID（カメラは除外）、USB 複合機の MI_xx をまとめる |
| スキャン（判定） | eSCL の ScannerCapabilities（mDNS の場所 → 80/8080/9095）。Windows の版（eSCL クラスドライバは Win11・Win10 19042〜19045 の UBR 1806 以降）で eSCL → WSD → USB(WIA) → メーカーのソフトの順に選ぶ |
| スキャン（つなぐ・ためす） | ネットワーク機は Windows の「デバイスの追加」を案内して追加を確認。WIA でテストスキャン（ピクチャに保存）。Windows スキャン アプリ・複合機の管理画面を開く |
| スキャン to フォルダ | UAC 1 回で保存フォルダ・SMB 共有「Scan」・送信用ユーザー scanuser（非表示・ランダム パスワード）・ファイル共有の FW 規則（プライベートだけ）を作り、複合機に入れる値を表示。「元に戻す」で共有とユーザーを消す。SMB1 は有効にしない（`src-tauri/src/scanfolder.rs`） |
| 画面 | かんたんモード（さがす→えらぶ→たしかめる→つなぐ→ためす）／詳細設定モード（全結果・生データ・IP 手入力・方式とドライバの手動選択） |

管理者権限が要るのは「つなぐ／設定する」のときだけ（UAC で PowerShell を昇格し、スクリプトは `-EncodedCommand` で渡す）。

## 開発

```powershell
npm install
npm run dev      # 開発起動
npm run build    # src-tauri/target/release/bundle/nsis/ に EXE インストーラ
npm test         # OSS ライセンス一覧が最新か＋単体テスト＋全フィクスチャの期待値チェック
npm run licenses # 依存を変えたら打つ（src/licenses.json を作り直す）
npm run test:install # インストール・アップデートの状態マトリクス（先に npm run build）
npm run test:sim # シミュレータとソケット越しに往復するテスト
npm run mock     # 模擬プリンタ・スキャナ 98 台を 127.0.0.10〜 に立てる（Ctrl+C で終了）
npm run dev:mock # 上のシミュレータ相手にアプリを起動（登録はせず、スクリプトを表示するだけ）
```

### モック（模擬プリンタ）
- 定義: `src-tauri/fixtures/printers/*.json`（メーカー別。1 台ごとに mDNS/WSD/SNMP/IPP/ポートの応答と、期待する結果 `expect` を書く）。
- 34 社すべてに 1 台以上（スキャナ・複合機は `scanners-network.json` と `scanners-usb.json`。eSCL 機は `net.escl` に ScannerCapabilities の中身を書き、期待は `expect.functions` と `expect.scan`）。古い機種（SNMP v1 だけ・LPR だけ・JetDirect 外付け・パラレル LPT）や、スリープ中・コミュニティ名変更などのくせも入れている。
- 未対応で見つからない／判定できないものは `expect.gap` に理由を書いて「既知のすき間」として残す（いまは 8 件: Canon BJNP、スリープ中の WSD だけ、ポートしか開いていない機種、Lexmark Optra の PDL、SNMP コミュニティ名、ScanSnap・fi-7300NX の独自方式、Panasonic のスキャナ ドライバ）。
- 環境変数 `PRINTER_SETUP_MOCK=1` で、アプリはスキャン先を 127.0.0.0/24 に、mDNS/USB をシミュレータの制御 API（127.0.0.1:8631）に切り替える。`PRINTER_SETUP_FIXTURES` で定義フォルダを差し替えられる。
- 443 は Windows が予約しているので立てない（IPPS 機は 631 の IPP と mDNS `_ipps` で表す）。

- 画面: `src/`（素の HTML/CSS/JS、アイコンは `src/icons.js` の SVG）。ブラウザで直接開くと `src/mock.js` のダミーで動く。
- 本体: `src-tauri/src/`（`discovery/` 探索、`ipp.rs`、`catalog.rs` おすすめ判定、`setup.rs` 登録、`escl.rs` eSCL、`scan.rs` スキャンの判定・テストスキャン、`scanfolder.rs` スキャン to フォルダ）。調査は `docs/research/scan-protocols.md`・`docs/research/scan-vendors.md`。
- サイレントインストール: NSIS の `/S`（Store の MSI/EXE 提出で使う）。

### 画面の言葉・用語辞典
- 画面の言葉は `src/glossary.js` の用語辞典に合わせる（冒頭に表記ルール）。新しい項目を足したら、画面の横に `ib('項目ID')` で ⓘ を置く。

### ライセンス・提供元
- 提供元: 株式会社ハシトシステム。利用規約・プライバシーポリシーは hashitosystem.com（利用規約 第1条がアプリストア経由のソフトウェアも対象にしている）。
- 同梱 OSS の一覧は `scripts/gen-licenses.mjs` が `cargo metadata` から作る（EXE に入る通常依存だけ）。アプリのフッター →「オープンソース ライセンス」で見られる。

### インストールとアップデート
- EXE インストーラ（Store 以外で配る場合）は、新しい版を上から入れるとそのまま更新になる（`/S` でサイレント）。状態ごとの決まりは [docs/install-matrix.md](docs/install-matrix.md)。ダウングレードは断る（`allowDowngrades: false`）。

### Microsoft Store（MSIX）
- Store には MSIX で出す（更新は Store が配る）。ID は `store/msix.json`（Partner Center の「製品 ID」の値。Store ID 9NN04718DWL2）。
- `npm run build` のあと `npm run build:msix` → `src-tauri/target/msix/PrinterSetup_<版>_x64.msix`（署名なし。Store が署名し直す）。版は `tauri.conf.json` の version に 4 つ目の 0 を足したもの。前に出した版より大きくする。
- この PC で試す: 開発者モードをオンにして `Add-AppxPackage -Register src-tauri\target\msix\layout\AppxManifest.xml`。外すときは `Get-AppxPackage hashito.49721B7454B61 | Remove-AppxPackage`（Store 版を入れる前に外す）。
- スクリーンショットは `store/screenshots/`（`npm run screenshots` で撮り直し）。
- タスクバー用に `Square44x44Logo.targetsize-NN(_altform-unplated / _altform-lightunplated)` と `resources.pri`（makepri）を同梱する。無いと Windows が 44px のロゴをアクセントカラーの下地に載せ、角丸の四隅にその色が出る。
- MSIX でも `%TEMP%` は振り替えられない（登録結果の受け渡しファイルはそのまま使える）。UAC の昇格もパッケージの中から動く（2026-11-23 に確認）。

手動テストは [MANUAL_TEST.md](MANUAL_TEST.md)。

## オープンソースとして

プリンタかんたん接続は [MIT ライセンス](LICENSE)のオープンソース ソフトウェアです。著作権は株式会社ハシトシステムにあります。

- 入手: [Microsoft Store](https://apps.microsoft.com/detail/9NN04718DWL2)（無料・自動で更新）か、[GitHub の Releases](https://github.com/hashito/printer-setup/releases/latest) の ZIP。ZIP は展開して `printer-setup.exe` を起動します（インストール不要・自動更新なし）
- 不具合の報告・要望は GitHub の Issues へ。直してくれる場合は Pull Request を歓迎します（大きな変更は先に Issue で相談してください）
- セキュリティの問題は Issues に書かず、GitHub の「Security」→「Report a vulnerability」から知らせてください
- MIT ライセンスが許すのはコードの利用です。アプリの名前とアイコンは、改変版を配るときは別のものに変えてください
- 無保証です。文中の他社の製品名・会社名は各社の商標で、このアプリは各社とは関係がありません

English: This app is open source under the MIT License. Issues and pull requests are welcome in Japanese or English.
