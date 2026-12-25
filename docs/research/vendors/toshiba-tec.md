# Toshiba TEC（東芝テック）

- 調査日: 2026-11-23
- 情報の断面: LibreNMS テストデータ（2026-11-23 時点）、IANA PEN
- 次回見直し目安: 2027-05-23（6か月）

## 製品系統

- 複合機 e-STUDIO、ラベル/バーコードプリンタ B-EV4・B-FV4・B-SX5T など [確認（機種名）][1]。
- e-STUDIO の一部は Lexmark OEM（下記 SNMP）[確認][1]。
- ラベル機の PDL（TPCL と呼ばれる独自言語とされる）は未確認。

## SNMP

| 機種 | sysDescr | sysObjectID | 根拠 |
|---|---|---|---|
| e-STUDIO2505AC | `TOSHIBA e-STUDIO2505AC` | `1.3.6.1.4.1.1129.2.3.58.2` | [確認][1] |
| e-STUDIO305CS（Lexmark OEM） | `TOSHIBA e-STUDIO305CS version NH63.GM.N639 kernel 3.0.0 All-N-1` | `1.3.6.1.4.1.641.2.71107164`（**Lexmark の PEN**） | [確認][1] |
| B-EV4 / B-FV4 / B-SX5T（ラベル） | `TOSHIBA TEC B-EV4` 等 | `.1.3.6.1.4.1.1129.1.2.1`（**先頭にドット付きの値として記録**） | [確認][1] |

- PEN 1129 の登録名は「Tec Corporation」[確認][2]。
- LibreNMS は sysObjectID `.1.3.6.1.4.1.1129.1.2.` か sysDescr `TOSHIBA e-STUDIO` で判定 [確認][1]。
- ラベル機の sysObjectID 値がテストデータで先頭ドット付き文字列になっている点は、記録の仕方の問題か実機の応答かは未確認。モックでは OID 文字列の先頭ドットを許容するパーサにしておくとよい。

## 未確認

Device ID 実値、LPD キュー名、mDNS、既定 community、Windows ドライバ（Universal Printer 2 等の名称）、ラベル機の探索方式。

## 公式情報源

- 東芝テック 複合機ドライバ — https://www.toshibatec.co.jp/

## 出典

1. LibreNMS toshiba-tec 定義・tests/snmpsim/toshiba-tec_*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/toshiba-tec.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
2. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
