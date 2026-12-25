// UI アイコン（すべて SVG・線 2px・24x24 グリッド・currentColor）
const P = {
  printer: '<path d="M7 8V3h10v5"/><rect x="3" y="8" width="18" height="9" rx="2"/><path d="M7 14h10v7H7z"/><circle cx="17.5" cy="11" r=".6" fill="currentColor"/>',
  wifi: '<path d="M2 8.5a15 15 0 0 1 20 0"/><path d="M5 12a10 10 0 0 1 14 0"/><path d="M8.5 15.5a5 5 0 0 1 7 0"/><circle cx="12" cy="19" r="1" fill="currentColor"/>',
  usb: '<circle cx="12" cy="20" r="2"/><path d="M12 18V4"/><path d="M9 6l3-3 3 3"/><path d="M12 14l-4-3V8"/><path d="M12 12l4-3V7"/><rect x="6.8" y="6.2" width="2.4" height="2.4"/><circle cx="16" cy="6" r="1.2"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/>',
  check: '<path d="M4 12.5l5 5L20 6.5"/>',
  checkCircle: '<circle cx="12" cy="12" r="9"/><path d="M8 12.5l3 3 5-6"/>',
  alert: '<path d="M12 3l10 18H2z"/><path d="M12 10v5"/><circle cx="12" cy="18" r=".6" fill="currentColor"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v6"/><circle cx="12" cy="7.5" r=".6" fill="currentColor"/>',
  right: '<path d="M5 12h14"/><path d="M13 6l6 6-6 6"/>',
  left: '<path d="M19 12H5"/><path d="M11 6l-6 6 6 6"/>',
  gear: '<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3M4.9 19.1L7 17M17 7l2.1-2.1"/>',
  sliders: '<path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0"/><circle cx="16" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="18" cy="18" r="2"/>',
  wand: '<path d="M4 20L15 9"/><path d="M14 4l1 2 2 1-2 1-1 2-1-2-2-1 2-1z"/><path d="M19 11l.6 1.4L21 13l-1.4.6L19 15l-.6-1.4L17 13l1.4-.6z"/>',
  external: '<path d="M14 4h6v6"/><path d="M20 4l-9 9"/><path d="M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
  refresh: '<path d="M20 11a8 8 0 0 0-14.5-4.5L4 8"/><path d="M4 3v5h5"/><path d="M4 13a8 8 0 0 0 14.5 4.5L20 16"/><path d="M20 21v-5h-5"/>',
  page: '<path d="M6 3h8l4 4v14H6z"/><path d="M14 3v4h4"/><path d="M9 12h6M9 16h4"/>',
  plug: '<path d="M9 3v5M15 3v5"/><path d="M6 8h12v3a6 6 0 0 1-12 0z"/><path d="M12 17v4"/>',
  network: '<rect x="9" y="3" width="6" height="5" rx="1"/><rect x="3" y="16" width="6" height="5" rx="1"/><rect x="15" y="16" width="6" height="5" rx="1"/><path d="M12 8v4M6 16v-4h12v4"/>',
  shield: '<path d="M12 3l8 3v6c0 4.5-3.4 8.3-8 9-4.6-.7-8-4.5-8-9V6z"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  scanner: '<path d="M3 14h18v5a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z"/><path d="M5 14l2-6h10l2 6"/><path d="M3 11l18-6"/><circle cx="17.5" cy="17" r=".6" fill="currentColor"/>',
  folder: '<path d="M3 7a1 1 0 0 1 1-1h5l2 2h9a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"/>',
};

export function icon(name, size = 20, cls = '') {
  return `<svg class="ic ${cls}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${P[name] || ''}</svg>`;
}

// 見つかった機械のイラスト（カード用の大きめ SVG）。shape: printer / mfp（複合機）/ scanner
export function printerArt(kind = 'network', shape = 'printer') {
  const badge = kind === 'usb'
    ? '<g transform="translate(46 4) scale(.75)" stroke="#7c3aed">' + P.usb + '</g>'
    : '<g transform="translate(46 4) scale(.75)" stroke="#0ea5e9">' + P.wifi + '</g>';
  if (shape === 'scanner') {
    return `<svg width="72" height="64" viewBox="0 0 72 64" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M10 20l30-10 4 3-30 11z" fill="#dbeafe" stroke="#0f766e"/>
    <rect x="6" y="30" width="54" height="22" rx="5" fill="#0f766e"/>
    <rect x="12" y="34" width="42" height="4" rx="2" fill="#99f6e4"/>
    <circle cx="51" cy="45" r="2.5" fill="#22c55e"/>
    ${badge}
  </svg>`;
  }
  const lid = shape === 'mfp'
    ? '<rect x="8" y="12" width="48" height="8" rx="3" fill="#0f766e"/><rect x="16" y="6" width="32" height="7" fill="#dbeafe"/>'
    : '<rect x="18" y="10" width="28" height="12" fill="#dbeafe"/>';
  return `<svg width="72" height="64" viewBox="0 0 72 64" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    ${lid}
    <rect x="6" y="22" width="52" height="26" rx="6" fill="#2563eb"/>
    <circle cx="49" cy="30" r="2.5" fill="#22c55e"/>
    <rect x="16" y="40" width="32" height="20" fill="#ffffff" stroke="#2563eb"/>
    <path d="M22 48h20M22 54h12" stroke="#93c5fd"/>
    ${badge}
  </svg>`;
}
