// The Servers section: the list, and one page per server.
let live = {}, srv = null, srvTab = 'perf', srvHook = null, hist = {}, faces = new Map(), playit = null;
const KINDS = { paper: 'Paper', fabric: 'Fabric', vanilla: 'Vanilla', forge: 'Forge', neoforge: 'NeoForge', custom: 'Server' };
const server = id => S.servers.find(x => x.id === (id || srv));
const srvVer = x => `${KINDS[x.kind] || x.kind} ${x.mc}`.trim();
const srvPic = x => h('img', { src: x.picture || builtinIcon(x.icon.startsWith('builtin:') ? x.icon.slice(8) : x.kind === 'paper' ? 'grass' : x.kind), alt: '' });
const srvPeople = x => ltr(`${live[x.id]?.players?.length || 0}/${x.max_players}`);
const srvState = x => { const s = live[x.id]?.status; return h('span.state' + (s ? '.' + s : ''), {}, h('span.dot'), t('ss_' + (s || 'off'))); };
const srvAddress = x => x.address || `${S.ip || '127.0.0.1'}${x.port === 25565 ? '' : ':' + x.port}`;
const copyText = s => navigator.clipboard.writeText(s).then(() => toast(`${t('copied')}: ${ltr(s)}`));

async function srvStart(x) {
  try { await invoke('server_start', { id: x.id }); } catch (e) {
    if (e !== 'eula') return toast(say(e), true);
    modal(close => h('div.in', {}, h('h2', {}, t('eula_t')), h('p.dim', {}, t('eula_p')), h('div.end', {}, button(t('eula_read'), 'globe', () => call('open_link', { what: 'eula' })), h('span.grow'), button(t('cancel'), null, close), button(t('eula_yes'), 'check', async () => { close(); if (await call('server_eula', { id: x.id })) srvStart(x); }, '.pri'))));
  }
}
const srvStop = (x, force = false) => call('server_stop', { id: x.id, force });
async function srvRestart(x) {
  const off = new Promise(done => { const timer = setInterval(() => { if (!live[x.id]) { clearInterval(timer); done(); } }, 300); });
  await srvStop(x); await off; srvStart(x);
}
function srvBtn(x, cls = '') {
  const s = live[x.id]?.status;
  if (!s) return button(t('start'), 'play', () => srvStart(x), '.pri' + cls);
  if (s === 'preparing') { const b = h('button.btn.busy' + cls, { title: t('cancel'), 'data-prog': x.id, onclick: () => srvStop(x, true) }, h('i'), h('span.cut')); paint(b, x.id); return b; }
  if (s === 'stopping') return button(t('force'), 'stop', async () => { if (await confirmBox(t('force'), t('force_p'), t('force'))) srvStop(x, true); }, '.bad' + cls);
  return button(t('stop'), 'stop', () => srvStop(x), '.stop' + cls);
}
function openServer(x, tab) { srv = x.id; srvTab = tab || srvTab; go('server'); }
const srvPatch = (x, patch) => call('server_update', { id: x.id, patch });
const srvItems = x => [
  live[x.id] ? [t('stop'), 'stop', () => srvStop(x)] : [t('start'), 'play', () => srvStart(x)], live[x.id]?.status === 'online' && [t('restart'), 'refresh', () => srvRestart(x)],
  [t('console'), 'log', () => openServer(x, 'console')], [t('players'), 'user', () => openServer(x, 'players')], [t('settings'), 'gear', () => openServer(x, 'settings')],
  [t('rename'), 'pen', async () => { const n = await ask(t('rename'), x.name, 60); if (n !== null && await srvPatch(x, { name: n })) reload(); }], [t('srv_picture'), 'image', () => pickIcon(x)], [t('copy_addr'), 'link', () => copyText(srvAddress(x))],
  [t('folder'), 'folder', () => call('open_folder', { id: x.id, kind: 'server-files', world: '' })],
  [t('copy'), 'copy', async () => { const n = await ask(t('copy'), (x.name + ' 2').slice(0, 60), 60, t('copy')); if (n !== null && await working(() => call('server_copy', { id: x.id, name: n }))) reload(); }],
  [t('del'), 'trash', async () => { if (await confirmBox(t('srv_del'), `${x.name}. ${t('srv_del_p')}`) && await call('server_delete', { id: x.id })) { if (page === 'server') page = 'servers'; toast(t('srv_deleted')); reload(); } }, 'bad']].filter(Boolean);

/** The chosen icon also becomes the picture players see in their server list: a 64x64 PNG. */
async function serverIcon(x, key) {
  const own = key.startsWith('file:'), im = new Image(); im.crossOrigin = 'anonymous'; im.src = own ? convertFileSrc(`${S.data_dir}\\icons\\${key.slice(5)}`) : builtinIcon(key.slice(8));
  try { await im.decode(); } catch { return toast(t('e_bad_image'), true); }
  const c = Object.assign(document.createElement('canvas'), { width: 64, height: 64 }), g = c.getContext('2d'), k = (own ? Math.max : Math.min)(64 / im.width, 64 / im.height); g.imageSmoothingQuality = 'high'; g.drawImage(im, (64 - im.width * k) / 2, (64 - im.height * k) / 2, im.width * k, im.height * k);
  if (await srvPatch(x, { icon: key, picture: c.toDataURL('image/png') })) toast(t(live[x.id] ? 'srv_later' : 'saved'));
}

function serversPage() {
  const head = h('div.row', { style: 'margin-bottom:14px' }, h('h1.grow', { style: 'font-size:22px' }, t('servers')), button(t('srv_import'), 'download', srvImport), button(t('srv_new'), 'plus', newServer, '.pri'));
  if (!S.servers.length) return empty('server', t('srv_none'), t('srv_none_p'), button(t('srv_new'), 'plus', newServer, '.pri.big'), button(t('srv_import'), 'download', srvImport, '.big'));
  return [head, h('div.srvs', {}, S.servers.map(x => h('article.srv' + (live[x.id] ? '.running' : ''), { oncontextmenu: e => contextMenu(e, x, srvItems(x)) },
    h('button.srvtop', { onclick: () => openServer(x), 'aria-label': x.name }, h('span.art', {}, srvPic(x)), h('span.cell.grow', {}, h('b.cut', { title: x.name }, x.name), h('span.dim.cut', {}, srvVer(x))), srvState(x)),
    h('div.srvinfo', {}, h('span.row', { title: t('players') }, icon('user'), srvPeople(x)), h('span.row.grow', { title: t('last_active') }, icon('clock'), h('span.cut', {}, live[x.id] ? t('now') : ago(x.last_active))), h('button.row.lnk2', { title: t('copy_addr'), onclick: () => copyText(srvAddress(x)) }, icon('link'), h('span.cut', {}, ltr(srvAddress(x))))),
    h('div.row', {}, srvBtn(x, '.grow'), iconBtn(t('console'), 'log', () => openServer(x, 'console')), iconBtn(t('players'), 'user', () => openServer(x, 'players')), iconBtn(t('settings'), 'gear', () => openServer(x, 'settings')), h('button.btn.sq', { title: t('more'), 'aria-label': t('more'), onclick: e => contextMenu(e, x, srvItems(x)) }, icon('dots'))))))];
}
async function srvImport() { const r = await working(() => call('server_import')); if (r && r !== true) { toast(t('srv_made')); await reload(); openServer(r, 'settings'); } }
async function newServer() {
  let kind = 'paper', token = 0, busy = false; const f = {}, err = h('p.err');
  const ok = () => f.go.disabled = busy || !f.eula.checked || !f.mc.value;
  const load = async () => {
    f.kind.replaceChildren(...['paper', 'fabric', 'vanilla'].map(k => h('button' + (k === kind ? '.on' : ''), { 'aria-pressed': String(k === kind), onclick() { kind = k; load(); } }, h('b', {}, KINDS[k]), h('small', {}, t('sk_' + k)))));
    const my = ++token, was = f.mc.value; f.mc.replaceChildren(h('option', { value: '' }, t('loading'))); ok(); let l = []; err.textContent = '';
    try { l = await invoke('server_versions', { kind }); } catch (e) { if (my === token) err.textContent = say(e); } if (my !== token) return;
    f.mc.replaceChildren(...l.map(v => h('option', { value: v }, v))); if (l.includes(was)) f.mc.value = was; ok();
  };
  const d = modal(close => h('form', { onsubmit: async e => {
      e.preventDefault(); if (busy) return; busy = true; ok(); f.go.lastChild.textContent = t('creating'); err.textContent = '';
      try { const x = await invoke('server_create', { name: f.name.value || f.name.placeholder, kind, mc: f.mc.value, memoryMb: +f.mem.value, eula: f.eula.checked }); busy = false; close(); toast(t('srv_made')); await reload(); openServer(x, 'perf'); }
      catch (x) { busy = false; err.textContent = say(x); f.go.lastChild.textContent = t('create'); ok(); } finally { delete prog.create; drawStatus(); }
    } }, h('h2', {}, t('srv_new')), h('label.f', {}, h('span', {}, t('name')), f.name = h('input.field', { maxLength: 60, placeholder: t('srv_my') })), h('div', {}, h('span.dim', {}, t('srv_kind')), f.kind = h('div.pick', { style: 'margin-top:6px' })),
    h('div.two', {}, h('label.f', {}, h('span', {}, t('mc_version')), f.mc = h('select.field', { onchange: () => ok() })), h('label.f', {}, h('span', {}, t('memory')), f.mem = memorySelect(0, srvAuto(), S.ram))),
    h('div.row', {}, h('label.row.grow', {}, f.eula = h('input', { type: 'checkbox', onchange: () => ok() }), h('span', {}, t('eula_box'))), h('button.lnk', { onclick: () => call('open_link', { what: 'eula' }) }, t('eula_read'))),
    err, h('div.end', {}, button(t('cancel'), null, () => busy || close()), f.go = h('button.btn.pri', { type: 'submit' }, icon('plus'), h('span', {}, t('create'))))));
  d.addEventListener('cancel', e => busy && e.preventDefault()); load(); f.name.focus();
}
const srvAuto = () => `${t('auto')} (${ltr(+(S.auto_server_memory / 1024).toFixed(1) + ' GB')})`;

// ---- one server ----
function srvHero(x) {
  const s = live[x.id]?.status, lan = `${S.ip}:${x.port}`, all = [x.address && [t('addr_pub'), x.address], [t('addr_lan'), lan]].filter(Boolean), off = { disabled: true };
  const list = e => contextMenu(e, x, [...all.map(([l, a]) => [`${l}: ${ltr(a)}`, 'copy', () => copyText(a)]), !x.address && [t('pub_get'), 'globe', () => openServer(x, 'host')]].filter(Boolean));
  return h('div', {}, iconBtn(t('back'), 'back', () => go('servers'), '.back'), h('button.ico.edit', { title: t('srv_picture'), 'aria-label': t('srv_picture'), onclick: () => pickIcon(x) }, srvPic(x)),
    h('div.grow.cell', {}, h('div.row', { style: 'gap:11px' }, h('h1.cut', { title: x.name }, x.name), srvState(x)), h('p.dim.cut', {}, srvVer(x))),
    h('div.row.power', {}, !s || s === 'preparing' ? srvBtn(x) : button(t('start'), 'play', null, '.pri', off), s === 'stopping' ? srvBtn(x) : button(t('stop'), 'stop', () => srvStop(x), '.stop', { disabled: !s || s === 'preparing' }), button(t('restart'), 'refresh', () => srvRestart(x), '', { disabled: s !== 'online' })),
    h('div.ipbox', {}, h('button.row.grow', { title: t('copy_addr'), onclick: () => copyText(all[0][1]) }, icon('link'), h('span.dim', {}, all[0][0]), h('b.cut', {}, ltr(all[0][1]))), h('button.row.more', { title: t('more'), 'aria-label': t('more'), onclick: list }, icon('down'), all[1] && ltr('+1'))),
    h('button.btn.sq', { title: t('more'), 'aria-label': t('more'), onclick: e => contextMenu(e, x, srvItems(x)) }, icon('dots')));
}
function serverPage() {
  const x = server(); if (!x) { page = 'servers'; return serversPage(); }
  const mods = { paper: 'server-plugins', fabric: 'server-mods', forge: 'server-mods', neoforge: 'server-mods' }[x.kind], tabs = [['perf', 'pulse'], ['console', 'log'], ['players', 'user'], mods && ['mods', 'puzzle'], ['settings', 'gear'], ['host', 'globe']].filter(Boolean);
  if (!tabs.some(k => k[0] === srvTab)) srvTab = 'perf';
  const box = h('div.srvbox'), wide = !['perf', 'console'].includes(srvTab), side = wide ? null : h('aside.box.whos'); srvHook = null;
  if (srvTab === 'mods') fillTab(x, box, mods); else SRV[srvTab](x, box);
  if (side) { const own = srvHook, show = () => nowPlaying(x, side); srvHook = () => { own?.(); show(); }; show(); }
  const item = ([k, ic]) => h('button' + (srvTab === k ? '.on' : ''), { 'aria-current': srvTab === k ? 'page' : null, onclick: () => { srvTab = k; render(); } }, icon(ic), h('span.cut.grow', {}, k === 'mods' && x.kind === 'paper' ? t('plugins') : t(k)), k === 'players' && h('small.count', {}, srvPeople(x)));
  return [h('section.hero.srvhero', { bg: art(x.id) }, srvHero(x)), h('div.srvpage' + (wide ? '.wide' : ''), {}, h('nav.srvnav', {}, tabs.map(item), h('button', { onclick: () => call('open_folder', { id: x.id, kind: 'server-files', world: '' }) }, icon('folder'), h('span.cut.grow', {}, t('srv_files')))), box, side)];
}
/** The head of a player's skin. */
function head(p) {
  const im = h('img.head', { alt: '' }); let j = faces.get(p.uuid);
  if (!j) { j = invoke('player_skin', { uuid: p.uuid }).catch(() => null).then(u => loadSkin(typeof u === 'string' ? u : defaultSkin())).then(i => skinFront(i, true)); faces.set(p.uuid, j); }
  j.then(u => im.src = u).catch(() => {}); return im;
}
async function playerAct(x, action, name, after) {
  if (['ban', 'ban-ip'].includes(action) && !await confirmBox(t(action.replace('-', '_')), name, t(action.replace('-', '_')))) return;
  if (await call('server_player', { id: x.id, action, name })) { toast(`${t('pa_' + action)}: ${ltr(name)}`); if (live[x.id]) setTimeout(after, 700); after(); }
}
const playerItems = (x, p, after) => [[t(p.op ? 'deop' : 'op'), 'star', () => playerAct(x, p.op ? 'deop' : 'op', p.name, after)], p.online && [t('kick'), 'exit', () => playerAct(x, 'kick', p.name, after)],
  p.banned ? [t('pardon'), 'check', () => playerAct(x, 'pardon', p.name, after)] : [t('ban'), 'ban', () => playerAct(x, 'ban', p.name, after), 'bad'], p.ip_banned ? [t('pardon_ip'), 'check', () => playerAct(x, 'pardon-ip', p.ip, after)] : p.ip && [t('ban_ip'), 'globe', () => playerAct(x, 'ban-ip', p.ip, after), 'bad']].filter(Boolean);
/** The panel of the players who are in the server now. */
async function nowPlaying(x, side) {
  const on = live[x.id]?.players?.length ? (await call('server_players', { id: x.id }))?.players?.filter(p => p.online) || [] : [], again = () => side.isConnected && nowPlaying(x, side);
  side.replaceChildren(h('div.row', {}, icon('user'), h('b.grow', {}, t('pl_now')), h('span.dim', {}, srvPeople(x))), button(t('invite'), 'share', () => copyText(srvAddress(x)), '.pri'),
    ...(on.length ? on.map(p => h('button.row.who', { onclick: e => contextMenu(e, p, playerItems(x, p, again)) }, head(p), h('span.cut.grow', {}, ltr(p.name)), p.op && h('span.tag', {}, 'OP'))) : [h('p.dim', { style: 'text-align:center;padding:26px 0' }, t('pl_zero'))]));
  const c = $('.srvnav .count'); if (c) c.textContent = srvPeople(x);
}
/** All measures of one server on one scale, as a share of what each can reach. Pointing at it shows the values at that moment. */
const LINES = [['cpu', 1, p => p.cpu, p => ltr(p.cpu.toFixed(1) + '%')], ['ram', 2, p => p.ram / p.memory_max / 1048576 * 100, p => ltr(gigs(p.ram))], ['tps', 3, p => p.tps == null ? null : p.tps * 5, p => p.tps == null ? '-' : p.tps.toFixed(1)]];
const RANGES = [1, 5, 30, 60, 240], gigs = n => n >= 1073741824 ? (n / 1073741824).toFixed(2) + ' GB' : Math.round(n / 1048576) + ' MB';
let range = 1;
function graph() {
  const NS = 'http://www.w3.org/2000/svg', svg = document.createElementNS(NS, 'svg'), mk = c => { const p = document.createElementNS(NS, 'path'); p.setAttribute('class', c); svg.append(p); return p; };
  svg.setAttribute('viewBox', '0 0 100 100'); svg.setAttribute('preserveAspectRatio', 'none'); svg.setAttribute('role', 'img'); svg.setAttribute('aria-label', t('graph')); mk('gb').setAttribute('d', 'M0 99.7H100M0 75H100M0 50H100M0 25H100M0 .3H100');
  const paths = LINES.map(l => mk('gl s' + l[1])), at = mk('gx'), when = h('span.dim'), keys = LINES.map(l => h('b')), chips = h('div.ranges');
  let all = [], pts = [], end = 0, over = null; const X = p => 100 - (end - p.t) / (range * 600);
  const label = () => { const p = over || pts.at(-1); LINES.forEach((l, i) => keys[i].textContent = p ? l[3](p) : '-'); when.textContent = over ? t('secs_ago').replace('#', dur2(Math.round((end - over.t) / 1000))) : ''; at.setAttribute('d', over ? `M${X(over)} 0V100` : ''); };
  svg.onpointermove = e => { const b = svg.getBoundingClientRect(), m = (e.clientX - b.left) / b.width * 100; over = pts.reduce((a, p) => !a || Math.abs(X(p) - m) < Math.abs(X(a) - m) ? p : a, null); label(); }; svg.onpointerleave = () => { over = null; label(); };
  const none = h('div.nodata', {}, icon('pulse'), h('b', {}, t('no_data')), h('span.dim', {}, t('no_data_p'))), plot = h('div.plot', {}, h('div.scale.dim', {}, ['100%', '50%', '0%'].map(v => h('span', {}, ltr(v)))), svg);
  const pick = () => chips.replaceChildren(...RANGES.map(r => h('button' + (r === range ? '.on' : ''), { 'aria-pressed': String(r === range), onclick() { range = r; pick(); el.set(all); } }, r < 60 ? `${r}m` : `${r / 60}h`)));
  const el = h('div.graph', {}, h('div.row', { style: 'flex-wrap:wrap' }, h('h3.grow', {}, t('graph')), when, chips), h('div.row.keys', {}, LINES.map((l, i) => h('span.row', {}, h('i.k' + l[1]), h('span.dim', {}, t('g_' + l[0])), keys[i]))), plot, none);
  el.set = list => {
    all = list; end = list.at(-1)?.t || 0; over = null; const l = list.filter(p => end - p.t <= range * 60000), n = Math.ceil(l.length / 240); pts = [];
    for (let i = 0; i < l.length; i += n) { const g = l.slice(i, i + n), avg = k => { const v = g.map(p => p[k]).filter(v => v != null); return v.length ? v.reduce((a, b) => a + b) / v.length : null; }; pts.push({ t: g.at(-1).t, cpu: avg('cpu'), ram: avg('ram'), tps: avg('tps'), memory_max: g[0].memory_max }); }
    LINES.forEach((k, i) => { let d = '', pen = false; for (const p of pts) { const v = k[2](p); if (v == null) { pen = false; continue; } d += `${pen ? 'L' : 'M'}${X(p).toFixed(2)} ${(99.4 - Math.min(100, v) * .988).toFixed(2)}`; pen = true; } paths[i].setAttribute('d', d); });
    none.hidden = !!pts.length; plot.hidden = !pts.length; label();
  };
  pick(); el.set([]); return el;
}
const dur2 = s => ltr(s < 120 ? s + 's' : Math.round(s / 60) + 'm');
/** Measures every running server, also while another page is open, so the graph has the last 4 hours. */
async function measure() {
  for (const id in live) { const p = await invoke('server_stats', { id }).catch(() => null); if (p?.uptime == null || !live[id]) continue; const l = hist[id] ??= []; l.push({ ...p, t: Date.now() }); if (l.length > 7300) l.shift(); }
  if (page === 'server' && srvTab === 'perf') srvDraw?.();
}
let srvDraw = null;
const SRV = {
  perf(x, box) {
    const max = (x.memory_mb || S.auto_server_memory) * 1048576, tile = (l, ic, n) => { const v = h('b.val', {}, '-'), s = h('small.dim'), bar = h('i'), e = h('div.tileb', {}, h('div.row', {}, h('div.cell.grow', {}, h('span.dim', {}, l), v), h('span.round.k' + n, {}, icon(ic))), n < 4 ? h('div.meter.k' + n, {}, bar) : s); e.set = (a, b = 0) => { v.textContent = a; if (n < 4) bar.style.width = Math.min(100, b) + '%'; else s.textContent = b || ''; }; return e; };
    const cpu = tile(t('g_cpu'), 'cpu', 1), ram = tile(`${t('g_ram')} / ${ltr(+(max / 1073741824).toFixed(1) + ' GB')}`, 'ram', 2), tps = tile('TPS', 'gauge', 3), up = tile(t('uptime'), 'clock', 4), g = graph(), disk = h('p.dim', {}, `${t('disk')}: ...`);
    box.append(h('h2', {}, t('perf_t')), h('p.dim', {}, t('perf_p')), h('div.perf', {}, h('div.tiles', {}, cpu, ram, tps, up), g), disk);
    invoke('server_disk', { id: x.id }).then(d => disk.textContent = `${t('disk')}: ${bytes(d.size)} · ${bytes(d.free)} ${t('free')}`).catch(() => disk.remove());
    srvDraw = () => { const l = hist[x.id] || [], p = live[x.id] && l.at(-1); g.set(l); cpu.set(ltr((p?.cpu || 0).toFixed(1) + '%'), p?.cpu); ram.set(ltr(p ? gigs(p.ram) : '0 MB'), p && p.ram / max * 100); tps.set(p?.tps != null ? p.tps.toFixed(1) : '-', p?.tps * 5 || 0); up.set(p ? p.uptime < 60 ? ltr(p.uptime + 's') : dur(p.uptime) : ltr('0s'), t('ss_' + (live[x.id]?.status || 'off'))); };
    srvDraw(); srvHook = srvDraw;
  },
  console(x, box) {
    TAB.logs(x, box); box.querySelector('.log').classList.add('short'); const past = hist['c' + x.id] ??= []; let at = past.length;
    const f = h('input.field', { placeholder: t('cmd_h'), 'aria-label': t('cmd_h'), maxLength: 2000, dir: 'ltr', autocomplete: 'off', spellcheck: false, onkeydown: e => { const d = { ArrowUp: -1, ArrowDown: 1 }[e.key]; if (!d) return; e.preventDefault(); at = Math.max(0, Math.min(past.length, at + d)); f.value = past[at] || ''; } }), go = h('button.btn.pri', { type: 'submit' }, icon('play'), h('span', {}, t('send')));
    box.append(h('form.row', { style: 'margin-top:10px', onsubmit: async e => { e.preventDefault(); const line = f.value.trim(); if (!line) return; if (await call('server_command', { id: x.id, line })) { past.push(line); at = past.length; f.value = ''; } } }, f, go));
    srvHook = () => f.disabled = go.disabled = !['starting', 'online'].includes(live[x.id]?.status); srvHook();
  },
  players(x, box) {
    let find = '', only = 'all', data = { players: [], banned_ips: [] }; const list = h('div'), tabs = h('div.ranges'), field = h('input.field', { placeholder: t('find'), 'aria-label': t('find'), oninput: e => { find = e.target.value; show(); } });
    const load = async () => { const r = await call('server_players', { id: x.id }); if (r && box.isConnected) { data = r; show(); } };
    const show = () => {
      const pass = { all: () => true, ops: p => p.op, banned: p => p.banned || p.ip_banned }, l = data.players.filter(p => pass[only](p) && p.name.toLowerCase().includes(find.toLowerCase()));
      tabs.replaceChildren(...[['all', 'user'], ['ops', 'star'], ['banned', 'ban']].map(([k, ic]) => h('button.row' + (k === only ? '.on' : ''), { 'aria-pressed': String(k === only), onclick() { only = k; show(); } }, icon(ic), t('pf_' + k), h('small', {}, data.players.filter(pass[k]).length))));
      list.replaceChildren(...[!l.length ? empty('user', t(data.players.length ? 'pl_zero' : 'pl_none'), data.players.length ? '' : t('pl_none_p')) : h('div.people', {}, l.map(p => { const items = playerItems(x, p, load); return h('div.person' + (p.online ? '.on' : ''), { oncontextmenu: e => contextMenu(e, p, playerItems(x, p, load)) },
        head(p), h('b.cut', { title: p.name }, ltr(p.name)), h('small.row.dim', { style: 'gap:6px' }, h('span.dot' + (p.online ? '.g' : '')), t(p.online ? 'online' : 'offline')), h('div.row.tags', {}, p.op && h('span.tag', {}, 'OP'), p.banned && h('span.tag.bad', {}, t('banned')), p.ip_banned && h('span.tag.bad', {}, t('ip_banned'))), h('div.row.pacts', {}, items.map(([l, ic, f, c]) => iconBtn(l, ic, f, c ? '.' + c : '')))); })),
        only !== 'ops' && data.banned_ips.length && h('div.box', { style: 'display:block;margin-top:12px' }, h('b', {}, t('banned_ips')), data.banned_ips.map(ip => h('div.row', { style: 'margin-top:8px' }, h('span.grow', {}, ltr(ip)), button(t('pardon_ip'), 'check', () => playerAct(x, 'pardon-ip', ip, load)))))].filter(Boolean));
      const c = $('.srvnav .count'); if (c) c.textContent = srvPeople(x);
    };
    box.append(h('div.bar', {}, tabs, h('div.search', {}, icon('search'), field), iconBtn(t('refresh'), 'refresh', load)), list); srvHook = load; load();
  },
  async settings(x, box) {
    const all = await call('server_props', { id: x.id }) || [], now = Object.fromEntries(all), fresh = all.length < 8, set = h('div.set', { style: 'margin-top:12px' }); box.append(set);
    const save = async (k, v) => { if (await call('server_props_save', { id: x.id, values: [[k, String(v)]] })) { now[k] = String(v); toast(t(live[x.id] ? 'srv_later' : 'saved')); await refresh(); srvHead(); return true; } };
    const input = (k, type, d) => {
      const v = now[k] ?? d ?? '';
      if (type === 'bool') { const b = h('button.sw', { role: 'switch', 'aria-checked': v, 'aria-label': k, async onclick() { const n = b.getAttribute('aria-checked') !== 'true'; if (await save(k, n)) b.setAttribute('aria-checked', n); } }); return b; }
      if (Array.isArray(type)) { const s = h('select.field', { 'aria-label': k, onchange: () => save(k, s.value) }, [...new Set([...type, v])].map(o => h('option', { value: o }, STR['o_' + o] ? t('o_' + o) : o))); s.value = v; return s; }
      const f = h('input.field', { value: v, 'aria-label': k, type: /password|secret/.test(k) ? 'password' : type === 'num' ? 'number' : 'text', onchange: async () => { if (!await save(k, f.value)) f.value = now[k] ?? d ?? ''; } }); return f;
    };
    const known = [['motd', 'text'], ['max-players', 'num', '20'], ['server-port', 'num', '25565'], ['gamemode', ['survival', 'creative', 'adventure', 'spectator'], 'survival'], ['difficulty', ['peaceful', 'easy', 'normal', 'hard'], 'easy'], ['hardcore', 'bool', 'false'], ['pvp', 'bool', 'true'], ['online-mode', 'bool', 'true'], ['allow-flight', 'bool', 'false'], ['enable-command-block', 'bool', 'false'], ['view-distance', 'num', '10'], ['spawn-protection', 'num', '16'], ['level-seed', 'text']].filter(k => fresh ? k[0] !== 'pvp' : k[0] in now), names = known.map(k => k[0]);
    set.append(line(t('name'), '', h('input.field', { value: x.name, maxLength: 60, 'aria-label': t('name'), onchange: async e => { if (await srvPatch(x, { name: e.target.value })) reload(); } })), line(t('srv_picture'), t('srv_picture_p'), button(t('picture'), 'image', () => pickIcon(x))), line(t('memory'), t('srv_mem_p'), memorySelect(x.memory_mb, srvAuto(), S.ram, async e => { if (await srvPatch(x, { memory_mb: +e.target.value })) { toast(t(live[x.id] ? 'srv_later' : 'saved')); await refresh(); } })),
      ...known.map(([k, type, d]) => line(t('pr_' + k), STR[`pr_${k}_p`] ? t(`pr_${k}_p`) : '', input(k, type, d))), h('details.box', { style: 'display:block' }, h('summary', {}, t('all_props')), fresh ? h('p.dim', {}, t('props_later')) : all.filter(p => !names.includes(p[0])).map(([k, v]) => h('div.row', { style: 'margin-top:8px' }, h('span.grow.cut', { dir: 'ltr', title: k }, k), input(k, v === 'true' || v === 'false' ? 'bool' : 'text')))));
  },
  host(x, box) {
    const pub = h('div.box.col'), addr = (a, note) => h('div.row', {}, h('div.addr.grow', {}, a), button(t('copy'), 'copy', () => copyText(a)), note);
    box.append(h('div.set.wide', { style: 'margin-top:12px' }, h('div.box.col', {}, h('b', {}, t('lan_t')), h('p.dim', {}, t('lan_p')), addr(`${S.ip}:${x.port}`)), pub)); let busy = false;
    const draw = async () => {
      const top = [h('b', {}, t('pub_t')), h('p.dim', {}, t('pub_p'))]; if (!playit) pub.replaceChildren(...top, h('p.dim', {}, t('loading')));
      const r = await call('playit_info'); if (r) playit = r; if (!box.isConnected || !playit) return; x = server(x.id) || x; const p = playit, mine = p.tunnels.find(u => u.port === String(x.port));
      if (p.claim) return pub.replaceChildren(...top, h('p.note', {}, t('claim_p')), addr(p.claim), h('div.row', {}, h('span.dim.grow', {}, t('claim_wait')), button(t('cancel'), null, async () => { await call('playit_cancel'); draw(); })));
      if (!p.linked) return pub.replaceChildren(...top, h('p.dim', {}, t('link_p')), h('div', {}, button(t('link'), 'link', async () => { if (await call('playit_link')) toast(t('linked')); draw(); }, '.pri')));
      const tun = async on => { busy = true; draw(); const r = await working(() => call('server_tunnel', { id: x.id, on })); busy = false; await refresh(); if (r && on) toast(t('pub_on')); srvHead(); draw(); };
      pub.replaceChildren(...[...top, p.error && h('p.note', {}, say(p.error)), x.tunnel && x.address ? addr(x.address) : null, mine?.off && h('p.err', {}, String(mine.off)), x.tunnel && h('p.dim', {}, t(live[x.id] ? 'pub_live' : 'pub_wait')),
        h('div.row', { style: 'flex-wrap:wrap' }, busy ? button(t('loading'), null, null, '', { disabled: true }) : x.tunnel ? button(t('pub_off'), 'x', async () => { if (await confirmBox(t('pub_off'), t('pub_off_p'), t('pub_off'))) tun(false); }, '.bad') : button(t('pub_get'), 'globe', () => tun(true), '.pri'), h('span.grow'), button('playit.gg', 'globe', () => call('open_link', { what: 'playit' })), button(t('unlink'), 'link', async () => { if (await confirmBox(t('unlink'), t('unlink_p'), t('unlink'))) { await call('playit_unlink'); await refresh(); srvHead(); draw(); } }))].filter(Boolean));
    };
    srvHook = draw; draw();
  },
};
function srvHead() { const x = server(), e = $('.srvhero'); if (x && e) e.replaceChildren(srvHero(x)); }

/** Called by app.js, which loads later and owns `listen`. */
function srvListen() {
  (async function loop() { await measure().catch(console.error); setTimeout(loop, 2000); })();
  listen('server', async ({ payload: p }) => {
    if (p.status === 'stopped') { delete live[p.id]; delete prog[p.id]; delete hist[p.id]; if (p.code) toast(`${server(p.id)?.name || ''}: ${t('srv_crashed')}`, true); await refresh(); } else { live[p.id] = p; if (p.status !== 'preparing') delete prog[p.id]; }
    if (page === 'servers') render(); else if (page === 'server' && srv === p.id) { srvHead(); srvHook?.(); }
  });
  listen('playit', ({ payload: p }) => { if (p?.error) toast(say(p.error), true); if (page === 'server' && srvTab === 'host') srvHook?.(); });
  listen('closing', () => { if ($('dialog.closing')) return; modal(close => h('div.in', {}, h('h2', {}, t('closing_t')), h('p.dim', {}, t('closing_p')), h('div.end', {}, button(t('cancel'), null, close), button(t('closing_yes'), 'stop', e => { e.currentTarget.disabled = true; e.currentTarget.lastChild.textContent = t('ss_stopping'); invoke('server_quit'); }, '.stop')))).classList.add('closing'); });
}
