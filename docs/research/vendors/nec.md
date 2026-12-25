# NEC（日本電気）

- 調査日: 2026-11-23
- 情報の断面: IANA PEN（2026-11-23 取得）のみ。それ以外は今回の調査で一次資料に当たれていない
- 次回見直し目安: 2027-02-23（3か月。未確認が多いため早めに再調査）

## 確認できたこと

- PEN 119 = NEC Corporation [確認][1]（プリンタ用の枝の OID 構成は未確認）。

## 未確認（推測で埋めない）

- MultiWriter / Color MultiWriter 系の世代と年代、PDL（NPDL・201PL と呼ばれる言語の仕様と CMD 上の表記）
- sysDescr / sysObjectID / Device ID の実値、LPD キュー名、mDNS、独自探索
- プリンタ事業の現状とドライバ配布状況、IPP クラスドライバ対応

## 次回調べる先

- NEC プリンタ サポート（https://jpn.nec.com/printer/ ）[要再確認]
- LibreNMS / foomatic-db に NEC の項目は今回の抽出では見つからなかった

## 出典

1. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
