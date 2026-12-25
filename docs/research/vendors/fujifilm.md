# FUJIFILM Business Innovation（旧 富士ゼロックス）

- 調査日: 2026-11-23
- 情報の断面: IANA PEN（2026-11-23 取得。PEN 297 の登録名が FUJIFILM Business Innovation Corp.）、LibreNMS テストデータ（2026-11-23 時点）、foomatic-db（2026-09-04 コミット）、FUJIFILM ドライバ配布ページ（2026-11-23 取得）
- 次回見直し目安: 2027-05-23（6か月）

## 1. 社名とブランドの断面

- PEN 297 の登録名は「FUJIFILM Business Innovation Corp.」[確認][1]。旧名（富士ゼロックス）からの改称時期は今回公式資料で確認しておらず、2021 年 4 月とされるが [要再確認]。
- SNMP・Device ID には旧ブランド `FUJI XEROX` と新ブランド `FUJIFILM` が両方出る [確認][2][3]。アプリの照合は両方を同一メーカーとして扱う必要がある。
- 機種系列: DocuPrint（プリンタ）、DocuCentre・ApeosPort（複合機、富士ゼロックス時代）、Apeos・ApeosPro（現行）[確認（名称のみ）][2]。

## 2. PDL

| PDL | 例 | 根拠 |
|---|---|---|
| HBPL（ホストベース） | `MFG:FUJI XEROX;CMD:HBPL;MDL:DocuPrint CM215;CLS:PRINTER;` | [確認][3] |
| PCL / PCL XL / PS / PDF ＋ HBPL | `MFG:FUJI XEROX;CMD:PJL,PCLXL,PCL,PDF,HBPL,POSTSCRIPT;MDL:DocuPrint CM305 df;DES:FUJI XEROX DocuPrint CM305 df;CLS:PRINTER;` | [確認][3] |
| ART EX（富士ゼロックス独自） | 国内向けドライバで使われる。仕様・CMD 上の表記は未確認 | 未確認 |

## 3. SNMP

| 項目 | 値の例 | 根拠 |
|---|---|---|
| sysDescr（旧ブランド） | `FUJI XEROX ApeosPort-VI C4471;ESS1.0.217,IOT 52.54.1,FIN C5.5.0,ADF 23.20.0,PANEL 10.17.4,BOOT 1.0.63,SJFI3.8.0,SSMI1.26.0,CNTS 12.1.12,Plugin 1.1.2` | [確認][2] |
| 同（プリンタ） | `FUJI XEROX DocuPrint CM305 df; Net 16.41,ESS 201210101131,IOT 03.00.05` | [確認][2] |
| sysDescr（新ブランド） | `FUJIFILM Apeos C7580`、`FUJIFILM ApeosPro C810`（版情報なし） | [確認][2] |
| sysObjectID | 旧: `1.3.6.1.4.1.297.1.11.93.1.*`（例 `.93.1.35.34.7.1`）/ 新: `1.3.6.1.4.1.297.1.11.93.2.*`（例 `.93.2.1.2.3.5`） | [確認][2] |
| PEN | 297 | [確認][1] |
| 既定 community | 未確認 | — |

- LibreNMS は旧 `297.1.11.93.1.` を Xerox、新 `297.1.11.93.2.1` を fujifilmprinter として判定 [確認][2]。
- sysDescr は「機種名 + `;` + 部品ごとの版」。機種名は最初の `;` まで。

## 4. LPD・探索・mDNS

- 富士ゼロックス DocuCentre DC220/230/265 の LPD キューは `lp`（古い機種）[二次][4]。現行機は未確認。
- 独自探索プロトコル、mDNS の `ty` 実値は未確認。

## 5. Windows ドライバ事情

- 機種別の「FUJIFILM Printer Driver (PCL6)（Microsoft WHQL 認証）」が提供され、富士ゼロックス製品の適合機種も対象に含む [二次][5]。
- 汎用（グローバル）ドライバの名称・範囲は未確認。

## 6. 公式情報源

- FUJIFILM Business Innovation ダウンロード — https://www.fujifilm.com/fb/download

## 出典

1. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
2. LibreNMS fujifilmprinter / xerox 定義・tests/snmpsim — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/fujifilmprinter.yaml , https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/xerox.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
3. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
4. Brooks Internet Software, LPR Queue Names — https://www.brooksnet.com/lpd-queue-names-network-print-servers/
5. FUJIFILM, DocuPrint CP500 d 用 PCL6 ドライバ（Windows 11 64bit）— https://www.fujifilm.com/fb/download/docuprint/cp500d/win11_64e/pcl_w
