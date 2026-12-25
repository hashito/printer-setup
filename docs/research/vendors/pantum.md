# Pantum（パンタム）

- 調査日: 2026-11-23
- 情報の断面: ipp-usb quirks（2026-11-23 時点の master）
- 次回見直し目安: 2027-05-23（6か月）

## 確認できたこと

- ipp-usb は `Pantum*`（全機種）に `buggy-ipp-responses = sanitize`（壊れた IPP 応答を補正）を適用している。BM5100ADN series は FAX 無効化 [確認][1]。
  → IPP-USB / IPP で Pantum を扱う場合、IPP 応答の形式不正（属性の重複・タグ誤り等。具体的な不正内容は未確認）を許容するパーサが必要。

## 未確認

IANA PEN（「Pantum」で登録を検索したが見つからず）、sysDescr、Device ID、mDNS、LPD、独自探索、Windows ドライバ（GDI 機かどうかを含む）、IPP クラスドライバ対応。

## 公式情報源

- Pantum Global — https://global.pantum.com/

## 出典

1. OpenPrinting ipp-usb quirks Pantum.conf — https://github.com/OpenPrinting/ipp-usb/blob/master/ipp-usb-quirks/Pantum.conf
