# 外付けプリントサーバー（I-O DATA・バッファロー・Allied Telesis ほか）

- 調査日: 2026-11-23
- 情報の断面: IANA PEN（2026-11-23 取得）、Axis 旧マニュアル、旧 LPD キュー名一覧（掲載サイトのフッタは © 2026、各情報の時期は 1990〜2000 年代機）
- 次回見直し目安: 2027-05-23（6か月）

## 共通の挙動

- マルチポート機は RAW の TCP ポートを 9100（ポート 1）、9101、9102… と割り当て、Windows の SNMP 状態取得では「デバイスインデックス」をポートごとに変える必要がある（単一ポート機は既定 1 のまま）[二次][1]。
- プリントサーバー越しのプリンタは、sysDescr・sysObjectID がプリントサーバー側の値になる（例: OKI の内蔵 OkiLAN `... PrintServer: Attached to MC342 ...` [確認][2]、HP JetDirect EX `JETDIRECT EX,JD28` [確認][2]、ZebraNet `ZebraNet Wired PS` [確認][2]）。プリンタ本体の機種名はパラレル/USB 越しに取得した 1284 Device ID（PPM MIB の ppmPrinterIEEE1284DeviceId など）を見る必要がある。
- 古いパラレル接続プリンタは双方向通信できず Device ID が空のことがある（未確認、一般論）。

## LPD キュー名（旧機種）[二次][3]

| 機器 | キュー名 |
|---|---|
| Axis 560/570/660/670 | `PR n` |
| Castelle LANpress | `L1` `L2`（LANpress 3 は `P1`〜`P3`） |
| D-Link DP-300/301 | `LPT1_TEXT` `LPT1` |
| Digi PortServer II | `raw_n` |
| Intel NetPort Express | `LPT1_PASSTHRU` `LPT2_PASSTHRU` `COM1_PASSTHRU` |
| Lantronix EPS | `EPS_nnnn_P1`（パラレル）、`EPS_nnnn_S1`（シリアル） |
| Linksys | `L1` `L2` `L3` |
| I-Data Easycom 10 / 100 | `par1` / `LPDPRT1` |
| HP JetDirect 外付け | `raw1`〜`raw3` / `text1`〜`text3` |
| Rose Microserve | `lp` |

## メーカー別

| メーカー | PEN | 確認できたこと | 未確認 |
|---|---|---|---|
| I-O DATA | 4615（I-O Data Device, Inc.）[確認][4] | — | ETG-PS / PSN 系の sysDescr・LPD 名・探索方式 |
| バッファロー | 5227（MELCO Inc.、旧社名）[確認][4] | — | LPV 系の仕様 |
| Allied Telesis | 207（Allied Telesis, Inc.）[確認][4] | — | プリントサーバー製品の仕様 |
| Silex | 1240（Silex Technology America）[確認][4] | — | USB デバイスサーバー（仮想 USB 方式）の探索 |
| Axis | 368（Axis Communications AB）[確認][4] | キュー名 `PR n`、デバイスインデックス表 [二次][1][3] | 現行品の有無 |
| Lantronix | 244 [確認][4] | キュー名 [二次][3] | — |
| Extended Systems | 683 [確認][4] | ZebraNet 旧プリントサーバーの sysObjectID が 683.6.0 [確認][2] | — |

## 出典

1. Axis 5900 マニュアル「SNMP Device Index」— https://www.manualslib.com/manual/501300/Axis-Axis-5900.html?page=147
2. LibreNMS tests/snmpsim（okilan / jetdirect_1 / zebra）— https://github.com/librenms/librenms/tree/master/tests/snmpsim
3. Brooks Internet Software, Network Printer LPR Queue Names — https://www.brooksnet.com/lpd-queue-names-network-print-servers/
4. IANA PEN — https://www.iana.org/assignments/enterprise-numbers.txt
