'use strict';
const { invoke, convertFileSrc } = window.__TAURI__.core, { listen } = window.__TAURI__.event;
const win = window.__TAURI__.window.getCurrentWindow();
const $ = s => document.querySelector(s);
const P = {
  grid:'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z', puzzle:'M9 4a2 2 0 0 1 4 0v2h5v5h-1.500a2 2 0 0 0 0 4H18v5h-5v-1.500a2 2 0 0 0-4 0V20H4v-5h1.500a2 2 0 0 0 0-4H4V6h5z',
  layers:'M12 3l9 5-9 5-9-5zM3 12l9 5 9-5M3 16l9 5 9-5', cube:'M12 2.500l8.500 4.800v9.400L12 21.500l-8.500-4.800V7.300zM3.500 7.300L12 12l8.500-4.700M12 12v9.500', sun:'M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8M12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.400 1.400M17.600 17.600L19 19M19 5l-1.400 1.400M6.400 17.600L5 19',
  globe:'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M3 12h18M12 3c5 5 5 13 0 18M12 3c-5 5-5 13 0 18', server:'M4 4h16v7H4zM4 13h16v7H4zM7.500 7.500h.01M7.500 16.500h.01M12 7.500h5M12 16.500h5', user:'M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8M4.500 20c.8-4 4-5.500 7.500-5.500s6.700 1.500 7.500 5.500',
  gear:'M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6M10.300 3h3.400l.5 2.600 2 1.100 2.500-.9 1.700 3-2 1.700v2.900l2 1.700-1.700 3-2.500-.9-2 1.200-.5 2.600h-3.400l-.5-2.600-2-1.200-2.500.9-1.700-3 2-1.700v-2.900l-2-1.700 1.700-3 2.500.9 2-1.100z',
  plus:'M12 5v14M5 12h14', folder:'M3 6h6l2 2.500h10V19H3z', help:'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M9.500 9.500a2.500 2.500 0 1 1 3.500 2.300c-.7.300-1 .8-1 1.700M12 16.800h.01', down:'M6 9l6 6 6-6', search:'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14M16 16l5 5',
  list:'M8 6h13M8 12h13M8 18h13M3.500 6h.01M3.500 12h.01M3.500 18h.01', star:'M12 3l2.700 5.900 6.300.7-4.700 4.300 1.300 6.300L12 17l-5.600 3.200 1.300-6.300L3 9.600l6.300-.7z', play:'M7 4.500v15l12-7.500z', stop:'M6 6h12v12H6z', back:'M19 12H5M11 6l-6 6 6 6', trash:'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5',
  refresh:'M20 11a8 8 0 1 0-.7 4.500M20 4v7h-7', image:'M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4M15.500 8.500h.01', clock:'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 7v5l3.500 2', log:'M4 5h16v14H4zM7.500 9.500l2.500 2.500-2.500 2.500M12.500 15h4', min:'M5 12h14', max:'M6 6h12v12H6z', x:'M6 6l12 12M18 6L6 18', ms:'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
  home:'M3.500 11L12 4l8.500 7M6 9.500V20h12V9.500M10 20v-6h4v6', shirt:'M8 4L3 7.500l2 4 2-1V20h10v-9.500l2 1 2-4L16 4c-1 2.500-7 2.500-8 0z', download:'M12 4v11M7 11l5 5 5-5M4 20h16', compass:'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M15.500 8.500l-2 5-5 2 2-5z', dots:'M12 5h.01M12 12h.01M12 19h.01', pen:'M4 20l1-4L16.500 4.500l3 3L8 19zM14 7l3 3',
  copy:'M8 8h12v12H8zM16 8V4H4v12h4', share:'M12 15V4M8 7.500L12 3.500l4 4M5 12v8h14v-8', link:'M10 14a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1', tag:'M4 4h8l8 8-8 8-8-8zM8 8h.01', note:'M5 3h14v18H5zM8.500 8h7M8.500 12h7M8.500 16h4', camera:'M4 7h4l1.500-2.500h5L16 7h4v12H4zM12 10a3 3 0 1 0 0 6 3 3 0 0 0 0-6',
  left:'M15 5l-7 7 7 7', right:'M9 5l7 7-7 7', sliders:'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4', up:'M12 20V5M6 11l6-6 6 6', walk:'M12 3.500h.01M9 21l2.500-6-1-5 3 .5 3 2.500M10.500 10L7.500 13M12 15l3 6', check:'M5 12.500l4.500 4.500L19 7.500',
  pulse:'M3 12h4l3-8 4 16 3-8h4', cpu:'M7 7h10v10H7zM10 10h4v4h-4zM9.500 3v4M14.500 3v4M9.500 17v4M14.500 17v4M3 9.500h4M3 14.500h4M17 9.500h4M17 14.500h4', ram:'M3 7h18v8H3zM6 15v3M10 15v3M14 15v3M18 15v3M7 10v2M12 10v2M17 10v2', gauge:'M5 18a9 9 0 1 1 14 0M12 14l4-5', ban:'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M5.700 5.700l12.600 12.600', exit:'M10 4H4v16h6M9 12h11M16 7.500l4.500 4.500-4.500 4.500',
  cart:'M3 4h3l2.500 11h9.500l2-8H7M10 19.500h.01M17 19.500h.01',
};
function icon(n) { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('class', 'i'); s.setAttribute('aria-hidden', 'true'); const p = document.createElementNS(s.namespaceURI, 'path'); p.setAttribute('d', P[n]); s.append(p); return s; }
/** h('div.card', {onclick}, children): text always goes in as text, never as HTML. */
function h(sel, props, ...kids) {
  const [tag, ...cls] = sel.split('.'), e = document.createElement(tag || 'div');
  if (cls.length) e.className = cls.join(' ');
  if (tag === 'button') e.type = 'button';
  for (const [k, v] of Object.entries(props || {})) {
    if (v == null || v === false) continue;
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else if (k === 'bg') e.style.backgroundImage = `url("${v}")`;
    else if (k in e && !k.includes('-') && k !== 'list') e[k] = v; else e.setAttribute(k, v);
  }
  e.append(...kids.flat(9).filter(k => k != null && k !== false)); return e;
}
let S = null, page = 'home', sel = localStorage.sel || null, tab = 'mods', world = '', q = '', filter = 'all', status = {}, prog = {}, login = null, draw = 0;
let skins = [], viewer = null, disc = { source: 'modrinth', kind: 'mods', q: '', world: '', loader: '' }, updatesFor = {};
let sort = localStorage.sort || 'name', look = ['cards', 'icons', 'covers', 'rows'].includes(localStorage.look) ? localStorage.look : 'cards';
const LOADERS = { fabric: 'Fabric', forge: 'Forge', neoforge: 'NeoForge', quilt: 'Quilt', vanilla: 'Vanilla' };
const t = k => (STR[k] || [k, k])[S?.settings.lang === 'ar' ? 1 : 0];
const say = e => { const k = 'e_' + e; return STR[k] ? t(k) : String(e); };
const inst = id => S.instances.find(i => i.id === (id || sel));
/** The picture of an instance: its own image, or its built-in icon in front of its landscape. */
function pic(sel, i, props) {
  const e = h(sel, { bg: i.icon_path ? convertFileSrc(i.icon_path) : art(i.id), ...props });
  if (!i.icon_path) e.append(bare(i));
  return e;
}
const verName = i => LOADERS[i.loader] + ' ' + i.mc;
/** Only the icon, with nothing behind it. Without a chosen one it is the icon of the mod loader. */
const bare = i => h('img' + (i.icon_path ? '' : '.pix'), { src: i.icon_path ? convertFileSrc(i.icon_path) : builtinIcon(i.icon.startsWith('builtin:') ? i.icon.slice(8) : i.loader), alt: '' });
const ltr = x => '\u2066' + x + '\u2069'; // keeps "8.2 MB" in order inside Arabic text
const bytes = n => ltr(n > 1e9 ? (n / 1073741824).toFixed(2) + ' GB' : n > 1e6 ? (n / 1048576).toFixed(1) + ' MB' : Math.ceil(n / 1024) + ' KB');
const dur = s => ltr(s < 3600 ? Math.floor(s / 60) + 'min' : Math.floor(s / 3600) + 'h ' + Math.floor(s % 3600 / 60) + 'm');
function ago(ts) { if (!ts) return t('never'); const s = ts - Date.now() / 1000, f = new Intl.RelativeTimeFormat(S.settings.lang, { numeric: 'auto' }); for (const [u, n] of [['day', 86400], ['hour', 3600], ['minute', 60]]) if (-s >= n) return f.format(Math.round(s / n), u); return f.format(0, 'minute'); }
function toast(m, bad) { const e = h(bad ? 'div.bad' : 'div', {}, m); $('#toasts').append(e); setTimeout(() => e.remove(), bad ? 9000 : 4000); }
/** Run a command; show its error and return undefined if it fails. */
async function call(cmd, args) { try { const r = await invoke(cmd, args); return r === null ? true : r; } catch (e) { toast(say(e), true); } }
async function refresh() { const [s, ip] = await Promise.all([invoke('state'), invoke('local_ip')]); S = { ...s, ip }; live = Object.fromEntries(S.live.map(l => [l.id, l])); }
async function reload() { await refresh(); if (sel && !inst()) { sel = null; if (page === 'instance') page = 'instances'; } render(); }
function select(id) { sel = id; localStorage.sel = id || ''; }
const patch = (i, p) => call('update_instance', { id: i.id, patch: p });
/** Run something that downloads, showing its progress in the bottom bar. */
async function working(f) { prog.content = { stage: 'content' }; drawStatus(); try { return await f(); } finally { delete prog.content; drawStatus(); } }

function button(label, ic, onclick, cls = '', extra) { return h('button.btn' + cls, { onclick, ...extra }, ic && icon(ic), label && h('span.cut', {}, label)); }
const iconBtn = (label, ic, onclick, cls = '') => h('button.btn.sq' + cls, { onclick, title: label, 'aria-label': label }, icon(ic));
function menu(label, ic, items, cls = '') {
  const box = h('div.menu');
  const shut = e => { if (!e || !box.contains(e.target)) { box.lastChild.tagName === 'DIV' && box.lastChild.remove(); removeEventListener('click', shut, true); btn.setAttribute('aria-expanded', false); } };
  const btn = h('button.btn' + cls, { 'aria-haspopup': 'menu', 'aria-expanded': false, onclick() { if (box.children.length > 1) return shut(); box.append(h('div', { onkeydown: e => { if (e.key === 'Escape') { shut(); btn.focus(); } } }, items().map(([l, i, f]) => h('button', { onclick() { shut(); f(); } }, icon(i), l)))); btn.setAttribute('aria-expanded', true); addEventListener('click', shut, true); } }, ic && icon(ic), h('span.cut', {}, label), icon('down'));
  box.append(btn); return box;
}
function modal(build, onclose) { const d = h('dialog', { onclose() { d.remove(); onclose?.(); } }); d.append(build(() => d.close())); document.body.append(d); d.showModal(); return d; }
const confirmBox = (title, text, ok) => new Promise(done => { let yes = false; modal(close => h('div.in', {}, h('h2', {}, title), h('p.dim', {}, text), h('div.end', {}, button(t('cancel'), null, close), button(ok || t('del'), ok ? 'check' : 'trash', () => { yes = true; close(); }, '.bad'))), () => done(yes)); });

// ---- actions ----
async function play(i, demo = false) {
  if (!demo && !S.accounts.length) return welcome(i);
  try { await invoke('launch', { id: i.id, demo }); } catch (e) { toast(say(e), true); if (e === 'sign_in_again') go('accounts'); }
}
function playBtn(i, cls = '') {
  const st = status[i.id];
  if (st === 'running') return button(t('stop'), 'stop', () => invoke('stop', { id: i.id }), '.stop' + cls);
  if (st) { const b = h('button.btn.busy' + cls, { title: t('cancel'), 'data-prog': i.id, onclick: () => invoke('stop', { id: i.id }) }, h('i'), h('span.cut')); paint(b, i.id); return b; }
  return button(t('play'), 'play', () => play(i), '.pri' + cls);
}
function paint(b, id) { const p = prog[id] || {}, pc = p.total ? Math.floor(p.done / p.total * 100) : 0; b.firstChild.style.width = pc + '%'; b.lastChild.textContent = t('st_' + (p.stage || 'preparing')) + (p.total ? ` ${pc}%` : '...'); }
function welcome(i) {
  modal(close => h('div.in', {}, h('h2', {}, t('w_t')), h('p.dim', {}, t('w_p')), !S.can_sign_in && h('p.note', {}, t('e_no_client_id')),
    h('div.row', { style: 'flex-wrap:wrap' }, button(t('w_yes'), 'ms', () => { close(); signIn(); }, '.pri', { disabled: !S.can_sign_in }), button(t('w_buy'), 'cart', () => call('open_link', { what: 'buy' })),
      button(t('demo'), 'play', () => { close(); i ? play(i, true) : tryDemo(); })), h('p.dim', {}, t('w_demo')), h('div.end', {}, button(t('w_later'), null, close))));
}
async function signIn() {
  const c = await call('login_start'); if (!c) return;
  login = modal(close => h('div.in', {}, h('h2', {}, t('code_t')), h('p.dim', {}, t('code_p')), h('div.code', {}, c.code), h('div.end', {}, button(t('cancel'), null, close), button(t('code_open'), 'ms', () => call('open_link', { what: 'device' }), '.pri'))), () => { login = null; invoke('login_cancel'); });
}
async function addInstance(first) {
  const versions = await call('versions'); if (!versions) return;
  let loader = LOADERS[first] ? first : 'fabric', preset = 'survival', snaps = false, token = 0, creating = false;
  const f = {}, err = h('p.err');
  const d = modal(close => h('form', { onsubmit: async e => {
      e.preventDefault(); if (creating) return; creating = true; f.go.disabled = true; f.go.lastChild.textContent = t('creating'); err.textContent = '';
      try {
        const r = await invoke('create_instance', { name: f.name.value || f.name.placeholder, mc: f.mc.value, loader, loaderVersion: loader === 'vanilla' ? '' : f.lv.value, preset });
        creating = false; delete prog.create; close(); select(r.instance.id); page = 'home'; await reload();
        r.warning ? toast(t('preset_fail') + ' ' + r.warning, true) : toast(t('created') + (r.missing.length ? '. ' + t('missing') + ' ' + r.missing.join(', ') : ''));
      } catch (x) { creating = false; delete prog.create; err.textContent = say(x); f.go.disabled = false; f.go.lastChild.textContent = t('create'); }
    } },
    h('h2', {}, t('add')),
    h('label.f', {}, h('span', {}, t('name')), f.name = h('input.field', { maxLength: 60 })),
    h('div.two', {}, h('label.f', {}, h('span', {}, t('mc_version')), f.mc = h('select.field', { onchange: sync })), f.lvBox = h('label.f', {}, h('span', {}, t('loader_v')), f.lv = h('select.field'))),
    h('label.row', {}, h('input', { type: 'checkbox', onchange: e => { snaps = e.target.checked; fillVersions(); } }), t('snapshots')),
    h('div.f', {}, h('span.dim', {}, t('loader')), f.loader = h('div.pick', { style: 'margin-top:6px' })),
    f.styleBox = h('div', {}, h('span.dim', {}, t('style')), f.style = h('div.pick', { style: 'margin:6px 0' }), h('small.dim', {}, t('style_note'))),
    f.forge = h('p.note', {}, t('forge_note') + ' ', h('button.lnk', { onclick: () => call('open_link', { what: 'forge' }) }, t('forge_link'))),
    err, h('div.end', {}, button(t('cancel'), null, close), f.go = h('button.btn.pri', { type: 'submit' }, icon('plus'), h('span', {}, t('create'))))));
  d.addEventListener('cancel', e => creating && e.preventDefault());
  const choices = (box, list, cur, set) => box.replaceChildren(...list.map(([k, a, b]) => h('button' + (k === cur ? '.on' : ''), { 'aria-pressed': String(k === cur), onclick() { set(k); picks(); } }, h('b', {}, a), h('small', {}, b))));
  function picks() {
    choices(f.loader, Object.entries(LOADERS).map(([k, l]) => [k, l, t('ld_' + k)]), loader, k => { loader = k; sync(); });
    choices(f.style, ['survival', 'hardcore', 'pvp', 'none'].map(k => [k, t('p_' + k), t(`p_${k}_d`)]), preset, k => preset = k);
    f.styleBox.hidden = f.lvBox.hidden = loader === 'vanilla';
    f.name.placeholder = LOADERS[loader] + ' ' + f.mc.value; f.forge.hidden = loader !== 'forge';
  }
  async function sync() {
    picks(); err.textContent = ''; if (loader === 'vanilla') { token++; f.go.disabled = false; return; }
    const my = ++token, want = loader; f.go.disabled = true; f.lv.replaceChildren(h('option', {}, t('loading')));
    let l = [], bad = ''; try { l = await invoke('loader_versions', { loader, mc: f.mc.value }); } catch (e) { bad = String(e); }
    if (my !== token || loader !== want) return;
    f.lv.replaceChildren(...l.map(v => h('option', { value: v }, v))); f.go.disabled = !l.length; if (!l.length) err.textContent = bad && !bad.includes('400') ? bad : t('no_fabric');
  }
  function fillVersions() { const v = f.mc.value; f.mc.replaceChildren(...versions.filter(x => snaps || x.type === 'release').map(x => h('option', { value: x.id }, x.id))); if ([...f.mc.options].some(o => o.value === v)) f.mc.value = v; sync(); }
  fillVersions(); f.name.focus();
}
function ask(title, value, max, ok = t('save')) {
  return new Promise(done => { let r = null, f; const d = modal(close => h('form', { onsubmit: e => { e.preventDefault(); r = f.value; close(); } }, h('h2', {}, title), f = h('input.field', { value, maxLength: max, 'aria-label': title }), h('div.end', {}, button(t('cancel'), null, close), h('button.btn.pri', { type: 'submit' }, ok))), () => done(r)); d.querySelector('input').select(); });
}
const editInstance = i => { select(i.id); openTab('settings_tab'); };
async function rename(i) { const n = await ask(t('rename'), i.name, 60); if (n !== null && await patch(i, { name: n })) reload(); }
async function regroup(i) { const g = await ask(t('ch_group'), i.group, 40); if (g !== null && await patch(i, { group: g })) reload(); }
async function copyInstance(i) { const n = await ask(t('copy'), (i.name + ' 2').slice(0, 60), 60, t('copy')); if (n === null) return; const c = await working(() => call('copy_instance', { id: i.id, name: n })); if (c) { select(c.id); toast(t('created')); reload(); } }
async function exportPack(i) { const r = await working(() => call('export_pack', { id: i.id })); if (r && r !== true) toast(t('exported')); }
async function importPack() { const r = await working(() => call('import_pack')); if (r && r !== true) { select(r.id); page = 'home'; toast(t('created')); reload(); } }
async function shortcut(i) { if (await call('create_shortcut', { id: i.id })) toast(t('shortcut_ok')); }
const instanceItems = i => [[t('rename'), 'pen', () => rename(i)], [t('picture'), 'image', () => pickIcon(i)], status[i.id] ? [t('stop'), 'stop', () => invoke('stop', { id: i.id })] : [t('play'), 'play', () => play(i)], [t('edit'), 'gear', () => editInstance(i)], [t('ch_group'), 'tag', () => regroup(i)], [t('folder'), 'folder', () => call('open_folder', { id: i.id, kind: '', world: '' })], [t('export'), 'share', () => exportPack(i)], [t('copy'), 'copy', () => copyInstance(i)], [t('shortcut'), 'link', () => shortcut(i)], [t('del'), 'trash', () => removeInstance(i), 'bad']];
function contextMenu(e, i, items = instanceItems(i)) {
  e.preventDefault(); e.stopPropagation(); document.querySelector('.ctx')?.close();
  const from = document.activeElement, m = h('div.ctx', { role: 'menu', onkeydown: k => { if (k.key === 'Escape') { m.close(); from?.focus(); } const d = { ArrowDown: 1, ArrowUp: -1 }[k.key]; if (d) { k.preventDefault(); const b = [...m.querySelectorAll('button')]; b[(b.indexOf(document.activeElement) + d + b.length) % b.length].focus(); } } }, h('b.cut', {}, i.name), items.map(([l, ic, f, c]) => h('button' + (c ? '.' + c : ''), { role: 'menuitem', onclick() { m.close(); f(); } }, icon(ic), l)));
  const out = x => { if (!m.contains(x.target)) m.close(); };
  m.close = () => { m.remove(); removeEventListener('pointerdown', out, true); removeEventListener('wheel', out, true); };
  document.body.append(m); addEventListener('pointerdown', out, true); addEventListener('wheel', out, true);
  const b = e.currentTarget.getBoundingClientRect(), x = e.clientX || b.left + 20, y = e.clientY || b.top + 20;
  m.style.left = Math.max(6, Math.min(x, innerWidth - m.offsetWidth - 6)) + 'px'; m.style.top = Math.max(6, Math.min(y, innerHeight - m.offsetHeight - 6)) + 'px'; m.querySelector('button').focus();
}
async function pickIcon(i) {
  let own = await call('icons_list') || [], cur = i.icon, find = ''; const grid = h('div.icons'), rm = button(t('icon_remove'), 'trash', async () => { const f = cur.slice(5); if (await confirmBox(t('del_c'), f) && await call('icon_remove', { file: f })) { own = await call('icons_list') || []; cur = ''; show(); } }, '.bad');
  const show = () => {
    const all = [...own.map(o => ['file:' + o.file, o.file.replace(/\.[^.]+$/, ''), convertFileSrc(o.path)]), ...builtins().map(b => ['builtin:' + b, b, builtinIcon(b)])].filter(x => x[1].toLowerCase().includes(find.toLowerCase()));
    grid.replaceChildren(...all.map(([k, n, u]) => h('button' + (k === cur ? '.on' : ''), { title: n, 'aria-pressed': String(k === cur), onclick() { cur = k; show(); }, ondblclick: save }, h('img' + (k[0] === 'b' ? '.pix' : ''), { src: u, alt: '' }), h('span.cut', {}, n)))); rm.disabled = !cur.startsWith('file:');
  };
  let close; const save = async () => { if (cur && cur !== i.icon) await (i.kind ? serverIcon(i, cur) : patch(i, { icon: cur })); close(); reload(); };
  modal(c => { close = c; return h('div.in', {}, h('h2', {}, t('icon_t')), h('div.search', {}, icon('search'), h('input.field', { placeholder: t('find'), 'aria-label': t('find'), oninput: e => { find = e.target.value; show(); } })), grid,
    h('div.end', {}, button(t('icon_add'), 'plus', async () => { const f = await call('icon_add'); if (typeof f === 'string') { own = await call('icons_list') || []; cur = 'file:' + f; show(); } }), rm, iconBtn(t('folder'), 'folder', () => call('open_folder', { id: null, kind: 'icons', world: '' })), h('span.grow'), button(t('cancel'), null, c), button(t('save'), null, save, '.pri'))); }).classList.add('wide');
  show();
}
function memorySelect(cur, zero, max, onchange) {
  const o = [1024, 1536, 2048, 3072, 4096, 6144, 8192, 12288, 16384].filter(v => v <= max * .8); if (cur && !o.includes(cur)) o.push(cur);
  const s = h('select.field', { onchange }, h('option', { value: 0 }, zero), o.map(v => h('option', { value: v }, ltr(v / 1024 + ' GB')))); s.value = cur; return s;
}
async function removeInstance(i) { if (await confirmBox(t('del_t'), `${i.name}. ${t('del_p')}`) && await call('delete_instance', { id: i.id })) { select(null); if (page === 'instance') page = 'instances'; reload(); } }
function go(p) { page = p; q = ''; render(); $('#main').scrollTop = 0; $('#main').focus({ preventScroll: true }); }
function openTab(k) { tab = k; world = ''; if (page === 'home') { render(); under(); } else if (page === 'instance') render(); else go('instance'); }
const under = () => $('#under')?.scrollIntoView({ behavior: S.settings.reduce_effects ? 'auto' : 'smooth' });
function browse(kind, i) { disc = { ...disc, kind, q: '', world: world || '', loader: i && i.loader !== 'vanilla' ? i.loader : '' }; if (i) select(i.id); go('discover'); }

// ---- views ----
const NAV = [['home', 'home'], ['instances', 'grid'], ['discover', 'compass'], ['skins', 'shirt'], ['servers', 'server'], 0, ['accounts', 'user'], ['settings', 'gear']];
const TABS = [['version', 'cube'], ['mods', 'puzzle'], ['resourcepacks', 'layers'], ['shaderpacks', 'sun'], ['datapacks', 'grid'], ['worlds', 'globe'], ['screenshots', 'camera'], ['notes', 'note'], ['logs', 'log'], ['settings_tab', 'gear']];
const account = () => S.accounts.find(a => a.id === S.settings.active_account);
let lastPage = '';
function render() {
  const ar = S.settings.lang === 'ar', root = document.documentElement; root.lang = S.settings.lang; root.dir = ar ? 'rtl' : 'ltr'; root.classList.toggle('lite', S.settings.reduce_effects); draw++;
  viewer?.dispose(); viewer = null;
  $('#titlebar').replaceChildren(h('img', { src: 'logo.svg', alt: '' }), h('span.grow', {}, 'ABN Launcher ' + S.version), ...[['min', 'minimize'], ['max', 'toggleMaximize'], ['x', 'close']].map(([i, f]) => h('button' + (i === 'x' ? '.x' : ''), { 'aria-label': f, onclick: () => win[f]() }, icon(i))));
  const cur = page === 'instance' ? 'instances' : page === 'server' ? 'servers' : page, acc = account();
  $('#side').replaceChildren(h('div.brand', {}, h('img', { src: 'logo.svg', alt: 'ABN' })), ...NAV.map(n => n ? h('button' + (n[0] === cur ? '.on' : ''), { 'aria-current': n[0] === cur ? 'page' : null, title: t(n[0]), 'aria-label': t(n[0]), onclick: () => go(n[0]) }, icon(n[1])) : h('hr')));
  $('#toolbar').replaceChildren(menu(t('add'), 'plus', () => [[t('add_new'), 'plus', () => addInstance()], [t('import'), 'download', importPack], [t('get_pack'), 'compass', () => browse('modpacks')]], '.pri'),
    menu(t('folders'), 'folder', () => ['instances', 'icons', 'skins', 'data'].map(k => [t('f_' + k), 'folder', () => call('open_folder', { id: null, kind: k, world: '' })])),
    menu(t('help'), 'help', () => [[t('l_modrinth'), 'globe', () => call('open_link', { what: 'modrinth' })], [t('l_fabric'), 'globe', () => call('open_link', { what: 'fabric' })], [t('about'), 'help', () => modal(close => h('div.in', {}, h('img', { src: 'logo.svg', alt: 'ABN', style: 'width:220px' }), h('p', {}, `ABN Launcher ${S.version} · GPL-3.0`), h('p.dim', {}, t('legal')), h('p.dim', {}, t('credit') + ' ', h('button.lnk', { onclick: () => call('open_link', { what: 'skinmotion' }) }, 'Osk1 (CC BY 4.0)')), h('div.end', {}, button(t('close'), null, close))))]]),
    h('span.grow'), h('button.btn', { onclick: () => go('accounts') }, icon('user'), h('span.cut', {}, acc ? acc.name : t('no_account_short')), h('span.dot' + (acc ? '.g' : ''))));
  drawStatus();
  const m = $('#main'), key = page, top = m.scrollTop; m.classList.toggle('flush', page === 'home');
  m.replaceChildren(...[(VIEWS[page] || VIEWS.home)()].flat().filter(Boolean)); if (key === lastPage) m.scrollTop = top; lastPage = key;
  drawPanel(); if (viewer) showSkin();
}
function drawStatus() { const p = prog.content || prog.create; $('#status').replaceChildren(h('span.dot.g'), h('span.cut', {}, p ? `${t('st_' + p.stage)}${p.total ? ` ${Math.floor(p.done / p.total * 100)}%` : '...'}` : t('ready')), h('span.grow'), h('span.row.dim', {}, icon('clock'), `${t('playtime')}: ${dur(S.instances.reduce((a, i) => a + i.playtime, 0))}`)); }
function drawPanel() {
  const p = $('#panel'), i = sel && inst(), my = draw, list = page === 'instances', on = list || page === 'instance'; p.style.display = on ? '' : 'none'; if (!on) return;
  if (!i) return p.replaceChildren(h('div.empty', {}, icon('sliders'), h('p', {}, t('select'))));
  const size = h('dd', {}, '...'), mods = h('dd', {}, '...');
  invoke('instance_info', { id: i.id }).then(x => { if (my === draw) { size.textContent = bytes(x.size); mods.textContent = `${x.mods} ${t('n_mods')}`; } }).catch(() => {});
  p.replaceChildren(h('div.box', {}, pic('div.pic', i), h('h2.cut', { style: 'font-size:18px', title: i.name }, i.name), h('p.dim', {}, verName(i)), list && playBtn(i),
      h('dl', {}, h('dt', {}, t('last')), h('dd', {}, ago(i.last_played)), h('dt', {}, t('time')), h('dd', {}, dur(i.playtime)), h('dt', {}, t('size')), size, h('dt', {}, t('content')), mods)),
    h('div.box', {}, h('b', {}, t('actions')), list && button(t('open'), 'layers', () => openTab('mods')), button(t('folder'), 'folder', () => call('open_folder', { id: i.id, kind: '', world: '' })), button(t('picture'), 'image', () => pickIcon(i)), button(t('export'), 'share', () => exportPack(i)), button(t('edit'), 'gear', () => editInstance(i)), button(t('del'), 'trash', () => removeInstance(i), '.bad')));
}
const empty = (ic, a, b, ...btns) => h('div.empty', {}, icon(ic), h('h2', {}, a), b && h('p', {}, b), btns.length ? h('div.row', {}, btns) : null);
function card(i) {
  const choose = () => { if (sel === i.id) return openTab('mods'); select(i.id); render(); };
  if (look !== 'cards') {
    const st = status[i.id], quick = h('button.quick' + (st ? '.stop' : ''), { title: t(st ? 'stop' : 'play'), 'aria-label': `${t(st ? 'stop' : 'play')} ${i.name}`, onclick: () => st ? invoke('stop', { id: i.id }) : play(i) }, icon(st ? 'stop' : 'play'));
    // One click selects, two play. The page is redrawn by the first click, so the clicks are counted here.
    const click = e => { if (e.detail > 1) { if (!status[i.id]) play(i); return; } if (sel !== i.id) { select(i.id); document.querySelectorAll('.tile').forEach(x => x.classList.toggle('on', x.dataset.id === i.id)); drawPanel(); } else if (!e.detail) openTab('mods'); };
    const text = [h('b.cut', { title: i.name }, i.name), h('span.dim.cut', {}, look === 'rows' ? `${verName(i)}  ·  ${ago(i.last_played)}` : verName(i))];
    return h('article.tile.v-' + look + (sel === i.id ? '.on' : ''), { 'data-id': i.id, oncontextmenu: e => contextMenu(e, i) }, h('button.face2', { onclick: click, 'aria-label': i.name }, look === 'covers' ? pic('span.pic', i) : h('span.art', {}, bare(i)), h('span.text', {}, text)), quick);
  }
  return h('article.card' + (sel === i.id ? '.on' : ''), { oncontextmenu: e => contextMenu(e, i) }, pic('button.pic', i, { onclick: choose, 'aria-label': i.name }),
    h('button.star' + (i.favorite ? '.on' : ''), { title: t('favorite'), 'aria-label': t('favorite'), 'aria-pressed': String(i.favorite), onclick: async () => { await patch(i, { favorite: !i.favorite }); reload(); } }, icon('star')),
    h('div.info', {}, h('h3.cut', { title: i.name }, i.name), h('span.dim.cut', {}, verName(i)), h('div.acts', {}, playBtn(i), iconBtn(t('open'), 'layers', () => { select(i.id); openTab('mods'); }))));
}
const chip = (l, on, f, ic) => h('button.chip' + (on ? '.on' : ''), { 'aria-pressed': String(on), onclick: f }, ic && icon(ic), l);
/** The player walks while the game is being prepared, and rests while it runs so the game gets the whole PC. */
function motion() { const s = Object.values(status); return S.settings.reduce_effects || s.includes('running') ? 'still' : s.length ? 'walk' : localStorage.motion || 'idle'; }
const PLACES = ['room', 'gate', 'night'];
let place = PLACES.includes(localStorage.scene) ? localStorage.scene : 'room';
const backdrop = () => S.background ? convertFileSrc(S.background) : `lobby-${place}.webp`;
/** Pick one of the built-in scenes, or an own picture. */
function pickScene() {
  modal(close => h('div.in', {}, h('h2', {}, t('bg_pick')), h('div.scenes', {}, PLACES.map(k => h('button' + (!S.background && place === k ? '.on' : ''), { 'aria-pressed': String(!S.background && place === k), onclick: async () => { place = localStorage.scene = k; close(); if (S.background) await call('background_reset'); reload(); } }, h('img', { src: `lobby-${k}.webp`, alt: '' }), h('span', {}, t('sc_' + k))))),
    h('div.end', {}, button(t('bg_own'), 'image', async () => { if (await call('background_pick') === true) { close(); reload(); } }), button(t('cancel'), null, close)))).classList.add('wide');
}
function stand(big) {
  const c = h('canvas', { role: 'img', 'aria-label': t('skins') }); viewer = new SkinView(c, motion());
  return h('div.stand' + (big ? '.big' : ''), {}, h('div.beam'), h('img.base', { src: 'stand.webp', alt: '' }), c);
}
const skinUrl = () => skins.find(x => x.file === localStorage.skin)?.url || defaultSkin();
async function showSkin() { const v = viewer; try { const i = await loadSkin(skinUrl()); if (v === viewer) v.skin(i); document.querySelectorAll('img.face').forEach(e => e.src = skinFront(i, true)); } catch { toast(t('e_bad_skin'), true); } }
const VIEWS = {
  instances() {
    if (!S.instances.length) return empty('cube', t('empty_t'), t('empty_p'), button(t('add_new'), 'plus', () => addInstance(), '.pri.big'), button(t('import'), 'download', importPack, '.big'));
    const results = h('div');
    const fillGrid = () => {
      const l = S.instances.filter(i => i.name.toLowerCase().includes(q.toLowerCase()) && (filter === 'all' || filter === i.loader || filter === 'favorites' && i.favorite));
      if (sort !== 'name') l.sort((a, b) => sort === 'played' ? b.last_played - a.last_played : b.playtime - a.playtime);
      if (!l.length) return results.replaceChildren(empty('search', t('none_found')));
      const groups = Map.groupBy(l, i => i.group), names = [...groups.keys()].sort((a, b) => !a - !b || a.localeCompare(b));
      results.replaceChildren(...names.flatMap(g => [names.length > 1 || g ? h('h2.group', {}, g || t('ungrouped')) : null, h('div.grid.v-' + look, {}, groups.get(g).map(card))]).filter(Boolean));
    };
    const s = h('select.field', { style: 'width:180px', 'aria-label': t('s_name'), onchange: e => { sort = localStorage.sort = e.target.value; fillGrid(); } }, ['name', 'played', 'time'].map(k => h('option', { value: k }, t('s_' + k)))); s.value = sort;
    fillGrid();
    return [h('div.row', {}, h('div.search', {}, icon('search'), h('input.field', { placeholder: t('search'), 'aria-label': t('search'), value: q, oninput: e => { q = e.target.value; fillGrid(); } })), s, h('div.seg', { role: 'group', 'aria-label': t('look') }, [['cards', 'image'], ['icons', 'grid'], ['covers', 'layers'], ['rows', 'list']].map(([k, ic]) => h('button' + (look === k ? '.on' : ''), { title: t('lk_' + k), 'aria-label': t('lk_' + k), 'aria-pressed': String(look === k), onclick() { look = localStorage.look = k; render(); } }, icon(ic))))),
      h('div.chips', { style: 'margin:12px 0' }, [['all', t('all')], ...Object.entries(LOADERS).filter(([k]) => S.instances.some(i => i.loader === k)), ['favorites', t('favorites')]].map(([k, l]) => chip(l, filter === k, () => { filter = k; render(); }))), results];
  },
  home() {
    if (!inst() && S.instances.length) select(S.instances.toSorted((a, b) => b.last_played - a.last_played)[0].id);
    const i = inst(), acc = account(), n = S.instances.length, step = d => { const k = S.instances.findIndex(x => x.id === sel); select(S.instances[(k + d + n) % n].id); render(); };
    const slots = h('div.slots', {}, S.instances.map(x => h('button.slot' + (x.id === sel ? '.on' : ''), { title: x.name, 'aria-pressed': String(x.id === sel), onclick() { const y = $('.slots').scrollTop; select(x.id); render(); $('.slots').scrollTop = y; }, ondblclick: () => play(x), oncontextmenu: e => contextMenu(e, x) }, x.icon_path ? pic('span.pic', x) : h('span.art', {}, bare(x)), h('span.cut', {}, x.name))), h('button.slot.new', { onclick: () => addInstance() }, icon('plus'), h('span.cut', {}, t('add_new'))));
    const mo = localStorage.motion || 'idle', round = (l, ic, f, on) => h('button.round' + (on ? '.on' : ''), { title: l, 'aria-label': l, onclick: f }, icon(ic));
    return [h('section.lobby', { bg: backdrop() },
      h('div.tilt', {}, h('div.row', {}, h('img.face', { alt: '', src: '' }), h('div.grow', {}, h('b.cut', {}, acc ? acc.name : t('no_account_short')), h('small.dim.cut', {}, i ? i.name : t('empty_t'))), h('span.dot' + (acc ? '.g' : ''))), slots),
      n > 1 && h('button.arrow.l', { 'aria-label': t('prev'), onclick: () => step(-1) }, icon('left')), stand(true), n > 1 && h('button.arrow.r', { 'aria-label': t('next'), onclick: () => step(1) }, icon('right')),
      h('div.rounds', {}, round(t('skins'), 'shirt', () => go('skins')), round(t('face'), 'refresh', () => viewer.face()), round(t('mo_' + mo), mo === 'walk' ? 'walk' : mo === 'idle' ? 'user' : 'stop', () => { localStorage.motion = { idle: 'walk', walk: 'still', still: 'idle' }[mo]; render(); }, mo !== 'still'), round(t('bg_pick'), 'image', pickScene)),
      h('div.dock', {}, i && h('p.now', {}, h('b.cut', {}, i.name), h('span', {}, verName(i))), h('div.row', {}, i && h('button.wing', { title: t('edit'), 'aria-label': t('edit'), onclick: under }, icon('sliders')), i ? playBtn(i, '.mega') : button(t('add_new'), 'plus', () => addInstance(), '.pri.mega'), i && h('button.wing', { title: t('discover'), 'aria-label': t('discover'), onclick: () => browse('mods', i) }, icon('compass'))))),
      i && h('section', { id: 'under' }, h('div.row', { style: 'margin-bottom:12px' }, button(t('to_top'), 'up', () => $('#main').scrollTo({ top: 0, behavior: S.settings.reduce_effects ? 'auto' : 'smooth' }))), instanceView(i))];
  },
  instance() { const i = inst(); return i ? instanceView(i, true) : VIEWS.home(); },
  discover, servers: serversPage, server: serverPage,
  skins() {
    const cur = localStorage.skin || '', acc = account(), use = f => { localStorage.skin = f; render(); };
    const tile = (f, name, url) => { const im = h('img', { alt: '' }); loadSkin(url).then(i => im.src = skinPose(i)).catch(() => {}); return h('button.skin' + (cur === f ? '.on' : ''), { title: name, 'aria-pressed': String(cur === f), onclick: () => use(f) }, im, h('span.cut', {}, name)); };
    const add = async cmd => { const f = await call(cmd); if (typeof f === 'string') { skins = await invoke('skins_list'); use(f); } };
    return h('div.wardrobe', {}, h('div.left', { bg: backdrop() }, h('h1', {}, t('skins')), stand(), h('p.dim', {}, t('drag'))),
      h('div.right', {}, h('div.bar', {}, button(t('skin_add'), 'plus', () => add('skin_add'), '.pri'), acc && button(t('skin_get'), 'download', () => add('skin_fetch')), cur && button(t('remove'), 'trash', async () => { if (await confirmBox(t('del_c'), cur) && await call('skin_remove', { file: cur })) { skins = await invoke('skins_list'); use(''); } }, '.bad')),
        h('div.skins', {}, tile('', 'ABN', defaultSkin()), skins.map(s => tile(s.file, s.name, s.url))),
        h('div.box', {}, h('b', {}, t('skin_wear')), h('p.dim', { style: 'margin:4px 0' }, t(acc ? 'skin_wear_p' : 'skin_wear_no')), button(t('skin_apply'), 'check', async () => { const i = await loadSkin(skinUrl()); if (await call('skin_apply', { file: cur, slim: i.slim })) toast(t('skin_ok')); }, '.pri', { disabled: !acc || !cur }))));
  },
  accounts() {
    const add = button(t('signin'), 'ms', signIn, '.pri', { disabled: !S.can_sign_in }), note = !S.can_sign_in && h('p.note', {}, t('e_no_client_id'));
    if (!S.accounts.length) return h('div.empty', {}, icon('user'), h('h2', {}, t('acc_none')), h('p', {}, t('acc_none_p')), note, h('div.row', {}, add, button(t('w_buy'), 'cart', () => call('open_link', { what: 'buy' }))), h('p', { style: 'margin-top:14px' }, t('w_demo')), button(t('demo'), 'play', tryDemo));
    return h('div.set', {}, S.accounts.map(a => { const on = a.id === S.settings.active_account; return h('div.box', {}, icon('user'), h('b.grow', {}, a.name), on ? h('span.row', {}, h('span.dot.g'), t('active')) : button(t('use'), null, () => setting('active_account', a.id)), button(t('remove'), 'trash', async () => { await call('remove_account', { id: a.id }); reload(); }, '.bad')); }), note, h('div', {}, add));
  },
  settings() {
    const lang = h('select.field', { 'aria-label': t('lang'), onchange: e => setting('lang', e.target.value) }, h('option', { value: 'en' }, 'English'), h('option', { value: 'ar' }, 'العربية')); lang.value = S.settings.lang;
    const sw = (k, l) => h('button.sw', { role: 'switch', 'aria-checked': String(S.settings[k]), 'aria-label': l, onclick: () => setting(k, !S.settings[k]) });
    return h('div.set', {}, h('h1', { style: 'font-size:22px' }, t('settings')), line(t('lang'), '', lang), line(t('memory'), t('memory_h'), memorySelect(S.settings.memory_mb, `${t('auto')} (${ltr(S.auto_memory / 1024 + ' GB')})`, S.ram, e => setting('memory_mb', +e.target.value))), line(t('mini'), t('mini_h'), sw('minimize_on_launch', t('mini'))), line(t('lite'), t('lite_h'), sw('reduce_effects', t('lite'))));
  },
};
const line = (a, b, c) => h('div.box', {}, h('div.grow', {}, h('b', {}, a), b && h('p.dim', {}, b)), c);
async function setting(k, v) { if (await call('save_settings', { settings: { ...S.settings, [k]: v } })) reload(); }
/** Start the official demo in a Vanilla instance, making one if there is none. */
async function tryDemo() {
  let i = S.instances.find(x => x.loader === 'vanilla');
  if (!i) { const v = await call('versions'); if (!v) return; const r = await call('create_instance', { name: 'Minecraft Demo', mc: v.find(x => x.type === 'release').id, loader: 'vanilla', loaderVersion: '', preset: '' }); if (!r) return; i = r.instance; }
  select(i.id); page = 'home'; await reload(); play(inst(), true);
}

function instanceView(i, back) {
  const box = h('div'); fillTab(i, box);
  return [h('section.hero', { bg: i.icon_path ? convertFileSrc(i.icon_path) : art(i.id) }, back && button('', 'back', () => go('instances'), '.back', { 'aria-label': t('back'), title: t('back') }), h('div', {}, pic('span.ico', i), h('div.grow', {}, h('h1.cut', { title: i.name }, i.name), h('p.dim', {}, `${verName(i)}  ·  ${dur(i.playtime)}  ·  ${ago(i.last_played)}`)), playBtn(i, '.big'), h('button.btn.sq', { title: t('more'), 'aria-label': t('more'), onclick: e => contextMenu(e, i) }, icon('dots')))),
    h('div.tabs', {}, TABS.map(([k, ic]) => chip(t(k), tab === k, () => openTab(k), ic))), box];
}
const TAB = {
  logs(i, box) { const pre = h('pre.log', { 'data-log': i.id, tabIndex: 0 }); box.append(h('div.bar', {}, h('span.grow'), button(t('copy'), 'copy', () => navigator.clipboard.writeText([...pre.children].map(x => x.textContent).join('')).then(() => toast(t('copied')))), button(t('clear'), 'trash', () => pre.textContent = '')), pre); invoke('get_log', { id: i.id }).then(l => l.length ? addLog(pre, l) : pre.append(h('span.dim', {}, t(i.kind ? 'srv_no_log' : 'no_log')))); },
  notes(i, box) { let timer; const f = h('textarea.field', { value: i.notes, maxLength: 20000, placeholder: t('notes_h'), 'aria-label': t('notes'), oninput() { i.notes = f.value; clearTimeout(timer); timer = setTimeout(() => patch(i, { notes: f.value }), 500); } }); box.append(h('div', { style: 'height:12px' }), f); },
  settings_tab(i, box) {
    let n, g; const max = Math.max(2048, S.ram), save = async p => { if (await patch(i, p)) reload(); };
    box.append(h('div.set', { style: 'margin-top:12px' }, line(t('name'), '', n = h('input.field', { value: i.name, maxLength: 60, 'aria-label': t('name'), onchange: () => save({ name: n.value }) })), line(t('group'), t('group_h'), g = h('input.field', { value: i.group, maxLength: 40, 'aria-label': t('group'), onchange: () => save({ group: g.value }) })), line(t('memory'), '', memorySelect(i.memory_mb, t('inherit'), max, e => save({ memory_mb: +e.target.value })))));
  },
  version(i, box) {
    const mc = h('select.field', { 'aria-label': t('mc_version') }, h('option', { value: i.mc }, i.mc)), ld = h('select.field', { 'aria-label': t('loader') }, Object.entries(LOADERS).map(([k, l]) => h('option', { value: k }, l))), lv = h('select.field', { 'aria-label': t('loader_v') }, i.loader_version && h('option', { value: i.loader_version }, i.loader_version)), lvLine = line(t('loader_v'), '', lv), go = button(t('save'), 'check', async () => { if (await patch(i, { mc: mc.value, loader: ld.value, loader_version: lv.value })) { delete updatesFor[i.id]; toast(t('saved')); reload(); } }, '.pri', { disabled: true });
    ld.value = i.loader; let token = 0;
    const sync = async () => { const my = ++token; lvLine.style.display = ld.value !== 'vanilla' ? '' : 'none'; go.disabled = true; if (ld.value !== 'vanilla') { const l = await invoke('loader_versions', { loader: ld.value, mc: mc.value }).catch(() => []); if (my !== token) return; lv.replaceChildren(...l.map(v => h('option', { value: v }, v))); if (mc.value === i.mc && ld.value === i.loader && l.includes(i.loader_version)) lv.value = i.loader_version; if (!l.length) return toast(t('no_fabric'), true); } go.disabled = false; };
    mc.onchange = ld.onchange = sync; lvLine.style.display = i.loader !== 'vanilla' ? '' : 'none'; lv.onchange = () => go.disabled = false;
    invoke('versions').then(v => { mc.replaceChildren(...v.filter(x => x.type === 'release' || x.id === i.mc).map(x => h('option', { value: x.id }, x.id))); mc.value = i.mc; }).catch(() => {}); if (i.loader !== 'vanilla') invoke('loader_versions', { loader: i.loader, mc: i.mc }).then(l => { if (token) return; lv.replaceChildren(...l.map(v => h('option', { value: v }, v))); lv.value = i.loader_version; }).catch(() => {});
    box.append(h('div.set', { style: 'margin-top:12px' }, line(t('mc_version'), '', mc), line(t('loader'), '', ld), lvLine, h('p.note', {}, t('version_h')), h('div', {}, go)));
  },
  async screenshots(i, box) {
    const l = await call('content_list', { id: i.id, kind: 'screenshots', world: '' }) || [];
    if (!l.length) return box.append(empty('camera', t('no_shots'), t('no_shots_p')));
    box.append(h('div.bar', {}, h('span.grow'), button(t('folder'), 'folder', () => call('open_folder', { id: i.id, kind: 'screenshots', world: '' }))), h('div.shots', {}, l.reverse().map(s => { const u = convertFileSrc(`${S.data_dir}\\instances\\${i.id}\\minecraft\\screenshots\\${s.file}`); return h('button', { 'aria-label': s.name, onclick: () => modal(c => h('img', { src: u, alt: s.name, onclick: c, style: 'width:100%;display:block' })).classList.add('wide') }, h('img', { src: u, loading: 'lazy', alt: '' })); })));
  },
};
async function fillTab(i, box, own) {
  if (!own && TAB[tab]) return TAB[tab](i, box);
  const kind = own || (tab === 'worlds' ? 'saves' : tab), table = h('div'), bar = h('div.bar'), chips = h('div.chips'); let find = '', only = '', picker = null, rows = [], meta = {}, ups = {};
  if (kind === 'mods' && i.loader === 'vanilla') box.append(h('p.note', { style: 'margin-top:12px' }, t('vanilla_mods')));
  box.append(bar, chips, table);
  if (kind === 'datapacks') {
    const w = await call('content_list', { id: i.id, kind: 'saves', world: '' }) || [];
    if (!w.length) return table.append(empty('globe', t('no_world'), t('no_world_p')));
    if (!w.some(x => x.file === world)) world = w[0].file;
    picker = h('select.field', { style: 'width:190px', 'aria-label': t('world'), onchange: e => { world = e.target.value; load(); } }, w.map(x => h('option', { value: x.file }, x.file))); picker.value = world;
  }
  const args = x => ({ id: i.id, kind, world, ...x }), ukey = () => kind + '/' + world, name = r => meta[r.file]?.title || r.name, isMods = kind !== 'saves';
  const load = async () => {
    rows = await call('content_list', args()) || []; show(); if (!isMods || !rows.length) return;
    meta = await invoke('content_meta', args()).catch(() => ({})); show();
    const u = updatesFor[i.id] ??= {}; ups = u[ukey()] ??= await invoke('content_updates', args()).catch(() => ({})); show();
  };
  const update = async files => { await working(async () => { for (const f of files) if (!await call('content_update', args({ file: f, version: ups[f].id }))) break; }); delete updatesFor[i.id]; load(); };
  const show = () => {
    if (!table.isConnected) return; const nUp = rows.filter(r => ups[r.file]).length, nOff = rows.filter(r => !r.enabled).length; if (only === 'up' && !nUp || only === 'off' && !nOff) only = '';
    chips.replaceChildren(...(isMods && rows.length ? [chip(`${t('all')} (${rows.length})`, !only, () => { only = ''; show(); }), nUp && chip(`${t('updates')} (${nUp})`, only === 'up', () => { only = 'up'; show(); }, 'download'), nOff && chip(`${t('disabled')} (${nOff})`, only === 'off', () => { only = 'off'; show(); }), h('span.grow'), nUp && button(t('update_all'), 'download', () => update(rows.filter(r => ups[r.file]).map(r => r.file)))].filter(Boolean) : []));
    const l = rows.filter(r => (name(r) + r.name).toLowerCase().includes(find.toLowerCase()) && (only !== 'up' || ups[r.file]) && (only !== 'off' || !r.enabled)).sort((a, b) => name(a).localeCompare(name(b)));
    if (!l.length) return table.replaceChildren(!isMods ? empty('globe', t('no_world'), t('no_world_p')) : find ? empty('search', t('none_found')) : empty('cube', t('nothing'), t(own ? 'srv_mods_p' : 'nothing_p'), ...(own ? [] : [button(t('browse'), 'compass', () => browse(kind, i), '.pri')])));
    table.replaceChildren(h('div.table', {}, h('div.tr', {}, h('span'), h('span', {}, t('c_name')), h('span', {}, t(isMods ? 'version_c' : 'c_mod')), h('span'), h('span'), h('span')), l.map(r => {
      const m = meta[r.file] || {}, up = ups[r.file];
      return h('div.tr' + (r.enabled ? '' : '.off'), {}, m.icon ? h('img.mod', { src: m.icon, alt: '', loading: 'lazy' }) : h('span.mod', {}, icon(isMods ? 'cube' : 'globe')), h('span.cell', {}, h('b.cut', { title: name(r) }, name(r)), h('small.dim.cut', {}, m.author || (isMods ? t('own_file') : ''))),
        isMods ? h('span.cell', {}, h('b.cut', {}, m.version || '-'), h('small.dim.cut', { title: r.name }, r.name)) : h('span.dim', {}, new Date(r.modified * 1000).toLocaleDateString(S.settings.lang)),
        up ? h('button.up', { title: `${t('update')}: ${up.version}`, 'aria-label': `${t('update')} ${name(r)}`, onclick: () => update([r.file]) }, icon('download')) : h('span'),
        isMods ? h('button.sw', { role: 'switch', 'aria-checked': String(r.enabled), 'aria-label': name(r), onclick: async () => { await call('content_toggle', args({ file: r.file })); delete updatesFor[i.id]; load(); } }) : h('span'),
        h('button.del', { title: t('del'), 'aria-label': `${t('del')} ${name(r)}`, onclick: async () => { if (await confirmBox(t('del_c'), name(r))) { await call('content_delete', args({ file: r.file })); load(); } } }, icon('trash')));
    })));
  };
  bar.append(h('div.search', {}, icon('search'), h('input.field', { placeholder: t('find'), 'aria-label': t('find'), oninput: e => { find = e.target.value; show(); } })), ...[picker, isMods && !own && button(t('browse'), 'compass', () => browse(kind, i), '.pri'), isMods && button(t('add_file'), 'plus', async () => { if (await call('content_add', args())) load(); })].filter(Boolean), iconBtn(t('folder'), 'folder', () => call('open_folder', args())), iconBtn(t('refresh'), 'refresh', () => { delete updatesFor[i.id]; load(); }));
  load();
}

// ---- library ----
function discover() {
  const d = disc, pack = d.kind === 'modpacks', byLoader = pack || d.kind === 'mods', fits = x => !byLoader || !d.loader || x.loader === d.loader;
  if (!pack && !(inst() && fits(inst()))) { const x = S.instances.find(fits); if (x) select(x.id); }
  const list = h('div.hits'), more = h('div', { style: 'text-align:center;margin:14px' }), i = inst() && fits(inst()) ? inst() : null; let token = 0, count = 0, have = new Set(), timer;
  const target = h('select.field', { style: 'width:220px', 'aria-label': t('pick_t'), onchange: e => { select(e.target.value); d.world = ''; render(); } }, !i && h('option', { value: '' }, t('pick_t')), S.instances.filter(fits).map(x => h('option', { value: x.id }, `${x.name} (${verName(x)})`))); if (i) target.value = i.id;
  const worlds = h('select.field', { style: 'width:160px', 'aria-label': t('world'), onchange: e => { d.world = e.target.value; marks(); } });
  const marks = async () => { if (!i || pack) return; const m = await invoke('content_meta', { id: i.id, kind: d.kind, world: d.world }).catch(() => ({})); have = new Set(Object.values(m).map(x => x.project)); list.querySelectorAll('[data-id]').forEach(mark); };
  const mark = b => { const on = have.has(b.dataset.id); b.disabled = on; b.lastChild.textContent = t(on ? 'installed' : 'install'); };
  const install = async (x, b) => {
    if (!pack && !i) return toast(t('pick_t'), true); if (d.kind === 'datapacks' && !d.world) return toast(t('no_world_p'), true);
    b.disabled = true; b.lastChild.textContent = t('installing');
    const r = await working(() => pack ? call('install_pack', { project: x.id }) : call('install', { id: i.id, kind: d.kind, world: d.world, source: d.source, project: x.id }));
    if (!b.isConnected) { if (r && pack) await refresh(); if (r) toast(`${x.title}: ${t('installed')}`); return; }
    if (r && pack) { select(r.id); toast(t('created')); page = 'home'; return reload(); }
    if (r) { have.add(x.id); delete updatesFor[i.id]; toast(`${x.title}: ${t('installed')}` + (r.missing.length ? `. ${t('missing')} ${r.missing.join(', ')}` : '')); } mark(b); if (r) marks();
  };
  const find = async add => {
    const my = ++token; if (!add) { count = 0; list.replaceChildren(h('p.dim', { style: 'padding:20px' }, t('loading'))); more.replaceChildren(); }
    let r; try { r = await invoke('search', { source: d.source, kind: d.kind, query: d.q, mc: pack ? '' : i?.mc || '', loader: d.loader || (!pack && i?.loader) || '', offset: count }); } catch (e) { if (my === token) list.replaceChildren(empty('compass', t('no_results'), say(e))); return; }
    if (my !== token) return; if (!add) list.replaceChildren(); count += r.hits.length; if (!count) return list.replaceChildren(empty('search', t('none_found')));
    list.append(...r.hits.map(x => { const b = button(t('install'), 'download', () => install(x, b), '.pri', { 'data-id': x.id }); mark(b); return h('article.hit', {}, x.icon ? h('img.mod', { src: x.icon, alt: '', loading: 'lazy' }) : h('span.mod', {}, icon('cube')), h('div.grow', {}, h('div.row', { style: 'gap:7px' }, h('b.cut', {}, x.title), h('small.dim.cut', {}, x.author)), h('p.dim', {}, x.text)), h('small.dim.dl', {}, icon('download'), Intl.NumberFormat('en', { notation: 'compact' }).format(x.downloads)), b); }));
    more.replaceChildren(...(count < r.total ? [button(t('load_more'), 'down', () => find(true))] : []));
  };
  const cf = d.source === 'curseforge' && !S.curseforge;
  if (cf) list.append(h('div.empty', {}, icon('compass'), h('h2', {}, t('cf_t')), h('p', {}, t('cf_p')), h('div.row', {}, button(t('f_data'), 'folder', () => call('open_folder', { id: null, kind: 'data', world: '' })), button(t('cf_get'), 'globe', () => call('open_link', { what: 'curseforge' }))))); else find();
  marks(); if (d.kind === 'datapacks' && i) invoke('content_list', { id: i.id, kind: 'saves', world: '' }).then(w => { if (!w.length) return worlds.replaceChildren(h('option', { value: '' }, t('no_world'))); worlds.replaceChildren(...w.map(x => h('option', { value: x.file }, x.file))); if (!w.some(x => x.file === d.world)) d.world = w[0].file; worlds.value = d.world; marks(); });
  const set = p => () => { Object.assign(d, p); render(); $('#main').scrollTop = 0; };
  return [h('div.row', { style: 'flex-wrap:wrap' }, h('h1.grow', { style: 'font-size:22px' }, t('discover')), h('div.seg', {}, [['modrinth', 'Modrinth'], ['curseforge', 'CurseForge']].map(([k, l]) => h('button' + (d.source === k ? '.on' : ''), { 'aria-pressed': String(d.source === k), onclick: set({ source: k, kind: k === 'curseforge' && pack ? 'mods' : d.kind }) }, l)))),
    h('div.chips', { style: 'margin:12px 0' }, [['mods', 'puzzle'], ['resourcepacks', 'layers'], ['shaderpacks', 'sun'], ['datapacks', 'grid'], ...(d.source === 'modrinth' ? [['modpacks', 'cube']] : [])].map(([k, ic]) => chip(t(k), d.kind === k, set({ kind: k }), ic))),
    byLoader && h('div.chips', { style: 'margin:0 0 12px' }, h('span.dim', { style: 'align-self:center' }, t('loader')), [['', t('all')], ...Object.entries(LOADERS).filter(([k]) => k !== 'vanilla')].map(([k, l]) => chip(l, d.loader === k, set({ loader: k })))),
    h('div.bar', {}, h('div.search', {}, icon('search'), h('input.field', { value: d.q, placeholder: t('find'), 'aria-label': t('find'), oninput: e => { d.q = e.target.value; clearTimeout(timer); if (!cf) timer = setTimeout(find, 350); } })), !pack && target, !pack && !i && button(t('add_new'), 'plus', () => addInstance(d.loader), '.pri'), d.kind === 'datapacks' && worlds), d.kind === 'mods' && i?.loader === 'vanilla' && h('p.note', { style: 'margin-bottom:12px' }, t('vanilla_mods')), list, more];
}
function addLog(pre, lines) {
  if (pre.querySelector('.dim')) pre.textContent = '';
  const low = pre.scrollHeight - pre.scrollTop - pre.clientHeight < 60;
  pre.append(...lines.map(l => h('span' + (/[/ ](ERROR|FATAL)\]|Exception|^\s+at /.test(l) ? '.e' : /[/ ]WARN\]/.test(l) ? '.w' : ''), {}, l + '\n')));
  while (pre.childElementCount > 2000) pre.firstChild.remove();
  if (low) pre.scrollTop = pre.scrollHeight;
}
listen('progress', ({ payload: p }) => { prog[p.id] = p; if (p.stage === 'playit' && p.total && p.done >= p.total) delete prog[p.id]; if (p.id === 'content' || p.id === 'create') drawStatus(); document.querySelectorAll(`[data-prog="${CSS.escape(p.id)}"]`).forEach(b => paint(b, p.id)); });
listen('status', async ({ payload: p }) => {
  if (p.status === 'stopped') { delete status[p.id]; delete prog[p.id]; if (p.code) toast(t('crashed'), true); await refresh(); } else status[p.id] = p.status;
  if (p.status === 'running' && !gameTex) await loadGameTextures().catch(console.error); // the first game was just downloaded
  if (['home', 'instances', 'instance'].includes(page)) render(); else drawStatus();
});
listen('log', ({ payload: p }) => { const e = document.querySelector(`[data-log="${CSS.escape(p.id)}"]`); if (e) addLog(e, p.lines); });
srvListen();
listen('login', ({ payload: p }) => { login?.close(); p.error ? toast(say(p.error), true) : toast(t('signed')); reload(); });
addEventListener('contextmenu', e => { if (!e.target.closest('input,textarea,.log,.code')) e.preventDefault(); });
(async () => { const kept = await loadGameTextures(true).catch(() => false), fresh = loadGameTextures().catch(console.error); if (!kept) await fresh; skins = await invoke('skins_list'); await reload(); if (kept) fresh.then(changed => changed && render()); S.running.forEach(id => status[id] = 'running'); const auto = S.autolaunch && inst(S.autolaunch); if (auto) { select(auto.id); render(); return play(auto); } if (!localStorage.welcomed && !S.accounts.length) { localStorage.welcomed = 1; welcome(); } })().catch(e => { document.body.textContent = String(e); });
