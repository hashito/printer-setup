// 用語辞典（画面の ⓘ ボタンとヘッダの「用語辞典」から開く）
//
// 画面の言葉はこの辞典に合わせる（表記ルール）:
// - 「つなぐ」= パソコンにプリンタを登録すること。画面では「つなぐ」、説明文では「登録」も使う
// - 「さがす」= ネットワークと USB を調べてプリンタを見つけること
// - 「たしかめる」= 選んだプリンタに問い合わせて、つなぎ方を決めること（動詞は「しらべる」）
// - 「ドライバ」（ドライバーとは書かない）、「プリンタ」（プリンターとは書かない）
// - 「IP アドレス」（IP と英字の間に半角スペース）、「USB」「Bluetooth」は英字のまま
// - 方式名は「IPP」「IPPS」「RAW」「LPR」。初出で（ドライバなし）（TCP 9100）などを補う
//
// 項目の形: { term: 見出し, yomi: 読み, cat: 分類, short: 一行の説明, body: 詳しい説明（HTML）, see: 関連 }

export const CATS = [
  ['basic', 'はじめに', '使い方の基本と、画面に出てくる言葉'],
  ['net', 'ネットワーク', 'IP アドレスやポートなど、つなぐ場所の話'],
  ['find', 'さがし方', 'プリンタを見つけるしくみ'],
  ['how', 'つなぎ方', 'パソコンからプリンタへ印刷データを送る方式'],
  ['driver', 'ドライバ', '印刷データをプリンタの言葉に変えるソフト'],
  ['info', 'プリンタの情報', '詳細設定モードに出てくる技術的な情報'],
  ['scanner', 'スキャナ・複合機', '紙を読み取ってパソコンに取り込むしくみ'],
];

const fig = (svg) => `<figure class="g-fig">${svg}</figure>`;
const PC = (x, y) => `<g transform="translate(${x},${y})"><rect x="0" y="0" width="64" height="44" rx="6" class="f-box"/><rect x="22" y="44" width="20" height="8" class="f-box"/><rect x="12" y="52" width="40" height="4" rx="2" class="f-box"/><text x="32" y="27" class="f-t">パソコン</text></g>`;
const PR = (x, y, label = 'プリンタ') => `<g transform="translate(${x},${y})"><rect x="10" y="0" width="44" height="14" class="f-box"/><rect x="0" y="12" width="64" height="30" rx="6" class="f-box"/><rect x="12" y="34" width="40" height="20" class="f-paper"/><text x="32" y="29" class="f-t">${label}</text></g>`;
const ARROW = (x1, y, x2, label) => `<line x1="${x1}" y1="${y}" x2="${x2}" y2="${y}" class="f-arrow" marker-end="url(#ah)"/><text x="${(x1 + x2) / 2}" y="${y - 8}" class="f-l">${label}</text>`;
const DEFS = `<defs><marker id="ah" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0L10 5L0 10z" class="f-head"/></marker></defs>`;

export const GLOSSARY = {
  // ---------- はじめに ----------
  'mode-easy': {
    term: 'かんたんモード',
    yomi: 'かんたんもーど',
    cat: 'basic',
    short: '画面の指示どおりに進むだけでプリンタをつなげるモード。',
    body: `<p>「さがす → えらぶ → たしかめる → つなぐ → ためす」の 5 つの段を、順番に進めるだけでプリンタ・スキャナ・複合機をつなげます。むずかしい設定は、このアプリが自動で決めます。</p>
      <div class="g-steps"><span>1 さがす</span><span>2 えらぶ</span><span>3 たしかめる</span><span>4 つなぐ</span><span>5 ためす</span></div>
      <ul class="g-points"><li>上の段の丸の下に、それぞれの段で決まったことが出ます。</li><li>済んだ段（緑の丸）を押すと、その段にもどってやり直せます。</li></ul>
      <p class="g-tip">うまくいかないときや、つなぎ方を自分で選びたいときは「詳細設定モード」を使います。</p>`,
    see: ['mode-detail', 'printer-registration'],
  },
  'mode-detail': {
    term: '詳細設定モード',
    yomi: 'しょうさいせっていもーど',
    cat: 'basic',
    short: '見つかったプリンタの情報をすべて見て、つなぎ方やドライバを自分で選べるモード。',
    body: `<p>パソコンにくわしい人や、かんたんモードでうまくつながらなかったとき向けです。</p>
      <ul class="g-points"><li>見つかったプリンタを表で一覧できます。</li><li>IP アドレスを入れて、1 台だけ直接調べられます。</li><li>「手動で設定」タブで、つなぎ方（IPP・RAW・LPR）とドライバを選んで登録できます。</li><li>このパソコンに登録済みのプリンタの一覧と、テスト印刷もここからできます。</li></ul>`,
    see: ['mode-easy', 'method', 'manual'],
  },
  'printer-registration': {
    term: 'プリンタをつなぐ（登録）',
    yomi: 'ぷりんたをつなぐ',
    cat: 'basic',
    short: 'Windows に「このプリンタに印刷する」と覚えさせること。',
    body: `<p>Wi-Fi や LAN につながっているだけでは、パソコンから印刷はできません。Windows に次の 3 つを登録して、はじめて Word やブラウザの「印刷」に出てくるようになります。</p>
      <table class="g-table"><tr><th>ポート</th><td>どこに送るか（IP アドレスと送り方）</td></tr><tr><th>ドライバ</th><td>どんな言葉に変えて送るか</td></tr><tr><th>プリンタ名</th><td>印刷するときに選ぶ名前（表示名）</td></tr></table>
      <p>このアプリは、この 3 つをまとめて自動で登録します。</p>`,
    see: ['driver', 'display-name', 'uac'],
  },
  'display-name': {
    term: '表示名',
    yomi: 'ひょうじめい',
    cat: 'basic',
    short: '印刷するときに一覧に出るプリンタの名前。自由に変えられます。',
    body: `<p>Word やブラウザで「印刷」を押したときに、プリンタを選ぶ一覧に出る名前です。プリンタの機種名が最初に入っていますが、「2階のプリンタ」など分かりやすい名前に変えてもかまいません。</p>
      <p class="g-tip">同じ名前がもう登録されているときは、自動で「名前 (2)」のように番号を付けます。</p>`,
    see: ['printer-registration'],
  },
  already: {
    term: '登録済み',
    yomi: 'とうろくずみ',
    cat: 'basic',
    short: 'そのプリンタは、もうこのパソコンにつながっている状態です。',
    body: `<p>選んだプリンタと同じ場所（IP アドレス）のプリンタが、すでにこのパソコンに登録されています。新しくつなぐ必要はありません。</p>
      <ul class="g-points"><li>「このまま使う」→ テスト印刷で動くか確かめます。</li><li>印刷できないときだけ「つなぎ直す」を選びます。いまの登録はそのまま残り、新しい名前で追加します。</li></ul>`,
    see: ['test-print', 'printer-registration'],
  },
  'test-print': {
    term: 'テスト印刷',
    yomi: 'てすといんさつ',
    cat: 'basic',
    short: 'Windows のテストページを 1 枚印刷して、ちゃんとつながったか確かめること。',
    body: `<p>Windows が用意しているテストページ（プリンタ名やドライバ名が書かれた紙）を 1 枚印刷します。</p>
      <ul class="g-points"><li>紙が出てくれば、つなぐのは成功です。</li><li>出てこないときは、プリンタの画面にエラーが出ていないか、用紙が入っているかを見てください。</li><li>文字化けした紙がたくさん出るときは、ドライバが合っていません。詳細設定モードで別のドライバを選んでつなぎ直してください。</li></ul>`,
    see: ['driver', 'mode-detail'],
  },
  uac: {
    term: '管理者の確認（UAC）',
    yomi: 'かんりしゃのかくにん',
    cat: 'basic',
    short: '「このアプリがデバイスに変更を加えることを許可しますか？」という Windows の確認画面。',
    body: `<p>プリンタの登録は、パソコン全体の設定を変える作業なので、Windows が「本当にいいですか？」と確認します。これを <b>UAC（ユーザー アカウント制御）</b> といいます。</p>
      <ul class="g-points"><li>「はい」を選ぶと登録します。</li><li>「いいえ」を選ぶと何も変えずに終わります（「キャンセルしました」と出ます）。</li><li>管理者のパスワードを聞かれたら、パソコンの管理者の人に入れてもらってください。</li></ul>
      <p class="g-tip">このアプリが管理者の権限を使うのは「つなぐ」「設定する」を押したときだけです。さがす・しらべるだけなら確認は出ません。</p>`,
    see: ['printer-registration'],
  },
  mock: {
    term: 'モック',
    yomi: 'もっく',
    cat: 'basic',
    short: '開発・テスト用に、本物のプリンタの代わりに模擬プリンタを相手に動いている状態。',
    body: `<p>左上に「モック」と出ているときは、開発用の模擬プリンタ（シミュレータ）を相手に動いています。「つなぐ」を押しても本当には登録せず、実行する予定の手順を表示するだけです。</p>
      <p class="g-tip">ふつうにインストールしたアプリでは出ません。</p>`,
    see: [],
  },

  // ---------- ネットワーク ----------
  network: {
    term: 'ネットワーク（LAN・Wi-Fi）',
    yomi: 'ねっとわーく',
    cat: 'net',
    short: 'パソコンとプリンタが同じ Wi-Fi か LAN ケーブルでつながっていること。',
    body: `<p>家や会社の Wi-Fi ルーターに、パソコンとプリンタの両方がつながっていると、ケーブルなしで印刷できます。</p>
      ${fig(`<svg viewBox="0 0 360 120">${DEFS}${PC(20, 30)}<g transform="translate(150,40)"><rect width="60" height="34" rx="6" class="f-box"/><text x="30" y="22" class="f-t">ルーター</text></g>${PR(276, 34)}<line x1="88" y1="56" x2="148" y2="56" class="f-line"/><line x1="212" y1="56" x2="274" y2="56" class="f-line"/></svg>`)}
      <ul class="g-points"><li>このアプリは、パソコンと<b>同じネットワーク</b>にいるプリンタだけを探します。</li><li>来客用 Wi-Fi やゲスト Wi-Fi は、ほかの機器と通信できないことが多いので、プリンタと同じ Wi-Fi につないでください。</li></ul>`,
    see: ['ip', 'subnet'],
  },
  ip: {
    term: 'IP アドレス',
    yomi: 'あいぴーあどれす',
    cat: 'net',
    short: 'ネットワークの中での「住所」。192.168.1.20 のような 4 つの数字。',
    body: `<p>ネットワークにつながった機器には、それぞれ住所のような番号が付きます。これが IP アドレスです。パソコンはこの住所あてに印刷データを送ります。</p>
      <div class="g-ex">例: <code>192.168.1.20</code>　<code>10.0.0.5</code></div>
      <ul class="g-points"><li>プリンタの IP アドレスは、プリンタの操作パネルの「ネットワーク設定」や「設定リスト印刷」で分かります。</li><li>プリンタの電源を入れ直すと IP アドレスが変わることがあります。変わると印刷できなくなるので、ルーターで「固定」しておくと安心です。</li></ul>`,
    see: ['manual', 'subnet', 'hostname'],
  },
  subnet: {
    term: '同じネットワーク（サブネット）',
    yomi: 'さぶねっと',
    cat: 'net',
    short: 'IP アドレスの前 3 つの数字が同じ範囲。このアプリはこの範囲を探します。',
    body: `<p>たとえばパソコンが <code>192.168.1.5</code> なら、<code>192.168.1.1</code>〜<code>192.168.1.254</code> の範囲が「同じネットワーク」です。画面には <code>192.168.1.0/24</code> のように出ます。</p>
      <p class="g-tip">会社などでネットワークが分かれていてプリンタが見つからないときは、IP アドレスを直接入れて探してください。</p>`,
    see: ['ip', 'manual'],
  },
  hostname: {
    term: 'ホスト名',
    yomi: 'ほすとめい',
    cat: 'net',
    short: 'IP アドレスの代わりに使える機器の名前（例 EPSON1234.local）。',
    body: `<p>機器が自分で名乗っている名前です。末尾が <code>.local</code> のものは Bonjour（mDNS）で使う名前です。IP アドレスが変わっても名前は変わらないことが多いので、機器を見分ける手がかりになります。</p>`,
    see: ['ip', 'mdns'],
  },
  port: {
    term: 'ポート番号',
    yomi: 'ぽーとばんごう',
    cat: 'net',
    short: '1 台の機器の中の「窓口の番号」。印刷の方式ごとに決まっています。',
    body: `<p>IP アドレスが建物の住所なら、ポート番号は部屋番号です。同じプリンタでも、どの窓口に送るかで印刷の方式が変わります。</p>
      <table class="g-table"><tr><th>631</th><td>IPP（ドライバなし印刷など）</td></tr><tr><th>443 / 631</th><td>IPPS（暗号化した IPP）</td></tr><tr><th>9100</th><td>RAW（データをそのまま流す）</td></tr><tr><th>515</th><td>LPR（昔からある方式）</td></tr></table>
      <p>詳細設定モードの「ポート」の列には、開いていた窓口の番号が出ます。</p>`,
    see: ['ipp', 'raw', 'lpr', 'port-check'],
  },

  // ---------- さがし方 ----------
  scan: {
    term: 'プリンタをさがすしくみ',
    yomi: 'ぷりんたをさがすしくみ',
    cat: 'find',
    short: '4 つの方法でネットワークに呼びかけ、USB も調べて、答えたプリンタを一覧にします。',
    body: `<p>プリンタによって、答えられる呼びかけの方法がちがいます。見落としがないように、いくつもの方法を同時に使います。</p>
      <table class="g-table"><tr><th>Bonjour</th><td>新しいプリンタの多くが答えます。名前と対応機能が分かります。</td></tr><tr><th>WSD</th><td>Windows 向けの呼びかけ。スリープ中でも答える機種があります。</td></tr><tr><th>SNMP</th><td>会社向けの機種や古い機種が答えます。機種名が分かります。</td></tr><tr><th>ポート確認</th><td>呼びかけに答えない機種も、印刷の窓口が開いているかで見つけます。</td></tr><tr><th>USB など</th><td>パソコンに直接つないだプリンタを Windows に聞きます。</td></tr></table>
      <p>同じプリンタが複数の方法で見つかったときは 1 台にまとめます。詳細設定モードの「見つけた方法」に、どの方法で見つかったかが出ます。</p>
      <p class="g-tip">10 秒ほどかかります。見つからないときは、プリンタの電源とスリープ、同じ Wi-Fi かどうかを確かめてください。</p>`,
    see: ['mdns', 'wsd', 'snmp', 'port-check', 'usb'],
  },
  mdns: {
    term: 'Bonjour（mDNS）',
    yomi: 'ぼんじゅーる',
    cat: 'find',
    short: '「プリンタはいますか？」と呼びかけて、答えた機器を見つける方法。',
    body: `<p>Apple が広めたしくみで、いまのプリンタの多くが対応しています。プリンタは名前のほか、ドライバなしで印刷できるか、どんな印刷言語を使えるかも教えてくれます。正式には mDNS / DNS-SD といいます。</p>
      <p class="g-tip">ルーターの設定で「マルチキャスト」が止められていると、この方法では見つかりません（ほかの方法で見つかることがあります）。</p>`,
    see: ['scan', 'airprint', 'hostname'],
  },
  wsd: {
    term: 'WSD',
    yomi: 'だぶりゅーえすでぃー',
    cat: 'find',
    short: 'Windows が標準で使う、プリンタやスキャナを見つける呼びかけ。',
    body: `<p>Web Services for Devices の略です。Windows の「プリンターの追加」でも使われています。省電力のスリープ中でも、ネットワークの部分だけ起きていて答えるプリンタがあります。</p>
      <p class="g-tip">スリープ中のプリンタは、名前が分からず IP アドレスだけで出ることがあります。プリンタのボタンを押して起こしてから、もう一度さがすと名前が出ます。</p>`,
    see: ['scan'],
  },
  snmp: {
    term: 'SNMP',
    yomi: 'えすえぬえむぴー',
    cat: 'find',
    short: 'ネットワーク機器に機種名や状態をたずねる方法。古い機種や会社向けの機種で役立ちます。',
    body: `<p>Simple Network Management Protocol の略です。会社の複合機や 10〜20 年前のプリンタでも、たいてい答えます。機種名、プリンタかどうか、メーカーが分かります。</p>
      <ul class="g-points"><li>合言葉（コミュニティ名）は、多くの機種で初期設定の <code>public</code> です。このアプリもこれを使います。</li><li>会社で合言葉を変えている場合は、この方法では答えてもらえません。</li></ul>`,
    see: ['scan', 'maker-model'],
  },
  'port-check': {
    term: 'ポート確認',
    yomi: 'ぽーとかくにん',
    cat: 'find',
    short: '同じネットワークの全部の住所に、印刷の窓口（631・9100・515）が開いているかを順に確かめる方法。',
    body: `<p>呼びかけに答えない古いプリンタや、設定で呼びかけを止めているプリンタも見つけられます。ただし、窓口が開いていることしか分からないので、名前やメーカーは分かりません（IP アドレスで表示します）。</p>`,
    see: ['port', 'scan'],
  },
  usb: {
    term: 'USB',
    yomi: 'ゆーえすびー',
    cat: 'find',
    short: 'ケーブルでパソコンに直接つないだプリンタ。',
    body: `<p>USB でつないだプリンタは、ドライバが入っていれば Windows が自動で登録します。このアプリは、ドライバが入っているか（入っていなければメーカーのページを案内）を調べます。</p>
      <ul class="g-points"><li>「ドライバ未インストール」と出るときは、メーカーのドライバを入れてから USB を挿し直してください。</li><li>最近の機種には、USB でもドライバなしで印刷できる「IPP over USB」に対応したものがあります。</li></ul>`,
    see: ['code28', 'vendor-driver', 'lpt', 'bluetooth'],
  },
  lpt: {
    term: 'パラレル（LPT）',
    yomi: 'ぱられる',
    cat: 'find',
    short: '昔のパソコンにあった太いケーブルの差し込み口。古いプリンタで使われます。',
    body: `<p>USB が広まる前の接続方法です。いまのパソコンには差し込み口がないので、USB 変換ケーブルや拡張カードでつないでいる場合に見つかります。ドライバの入れ方は USB と同じです。</p>`,
    see: ['usb'],
  },
  bluetooth: {
    term: 'Bluetooth',
    yomi: 'ぶるーとぅーす',
    cat: 'find',
    short: '無線でパソコンと 1 対 1 でつなぐ方法。小型のモバイルプリンタやラベルプリンタで使われます。',
    body: `<p>Windows の「設定 → Bluetooth とデバイス」でペアリングすると、ここに出ます。ペアリングしたあとは USB と同じく、ドライバがあれば Windows が自動で登録します。</p>`,
    see: ['usb'],
  },
  manual: {
    term: 'IP アドレスで探す（手入力）',
    yomi: 'てにゅうりょく',
    cat: 'find',
    short: '自動で見つからないプリンタを、IP アドレスを入れて直接調べること。',
    body: `<p>詳細設定モードの右上に IP アドレスを入れて「この IP を調べる」を押すと、その住所のプリンタだけを調べます。ネットワークが分かれている会社などで使います。</p>
      <p class="g-tip">IP アドレスは、プリンタの操作パネルで「ネットワーク設定」を見るか、「設定リスト」を印刷すると分かります。</p>`,
    see: ['ip', 'subnet'],
  },

  // ---------- つなぎ方 ----------
  method: {
    term: 'つなぎ方（方式）',
    yomi: 'つなぎかた',
    cat: 'how',
    short: 'パソコンからプリンタへ印刷データを送る方式。IPP・IPPS・RAW・LPR があります。',
    body: `<p>プリンタが対応している方式の中から、このアプリがいちばん良いものを選びます。迷ったら、おすすめのままで大丈夫です。</p>
      <table class="g-table"><tr><th>IPP</th><td>いちばんおすすめ。ドライバなしで印刷できることが多い。</td></tr><tr><th>IPPS</th><td>IPP を暗号化したもの。会社のネットワーク向け。</td></tr><tr><th>RAW</th><td>データをそのまま流す。ほとんどの機種が対応。ドライバが必要。</td></tr><tr><th>LPR</th><td>昔からある方式。古い機種やプリントサーバーで使う。ドライバが必要。</td></tr></table>`,
    see: ['ipp', 'ipps', 'raw', 'lpr'],
  },
  ipp: {
    term: 'IPP（ドライバなし）',
    yomi: 'あいぴーぴー',
    cat: 'how',
    short: 'インターネットの技術を使った印刷の方式。対応機ならドライバなしで印刷できます。',
    body: `<p>Internet Printing Protocol の略で、ポート 631 を使います。プリンタに「何ができますか？」とたずねて、プリンタが分かる形でデータを送ります。</p>
      ${fig(`<svg viewBox="0 0 360 110">${DEFS}${PC(16, 26)}${PR(278, 26)}${ARROW(92, 44, 272, 'できることは？')}${ARROW(92, 74, 272, '印刷データ')}</svg>`)}
      <ul class="g-points"><li>IPP Everywhere・Mopria に対応したプリンタなら、Windows 標準の「Microsoft IPP Class Driver」で印刷できます。メーカーのドライバを入れなくて済みます。</li><li>両面・カラー・用紙サイズなどの設定も、プリンタから教えてもらって使えます。</li></ul>`,
    see: ['driverless', 'ipps', 'ipp-check'],
  },
  ipps: {
    term: 'IPPS（暗号化）',
    yomi: 'あいぴーぴーえす',
    cat: 'how',
    short: 'IPP の通信を暗号化したもの。印刷内容をのぞき見されにくくなります。',
    body: `<p>ホームページの https と同じしくみで、IPP の通信を暗号化します。ポートは 443 か、IPP と同じ 631 を使います（機種によってちがいます）。会社のネットワークで、暗号化した通信しか受け付けない設定のプリンタで選びます。</p>
      <p class="g-tip">プリンタの証明書が自己署名のときは、Windows が警告を出すことがあります。</p>`,
    see: ['ipp'],
  },
  raw: {
    term: 'RAW（TCP 9100）',
    yomi: 'ろー',
    cat: 'how',
    short: 'ドライバが作ったデータを、そのままプリンタのポート 9100 に流す方式。',
    body: `<p>HP の JetDirect から広まった方式で、「ポート 9100」「Standard TCP/IP ポート」とも呼ばれます。ほとんどのネットワークプリンタが対応していて、速くて安定しています。</p>
      <p>データをそのまま流すだけなので、<b>プリンタに合ったドライバが必要</b>です（Windows 標準の PCL6 / PostScript ドライバか、メーカーのドライバ）。</p>`,
    see: ['class-driver', 'vendor-driver', 'lpr', 'port'],
  },
  lpr: {
    term: 'LPR（TCP 515）',
    yomi: 'えるぴーあーる',
    cat: 'how',
    short: '昔からある印刷の方式。古いプリンタやプリントサーバーで使います。',
    body: `<p>Line Printer Remote の略で、ポート 515 を使います。RAW と同じく、プリンタに合ったドライバが必要です。送るときに「キュー名」を指定します。</p>
      <p class="g-tip">RAW（9100）が使えるなら、RAW のほうがトラブルが少なめです。LPR は、RAW に対応していない古い機種やプリントサーバーで使います。</p>`,
    see: ['lpr-queue', 'raw'],
  },
  'lpr-queue': {
    term: 'キュー名',
    yomi: 'きゅーめい',
    cat: 'how',
    short: 'LPR で送るときの「受け付け窓口の名前」。機種ごとに決まっています。',
    body: `<p>多くのプリンタは、どんな名前でも受け付けます。分からなければ <code>lp</code> のままで試してください。うまくいかないときは、プリンタの説明書で「LPR」「キュー名」を調べます。</p>
      <table class="g-table"><tr><th>HP（JetDirect）</th><td><code>raw</code>（そのまま）・<code>text</code>（文字だけ）</td></tr><tr><th>Brother</th><td><code>BINARY_P1</code></td></tr><tr><th>Canon</th><td><code>lp</code></td></tr><tr><th>Lexmark</th><td><code>printer</code></td></tr></table>`,
    see: ['lpr'],
  },
  'ipp-check': {
    term: 'IPP で問い合わせる',
    yomi: 'あいぴーぴーでといあわせる',
    cat: 'how',
    short: 'プリンタに IPP で「何ができますか？」とたずねて、ドライバなしで印刷できるかを調べること。',
    body: `<p>かんたんモードの「たしかめる」でも自動で行っています。詳細設定モードでは、結果を「生データ」タブで見られます。</p>
      <ul class="g-points"><li><b>ドライバなしOK</b>: Windows 標準の IPP ドライバで印刷できます。</li><li><b>対応（ドライバなしは不可）</b>: IPP には答えますが、Windows が分かる形式（PWG ラスター・PDF）に対応していません。AirPrint 専用の機種などです。</li><li><b>応答なし</b>: IPP に対応していないか、プリンタ側で止められています。</li></ul>`,
    see: ['ipp', 'driverless', 'airprint'],
  },

  // ---------- ドライバ ----------
  driver: {
    term: 'ドライバ',
    yomi: 'どらいば',
    cat: 'driver',
    short: 'パソコンの印刷データを、プリンタが分かる言葉に翻訳するソフト。',
    body: `<p>プリンタはメーカーや機種ごとに分かる「言葉（印刷言語）」がちがいます。ドライバは、Word やブラウザの印刷内容を、そのプリンタの言葉に翻訳して送ります。</p>
      ${fig(`<svg viewBox="0 0 360 100">${DEFS}${PC(10, 22)}<g transform="translate(140,30)"><rect width="80" height="34" rx="17" class="f-accent"/><text x="40" y="22" class="f-t">ドライバ</text></g>${PR(286, 22)}${ARROW(80, 47, 136, '文書')}${ARROW(224, 47, 282, 'プリンタの言葉')}</svg>`)}
      <p>このアプリは、次の順でドライバを選びます。</p>
      <ol class="g-points"><li>ドライバなしで印刷できるなら、Windows 標準の IPP ドライバ</li><li>メーカーのドライバがもう入っていれば、それ</li><li>PCL6・PostScript に対応していれば、Windows 標準のドライバ</li><li>どれもだめなら、メーカーのドライバのページを案内</li></ol>`,
    see: ['driverless', 'class-driver', 'vendor-driver', 'pdl'],
  },
  driverless: {
    term: 'ドライバなし印刷',
    yomi: 'どらいばなしいんさつ',
    cat: 'driver',
    short: 'メーカーのドライバを入れずに、Windows に入っているドライバだけで印刷できること。',
    body: `<p>IPP Everywhere・Mopria に対応したプリンタは、Windows 10 / 11 に最初から入っている「Microsoft IPP Class Driver」で印刷できます。ダウンロードもインストールもいりません。</p>
      <ul class="g-points"><li>2015 年ごろ以降のネットワーク対応プリンタの多くが対応しています。</li><li>Microsoft は、今後はこの方式を標準にしていく方針です（メーカー製ドライバの配布は段階的に減っていきます）。</li></ul>
      <p class="g-tip">メーカーのドライバにしかない機能（細かい色調整、仕分け、認証印刷など）を使いたいときは、メーカーのドライバを入れてください。</p>`,
    see: ['ipp', 'class-driver', 'ipp-everywhere', 'mopria'],
  },
  'class-driver': {
    term: 'Windows 標準ドライバ（クラスドライバ）',
    yomi: 'くらすどらいば',
    cat: 'driver',
    short: 'Windows に最初から入っている、多くの機種で共通に使えるドライバ。',
    body: `<p>特定の機種向けではなく、同じ言葉（印刷言語）を話すプリンタなら共通で使えるドライバです。</p>
      <table class="g-table"><tr><th>Microsoft IPP Class Driver</th><td>ドライバなし印刷（IPP）用</td></tr><tr><th>Microsoft PCL6 Class Driver</th><td>PCL6 が分かるプリンタ用（HP・会社向けの機種に多い）</td></tr><tr><th>Microsoft PS Class Driver</th><td>PostScript が分かるプリンタ用</td></tr><tr><th>Generic / Text Only</th><td>文字だけを送る。レシート・ラベルなどの確認用</td></tr></table>`,
    see: ['pdl', 'driverless', 'vendor-driver'],
  },
  'vendor-driver': {
    term: 'メーカーのドライバ',
    yomi: 'めーかーのどらいば',
    cat: 'driver',
    short: 'プリンタのメーカーが配っている、その機種専用のドライバ。',
    body: `<p>ドライバなしで印刷できず、Windows 標準のドライバも使えない機種では、メーカーのドライバが必要です。このアプリはドライバを同梱していないので、<b>メーカーの公式ページ</b>を開いて案内します。</p>
      <ol class="g-points"><li>「メーカーのページ」のボタンで公式サイトを開く</li><li>プリンタ本体に書いてある型番で検索し、Windows 11 / 10 用をダウンロード</li><li>インストールしたら、このアプリにもどって「もう一度しらべる」</li></ol>
      <p class="g-tip">メーカーが分からないときは、プリンタ本体の前面や上面にあるロゴと型番を見てください。公式サイト以外の「ドライバ配布サイト」は使わないでください。</p>`,
    see: ['driver', 'maker-model'],
  },
  code28: {
    term: 'ドライバ未インストール（コード 28）',
    yomi: 'こーど28',
    cat: 'driver',
    short: 'Windows がプリンタを認識しているのに、ドライバが見つからない状態。',
    body: `<p>USB などでつないだのに、Windows の中に合うドライバがないときに出ます（デバイス マネージャーでは「コード 28」と表示されます）。メーカーのドライバを入れて、USB ケーブルを挿し直すと直ります。</p>`,
    see: ['usb', 'vendor-driver'],
  },

  // ---------- プリンタの情報 ----------
  'maker-model': {
    term: 'メーカー / 機種',
    yomi: 'めーかー',
    cat: 'info',
    short: 'プリンタが名乗った、作った会社と型番。',
    body: `<p>Bonjour・WSD・SNMP・IPP で、プリンタ自身が教えてくれた情報です。メーカーのドライバのページを選ぶのに使います。</p>
      <p class="g-tip">他社から仕入れて自社ブランドで売っている機種（OEM）は、中身のメーカー名を名乗ることがあります。</p>`,
    see: ['vendor-driver', 'device-id'],
  },
  pdl: {
    term: '印刷言語（PCL・PostScript など）',
    yomi: 'いんさつげんご',
    cat: 'info',
    short: 'プリンタが理解できるデータの形式。ドライバ選びの決め手になります。',
    body: `<p>英語では PDL（Page Description Language）といいます。</p>
      <table class="g-table"><tr><th>PWG ラスター・PDF</th><td>ドライバなし印刷（IPP Everywhere）で使う</td></tr><tr><th>URF</th><td>AirPrint（Apple）専用。Windows のドライバなし印刷では使えない</td></tr><tr><th>PCL</th><td>HP が作った言語。多くのレーザープリンタが対応</td></tr><tr><th>PostScript</th><td>Adobe が作った言語。デザイン向けの機種が対応</td></tr><tr><th>各社独自</th><td>Canon の UFR II・LIPS、Ricoh の RPCS、Epson の ESC/P など。メーカーのドライバが必要</td></tr></table>`,
    see: ['driver', 'class-driver'],
  },
  'device-id': {
    term: 'デバイス ID',
    yomi: 'でばいすあいでぃー',
    cat: 'info',
    short: 'プリンタが自分の正体を書いた名札（例 MFG:EPSON;MDL:EW-M752T;）。',
    body: `<p>メーカー（MFG）、機種（MDL）、印刷言語（CMD）などを決まった形で並べたものです。USB でも SNMP でも同じ形で読めるので、メーカーや機種を見分けるのに使います。正式には IEEE 1284 デバイス ID といいます。</p>`,
    see: ['maker-model', 'pdl'],
  },
  'raw-data': {
    term: '生データ',
    yomi: 'なまでーた',
    cat: 'info',
    short: 'プリンタから受け取った情報を、手を加えずにそのまま並べたもの。',
    body: `<p>メーカーのサポートに問い合わせるときや、うまくつながらない原因を調べるときに使います。項目名の前に、どの方法（mDNS・WSD・SNMP・IPP）で受け取ったかが付いています。</p>`,
    see: ['scan', 'ipp-check'],
  },
  airprint: {
    term: 'AirPrint',
    yomi: 'えあぷりんと',
    cat: 'info',
    short: 'iPhone・Mac からドライバなしで印刷する Apple のしくみ。',
    body: `<p>AirPrint 対応のプリンタの多くは IPP Everywhere にも対応していて、Windows でもドライバなしで印刷できます。ただし、<b>AirPrint 専用の形式（URF）しか使えない機種</b>は、Windows ではドライバなしで印刷できません。その場合はメーカーのドライバを案内します。</p>`,
    see: ['ipp-everywhere', 'pdl', 'driverless'],
  },
  'ipp-everywhere': {
    term: 'IPP Everywhere',
    yomi: 'あいぴーぴーえぶりうぇあ',
    cat: 'info',
    short: 'ドライバなし印刷のための業界標準（PWG という団体が決めています）。',
    body: `<p>対応したプリンタは、Windows・Mac・Linux・スマホのどれからでも、ドライバなしで印刷できます。Windows の「Microsoft IPP Class Driver」もこの規格を使います。</p>`,
    see: ['driverless', 'ipp', 'mopria'],
  },
  mopria: {
    term: 'Mopria',
    yomi: 'もぷりあ',
    cat: 'info',
    short: 'Android や Windows からドライバなしで印刷するための認証。',
    body: `<p>プリンタメーカーなどが集まった団体（Mopria Alliance）の認証です。Mopria 認証のプリンタは、Windows のドライバなし印刷（Microsoft IPP Class Driver）で動くことが確かめられています。</p>`,
    see: ['driverless', 'ipp-everywhere'],
  },
  // ---------- スキャナ・複合機 ----------
  mfp: {
    term: '複合機',
    yomi: 'ふくごうき',
    cat: 'scanner',
    short: '印刷・スキャン（コピー・FAX）が 1 台でできる機械。',
    body: `<p>家庭用のインクジェット「プリンタ」も、原稿台があればたいてい複合機です。印刷とスキャンは、パソコンの中では別々の機器として登録されます。</p>
      <ul class="g-points"><li>このアプリは、印刷とスキャンのどちらをつなぐかを選べます（両方でもかまいません）。</li><li>印刷はつながっているのにスキャンだけできない、ということもよくあります。その場合も「スキャン」だけつなぎ直せます。</li></ul>`,
    see: ['scanner', 'scan-method'],
  },
  scanner: {
    term: 'スキャナ',
    yomi: 'すきゃな',
    cat: 'scanner',
    short: '紙や写真を読み取って、画像や PDF にする機械。',
    body: `<p>原稿台に置く「フラットベッド」と、紙を何枚も送り込む「ドキュメントスキャナ（ADF 付き）」があります。ScanSnap や fi シリーズ、DR シリーズなどは、メーカーのソフトで使うのが基本です。</p>`,
    see: ['mfp', 'adf', 'scan-vendor'],
  },
  'scan-method': {
    term: 'スキャンのつなぎ方',
    yomi: 'すきゃんのつなぎかた',
    cat: 'scanner',
    short: 'Windows がスキャナから画像を受け取る方法。機種と Windows の版で決まります。',
    body: `<p>このアプリは、次の順番で一番手間の少ない方法を選びます。</p>
      <ol class="g-points"><li><b>eSCL</b>：ドライバなしで使える新しい方式（Windows 11、更新済みの Windows 10）</li><li><b>WSD スキャン</b>：Windows に最初から入っている方式</li><li><b>USB（WIA）</b>：USB でつないで、ドライバが入っていればそのまま</li><li><b>メーカーのソフト</b>：上のどれも使えないとき</li></ol>`,
    see: ['escl', 'wsd-scan', 'wia', 'scan-vendor'],
  },
  'scan-protocols': {
    term: '対応しているスキャン方式',
    yomi: 'たいおうしているすきゃんほうしき',
    cat: 'scanner',
    short: 'さがしたときに、その機械が答えてくれたスキャンの方式の一覧。',
    body: `<p>「eSCL」「WSD Scan」「WIA」などが並びます。「Bonjour スキャナ」は、メーカー独自の方式で答えていることを表します（そのままでは Windows から使えないことが多い方式です）。</p>`,
    see: ['scan-method', 'escl', 'wsd-scan'],
  },
  escl: {
    term: 'eSCL（AirScan）',
    yomi: 'いーえすしーえる',
    cat: 'scanner',
    short: 'ドライバなしでネットワーク越しにスキャンできる方式。Mopria スキャンとも呼ばれます。',
    body: `<p>スマホや Mac の「AirScan」と同じしくみです。Windows 11 と、2022 年 6 月以降の更新を入れた Windows 10（21H2・22H2 など）が対応しています。</p>
      <p class="g-tip">Windows の「設定 → プリンターとスキャナー → デバイスの追加」で見つかれば、そのまま使えます。</p>`,
    see: ['mopria', 'scan-add', 'wsd-scan'],
  },
  'wsd-scan': {
    term: 'WSD スキャン',
    yomi: 'だぶりゅえすでぃーすきゃん',
    cat: 'scanner',
    short: 'Windows Vista から入っている、ネットワーク スキャンの標準方式。',
    body: `<p>古めの複合機でもたいてい対応しています。Windows の「デバイスの追加」で複合機を追加すると、スキャナとしても登録されます。</p>
      <ul class="g-points"><li>複合機の設定で WSD がオフになっていると見つかりません（業務用の複合機に多い）。</li><li>ルーターを越えた別のネットワークからは見つかりません。</li></ul>`,
    see: ['wsd', 'scan-add', 'escl'],
  },
  wia: {
    term: 'WIA',
    yomi: 'だぶりゅあいえー',
    cat: 'scanner',
    short: 'Windows がスキャナから画像を受け取るしくみ（Windows Image Acquisition）。',
    body: `<p>「Windows スキャン」アプリや「Windows FAX とスキャン」は WIA を使います。USB スキャナは、メーカーのドライバ（WIA ドライバ）が入っていれば WIA で使えます。業務用スキャナは TWAIN や ISIS というメーカー向けのしくみを使うことが多いです。</p>`,
    see: ['scan-vendor', 'windows-scan', 'test-scan'],
  },
  adf: {
    term: '読み取り口（原稿台・ADF）',
    yomi: 'よみとりぐち',
    cat: 'scanner',
    short: '原稿を置く場所。ガラスの「原稿台」と、紙を自動で送る「ADF」があります。',
    body: `<p>ADF（自動原稿送り装置）があれば、何枚もの書類をまとめて読み取れます。「ADF（両面）」は、裏表を一度に読み取れることを表します。</p>`,
    see: ['scanner', 'mfp'],
  },
  'scan-vendor': {
    term: 'メーカーのスキャン用ソフト',
    yomi: 'めーかーのすきゃんようそふと',
    cat: 'scanner',
    short: 'Windows 標準の方式で使えない機種は、メーカーのソフトやドライバを入れて使います。',
    body: `<p>たとえば、ScanSnap（ScanSnap Home）、fi シリーズ（PaperStream IP）、キヤノン DR シリーズ、エプソン（Epson Scan 2）、ブラザー（iPrint&amp;Scan）、業務用複合機のネットワーク TWAIN ドライバなどです。</p>
      <p class="g-tip">このアプリは、メーカーの公式ページを開くところまでを案内します（ファイルのダウンロードやインストールはしません）。</p>`,
    see: ['vendor-driver', 'wia'],
  },
  code28: {
    term: 'ドライバ未インストール（コード 28）',
    yomi: 'こーど28',
    cat: 'scanner',
    short: 'USB で機械は見えているのに、ドライバが入っていない状態。',
    body: `<p>デバイス マネージャーで「ほかのデバイス」に黄色い印付きで出ている状態です。メーカーのページからドライバを入れると使えるようになります。</p>`,
    see: ['scan-vendor', 'usb'],
  },
  'scan-add': {
    term: 'スキャナの追加',
    yomi: 'すきゃなのついか',
    cat: 'scanner',
    short: 'ネットワークのスキャナは、Windows の設定画面から追加します。',
    body: `<p>「設定 → Bluetooth とデバイス → プリンターとスキャナー → デバイスの追加」を押すと、同じネットワークのスキャナ・複合機が出てきます。出てきたものの「デバイスの追加」を押せば完了です。</p>
      <p class="g-tip">このアプリは設定画面を開いて、どれを選べばよいかを案内します。追加したら「追加できた」を押すと、テストスキャンに進めます。</p>`,
    see: ['escl', 'wsd-scan', 'test-scan'],
  },
  'test-scan': {
    term: 'テストスキャン',
    yomi: 'てすとすきゃん',
    cat: 'scanner',
    short: '原稿台の原稿を 1 枚読み取って、ちゃんと取り込めるかを確かめます。',
    body: `<p>読み取った画像は「ピクチャ」の中の「プリンタかんたん接続」フォルダに保存して開きます。紙が無い・使用中・電源が切れている、などのときは、その理由を表示します。</p>`,
    see: ['wia', 'windows-scan'],
  },
  'windows-scan': {
    term: 'Windows スキャン',
    yomi: 'うぃんどうずすきゃん',
    cat: 'scanner',
    short: 'Microsoft の無料のスキャン用アプリ。',
    body: `<p>原稿台か ADF か、カラーか白黒か、PDF か JPEG かを選んで読み取れます。入っていないときは Microsoft Store のページを開きます。</p>`,
    see: ['test-scan', 'wia'],
  },
  'scan-to-folder': {
    term: '複合機からパソコンへ送る（スキャン to フォルダ）',
    yomi: 'すきゃんとぅーふぉるだ',
    cat: 'scanner',
    short: '複合機のパネルで読み取って、パソコンの共有フォルダに保存する使い方。',
    body: `<p>このアプリは、管理者の確認のあと次のものを作ります。</p>
      <ul class="g-points"><li>保存フォルダ（ユーザーのフォルダの中の「スキャン」）と、その共有「Scan」</li><li>送信専用のユーザー「scanuser」（サインイン画面には出ません。パスワードはランダムに作って、一度だけ表示します）</li><li>プライベート ネットワークでのファイル共有の許可（ファイアウォール）</li></ul>
      <p>表示された「送り先・共有フォルダ・ユーザー名・パスワード」を、複合機の管理画面のアドレス帳に登録します。「元に戻す」を押すと、共有とユーザーを消します（保存したファイルは残ります）。</p>
      <p class="g-tip">SMB1 という古い方式しか使えない複合機には送れません。安全のため、このアプリは SMB1 を有効にしません。</p>`,
    see: ['admin-page', 'scan-to-email', 'uac'],
  },
  'scan-to-email': {
    term: 'メールで送る（スキャン to メール）',
    yomi: 'すきゃんとぅーめーる',
    cat: 'scanner',
    short: '複合機から読み取った画像をメールで送る使い方。設定は複合機の中で行います。',
    body: `<p>複合機の管理画面で、送信用のメールサーバー（SMTP）を登録します。Gmail は「アプリ パスワード」、Microsoft 365 は 2026 年末に昔ながらのパスワード送信（基本認証）が止まる予定なので、OAuth 対応の複合機か、別の送り方を使ってください。</p>`,
    see: ['scan-to-folder', 'admin-page'],
  },
  'admin-page': {
    term: '複合機の管理画面',
    yomi: 'ふくごうきのかんりがめん',
    cat: 'scanner',
    short: 'ブラウザで複合機の IP アドレスを開くと出てくる設定画面。',
    body: `<p>アドレス帳（送信先）・メール・ネットワークの設定ができます。ログインには管理者のパスワードが必要なことがあります（本体のラベルや説明書に書かれています）。</p>`,
    see: ['ip', 'scan-to-folder'],
  },
};

// 画面の言葉 → 辞典の項目（見出しから引けるように）
export const SRC_HELP = { mdns: 'mdns', wsd: 'wsd', snmp: 'snmp', port: 'port-check', usb: 'usb', lpt: 'lpt', bluetooth: 'bluetooth', manual: 'manual' };
export const METHOD_HELP = { ipp: 'ipp', ipps: 'ipps', raw: 'raw', lpr: 'lpr' };
