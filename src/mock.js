// ブラウザで index.html を直接開いたとき用のダミー（見た目の確認だけ。アプリ本体では使わない）
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const devices = [
  { key: 'net:192.168.1.20', connection: 'network', ip: '192.168.1.20', host: 'EPSON-EW-M752T.local', name: 'EPSON EW-M752T Series', make: 'EPSON', model: 'EW-M752T Series', sources: ['mdns', 'wsd'], ports: [631, 9100], ippPath: 'ipp/print', deviceId: null, pdl: ['PWG Raster', 'URF (AirPrint)', 'JPEG'], details: [['mDNS', '_ipp._tcp :631']], functions: ['print', 'scan'], scanProtocols: ['eSCL', 'WSD Scan'], escl: { port: 80, tls: false, path: 'eSCL' } },
  { key: 'net:192.168.1.40', connection: 'network', ip: '192.168.1.40', host: null, name: 'Brother ADS-4700W', make: 'Brother', model: 'ADS-4700W', sources: ['wsd'], ports: [], ippPath: null, deviceId: null, pdl: [], details: [['WSD', 'wscn:ScanDeviceType']], functions: ['scan'], scanProtocols: ['WSD Scan'] },
  { key: 'net:192.168.1.31', connection: 'network', ip: '192.168.1.31', host: null, name: 'RICOH IM C3000', make: null, model: null, sources: ['snmp', 'port'], ports: [515, 9100], ippPath: null, deviceId: null, pdl: [], details: [['SNMP sysDescr', 'RICOH IM C3000 1.00']] },
  { key: 'net:10.0.0.2', connection: 'network', ip: '10.0.0.2', host: null, name: '10.0.0.2', make: null, model: null, sources: ['wsd'], ports: [], ippPath: null, deviceId: null, pdl: [], details: [['WSD', 'スリープ中の代理応答']] },
  { key: 'usb:USBPRINT\\BROTHERHL-L2375DW\\1', connection: 'usb', ip: null, host: null, name: 'Brother HL-L2375DW series', make: 'Brother', model: null, sources: ['usb'], ports: [], ippPath: null, deviceId: null, pdl: [], details: [['ドライバ', '未インストール（コード 28）']] },
  { key: 'usb:USB\\VID_04C5&PID_132E\\1', connection: 'usb', ip: null, host: null, name: 'ScanSnap iX1300', make: 'PFU / Fujitsu', model: null, sources: ['usb'], ports: [], ippPath: null, deviceId: null, pdl: [], details: [['スキャナのドライバ', '未インストール（コード 28）'], ['USB VID/PID', '04C5:132E']], functions: ['scan'], scanProtocols: [] },
];
const vendors = [
  { id: 'brother', name: 'Brother', nameJa: 'ブラザー', keywords: [], support: { name: 'ドライバ・ソフトウェア', url: 'https://support.brother.co.jp/' }, universal: null },
  { id: 'pfu', name: 'PFU', nameJa: 'PFU（リコー／富士通のスキャナ）', keywords: [], support: { name: 'ScanSnap のダウンロード', url: 'https://www.pfu.ricoh.com/scansnap/dl/' }, universal: null, scanApp: { name: 'fi / SP シリーズのダウンロード', url: 'https://www.pfu.ricoh.com/fisp/dl/' } },
];
export async function invoke(cmd, args) {
  await wait(cmd.startsWith('scan') ? 900 : 300);
  switch (cmd) {
    case 'scan_network':
      return { localIp: '192.168.1.5', subnet: '192.168.1.0/24', devices: devices.filter((d) => d.connection === 'network'), log: ['mDNS: 1 件', 'WSD: 1 件', 'SNMP: 1 件', 'ポート確認: 2 件'] };
    case 'scan_usb':
      return { devices: devices.filter((d) => d.connection === 'usb'), error: null };
    case 'ipp_check':
      return args.ip === '192.168.1.20'
        ? { ok: true, url: 'http://192.168.1.20:631/ipp/print', makeAndModel: 'EPSON EW-M752T Series', formats: ['image/pwg-raster', 'image/urf', 'image/jpeg'], features: ['ipp-everywhere'], driverless: true }
        : { ok: false, formats: [], features: [] };
    case 'recommend':
      if (args.device.ip === '10.0.0.2') return { method: 'vendor', title: 'メーカーのドライバが必要です', reason: 'メーカーが分かりませんでした。プリンタ本体の型番でメーカーのサポートページを探して、ドライバを入れてください。', vendor: null, already: ['Canon LBP621C CARPS2'], suggestedName: '10.0.0.2' };
      if (args.device.connection === 'usb') return { method: 'usb-driver', title: 'メーカーのドライバが必要です', reason: 'USB で見えていますが、ドライバが入っていません。', vendor: vendors[0], already: [], suggestedName: args.device.name };
      if (args.ipp?.driverless) return { method: 'ipp', title: 'ドライバなしでつなげます（おすすめ）', reason: 'Windows 標準の「Microsoft IPP Class Driver」で使えます。', driver: 'Microsoft IPP Class Driver', ippPath: 'ipp/print', already: [], suggestedName: args.ipp.makeAndModel };
      return { method: 'raw', title: 'Windows 標準のドライバでつなげます', reason: 'PCL6 に対応しているので「Microsoft PCL6 Class Driver」で印刷できます。', driver: 'Microsoft PCL6 Class Driver', rawPort: 9100, already: [], suggestedName: args.device.name };
    case 'system_info':
      return { printers: [{ name: 'Microsoft Print to PDF', driver: 'Microsoft Print To PDF', port: 'PORTPROMPT:', host: null }], drivers: ['Microsoft IPP Class Driver', 'Microsoft PCL6 Class Driver', 'Microsoft PS Class Driver', 'Generic / Text Only'], isAdmin: false, mock: !location.search.includes('shot') };
    case 'vendors':
      return vendors;
    case 'apply_setup':
      await wait(1200);
      return { ok: true, printerName: args.plan.name, message: '' };
    case 'escl_check':
      return args.ip === '192.168.1.20'
        ? { ok: true, url: 'http://192.168.1.20:80/eSCL/ScannerCapabilities', version: '2.63', makeAndModel: 'EPSON EW-M752T Series', sources: ['原稿台'], colorModes: ['Grayscale8', 'RGB24'], formats: ['application/pdf', 'image/jpeg'], maxResolution: 1200, tried: [] }
        : { ok: false, sources: [], colorModes: [], formats: [], tried: [] };
    case 'scanner_info':
      return { scanners: [], win: { build: 26100, ubr: 4000 }, error: null };
    case 'scan_recommend': {
      const d = args.device;
      if (d.connection === 'usb') return { method: 'usb-driver', title: 'メーカーのソフトが必要です', reason: 'USB で見えていますが、スキャナのドライバが入っていません。', protocols: [], sources: [], vendor: vendors[1], app: vendors[1].scanApp, already: [], adminUrl: null, pushToPc: false };
      if (args.escl) return { method: 'escl', title: 'ドライバなしでスキャンできます（おすすめ）', reason: 'eSCL に対応しているので、Windows の設定から追加するだけで使えます。', protocols: d.scanProtocols, sources: args.escl.sources, vendor: null, app: null, already: [], adminUrl: `http://${d.ip}/`, pushToPc: true };
      return { method: 'wsd', title: 'Windows 標準の方式でスキャンできます', reason: 'WSD スキャンに対応しています。Windows の設定から追加してください。', protocols: d.scanProtocols, sources: [], vendor: vendors[0], app: null, already: [], adminUrl: `http://${d.ip}/`, pushToPc: false };
    }
    case 'test_scan':
      await wait(1500);
      return { ok: true, path: 'C:\\Users\\you\\Pictures\\プリンタかんたん接続\\テストスキャン-1.jpg', message: 'ダミーです（読み取っていません）' };
    case 'scan_folder_setup':
      await wait(1200);
      return args.action === 'remove'
        ? { ok: true, message: '', warnings: [] }
        : { ok: true, mock: true, computer: 'MY-PC', ip: '192.168.1.5', share: 'Scan', user: 'scanuser', password: 'Ab3dEf5hJk7mNp9q', folder: 'C:\\Users\\you\\スキャン', warnings: ['ダミーの値です（実際には作っていません）'], message: '', script: '# ダミー' };
    case 'open_scan_app':
    case 'open_admin':
      return null;
    case 'probe_ip':
      return { key: `net:${args.ip}`, connection: 'network', ip: args.ip, name: args.ip, sources: ['manual'], ports: [9100], pdl: [], details: [] };
    default:
      return null;
  }
}
