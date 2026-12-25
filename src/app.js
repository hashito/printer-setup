import { icon, printerArt } from './icons.js';
import { GLOSSARY, CATS, SRC_HELP, METHOD_HELP } from './glossary.js';

// Tauri の中なら本物、ブラウザで開いたときは見た目確認用のダミー
const invoke = window.__TAURI__?.core?.invoke ?? (await import('./mock.js')).invoke;

const $ = (s) => document.querySelector(s);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

const METHOD = {
  ipp: 'IPP（ドライバなし）',
  ipps: 'IPPS（暗号化・ドライバなし）',
  raw: 'RAW（TCP 9100）',
  lpr: 'LPR（TCP 515）',
};
const SRC = { mdns: 'Bonjour', wsd: 'WSD', snmp: 'SNMP', port: 'ポート確認', usb: 'USB', lpt: 'パラレル', bluetooth: 'Bluetooth', manual: '手入力' };
const LOCAL = { usb: 'USB', lpt: 'パラレル（LPT）', bluetooth: 'Bluetooth' };
const localKind = (d) => d.sources.find((s) => LOCAL[s]) || 'usb';
const STEPS = ['さがす', 'えらぶ', 'たしかめる', 'つなぐ', 'ためす'];
// できること（print / scan / fax）
const can = (d, f) => (d?.functions ?? ['print']).includes(f) || (f === 'print' && !(d?.functions ?? []).length);
const shape = (d) => (can(d, 'print') && can(d, 'scan') ? 'mfp' : can(d, 'scan') ? 'scanner' : 'printer');
const SHAPE = { printer: 'プリンタ', mfp: '複合機', scanner: 'スキャナ' };
const SCAN_METHOD = {
  escl: 'eSCL（ドライバなし）',
  wsd: 'WSD スキャン（Windows 標準）',
  'usb-ready': 'USB（ドライバ導入済み）',
  'usb-driver': 'USB（ドライバが必要）',
  vendor: 'メーカーのソフト',
};
const SCAN_HELP = { escl: 'escl', wsd: 'wsd-scan', 'usb-ready': 'wia', 'usb-driver': 'code28', vendor: 'scan-vendor' };
// Windows の設定から追加する（ネットワークのスキャナ）
const scanNeedsAdd = (sr) => sr && (sr.method === 'escl' || sr.method === 'wsd') && !sr.already?.length;

const S = {
  mode: 'easy',
  tab: 'info',
  step: 0,
  scanning: false,
  devices: [],
  log: [],
  subnet: null,
  sel: null,
  ipp: {},
  rec: null,
  // スキャン: eSCL の問い合わせ結果・判定・どちらを設定するか・追加の進み具合
  escl: {},
  srec: null,
  wantPrint: true,
  wantScan: true,
  scanAdded: null,
  scanTest: null,
  sinfo: null,
  folder: null,
  checking: false,
  name: '',
  applying: false,
  result: null,
  done: null,
  sys: null,
  vendors: [],
  form: { method: 'raw', rawPort: 9100, lprQueue: 'lp', driver: '', name: '' },
  help: null,
  lic: null,
  version: '0.1.0',
};

function toast(msg) {
  const t = $('#toast');
  t.textContent = msg;
  t.classList.add('show');
  clearTimeout(toast.h);
  toast.h = setTimeout(() => t.classList.remove('show'), 2600);
}

const selected = () => S.devices.find((d) => d.key === S.sel);

// 項目の横に置く ⓘ（押すと用語辞典のその項目を開く）
const ib = (id) => (GLOSSARY[id] ? `<button class="ib" data-help="${id}" title="「${esc(GLOSSARY[id].term)}」の説明" aria-label="「${esc(GLOSSARY[id].term)}」の説明">${icon('info', 16)}</button>` : '');
const PUBLISHER = {
  name: '株式会社ハシトシステム',
  nameEn: 'Hashito System Inc.',
  site: 'https://hashitosystem.com/',
  terms: 'https://hashitosystem.com/terms/',
  privacy: 'https://hashitosystem.com/privacy/',
  contact: 'https://hashitosystem.com/contact/',
};

// ---------- 共通の処理 ----------
async function scanAll() {
  S.scanning = true;
  render();
  try {
    const [net, usb] = await Promise.all([invoke('scan_network'), invoke('scan_usb')]);
    S.subnet = net.subnet;
    S.log = [...net.log, usb.error ? `USB: 失敗（${usb.error}）` : `USB: ${usb.devices.length} 件`];
    const manual = S.devices.filter((d) => d.sources.includes('manual'));
    S.devices = [...net.devices, ...usb.devices];
    for (const m of manual) if (!S.devices.some((d) => d.key === m.key)) S.devices.push(m);
    if (!S.devices.some((d) => d.key === S.sel)) S.sel = S.devices[0]?.key ?? null;
  } catch (e) {
    toast('さがせませんでした: ' + e);
  }
  S.scanning = false;
  render();
}

async function loadSys() {
  try {
    S.sys = await invoke('system_info');
  } catch (e) {
    toast('プリンタ一覧を読めませんでした: ' + e);
  }
}

async function check(dev) {
  S.checking = true;
  S.rec = null;
  S.srec = null;
  S.scanAdded = null;
  render();
  try {
    const net = dev.connection === 'network';
    // IPP（印刷）と eSCL（スキャン）は並べて問い合わせる
    const [ipp, escl] = await Promise.all([
      net && can(dev, 'print') && (dev.ports.includes(631) || dev.sources.includes('mdns'))
        ? invoke('ipp_check', { ip: dev.ip, path: dev.ippPath ?? null })
        : null,
      net ? invoke('escl_check', { ip: dev.ip, hint: dev.escl ?? null }).catch(() => null) : null,
    ]);
    if (ipp) S.ipp[dev.key] = ipp;
    if (escl) S.escl[dev.key] = escl;
    const [rec, srec] = await Promise.all([
      can(dev, 'print') ? invoke('recommend', { device: dev, ipp: ipp?.ok ? ipp : null }) : null,
      can(dev, 'scan') || escl?.ok ? invoke('scan_recommend', { device: dev, escl: escl?.ok ? escl : null }) : null,
    ]);
    S.rec = rec;
    S.srec = srec;
    // 印刷がもう登録済みなら、最初は印刷のチェックを外しておく
    S.wantPrint = !!rec && !(rec.already?.length && srec);
    S.wantScan = !!srec;
    S.name = rec?.suggestedName || dev.name;
  } catch (e) {
    toast('しらべられませんでした: ' + e);
  }
  S.checking = false;
  render();
}

// 追加したスキャナが Windows から見えるようになったか
async function confirmScanner() {
  const d = selected();
  try {
    S.srec = await invoke('scan_recommend', { device: d, escl: S.escl[d.key]?.ok ? S.escl[d.key] : null });
    S.scanAdded = S.srec.already?.length ? { ok: true, name: S.srec.already[0] } : { ok: false };
    if (!S.scanAdded.ok) toast('まだ見つかりません。Windows の設定で追加が終わってから、もう一度押してください');
  } catch (e) {
    toast(String(e));
  }
  render();
}

async function testScan(name) {
  S.scanTest = { running: true };
  render();
  try {
    S.scanTest = await invoke('test_scan', { name });
  } catch (e) {
    S.scanTest = { ok: false, message: String(e) };
  }
  render();
}

async function apply(plan) {
  S.applying = true;
  S.result = null;
  render();
  try {
    S.result = await invoke('apply_setup', { plan });
  } catch (e) {
    S.result = { ok: false, message: String(e) };
  }
  S.applying = false;
  await loadSys();
  render();
  return S.result;
}

async function testPrint(name) {
  try {
    await invoke('test_print', { name });
    toast('テストページを送りました。プリンタを見てみてください');
  } catch (e) {
    toast('送れませんでした: ' + e);
  }
}

async function openLink(url) {
  try {
    await invoke('open_link', { url });
  } catch (e) {
    toast(String(e));
  }
}

function deviceLine(d) {
  if (d.connection === 'usb') return `${LOCAL[localKind(d)]} でつながっています`;
  return `${d.ip}${d.host ? ' ・ ' + d.host : ''}`;
}

function tagsHtml(d, ipp) {
  const t = [];
  t.push(d.connection === 'usb' ? `<span class="tag usb">${esc(LOCAL[localKind(d)])}</span>` : `<span class="tag net">ネットワーク</span>`);
  if (can(d, 'print')) t.push(`<span class="tag fn">印刷</span>`);
  if (can(d, 'scan')) t.push(`<span class="tag fn">スキャン</span>`);
  if (ipp?.driverless) t.push(`<span class="tag ok">ドライバなしOK</span>`);
  for (const s of d.sources) if (!LOCAL[s]) t.push(`<span class="tag">${esc(SRC[s] || s)}</span>`);
  return `<div class="tags">${t.join('')}</div>`;
}

function vendorLinks(v) {
  if (!v) return '';
  const ls = [v.support, v.universal].filter(Boolean);
  if (!ls.length) return `<p class="lead">${esc(v.nameJa)} の公式サイトで型番を検索してください。</p>`;
  return `<div class="links">${ls
    .map((l) => `<button class="btn" data-link="${esc(l.url)}">${icon('external', 18)}${esc(v.nameJa)}：${esc(l.name)}</button>`)
    .join('')}</div>`;
}

// スキャン用のページ（スキャン用ソフト → サポート。印刷用の汎用ドライバは出さない）
function scanLinks(sr) {
  const v = sr.vendor;
  const ls = [sr.app, v?.support].filter(Boolean).filter((l, i, a) => a.findIndex((x) => x.url === l.url) === i);
  if (!ls.length) return v ? `<p class="lead">${esc(v.nameJa)} の公式サイトで型番を検索してください。</p>` : '';
  return `<div class="links">${ls
    .map((l) => `<button class="btn" data-link="${esc(l.url)}">${icon('external', 18)}${esc(v?.nameJa ?? '')}：${esc(l.name)}</button>`)
    .join('')}</div>`;
}

// ---------- かんたんモード ----------
const busy = () => S.scanning || S.checking || S.applying;

// 各段で決まったこと（ステッパーの下に出す）
function stepResult(i) {
  if (i >= S.step) return '';
  const d = selected();
  const r = S.rec;
  if (i === 0) return `${S.devices.length} 台見つかった`;
  if (i === 1) return d?.name ?? '';
  if (i === 2) {
    const parts = [];
    if (r) {
      if (r.already?.length) parts.push('印刷: 登録済み');
      else if (d?.connection !== 'network') parts.push(LOCAL[localKind(d)] ?? '');
      else parts.push(METHOD[r.ippTls ? 'ipps' : r.method]?.replace(/（.*）/, '') || 'メーカーのドライバ');
    }
    if (S.srec) parts.push('スキャン: ' + (SCAN_METHOD[S.srec.method]?.replace(/（.*）/, '') ?? ''));
    return parts.join(' / ');
  }
  if (i === 3) {
    const parts = [];
    if (S.done?.existing) parts.push('登録済みを使う');
    else if (S.done?.printerName) parts.push(S.done.printerName);
    if (S.scanAdded?.ok) parts.push('スキャナ追加');
    return parts.join(' / ');
  }
  return '';
}

function stepper() {
  return `<ol class="steps">${STEPS.map((s, i) => {
    const cls = i === S.step ? 'now' : i < S.step ? 'done' : '';
    const inner = `<span class="n">${i < S.step ? icon('check', 14) : i + 1}</span><span class="l">${s}</span><span class="r">${esc(stepResult(i))}</span>`;
    const canGo = i < S.step && !busy() && !(i === 3 && S.done?.existing);
    return `<li class="${cls}">${canGo ? `<button class="step-go" data-step="${i}" title="「${s}」にもどる">${inner}</button>` : `<div class="step-go">${inner}</div>`}</li>`;
  }).join('')}</ol>`;
}

function recHelp(r) {
  if (r.already?.length && !S.redo) return 'already';
  if (r.method === 'ipp') return r.ippTls ? 'ipps' : 'driverless';
  if (r.method === 'raw' || r.method === 'lpr') return r.driver?.startsWith('Microsoft') ? 'class-driver' : r.method;
  if (r.method === 'usb-driver') return 'code28';
  if (r.method === 'usb-ready') return 'usb';
  return 'vendor-driver';
}

function goStep(i) {
  if (i === 0) {
    S.step = 0;
  } else if (i === 1) {
    S.step = 1;
  } else if (i === 2) {
    S.step = 2;
    if (!S.rec) check(selected());
  } else if (i === 3) {
    S.step = S.done?.ok ? 4 : 3;
  }
  render();
}

const okPrint = (r) => r && ['ipp', 'raw', 'lpr'].includes(r.method);
const scanUsable = (sr) => sr && (sr.method === 'usb-ready' || sr.already?.length || S.scanAdded?.ok);

// 「たしかめる」: 印刷とスキャンの判定を並べる（複合機はそれぞれ選べる）
function checkView(d, r, sr) {
  const both = !!(r && sr);
  const head = (id, on, label, help) =>
    both
      ? `<label class="chk"><input type="checkbox" id="${id}" ${on ? 'checked' : ''}><b>${label}</b>を使えるようにする${ib(help)}</label>`
      : `<h2>${label}${ib(help)}</h2>`;
  let printPart = '';
  if (r) {
    const kind = okPrint(r) || r.method === 'usb-ready' ? 'ok' : 'warn';
    const note = r.already?.length
      ? `<div class="note ok">${icon('checkCircle', 22)}<div><b>このパソコンにはもう登録されています</b>${ib('already')}<br>「${esc(r.already.join('」「'))}」として使えます。${both ? '登録し直すときだけチェックを入れてください。' : ''}</div></div>`
      : `<div class="note ${kind}">${icon(kind === 'ok' ? 'checkCircle' : 'alert', 22)}<div><b>${esc(r.title)}</b>${ib(recHelp(r))}<br>${esc(r.reason)}</div></div>`;
    printPart = `<div class="fn-block">${head('want-print', S.wantPrint, '印刷', 'method')}
      ${note}
      <dl class="facts">
        <dt>つなぎ方</dt><dd>${esc(d.connection === 'usb' ? LOCAL[localKind(d)] : METHOD[r.ippTls ? 'ipps' : r.method] || '—')}</dd>
        <dt>ドライバ</dt><dd>${esc(r.driver || (r.method === 'vendor' || r.method === 'usb-driver' ? 'メーカーのドライバ（これから入れる）' : 'Windows が自動で選びます'))}</dd>
      </dl>
      ${okPrint(r) && S.wantPrint ? `<label class="field"><span>パソコンでの表示名${ib('display-name')}</span><input id="pname" value="${esc(S.name)}" maxlength="100"></label>` : ''}
      ${r.method === 'vendor' || r.method === 'usb-driver' ? `<h3>メーカーのページ${ib('vendor-driver')}</h3>${vendorLinks(r.vendor) || '<p class="lead">メーカーが分かりませんでした。本体の型番で検索してください。</p>'}` : ''}
    </div>`;
  }
  let scanPart = '';
  if (sr) {
    const ok = ['escl', 'wsd', 'usb-ready'].includes(sr.method);
    const note = sr.already?.length
      ? `<div class="note ok">${icon('checkCircle', 22)}<div><b>このパソコンでもうスキャンできます</b>${ib('already')}<br>「${esc(sr.already.join('」「'))}」として使えます。</div></div>`
      : `<div class="note ${ok ? 'ok' : 'warn'}">${icon(ok ? 'checkCircle' : 'alert', 22)}<div><b>${esc(sr.title)}</b>${ib(SCAN_HELP[sr.method] || 'scan-method')}<br>${esc(sr.reason)}</div></div>`;
    scanPart = `<div class="fn-block">${head('want-scan', S.wantScan, 'スキャン', 'scan-method')}
      ${note}
      <dl class="facts">
        <dt>つなぎ方${ib(SCAN_HELP[sr.method] || 'scan-method')}</dt><dd>${esc(SCAN_METHOD[sr.method] || '—')}</dd>
        <dt>対応している方式${ib('scan-protocols')}</dt><dd>${esc(sr.protocols.join('、') || '不明')}</dd>
        ${sr.sources?.length ? `<dt>読み取り口${ib('adf')}</dt><dd>${esc(sr.sources.join('、'))}</dd>` : ''}
      </dl>
      ${sr.method === 'vendor' || sr.method === 'usb-driver'
        ? `<h3>メーカーのページ${ib('scan-vendor')}</h3>${scanLinks(sr) || '<p class="lead">メーカーが分かりませんでした。本体の型番で検索してください。</p>'}`
        : ''}
    </div>`;
  }
  const doPrint = S.wantPrint && okPrint(r) && (!r.already?.length || both);
  const doScan = S.wantScan && scanNeedsAdd(sr);
  const needDriver = (r && (r.method === 'vendor' || r.method === 'usb-driver')) || (sr && (sr.method === 'vendor' || sr.method === 'usb-driver'));
  const next = doPrint || doScan
    ? `<button class="btn pri" id="connect">${icon(doPrint ? 'shield' : 'plug', 18)}この内容でつなぐ</button>`
    : (S.wantScan && scanUsable(sr)) || r?.already?.length
      ? `<button class="btn pri" id="skip-connect">次へ（ためす）${icon('right', 18)}</button>`
      : '';
  return `<h1>${esc(d.name)} <span class="tag fn">${esc(SHAPE[shape(d)])}</span>${ib(shape(d) === 'mfp' ? 'mfp' : shape(d) === 'scanner' ? 'scanner' : 'printer-registration')}</h1>
    <p class="lead">${esc(deviceLine(d))}</p>
    ${printPart}${scanPart}
    <div class="row between">
      <button class="btn" id="back">${icon('left', 18)}もどる</button>
      <div class="row">
        ${needDriver ? `<button class="btn" id="recheck">${icon('refresh', 18)}ドライバを入れたので、もう一度しらべる</button>` : ''}
        ${next}
      </div>
    </div>
    ${doPrint ? `<p class="log">「つなぐ」を押すと、Windows の管理者の確認${ib('uac')}が出ます。「はい」を選んでください。</p>` : ''}`;
}

// 「つなぐ」のスキャナ追加（ネットワークのスキャナは Windows の設定の「デバイスを追加」で入れる）
function scanAddView() {
  const d = selected();
  const sr = S.srec;
  const printed = S.done?.ok
    ? `<div class="note ok">${icon('checkCircle', 22)}<div><b>印刷: 「${esc(S.done.printerName)}」${S.done.existing ? 'をそのまま使います' : 'として登録しました'}</b></div></div>`
    : '';
  const added = S.scanAdded?.ok;
  return `${printed}
    <h1>スキャナを Windows に追加します${ib('scan-add')}</h1>
    ${added
      ? `<div class="note ok">${icon('checkCircle', 22)}<div><b>追加できました</b><br>「${esc(S.scanAdded.name)}」としてスキャンできます。</div></div>`
      : `<ol class="howto">
          <li>下の「Windows の設定を開く」を押します。</li>
          <li>「プリンターとスキャナー」の <b>「デバイスの追加」</b>を押します。</li>
          <li>一覧に出てくる <b>「${esc(d.name)}」</b>（${esc(d.ip ?? '')}）の「デバイスの追加」を押します。${ib('scan-add')}</li>
          <li>追加が終わったら、このアプリにもどって「追加できたので確かめる」を押します。</li>
        </ol>
        <p class="log">${sr?.method === 'escl' ? 'Windows 11 は eSCL（Mopria スキャン）の機械を標準ドライバで追加します。' : 'WSD スキャンの機械は Windows 標準のドライバで追加されます。'}一覧に出ないときは、機械の電源・スリープと、パソコンと同じネットワークにいるかを確かめてください。</p>`}
    <div class="row between">
      <button class="btn" id="back">${icon('left', 18)}もどる</button>
      <div class="row">
        ${added ? '' : `<button class="btn" id="open-settings">${icon('gear', 18)}Windows の設定を開く</button>
        <button class="btn" id="scan-confirm">${icon('refresh', 18)}追加できたので確かめる</button>
        <button class="btn link" id="scan-later">あとでやる</button>`}
        ${added ? `<button class="btn pri" id="to-try">次へ（ためす）${icon('right', 18)}</button>` : ''}
      </div>
    </div>`;
}

// 「ためす」: テスト印刷・テストスキャン・PC への送り先
function tryView() {
  const d = selected();
  const sr = S.srec;
  const n = S.done?.ok ? S.done.printerName : null;
  const parts = [];
  if (n) {
    parts.push(`<div class="fn-block"><h2>印刷${ib('test-print')}</h2>
      <p class="lead">${S.done.existing ? `「${esc(n)}」は登録済みです。` : `「${esc(n)}」として登録しました。`}テストページを印刷して確かめてみましょう。</p>
      ${S.done?.message ? `<div class="raw">${esc(S.done.message)}</div>` : ''}
      <div class="row"><button class="btn pri" data-test="${esc(n)}">${icon('page', 18)}テスト印刷する</button><button class="btn" id="open-settings">${icon('gear', 18)}Windows のプリンタ設定</button></div></div>`);
  }
  if (sr && S.wantScan) {
    const name = S.scanAdded?.name || sr.already?.[0] || d.name;
    if (scanUsable(sr)) {
      const t = S.scanTest;
      parts.push(`<div class="fn-block"><h2>スキャン${ib('test-scan')}</h2>
        <p class="lead">原稿台か ADF に紙を 1 枚置いて「テストスキャン」を押すと、150dpi で読み取って「ピクチャ」フォルダに保存し、開きます。</p>
        <div class="row"><button class="btn pri" id="test-scan" data-name="${esc(name)}" ${t?.running ? 'disabled' : ''}>${icon('scanner', 18)}${t?.running ? '読み取っています…' : 'テストスキャンする'}</button>
        <button class="btn" id="open-scan-app">${icon('external', 18)}「Windows スキャン」アプリを開く</button>${ib('windows-scan')}</div>
        ${t && !t.running ? `<div class="note ${t.ok ? 'ok' : 'ng'}">${icon(t.ok ? 'checkCircle' : 'alert', 20)}<div>${esc(t.message)}${t.path ? `<br><span class="log">${esc(t.path)}</span>` : ''}</div></div>` : ''}</div>`);
    } else if (sr.method === 'escl' || sr.method === 'wsd') {
      parts.push(`<div class="fn-block"><h2>スキャン</h2><div class="note">${icon('info', 20)}<div>スキャナはまだ Windows に追加していません。あとで「Windows の設定 → プリンターとスキャナー → デバイスの追加」から追加できます。</div></div>
        <div class="row"><button class="btn" id="open-settings">${icon('gear', 18)}Windows の設定を開く</button><button class="btn" id="to-scan-add">いま追加する${icon('right', 18)}</button></div></div>`);
    } else {
      parts.push(`<div class="fn-block"><h2>スキャン</h2><div class="note warn">${icon('alert', 20)}<div>${esc(sr.title)}。${esc(sr.reason)}</div></div>${scanLinks(sr)}</div>`);
    }
    if (sr.pushToPc) parts.push(folderCard(d, sr));
  }
  const title = n || scanUsable(sr) ? 'つながりました！' : 'あと少しです';
  return `<div class="hero"><div class="orb" style="background:var(--ok-weak);color:var(--ok)">${icon('check', 56)}</div><h1>${title}</h1></div>
    ${parts.join('')}
    <div class="row end" style="margin-top:8px"><button class="btn" id="again">${icon('plus', 18)}ほかの機械もつなぐ</button></div>`;
}

// 複合機のパネルからこのパソコンへ送る（スキャン to フォルダ）
function folderCard(d, sr) {
  const f = S.folder;
  const cp = (v) => `<code>${esc(v)}</code><button class="ib" data-copy="${esc(v)}" title="コピー" aria-label="コピー">${icon('copy', 16)}</button>`;
  const rows = f?.ok
    ? `<dl class="facts copyable">
        <dt>送り先（ホスト名）</dt><dd>${cp(f.computer)}</dd>
        <dt>送り先（IP アドレス）</dt><dd>${f.ip ? cp(f.ip) : '—'}</dd>
        <dt>共有フォルダ（パス）</dt><dd>${cp(`\\\\${f.computer}\\${f.share}`)}</dd>
        <dt>ユーザー名</dt><dd>${cp(f.user)}</dd>
        <dt>パスワード</dt><dd>${f.password ? cp(f.password) : '（作り直すと新しくなります）'}</dd>
        <dt>保存される場所</dt><dd>${esc(f.folder)}</dd>
      </dl>
      ${f.warnings?.length ? `<div class="note warn">${icon('alert', 20)}<div>${f.warnings.map(esc).join('<br>')}</div></div>` : ''}
      ${f.message ? `<p class="log">${esc(f.message)}</p>` : ''}
      ${f.mock && f.script ? `<details class="more"><summary>実行するはずだったスクリプト</summary><pre class="log">${esc(f.script)}</pre></details>` : ''}
      <p class="log">パスワードはこの画面でしか見られません。複合機の管理画面（Web）の「アドレス帳」や「送信先」に入れたら、この画面を閉じてかまいません。ユーザー名の欄に「ドメイン」もあるときは、送り先（ホスト名）と同じ値を入れます。</p>`
    : f && !f.running
      ? `<div class="note ng">${icon('alert', 20)}<div>${esc(f.message)}</div></div>`
      : '';
  return `<div class="fn-block"><h2>${icon('folder', 20)}複合機のパネルから、このパソコンへ送る${ib('scan-to-folder')}</h2>
    <p class="lead">複合機の操作パネルで「スキャン → PC（フォルダ）」を選ぶと、このパソコンのフォルダに保存されるようにします。送り先の共有フォルダと、送信専用のユーザーをこのパソコンに作ります（管理者の確認が出ます）。<br>古い共有方式（SMB1）しか使えない古い複合機は、安全のため対象外です（メール送信や USB メモリへの保存を使ってください）。</p>
    <div class="row">
      <button class="btn pri" id="folder-make" ${f?.running ? 'disabled' : ''}>${icon('shield', 18)}${f?.running ? '作っています…' : f?.ok ? '作り直す' : '送り先フォルダを作る'}</button>
      ${sr.adminUrl ? `<button class="btn" data-admin="${esc(sr.adminUrl)}">${icon('external', 18)}複合機の管理画面を開く</button>${ib('admin-page')}` : ''}
      ${f?.ok ? `<button class="btn link" id="folder-remove">${icon('refresh', 16)}元に戻す（共有とユーザーを消す）</button>` : ''}
    </div>
    ${rows}
    <details class="more"><summary>メールで送りたいとき（スキャン to メール）${ib('scan-to-email')}</summary>
      <p class="lead">メールで送る設定は複合機の中（管理画面の「メール」「SMTP」）で行います。Gmail や Microsoft 365 は、昔ながらのパスワードでの送信を止めつつあるので、複合機が対応していれば「アプリ パスワード」や OAuth を使ってください。古い複合機では送れないことがあります。</p>
    </details>
  </div>`;
}

function easyView() {
  let body = '';
  if (S.step === 0) {
    body = S.scanning
      ? `<div class="hero"><div class="orb spin">${icon('search', 52)}</div><h1>さがしています…${ib('scan')}</h1><p class="lead">ネットワーク（Bonjour・WSD・SNMP）と USB を順番に見ています。10秒くらいで終わります。</p></div>`
      : `<div class="hero"><div class="orb">${icon('printer', 56)}</div><h1>プリンタ・スキャナをつなぎましょう${ib('mode-easy')}</h1>
         <p class="lead">このパソコンと同じネットワーク${ib('network')}、または USB${ib('usb')} につながっているプリンタ・複合機${ib('mfp')}・スキャナ${ib('scanner')}を探します。<br>電源を入れて、Wi-Fi か LAN ケーブル（または USB）につないでおいてください。</p>
         <button class="btn pri big" id="go-scan">${icon('search', 20)}さがしはじめる</button>
         <button class="btn link" data-help="scan">${icon('info', 16)}どうやってさがすの？</button></div>`;
  } else if (S.step === 1) {
    const list = S.devices;
    body = `<h1>どれをつなぎますか？${ib('scan')}</h1>
      <p class="lead">${list.length ? `${list.length} 台見つかりました。つなぎたいものを選んでください。` : ''}</p>
      ${list.length
        ? `<div class="cards">${list
            .map(
              (d) => `<button class="card ${d.key === S.sel ? 'sel' : ''}" data-sel="${esc(d.key)}" title="${esc(SHAPE[shape(d)])}">${printerArt(d.connection, shape(d))}
              <div><div class="t">${esc(d.name)}</div><div class="s">${esc(deviceLine(d))}</div>${tagsHtml(d, S.ipp[d.key])}</div></button>`
            )
            .join('')}</div>`
        : `<div class="note warn">${icon('alert', 20)}<div>見つかりませんでした。プリンタの電源と、パソコンと同じ Wi-Fi / LAN につながっているかを確かめてから、もう一度さがしてください。<br>IP アドレスが分かるなら「詳細設定」から直接入れられます。</div></div>`}
      <div class="row between">
        <button class="btn" id="re-scan">${icon('refresh', 18)}もう一度さがす</button>
        <div class="row"><button class="btn" id="to-detail">${icon('sliders', 18)}IP アドレスで探す</button>${ib('manual')}
        <button class="btn pri" id="pick" ${S.sel ? '' : 'disabled'}>これにする${icon('right', 18)}</button></div>
      </div>`;
  } else if (S.step === 2) {
    const d = selected();
    const r = S.rec;
    const sr = S.srec;
    if (S.checking || (!r && !sr)) {
      body = `<div class="hero"><div class="orb spin">${icon('wand', 52)}</div><h1>いちばん良いつなぎ方を調べています…</h1><p class="lead">${esc(d?.name)}</p></div>`;
    } else if (!r || sr) {
      body = checkView(d, r, sr);
    } else {
      const okMethod = ['ipp', 'raw', 'lpr'].includes(r.method);
      const kind = okMethod || r.method === 'usb-ready' ? 'ok' : 'warn';
      if (r.already?.length && !S.redo) {
        const names = r.already;
        body = `<h1>${esc(d.name)}</h1>
        <div class="note ok">${icon('checkCircle', 22)}<div><b>このパソコンにはもう登録されています</b>${ib('already')}<br>「${esc(names.join('」「'))}」として使えます。新しくつなぐ必要はありません。テスト印刷で動くか確かめましょう。</div></div>
        <dl class="facts"><dt>登録名${ib('display-name')}</dt><dd>${esc(names.join('、'))}</dd><dt>場所${ib(d.connection === 'network' ? 'ip' : localKind(d))}</dt><dd>${esc(deviceLine(d))}</dd></dl>
        <div class="row between">
          <button class="btn" id="back">${icon('left', 18)}もどる</button>
          <div class="row">
            <button class="btn" id="redo">${icon('refresh', 18)}つなぎ直す</button>
            <button class="btn pri" id="use-existing" data-name="${esc(names[0])}">このまま使う${icon('right', 18)}</button>
          </div>
        </div>`;
        return `${stepper()}<section class="panel">${body}</section>`;
      }
      const already = r.already?.length
        ? `<div class="note">${icon('info', 20)}<div>「${esc(r.already.join('」「'))}」として登録済みですが、つなぎ直します。</div></div>`
        : '';
      body = `<h1>${esc(d.name)}</h1>
        <div class="note ${kind}">${icon(kind === 'ok' ? 'checkCircle' : 'alert', 22)}<div><b>${esc(r.title)}</b>${ib(recHelp(r))}<br>${esc(r.reason)}</div></div>
        ${already}
        <dl class="facts">
          <dt>つなぎ方${ib(d.connection === 'network' ? METHOD_HELP[r.ippTls ? 'ipps' : r.method] || 'method' : localKind(d))}</dt><dd>${esc(d.connection === 'usb' ? LOCAL[localKind(d)] : METHOD[r.ippTls ? 'ipps' : r.method] || '—')}</dd>
          <dt>ドライバ${ib(r.method === 'ipp' ? 'driverless' : r.method === 'vendor' || r.method === 'usb-driver' ? 'vendor-driver' : r.driver ? 'class-driver' : 'driver')}</dt><dd>${esc(r.driver || (r.method === 'vendor' || r.method === 'usb-driver' ? 'メーカーのドライバ（これから入れる）' : 'Windows が自動で選びます'))}</dd>
          <dt>場所${ib(d.connection === 'network' ? 'ip' : localKind(d))}</dt><dd>${esc(deviceLine(d))}</dd>
        </dl>
        ${okMethod ? `<label class="field"><span>パソコンでの表示名${ib('display-name')}</span><input id="pname" value="${esc(S.name)}" maxlength="100"></label>` : ''}
        ${r.method === 'vendor' || r.method === 'usb-driver' ? `<h2>メーカーのページ${ib('vendor-driver')}</h2>${vendorLinks(r.vendor) || '<p class="lead">メーカーが分かりませんでした。プリンタ本体の型番で検索してください。</p>'}` : ''}
        ${r.method === 'usb-ready' ? `<div class="row"><button class="btn" id="open-settings">${icon('gear', 18)}Windows のプリンタ設定を開く</button></div>` : ''}
        <div class="row between">
          <button class="btn" id="back">${icon('left', 18)}もどる</button>
          <div class="row">
            ${r.method === 'vendor' || r.method === 'usb-driver' ? `<button class="btn" id="recheck">${icon('refresh', 18)}ドライバを入れたので、もう一度しらべる</button>` : ''}
            ${okMethod ? `<button class="btn pri" id="connect">${icon('shield', 18)}この内容でつなぐ</button>` : ''}
          </div>
        </div>
        ${okMethod ? `<p class="log">「つなぐ」を押すと、Windows の管理者の確認${ib('uac')}が出ます。「はい」を選んでください。</p>` : ''}`;
    }
  } else if (S.step === 3) {
    const res = S.done;
    if (S.applying) {
      body = `<div class="hero"><div class="orb spin">${icon('plug', 52)}</div><h1>つないでいます…${ib('uac')}</h1><p class="lead">管理者の確認が出たら「はい」を選んでください。</p></div>`;
    } else if (res && !res.ok) {
      body = `<div class="note ng">${icon('alert', 22)}<div><b>${res.cancelled ? 'キャンセルしました' : 'うまくつなげませんでした'}</b><br>${esc(res.message)}</div></div>
        <p class="lead">詳細設定モードなら、つなぎ方やドライバを変えて試せます。</p>
        <div class="row between"><button class="btn" id="back">${icon('left', 18)}もどる</button>
        <div class="row">${S.wantScan && scanNeedsAdd(S.srec) ? `<button class="btn" id="to-scan-add">スキャンの追加へ進む${icon('right', 18)}</button>` : ''}<button class="btn" id="to-detail">${icon('sliders', 18)}詳細設定で試す</button></div></div>`;
    } else {
      body = scanAddView();
    }
  } else {
    body = tryView();
  }
  return `${stepper()}<section class="panel">${body}</section>`;
}

function bindEasy() {
  $('#go-scan')?.addEventListener('click', async () => {
    S.rec = null;
    S.done = null;
    await scanAll();
    S.step = 1;
    render();
  });
  $('#re-scan')?.addEventListener('click', async () => {
    S.step = 0;
    await scanAll();
    S.step = 1;
    render();
  });
  document.querySelectorAll('[data-sel]').forEach((b) =>
    b.addEventListener('click', () => {
      if (S.sel !== b.dataset.sel) S.rec = null;
      S.sel = b.dataset.sel;
      render();
    })
  );
  document.querySelectorAll('[data-sel]').forEach((b) => b.addEventListener('dblclick', () => $('#pick')?.click()));
  $('#pick')?.addEventListener('click', () => {
    S.step = 2;
    S.redo = false;
    S.done = null;
    check(selected());
  });
  document.querySelectorAll('button[data-step]').forEach((b) => b.addEventListener('click', () => goStep(Number(b.dataset.step))));
  $('#redo')?.addEventListener('click', () => {
    S.redo = true;
    render();
  });
  $('#use-existing')?.addEventListener('click', (e) => {
    S.done = { ok: true, printerName: e.currentTarget.dataset.name, existing: true, message: '' };
    S.step = 4;
    render();
  });
  $('#recheck')?.addEventListener('click', () => {
    S.redo = false;
    check(selected());
  });
  $('#back')?.addEventListener('click', () => {
    S.step = S.step === 3 ? 2 : 1;
    render();
  });
  $('#pname')?.addEventListener('input', (e) => (S.name = e.target.value));
  $('#want-print')?.addEventListener('change', (e) => {
    S.wantPrint = e.target.checked;
    render();
  });
  $('#want-scan')?.addEventListener('change', (e) => {
    S.wantScan = e.target.checked;
    render();
  });
  $('#connect')?.addEventListener('click', async () => {
    const d = selected();
    const r = S.rec;
    const sr = S.srec;
    S.step = 3;
    S.done = null;
    if (S.wantPrint && okPrint(r) && (!r.already?.length || sr)) {
      const res = await apply({
        method: r.method,
        ippTls: !!r.ippTls,
        ippPort: r.ippPort ?? null,
        name: S.name || d.name,
        ip: d.ip,
        ippPath: r.ippPath ?? d.ippPath ?? null,
        rawPort: r.rawPort ?? 9100,
        lprQueue: 'lp',
        driver: r.driver ?? null,
      });
      S.done = res;
      if (!res.ok) return render();
    } else if (r?.already?.length) {
      S.done = { ok: true, printerName: r.already[0], existing: true, message: '' };
    }
    // ネットワークのスキャナは「つなぐ」の中で Windows に追加してもらう
    if (S.wantScan && scanNeedsAdd(sr) && !S.scanAdded?.ok) return render();
    S.step = 4;
    render();
  });
  $('#skip-connect')?.addEventListener('click', () => {
    const r = S.rec;
    if (r?.already?.length) S.done = { ok: true, printerName: r.already[0], existing: true, message: '' };
    S.step = 4;
    render();
  });
  $('#to-scan-add')?.addEventListener('click', () => {
    S.done = S.done?.ok ? S.done : null;
    S.step = 3;
    render();
  });
  $('#scan-confirm')?.addEventListener('click', confirmScanner);
  $('#scan-later')?.addEventListener('click', () => {
    S.step = 4;
    render();
  });
  $('#to-try')?.addEventListener('click', () => {
    S.step = 4;
    render();
  });
  $('#test-scan')?.addEventListener('click', (e) => testScan(e.currentTarget.dataset.name));
  $('#open-scan-app')?.addEventListener('click', async () => {
    try {
      await invoke('open_scan_app');
    } catch (e) {
      toast(String(e));
    }
  });
  $('#folder-make')?.addEventListener('click', () => folderSetup('create'));
  $('#folder-remove')?.addEventListener('click', () => folderSetup('remove'));
  $('#again')?.addEventListener('click', () => {
    S.step = 0;
    S.done = null;
    S.redo = false;
    S.rec = null;
    S.srec = null;
    S.scanAdded = null;
    S.scanTest = null;
    S.folder = null;
    render();
  });
}

// スキャン to フォルダの送り先（共有フォルダと送信用ユーザー）を作る・消す
async function folderSetup(action) {
  S.folder = { running: true };
  render();
  try {
    S.folder = await invoke('scan_folder_setup', { action });
    if (action === 'remove' && S.folder.ok) {
      toast('共有フォルダと送信用ユーザーを消しました（保存したファイルは残しています）');
      S.folder = null;
    }
  } catch (e) {
    S.folder = { ok: false, message: String(e) };
  }
  render();
}

// ---------- 詳細設定モード ----------
function detailView() {
  const d = selected();
  const ipp = d && S.ipp[d.key];
  const drivers = S.sys?.drivers ?? [];
  const f = S.form;
  const rows = S.devices
    .map(
      (x) => `<tr class="${x.key === S.sel ? 'sel' : ''}" data-row="${esc(x.key)}">
      <td><b>${esc(x.name)}</b>${x.make || x.model ? `<div class="log">${esc([x.make, x.model].filter(Boolean).join(' / '))}</div>` : ''}</td>
      <td>${x.connection === 'usb' ? esc(LOCAL[localKind(x)]) : esc(x.ip)}</td>
      <td>${x.sources.map((s) => esc(SRC[s] || s)).join(', ')}</td>
      <td>${esc(x.ports.join(', ') || '—')}</td></tr>`
    )
    .join('');
  const tab = S.tab;
  const tabs = [
    ['info', 'info', '概要'],
    ['raw', 'page', '生データ'],
    ...(d?.connection === 'network' ? [['setup', 'sliders', '手動で設定']] : []),
  ];
  const tabBody = !d
    ? ''
    : tab === 'raw'
      ? `<div class="raw tall">${esc(d.details.map(([k, v]) => `${k}: ${v}`).join('\n') || '—')}${ipp?.ok ? esc(`\n\nIPP formats: ${ipp.formats.join(', ')}\nIPP features: ${ipp.features.join(', ')}\nIPP device-id: ${ipp.deviceId || ''}\nIPP URL: ${ipp.url}`) : ''}</div>`
      : tab === 'setup' && d.connection === 'network'
        ? `<div class="form-grid">
        <label class="field"><span>つなぎ方${ib(METHOD_HELP[f.method] || 'method')}</span><select id="f-method">${Object.entries(METHOD).map(([k, v]) => `<option value="${k}" ${f.method === k ? 'selected' : ''}>${v}</option>`).join('')}</select></label>
        ${f.method === 'raw' ? `<label class="field"><span>ポート番号${ib('port')}</span><input id="f-port" type="number" min="1" max="65535" value="${esc(f.rawPort)}"></label>` : ''}
        ${f.method === 'lpr' ? `<label class="field"><span>キュー名${ib('lpr-queue')}</span><input id="f-queue" value="${esc(f.lprQueue)}"></label>` : ''}
        ${!f.method.startsWith('ipp') ? `<label class="field"><span>ドライバ${ib('driver')}</span><select id="f-driver">${drivers.map((x) => `<option ${x === f.driver ? 'selected' : ''}>${esc(x)}</option>`).join('')}</select></label>` : `<p class="log field">ドライバは Microsoft IPP Class Driver を使います。${ib('driverless')}</p>`}
        <label class="field"><span>表示名${ib('display-name')}</span><input id="f-name" value="${esc(f.name || d.name)}" maxlength="100"></label>
        </div>
        <div class="row end" style="margin-top:8px"><button class="btn pri" id="f-apply" ${S.applying ? 'disabled' : ''}>${icon('shield', 18)}${S.applying ? '設定中…' : '設定する（管理者）'}</button>${ib('uac')}</div>
        ${S.result ? `<div class="note ${S.result.ok ? 'ok' : 'ng'}">${icon(S.result.ok ? 'checkCircle' : 'alert', 20)}<div>${S.result.ok ? `「${esc(S.result.printerName)}」を登録しました <button class="btn small" data-test="${esc(S.result.printerName)}">テスト印刷</button>${S.result.message ? `<div class="raw" style="margin-top:8px">${esc(S.result.message)}</div>` : ''}` : esc(S.result.message)}</div></div>` : ''}`
        : `<dl class="facts two">
          <dt>接続${ib(d.connection === 'network' ? 'network' : localKind(d))}</dt><dd>${d.connection === 'usb' ? esc(LOCAL[localKind(d)]) : 'ネットワーク'}</dd>
          <dt>IP アドレス${ib('ip')}</dt><dd>${esc(d.ip || '—')}</dd>
          <dt>ホスト名${ib('hostname')}</dt><dd>${esc(d.host || '—')}</dd>
          <dt>開いているポート${ib('port')}</dt><dd>${esc(d.ports.join(', ') || '—')}</dd>
          <dt>メーカー / 機種${ib('maker-model')}</dt><dd>${esc([d.make, d.model].filter(Boolean).join(' / ') || '—')}</dd>
          <dt>印刷言語${ib('pdl')}</dt><dd>${esc(d.pdl.join(', ') || '不明')}</dd>
          <dt>見つけた方法${ib('scan')}</dt><dd>${d.sources.map((s) => `${esc(SRC[s] || s)}${ib(SRC_HELP[s])}`).join(' ')}</dd>
          <dt>IPP${ib('ipp-check')}</dt><dd>${ipp ? (ipp.ok ? `${ipp.driverless ? 'ドライバなしOK' : '対応（ドライバなしは不可）'} ・ ${esc(ipp.makeAndModel || '')}` : '応答なし') : 'まだ調べていません'}</dd>
        </dl>
        ${d.connection === 'network' ? `<button class="btn small" id="ipp-check">${icon('search', 16)}IPP で問い合わせる</button>${ib('ipp-check')}` : `<p class="log">パソコンに直接つないだプリンタ（USB・パラレル・Bluetooth）は、ドライバを入れると Windows が自動で登録します。</p>`}`;
  const side = d
    ? `<section class="panel" style="margin-top:16px">
        <div class="row" style="margin-bottom:12px"><h2 style="margin:0">${esc(d.name)}</h2></div>
        <div class="tabs" role="tablist">${tabs.map(([k, ic, l]) => `<button class="tab ${tab === k ? 'on' : ''}" role="tab" aria-selected="${tab === k}" data-tab="${k}">${icon(ic, 16)}${l}</button>`).join('')}<span class="spacer"></span>${ib(tab === 'raw' ? 'raw-data' : tab === 'setup' ? 'method' : 'maker-model')}</div>
        <div class="tab-body">${tabBody}</div>
      </section>`
    : '';

  const installed = (S.sys?.printers ?? [])
    .map((p) => `<tr><td>${esc(p.name)}</td><td>${esc(p.driver)}</td><td>${esc(p.port)}</td><td><button class="btn small" data-test="${esc(p.name)}">${icon('page', 14)}テスト</button></td></tr>`)
    .join('');
  const vlinks = S.vendors
    .map((v) => [v.support, v.universal].filter(Boolean).map((l) => `<button class="btn small" data-link="${esc(l.url)}">${icon('external', 14)}${esc(v.nameJa)}：${esc(l.name)}</button>`).join(''))
    .join('');

  return `<section class="panel" style="margin-bottom:16px">
      <div class="row">
        <button class="btn pri" id="d-scan" ${S.scanning ? 'disabled' : ''}>${icon(S.scanning ? 'refresh' : 'search', 18)}${S.scanning ? 'さがしています…' : 'ネットワークと USB をさがす'}</button>
        <span class="spacer"></span>
        <input id="d-ip" placeholder="IP アドレス（例 192.168.1.20）" style="padding:9px 12px;border:1px solid var(--line);border-radius:8px;width:240px">
        <button class="btn" id="d-probe">${icon('network', 18)}この IP を調べる</button>${ib('manual')}
      </div>
      ${S.log.length ? `<div class="log">${esc(S.subnet || '')} ・ ${esc(S.log.join(' / '))}</div>` : ''}
    </section>
    <section class="panel" style="padding:12px">
        ${S.devices.length ? `<table class="tbl"><thead><tr><th>名前${ib('maker-model')}</th><th>場所${ib('ip')}</th><th>見つけた方法${ib('scan')}</th><th>ポート${ib('port')}</th></tr></thead><tbody>${rows}</tbody></table>` : `<div class="empty">まだ何もありません。「さがす」を押してください。</div>`}
    </section>
    ${side}
    <section class="panel" style="margin-top:16px">
      <h2>このパソコンに登録済みのプリンタ${ib('printer-registration')}</h2>
      ${installed ? `<table class="tbl"><thead><tr><th>名前${ib('display-name')}</th><th>ドライバ${ib('driver')}</th><th>ポート${ib('port')}</th><th></th></tr></thead><tbody>${installed}</tbody></table>` : '<p class="log">読み込み中…</p>'}
    </section>
    <section class="panel" style="margin-top:16px">
      <h2>メーカーのドライバページ${ib('vendor-driver')}</h2>
      <p class="lead">ドライバはメーカーの公式サイトから入れてください（このアプリには同梱していません）。</p>
      <div class="row">${vlinks || '<span class="log">準備中</span>'}</div>
    </section>`;
}

function bindDetail() {
  $('#d-scan')?.addEventListener('click', scanAll);
  document.querySelectorAll('[data-tab]').forEach((b) =>
    b.addEventListener('click', () => {
      S.tab = b.dataset.tab;
      render();
    })
  );
  $('#d-probe')?.addEventListener('click', async () => {
    const ip = $('#d-ip').value.trim();
    try {
      const d = await invoke('probe_ip', { ip });
      const i = S.devices.findIndex((x) => x.key === d.key);
      if (i >= 0) S.devices[i] = { ...S.devices[i], ports: d.ports, sources: [...new Set([...S.devices[i].sources, 'manual'])] };
      else S.devices.unshift(d);
      S.sel = d.key;
      toast(d.ports.length ? `ポート ${d.ports.join(', ')} が開いています` : '印刷用のポートは開いていませんでした');
      render();
    } catch (e) {
      toast(String(e));
    }
  });
  document.querySelectorAll('[data-row]').forEach((r) =>
    r.addEventListener('click', () => {
      S.sel = r.dataset.row;
      S.result = null;
      S.form.name = '';
      if (S.tab === 'setup' && S.devices.find((x) => x.key === S.sel)?.connection !== 'network') S.tab = 'info';
      render();
    })
  );
  $('#ipp-check')?.addEventListener('click', async () => {
    const d = selected();
    toast('IPP で問い合わせています…');
    try {
      S.ipp[d.key] = await invoke('ipp_check', { ip: d.ip, path: d.ippPath ?? null });
      if (S.ipp[d.key].driverless) S.form.method = 'ipp';
    } catch (e) {
      toast(String(e));
    }
    render();
  });
  $('#f-method')?.addEventListener('change', (e) => {
    S.form.method = e.target.value;
    render();
  });
  $('#f-port')?.addEventListener('input', (e) => (S.form.rawPort = Number(e.target.value) || 9100));
  $('#f-queue')?.addEventListener('input', (e) => (S.form.lprQueue = e.target.value));
  $('#f-driver')?.addEventListener('change', (e) => (S.form.driver = e.target.value));
  $('#f-name')?.addEventListener('input', (e) => (S.form.name = e.target.value));
  $('#f-apply')?.addEventListener('click', () => {
    const d = selected();
    const f = S.form;
    apply({
      method: f.method === 'ipps' ? 'ipp' : f.method,
      ippTls: f.method === 'ipps',
      ippPort: f.method === 'ipps' ? d.ippsPort ?? 443 : null,
      name: f.name || d.name,
      ip: d.ip,
      ippPath: S.ipp[d.key]?.url?.split('/').slice(3).join('/') || d.ippPath || null,
      rawPort: f.rawPort,
      lprQueue: f.lprQueue,
      driver: f.driver || $('#f-driver')?.value || null,
    });
  });
}

// ---------- 用語辞典・OSS ライセンス（重ねて開く画面） ----------
function openHelp(h) {
  S.help = h;
  renderOverlay();
  if (h?.view === 'licenses' && !S.lic) loadLicenses();
}

async function loadLicenses() {
  try {
    S.lic = await (await fetch('licenses.json')).json();
  } catch (e) {
    S.lic = { error: String(e), crates: [], texts: {} };
  }
  renderOverlay();
}

// "MIT OR Apache-2.0" → ['MIT', 'Apache-2.0']
const spdxIds = (expr) => [...new Set(String(expr).split(/\s+OR\s+|\s+AND\s+|\s*\/\s*|[()]/).map((x) => x.trim()).filter(Boolean))];

const LICENSE_JA = {
  MIT: '自由に使えます。著作権表示と許諾文を残すことが条件です。',
  'Apache-2.0': '自由に使えます。著作権表示・許諾文・変更点の明示が条件です。特許の許諾も含みます。',
  'BSD-3-Clause': '自由に使えます。著作権表示を残し、作者名を宣伝に使わないことが条件です。',
  'MPL-2.0': '自由に使えます。そのファイル自体を改変した場合は、改変部分のソースを公開することが条件です（本アプリは改変していません）。',
  Zlib: '自由に使えます。出所を偽らないことが条件です。',
  'Unicode-3.0': 'Unicode のデータを使うための許諾です。著作権表示を残すことが条件です。',
  Unlicense: '権利を放棄した、誰でも自由に使えるソフトです。',
  ISC: 'MIT とほぼ同じで、自由に使えます。',
  '0BSD': '条件なしで自由に使えます。',
  'CC0-1.0': '権利を放棄した、誰でも自由に使えるソフトです。',
  'MIT-0': '条件なしで自由に使えます。',
};

function glossaryIndex(q = '') {
  return `<div class="g-head"><h2>${icon('info', 22)}用語辞典</h2><input id="g-q" class="g-search" type="search" placeholder="ことばで探す（例 ドライバ、IP）" value="${esc(q)}" aria-label="用語を探す"></div>
    <p class="lead">このアプリに出てくる言葉を、はじめての人にも分かるように説明しています。画面の ${icon('info', 14)} を押すと、その項目の説明が直接開きます。</p>
    ${CATS.map(([cat, title, sub]) => {
      const items = Object.entries(GLOSSARY).filter(([, g]) => g.cat === cat);
      return `<section class="g-cat" data-cat="${cat}"><h3>${esc(title)}<small>${esc(sub)}</small></h3><div class="g-grid">${items
        .map(([id, g]) => `<button class="g-card" data-help="${id}" data-q="${esc((g.term + g.yomi + g.short).toLowerCase())}"><b>${esc(g.term)}</b><span>${esc(g.short)}</span></button>`)
        .join('')}</div></section>`;
    }).join('')}
    <p class="empty" id="g-none" hidden>見つかりませんでした。ちがう言葉で探してみてください。</p>`;
}

function glossaryTerm(id) {
  const g = GLOSSARY[id];
  const cat = CATS.find(([c]) => c === g.cat);
  return `<button class="btn link" data-help-index>${icon('left', 16)}用語辞典の一覧</button>
    <div class="g-term"><span class="g-cat-tag">${esc(cat?.[1] ?? '')}</span><h2>${esc(g.term)}</h2><div class="g-yomi">${esc(g.yomi)}</div></div>
    <div class="g-sum">${icon('checkCircle', 20)}<div>${esc(g.short)}</div></div>
    <div class="g-body">${g.body}</div>
    ${g.see?.length ? `<div class="g-see"><b>あわせて読む</b>${g.see.filter((x) => GLOSSARY[x]).map((x) => `<button class="chip" data-help="${x}">${esc(GLOSSARY[x].term)}</button>`).join('')}</div>` : ''}`;
}

function licensesView(q = '') {
  const L = S.lic;
  const own = `<section class="lic-own">
      <h3>このアプリ</h3>
      <p><b>プリンタかんたん接続</b> ・ バージョン ${esc(S.version)}<br>&copy; 2026 ${esc(PUBLISHER.name)} (${esc(PUBLISHER.nameEn)}). All rights reserved.</p>
      <p>本アプリには、${esc(PUBLISHER.name)}の<a href="#" data-link="${PUBLISHER.terms}">利用規約</a>と<a href="#" data-link="${PUBLISHER.privacy}">プライバシーポリシー</a>（hashitosystem.com に掲載）が適用されます。</p>
      <p>本アプリは次のオープンソース ソフトウェア（OSS）を使っています。各 OSS の著作権は、それぞれの作者に帰属します。ライセンスの条件にしたがって、著作権表示と許諾文を下に載せています。</p>
    </section>`;
  if (!L) return `<h2>${icon('page', 22)}オープンソース ライセンス</h2>${own}<p class="log">読み込み中…</p>`;
  const counts = {};
  for (const c of L.crates) for (const id of spdxIds(c.license)) counts[id] = (counts[id] || 0) + 1;
  const chips = Object.entries(counts)
    .sort((a, b) => b[1] - a[1])
    .map(([id, n]) => `<button class="chip lic-chip" data-lic="${esc(id)}" title="${esc(LICENSE_JA[id] || '')}">${esc(id)}<small>${n}</small></button>`)
    .join('');
  const kinds = Object.keys(counts)
    .filter((id) => LICENSE_JA[id])
    .map((id) => `<tr><th>${esc(id)}</th><td>${esc(LICENSE_JA[id])}</td></tr>`)
    .join('');
  const list = L.crates
    .map(
      (c, i) => `<details class="lic" data-i="${i}" data-q="${esc(`${c.name} ${c.license} ${c.authors.join(' ')}`.toLowerCase())}" data-ids="${esc(spdxIds(c.license).join(' '))}">
        <summary><b>${esc(c.name)}</b><span class="ver">${esc(c.version)}</span><span class="tag">${esc(c.license)}</span></summary>
        <div class="lic-body"></div></details>`
    )
    .join('');
  return `<div class="g-head"><h2>${icon('page', 22)}オープンソース ライセンス</h2><input id="lic-q" class="g-search" type="search" placeholder="名前やライセンスで探す" value="${esc(q)}" aria-label="OSS を探す"></div>
    ${own}
    <section><h3>ライセンスの種類（${L.crates.length} 件）</h3><div class="chips">${chips}<button class="chip lic-chip on" data-lic="">すべて</button></div>
    <details class="lic-kinds"><summary>それぞれのライセンスの意味（かんたんな説明）</summary><table class="g-table">${kinds}</table><p class="log">正式な条件は、各 OSS の許諾文（英語）が優先します。</p></details></section>
    <section><h3>使っている OSS</h3><p class="log">名前を押すと、著作権表示と許諾文が開きます。</p><div class="lic-list">${list}</div><p class="empty" id="lic-none" hidden>見つかりませんでした。</p></section>
    <section class="lic-own"><h3>そのほか</h3><p>画面の表示には Microsoft Edge WebView2 ランタイム（Microsoft Corporation）を使います。WebView2 ランタイムは Windows に含まれているか、Microsoft の条件で別途提供されるもので、本アプリには含まれていません。</p></section>`;
}

function crateDetail(c) {
  const repo = c.repository ? `<button class="btn small" data-link="${esc(c.repository)}">${icon('external', 14)}ソース（${esc(c.repository.replace(/^https:\/\//, ''))}）</button>` : '';
  return `<dl class="facts"><dt>バージョン</dt><dd>${esc(c.version)}</dd><dt>ライセンス</dt><dd>${esc(c.license)}</dd><dt>作者</dt><dd>${esc(c.authors.join(', ') || '—')}</dd></dl>${repo}
    ${c.files.map((f) => `<div class="lic-file">${esc(f.file)}</div><pre class="raw tall">${esc(S.lic.texts[f.text] || '')}</pre>`).join('') || '<p class="log">許諾文のファイルはありません。</p>'}`;
}

function renderOverlay() {
  const o = $('#overlay');
  const h = S.help;
  if (!h) {
    o.hidden = true;
    o.innerHTML = '';
    document.body.classList.remove('locked');
    return;
  }
  const inner = h.view === 'term' && GLOSSARY[h.id] ? glossaryTerm(h.id) : h.view === 'licenses' ? licensesView(h.q) : glossaryIndex(h.q);
  o.hidden = false;
  document.body.classList.add('locked');
  o.innerHTML = `<div class="ov-back" data-close></div><div class="ov" role="dialog" aria-modal="true">
    <button class="ov-x" data-close aria-label="閉じる">×</button><div class="ov-in">${inner}</div></div>`;
  o.querySelector('.ov-in').scrollTop = 0;
  o.querySelectorAll('[data-close]').forEach((b) => b.addEventListener('click', () => openHelp(null)));
  o.querySelectorAll('[data-help]').forEach((b) => b.addEventListener('click', () => openHelp({ view: 'term', id: b.dataset.help })));
  o.querySelector('[data-help-index]')?.addEventListener('click', () => openHelp({ view: 'index', q: '' }));
  o.querySelectorAll('[data-link]').forEach((b) =>
    b.addEventListener('click', (e) => {
      e.preventDefault();
      openLink(b.dataset.link);
    })
  );
  // 用語の絞り込み（打つたびに描き直すと入力欄のフォーカスが外れるので、表示だけ切り替える）
  const gq = o.querySelector('#g-q');
  if (gq) {
    const f = () => {
      const q = gq.value.trim().toLowerCase();
      S.help.q = gq.value;
      let any = false;
      o.querySelectorAll('.g-cat').forEach((sec) => {
        let n = 0;
        sec.querySelectorAll('.g-card').forEach((c) => {
          const hit = !q || c.dataset.q.includes(q);
          c.hidden = !hit;
          if (hit) n++;
        });
        sec.hidden = !n;
        any ||= n > 0;
      });
      o.querySelector('#g-none').hidden = any;
    };
    gq.addEventListener('input', f);
    f();
    gq.focus();
  }
  const lq = o.querySelector('#lic-q');
  if (lq) {
    let lic = '';
    const f = () => {
      const q = lq.value.trim().toLowerCase();
      S.help.q = lq.value;
      let any = false;
      o.querySelectorAll('details.lic').forEach((d) => {
        const hit = (!q || d.dataset.q.includes(q)) && (!lic || d.dataset.ids.split(' ').includes(lic));
        d.hidden = !hit;
        any ||= hit;
      });
      o.querySelector('#lic-none').hidden = any;
    };
    lq.addEventListener('input', f);
    o.querySelectorAll('.lic-chip').forEach((b) =>
      b.addEventListener('click', () => {
        lic = b.dataset.lic;
        o.querySelectorAll('.lic-chip').forEach((x) => x.classList.toggle('on', x === b));
        f();
      })
    );
    o.querySelectorAll('details.lic').forEach((d) =>
      d.addEventListener('toggle', () => {
        const body = d.querySelector('.lic-body');
        if (d.open && !body.innerHTML) {
          body.innerHTML = crateDetail(S.lic.crates[Number(d.dataset.i)]);
          body.querySelectorAll('[data-link]').forEach((b) => b.addEventListener('click', () => openLink(b.dataset.link)));
        }
      })
    );
    f();
  }
}

function renderFooter() {
  $('#foot').innerHTML = `<div class="foot-links">
      <button class="btn link" data-help-open="index">${icon('info', 16)}用語辞典</button>
      <button class="btn link" data-help-open="licenses">${icon('page', 16)}オープンソース ライセンス</button>
      <button class="btn link" data-link="${PUBLISHER.terms}">利用規約</button>
      <button class="btn link" data-link="${PUBLISHER.privacy}">プライバシーポリシー</button>
      <button class="btn link" data-link="${PUBLISHER.contact}">お問い合わせ</button>
    </div>
    <div class="foot-note">本アプリには ${esc(PUBLISHER.name)} の利用規約・プライバシーポリシー（hashitosystem.com に掲載）が適用されます。プリンタの情報は、このパソコンと同じネットワークの中だけで調べ、外部には送りません。</div>
    <div class="foot-copy">&copy; 2026 ${esc(PUBLISHER.name)} (${esc(PUBLISHER.nameEn)}) ・ バージョン ${esc(S.version)}</div>`;
  $('#foot').querySelectorAll('[data-help-open]').forEach((b) => b.addEventListener('click', () => openHelp({ view: b.dataset.helpOpen, q: '' })));
  $('#foot').querySelectorAll('[data-link]').forEach((b) => b.addEventListener('click', () => openLink(b.dataset.link)));
}

// ---------- 描画 ----------
function render() {
  $('#mock-badge').hidden = !S.sys?.mock;
  $('#mode-easy').innerHTML = `${icon('wand', 16)}かんたん`;
  $('#mode-detail').innerHTML = `${icon('sliders', 16)}詳細設定`;
  $('#mode-easy').classList.toggle('on', S.mode === 'easy');
  $('#mode-detail').classList.toggle('on', S.mode === 'detail');
  $('#mode-easy').setAttribute('aria-selected', S.mode === 'easy');
  $('#mode-detail').setAttribute('aria-selected', S.mode === 'detail');
  $('#view').innerHTML = S.mode === 'easy' ? easyView() : detailView();
  if (S.mode === 'easy') bindEasy();
  else bindDetail();
  $('#to-detail')?.addEventListener('click', () => setMode('detail'));
  $('#open-settings')?.addEventListener('click', () => invoke('open_printers_settings'));
  document.querySelectorAll('[data-test]').forEach((b) => b.addEventListener('click', () => testPrint(b.dataset.test)));
  $('#view').querySelectorAll('[data-link]').forEach((b) => b.addEventListener('click', () => openLink(b.dataset.link)));
  $('#view').querySelectorAll('[data-admin]').forEach((b) =>
    b.addEventListener('click', () => invoke('open_admin', { url: b.dataset.admin }).catch((e) => toast(String(e))))
  );
  $('#view').querySelectorAll('[data-help]').forEach((b) => b.addEventListener('click', () => openHelp({ view: 'term', id: b.dataset.help })));
  $('#view').querySelectorAll('[data-copy]').forEach((b) =>
    b.addEventListener('click', () =>
      navigator.clipboard
        .writeText(b.dataset.copy)
        .then(() => toast('コピーしました'))
        .catch(() => toast('コピーできませんでした。値を選んでコピーしてください'))
    )
  );
}

function setMode(m) {
  S.mode = m;
  S.result = null;
  if (m === 'detail' && !S.sys) loadSys().then(render);
  render();
}

$('#mode-easy').addEventListener('click', () => setMode('easy'));
$('#mode-detail').addEventListener('click', () => setMode('detail'));
invoke('vendors').then((v) => (S.vendors = v)).catch(() => {});
loadSys().then(() => {
  if (!S.form.driver) S.form.driver = S.sys?.drivers?.[0] ?? '';
});
window.__TAURI__?.app
  ?.getVersion()
  .then((v) => {
    S.version = v;
    renderFooter();
  })
  .catch(() => {});
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && S.help) openHelp(null);
});
$('#help-open').innerHTML = `${icon('info', 16)}用語辞典`;
$('#mock-badge').addEventListener('click', () => openHelp({ view: 'term', id: 'mock' }));
$('#help-open').addEventListener('click', () => openHelp({ view: 'index', q: '' }));
renderFooter();
render();
