# Panasonic（パナソニック）

- 調査日: 2026-11-23
- 情報の断面: IANA PEN（2026-11-23 取得）のみ
- 次回見直し目安: 2027-02-23（3か月）

## 確認できたこと

- PEN 258 = Matsushita Electric Industrial Co., Ltd.（旧社名で登録）。ほかに Panasonic 名義の PEN が複数ある（396、12329 など、いずれもプリンタとの関係は未確認）[確認][1]
- LibreNMS に `panasonic-ns` 定義はあるがプリンタ用ではない（ファイル名から判断。内容未確認）[2]

## 未確認

複合機（Panafax / Workio 等）・プリンタの事業終了時期、PDL、sysDescr、Device ID、mDNS、LPD、Windows ドライバ。

## 出典

1. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
2. LibreNMS os_detection 一覧 — https://github.com/librenms/librenms/tree/master/resources/definitions/os_detection
