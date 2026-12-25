# HP（Hewlett-Packard / HP Inc.）

- 調査日: 2026-11-23
- 情報の断面: HPLIP 3.22.10（Debian 版ソース）、CUPS master（2026-11-23）、LibreNMS テストデータ（最新サンプルは CIDATE 06/17/2025）、HP JetDirect 管理者ガイド（旧版、第三者サイト掲載）、ipp-usb quirks（2026-11-23）
- 次回見直し目安: 2027-05-23（6か月）

## 1. 世代と PDL（1284 CMD に現れる語）

| 系統 | CMD の例 | 根拠 |
|---|---|---|
| LaserJet（PCL 系） | `PJL,MLC,PCL,PCLXL,POSTSCRIPT`（LaserJet 1220） | [確認][1] |
| LaserJet ホストベース | `ACL`（LaserJet 1022n、P1005） | [確認][1] |
| DeskJet / Photosmart / PSC | `MLC,PCL,PML,DW-PCL,DESKJET,DYN`、`LDL` | [確認][1] |
| 現行 LaserJet（FutureSmart 等） | `PJL,PML,PCLXL,URP,PCL,PDF,POSTSCRIPT`、`CID:HPLJPDLV1` | [確認][2] |
| 廉価 LaserJet MFP | `PJL,PML,URP`、`CID:HPLJPCLMSMV1` | [確認][2] |
| 旧 Samsung 系の HP Laser | 未確認（ipp-usb で `HP Inc. HP Laser MFP 135a`・`HP Laser 107a` がブラックリスト）[3] | [3] |

- `MFG` が `Hewlett-Packard` / `HP` / `hp` / `HEWLETT-PACKARD` と揺れる。2020 年代の機種でも `Hewlett-Packard` を返すもの（M452nw、M252dw、M880）と `HP` を返すもの（M130nw、M480）が混在 [確認][1][2]。

## 2. 独自探索: SLP（hpnp）

HPLIP の実装 [確認][4]:
- 宛先 224.0.1.60:427/udp（IANA 名 hp-device-disc、登録 1997）[5]、TTL 既定 4。
- SLPv1 AttrRqst: `01 06 00 2c 00 00 65 6e 00 03` + XID 2 バイト + `00 00` + `00 18` + `service:x-hpnp-discover:` + `00 00 00 00`（ver=1、func=6、長さ 44、言語 `en`、文字コード 3）。
- 応答ヘッダを `!BBHBBHHHHH`（16 バイト）で読み、後続の属性文字列から `(x-hp-p1=...)`、`(x-hp-p2=...)`、`(x-hp-p3=...)`、`(x-hp-num_port=...)`、`(x-hp-hn=...)`、`(x-hp-ip=...)`、`(x-hp-mac=...)`、`(x-hp-prod_id=...)` を取り出す。`num_port` 0 は内蔵 NIC。
- 3329/tcp・udp も hp-device-disc として登録 [5]。用途の詳細は未確認。

## 3. SNMP

| 項目 | 値の例 | 根拠 |
|---|---|---|
| sysDescr（新） | `HP ETHERNET MULTI-ENVIRONMENT,SN:VNCRC48198,FN:4Q817L4,SVCID:31339,PID:HP LaserJet MFP M130nw` | [確認][2] |
| sysDescr（FutureSmart/JetDirect） | `HP ETHERNET MULTI-ENVIRONMENT,ROM none,JETDIRECT,JD149,EEPROM JOL25090080,CIDATE 06/17/2025` | [確認][2] |
| sysDescr（旧外付け） | `HP ETHERNET MULTI-ENVIRONMENT,ROM J.sp.00,JETDIRECT EX,JD28 EEPROM 5.58` | [確認][2] |
| sysDescr（旧） | `JETDIRECT,JD128,EEPROM V.28.65` 形式の報告あり | [二次][6] |
| sysObjectID | `1.3.6.1.4.1.11.2.3.9.1`（古い例で `1.3.6.1.4.1.11.1`） | [確認][2] |
| hrDeviceDescr.1 | `HP LaserJet MFP M130nw`、`HP Color LaserJet flow MFP M880` | [確認][2] |
| Device ID OID | `1.3.6.1.4.1.11.2.3.9.1.1.7.0` | [確認][2][7] |
| PEN | 11 = Hewlett-Packard | [確認][8] |
| 既定 community | 未確認 | — |

- sysDescr の `PID:` に**ユーザーが付けた名前**が入る例がある（`PID:Purchasing Color Laser`）[確認][2]。機種名を sysDescr から取らず hrDeviceDescr / Device ID を使うこと。
- LibreNMS の判定: sysDescr に `JETDIRECT` / `HP ETHERNET MULTI-ENVIRONMENT` / `HP Laser MFP`、または sysObjectID `.1.3.6.1.4.1.11.2.3.9.1` [確認][2]。
- SNMPv3 の context 名 `Jetdirect` に関する HP コミュニティの質問あり [二次][9]。v3 の詳細仕様は未確認。
- 古い JetDirect は管理パスワードを SNMP で読める脆弱性（CERT VU#377003）[二次][10]。

## 4. 1284 Device ID の実例（SNMP で取得）[確認][2]

```
MFG:Hewlett-Packard;CMD:PJL,PML,PCLXL,URP,PCL,PDF,POSTSCRIPT;MDL:HP Color LaserJet M452nw;CLS:PRINTER;DES:Hewlett-Packard Color LaserJet M452nw;MEM:MEM=105MB;COMMENT:RES=600x8;LEDMDIS:USB#ff#04#01;CID:HPLJPDLV1;IPP-E:FF-04-01,FF-04-01,FF-09-01,FF-09-01;MCT:PR;MCL:DL;MCV:2.2;
MFG:HP;CMD:PJL,PML,URP;MDL:HP LaserJet MFP M129-M134;CLS:PRINTER;DES:HP LaserJet MFP M130nw;...;CID:HPLJPCLMSMV1;IPP-E:...;eSCL:FF-04-01,...;MCT:MF;...
MFG:HP;CMD:PJL,PCLXL,PCL,PDF,POSTSCRIPT;CID:HPLJPDLV1;MDL:HP Color LaserJet MFP M480;CLS:PRINTER;DES:HP Color LaserJet MFP M480;MCT:MF;MCL:EN;MCV:8.16;
```

- `MDL` がシリーズ名（`M129-M134`）で、個別機種は `DES` 側にある例 [2]。
- `IPP-E:` / `eSCL:` / `LEDMDIS:` は USB インターフェースの class/subclass/protocol（`FF-04-01` 等）を列挙していると読めるが、HP の公式定義は未確認。
- `CID` はキー順の先頭近くに来ることもある（M480）。キー順に依存しないパーサにすること。

## 5. mDNS

- HPLIP のログ例: `ty: HP ENVY 5640 series`、`usb_MFG: HP`、`usb_MDL: ENVY 5640 series`、`product: (HP ENVY 5640 series)`、`kind: document,envelope,photo,postcard` [二次][11]
- `_uscan._tcp` で `ty=HP LaserJet MFP M28-M31` [二次][11]
- `ty` キーが無い HP 機の報告がある（OfficeJet Pro 8020）[二次][11]
- HPLIP は `avahi-browse -kprt _printer._tcp` の `ty` から Device ID を組み立てる [二次][11]

## 6. LPD キュー名（JetDirect）[二次][12]

| キュー | 動作 |
|---|---|
| `raw`（外付けは `raw1`〜`raw3`） | 無加工（PCL/PS/HP-GL/2） |
| `text`（`text1`〜） | 各行に CR を付加 |
| `auto`（`auto1`〜、新しいファームのみ） | 自動判別。既定キュー名が AUTO の機種あり |
| `binps`（`binps1`〜） | バイナリ PostScript |
| それ以外 | `raw1` として扱う |

## 7. IPP-USB の癖（ipp-usb quirks）[確認][3]

M28-M31 は keep-alive 必須、OfficeJet Pro 8730 は close 必須、OfficeJet Pro 8710 はソフトリセット、Photosmart 6520 / ENVY 5530 は FAX 無効化、Color LaserJet Flow 系は初期化 20 秒待ち、LaserJet M406 はスキャン無効化。

## 8. Windows ドライバ事情

- HP Universal Print Driver（UPD、PCL6 / PS）が汎用ドライバとして提供されている [要再確認][13]。対応 OS・最新版は未確認。
- IPP クラスドライバ: 現行機の多くが Mopria 認証と言われるが、機種ごとの確認は未確認。

## 9. 公式情報源

- HP サポート — https://support.hp.com/
- HPLIP — https://developers.hp.com/hp-linux-imaging-and-printing

## 出典

1. OpenPrinting foomatic-db — https://github.com/OpenPrinting/foomatic-db/tree/master/db/source/printer
2. LibreNMS jetdirect 定義・tests/snmpsim/jetdirect*.snmprec — https://github.com/librenms/librenms/blob/master/resources/definitions/os_detection/jetdirect.yaml , https://github.com/librenms/librenms/tree/master/tests/snmpsim
3. OpenPrinting ipp-usb quirks（HP.conf・blacklist.conf）— https://github.com/OpenPrinting/ipp-usb/tree/master/ipp-usb-quirks
4. HPLIP base/slp.py — https://sources.debian.org/src/hplip/3.22.10+dfsg0-2/base/slp.py
5. IANA マルチキャスト・ポート登録 — https://www.iana.org/assignments/multicast-addresses/multicast-addresses.txt , https://www.iana.org/assignments/service-names-port-numbers/service-names-port-numbers.csv
6. Lansweeper コミュニティ（旧 URL、現在はリダイレクト）— https://community.lansweeper.com/t5/archive/toner-statistics-not-scanned-for-a-hp-5200-printer/td-p/43458
7. CUPS backend/snmp.c — https://github.com/OpenPrinting/cups/blob/master/backend/snmp.c
8. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
9. HP Community「snmpv3 Context Name "Jetdirect"」— https://h30434.www3.hp.com/t5/Unanswered-Topics-Printers/snmpv3-Context-Name-quot-Jetdirect-quot/td-p/6562383
10. CERT VU#377003 — https://kb.cert.org/vuls/id/377003
11. Launchpad HPLIP bug 1502632 / 1811504 / question 705156、HPLIP base/avahi.py — https://bugs.launchpad.net/hplip/+bug/1502632 , https://answers.launchpad.net/ubuntu/+source/hplip/+bug/1811504/comments/7 , https://answers.launchpad.net/hplip/+question/705156 , https://sources.debian.org/src/hplip/3.22.10+dfsg0-2/base/avahi.py
12. HP Jetdirect Print Servers Administrator Guide（manualowl 掲載）— https://www.manualowl.com/m/Hewlett-Packard/3500/Manual/10334?page=160
13. HP Universal Print Driver — https://www.hp.com/go/upd
