# Zebra Technologies（ラベルプリンタ）

- 調査日: 2026-11-23
- 情報の断面: Zebra 公式ドキュメント（docs.zebra.com、ZebraNet 旧資料、2026-11-23 取得）、LibreNMS テストデータ、IANA PEN
- 次回見直し目安: 2027-05-23（6か月）

## PDL

- ZPL（ZPL II）、旧 EPL。プログラミングガイドは Zebra 公式 [要再確認][3]。SGD（Set-Get-Do）コマンドで設定値を読み書き（`ip.port`、`ip.port_alternate` など）[二次][2]。

## ポート・探索

| 用途 | ポート | 根拠 |
|---|---|---|
| ネットワーク探索 | UDP 4201（ZebraNet プリントサーバーの探索宛先。管理ツール側は動的ポート） | [確認][1][4] |
| RAW 印刷 | TCP 9100 | [確認][1] |
| 主 / 代替印刷ポート | `ip.port` / `ip.port_alternate`。既定は「主 6101・代替 9100」との利用者回答あり（9100 既定とする資料と食い違うため要実機確認） | [二次][5] |

4201 の探索パケット形式は未確認。マルチキャスト/ブロードキャストが遮断されると見つからない [二次][5]。

## SNMP [確認][6]

| 項目 | 値 |
|---|---|
| sysDescr | `ZebraNet Wired PS`（テストデータでは 16 進文字列で記録）、`Zebra Wired` |
| sysObjectID | `1.3.6.1.4.1.683.6.0`（683 = Extended Systems。旧 ZebraNet プリントサーバー）、`1.3.6.1.4.1.10642.1.1`（10642 = Zebra Technologies） |

PEN は IANA で確認 [7]。LibreNMS は `.1.3.6.1.4.1.683.` / `.1.3.6.1.4.1.10642.` で判定 [6]。

## LPD

- IBM i の資料で Zebra（ZPL）の LPR キュー例として `RAW` [二次][8]。

## 未確認

Device ID、mDNS、Windows ドライバ（ZDesigner）の現行版、IPP 対応。

## 出典

1. Zebra, Protocols Used By ZebraNet Print Servers — https://support.zebra.com/cpws/docs/znet2/ps_firm/znt2_ports.htm
2. Zebra ZT411 User Guide, Network Settings — https://docs.zebra.com/us/en/printers/industrial/zt411-zt421-industrial-printer-user-guide/r-zt211-zt111-network-settings.html
3. Zebra ZPL Programming Guide — https://docs.zebra.com/us/en/printers/software/zpl-pg.html
4. Zebra Print User Guide, Communications — https://docs.zebra.com/us/en/printers/software/zebra-print-ug/c-zprint-introduction/r-zprint-communications.html
5. Zebra Developer Forum「how to get the port number of label printer」— https://developer.zebra.com/thread/35222
6. LibreNMS zebra 定義・tests/snmpsim/zebra*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/zebra.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
7. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
8. IBM Support, Information on Printers（Ricoh 版ページ内の例）— https://www.ibm.com/support/pages/information-printers-ricoh
