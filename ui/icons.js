// The instance icons. Blocks, items and mobs are drawn in 3D from the textures of the Minecraft copy on this PC (Mojang's files are never shipped).
// Until a version is downloaded, and for the mod loader logos, the pictures made by brand/icons.py in icons/ are shown.
const TEX = {
  grass_side: 'block/grass_block_side blocks/grass_side', grass_over: 'block/grass_block_side_overlay blocks/grass_side_overlay', grass_top: 'block/grass_block_top blocks/grass_top', dirt: 'block/dirt blocks/dirt', stone: 'block/stone blocks/stone',
  planks: 'block/oak_planks blocks/planks_oak', brick: 'block/bricks blocks/brick', obsidian: 'block/obsidian blocks/obsidian', tnt_side: 'block/tnt_side blocks/tnt_side', tnt_top: 'block/tnt_top blocks/tnt_top', bookshelf: 'block/bookshelf blocks/bookshelf',
  craft_front: 'block/crafting_table_front blocks/crafting_table_front', craft_side: 'block/crafting_table_side blocks/crafting_table_side', craft_top: 'block/crafting_table_top blocks/crafting_table_top', furnace_front: 'block/furnace_front_on blocks/furnace_front_on', furnace_side: 'block/furnace_side blocks/furnace_side', furnace_top: 'block/furnace_top blocks/furnace_top',
  jack: 'block/jack_o_lantern blocks/pumpkin_face_on', pumpkin_side: 'block/pumpkin_side blocks/pumpkin_side', pumpkin_top: 'block/pumpkin_top blocks/pumpkin_top', portal: 'block/nether_portal blocks/portal', lava: 'block/lava_still blocks/lava_still', ice: 'block/ice blocks/ice',
  iron: 'block/iron_block blocks/iron_block', gold: 'block/gold_block blocks/gold_block', diamond: 'block/diamond_block blocks/diamond_block', emerald: 'block/emerald_block blocks/emerald_block', netherite: 'block/netherite_block',
  iron_ingot: 'item/iron_ingot items/iron_ingot', gold_ingot: 'item/gold_ingot items/gold_ingot', netherite_ingot: 'item/netherite_ingot', diamond_gem: 'item/diamond items/diamond', emerald_gem: 'item/emerald items/emerald', redstone: 'item/redstone items/redstone_dust', lapis: 'item/lapis_lazuli', coal: 'item/coal items/coal', apple: 'item/apple items/apple', golden_apple: 'item/golden_apple items/apple_golden', totem: 'item/totem_of_undying items/totem',
  sword: 'item/diamond_sword items/diamond_sword', pickaxe: 'item/diamond_pickaxe items/diamond_pickaxe', meat: 'item/cooked_beef items/beef_cooked', enderpearl: 'item/ender_pearl items/ender_pearl', netherstar: 'item/nether_star items/nether_star', heart: 'gui/sprites/hud/heart/full', heart_box: 'gui/sprites/hud/heart/container',
  creeper: 'entity/creeper/creeper', enderman: 'entity/enderman/enderman', enderman_eyes: 'entity/enderman/enderman_eyes', wither: 'entity/wither/wither', witherskull: 'entity/skeleton/wither_skeleton', dragon: 'entity/enderdragon/dragon', dragon_eyes: 'entity/enderdragon/dragon_eyes', steve: 'entity/player/wide/steve entity/steve', zombie: 'entity/zombie/zombie', skeleton: 'entity/skeleton/skeleton', spider: 'entity/spider/spider', spider_eyes: 'entity/spider/spider_eyes entity/spider_eyes', slime: 'entity/slime/slime',
  pig: 'entity/pig/pig_temperate entity/pig/temperate_pig entity/pig/pig', cow: 'entity/cow/cow_temperate entity/cow/temperate_cow entity/cow/cow', sheep: 'entity/sheep/sheep', wool: 'entity/sheep/sheep_wool entity/sheep/sheep_fur', chicken: 'entity/chicken/chicken_temperate entity/chicken/temperate_chicken entity/chicken', fox: 'entity/fox/fox', wolf: 'entity/wolf/wolf', villager: 'entity/villager/villager', bee: 'entity/bee/bee',
  chest: 'entity/chest/normal', chest_new: 'entity/chest/normal_left', // only games with this second file have the chest layout used below
};
// Sizes as in the game: x to the viewer's right, y down, z away from the viewer. box = [x, y, z, width, height, depth, u, v, grow]
const mob = (t, ...boxes) => ({ boxes: boxes.map(b => [t, ...b]), yaw: 30, tilt: 22, light: [1, .7, .92] });
const more = (m, t, ...boxes) => ({ ...m, boxes: [...m.boxes, ...boxes.map(b => [t, ...b])] });
const cube = (front, side = front, top = side) => ({ faces: block(-8, -16, -8, 16, 16, 16, front, side, top), yaw: 45, tilt: 30, light: [.84, .62, 1] });
const item = (...t) => ({ item: t, yaw: 24, tilt: 14, light: [1, .62, .85] });
/** The three faces that can be seen, each: texture, corner, direction of u, direction of v, u, v, width, height, which light. */
const sides = (x, y, z, w, h, d, f, r, t) => [[f[0], [x, y, z], [w, 0, 0], [0, h, 0], ...f.slice(1), 0], [r[0], [x + w, y, z], [0, 0, d], [0, h, 0], ...r.slice(1), 1], [t[0], [x, y, z + d], [w, 0, 0], [0, 0, -d], ...t.slice(1), 2]];
const block = (x, y, z, w, h, d, f, r, t) => sides(x, y, z, w, h, d, [f, 0, 0, w, h], [r, 0, 0, d, h], [t, 0, 0, w, d]);
const HEAD = [-4, -8, -4, 8, 8, 8, 0, 0];
const chestBox = (x, y, z, w, h, d, u, v) => sides(x, y, z, w, h, d, ['chest', u + 2 * d + 2 * w, v + d + h, -w, -h], ['chest', u + 2 * d + w, v + d + h, -d, -h], ['chest', u + d + w, v, w, d]);
const MODEL = {
  grass: cube('grass_side', 'grass_side', 'grass_top'), creeper: mob('creeper', HEAD),
  bee: { ...mob('bee', [-3.5, -4, -5, 7, 7, 10, 0, 0], [1.5, -4, -8, 1, 2, 3, 2, 0], [-2.5, -4, -8, 1, 2, 3, 2, 3], [-3.5, 3, -2, 7, 2, 0, 26, 1], [-3.5, 3, 0, 7, 2, 0, 26, 3], [-3.5, 3, 2, 7, 2, 0, 26, 5], [-8.5, -4.1, -3, 9, 0, 6, 0, 18], [-.5, -4.1, -3, 9, 0, 6, 0, 18, 0, 1]), zoom: 1.35 }, // the edges of its wing pictures are empty
  enderman: more(mob('enderman', HEAD), 'enderman_eyes', [...HEAD, .02]),
  wither: mob('wither', [-4, -4, -4, 8, 8, 8, 0, 0], [-12, 0, -4, 6, 6, 6, 32, 0], [6, 0, -4, 6, 6, 6, 32, 0], [-10, 3.9, -.5, 20, 3, 3, 0, 16], [-2, 6.9, -.5, 3, 10, 3, 0, 22], [-6, 8.4, 0, 11, 2, 2, 24, 22], [-6, 10.9, 0, 11, 2, 2, 24, 22], [-6, 13.4, 0, 11, 2, 2, 24, 22]),
  witherskull: mob('witherskull', HEAD),
  dragon: more(mob('dragon', [-6, -1, -24, 12, 5, 16, 176, 44], [-8, -8, -10, 16, 16, 16, 112, 30], [-5, -12, -4, 2, 4, 6, 0, 0], [3, -12, -4, 2, 4, 6, 0, 0], [-5, -3, -22, 2, 2, 4, 112, 0], [3, -3, -22, 2, 2, 4, 112, 0], [-6, 4, -24, 12, 4, 16, 176, 65]), 'dragon_eyes', [-8, -8, -10, 16, 16, 16, 112, 30, .02]),
  herobrine: mob('herobrine', HEAD), player: mob('steve', HEAD, [...HEAD.slice(0, 6), 32, 0, .5]), zombie: mob('zombie', HEAD), skeleton: mob('skeleton', HEAD), spider: more(mob('spider', [-4, -4, -8, 8, 8, 8, 32, 4]), 'spider_eyes', [-4, -4, -8, 8, 8, 8, 32, 4, .02]),
  slime: mob('slime', [-3, 17, -3, 6, 6, 6, 0, 16], [-3.25, 18, -3.5, 2, 2, 2, 32, 0], [1.25, 18, -3.5, 2, 2, 2, 32, 4], [0, 21, -3.5, 1, 1, 1, 32, 8], [-4, 16, -4, 8, 8, 8, 0, 0]),
  pig: mob('pig', [-4, -4, -8, 8, 8, 8, 0, 0], [-2, 0, -9, 4, 3, 1, 16, 16]), cow: mob('cow', [-4, -4, -6, 8, 8, 6, 0, 0], [-3, 1, -7, 6, 3, 1, 1, 33], [-5, -5, -5, 1, 3, 1, 22, 0], [4, -5, -5, 1, 3, 1, 22, 0]),
  sheep: more(mob('sheep', [-3, -4, -6, 6, 6, 8, 0, 0]), 'wool', [-3, -4, -4, 6, 6, 6, 0, 0, .6]), chicken: mob('chicken', [-2, -6, -2, 4, 6, 3, 0, 0], [-2, -4, -4, 4, 2, 2, 14, 0], [-1, -2, -3, 2, 2, 2, 14, 4]),
  fox: mob('fox', [-3, -2, -5, 8, 6, 6, 1, 5], [-3, -4, -4, 2, 2, 1, 8, 1], [3, -4, -4, 2, 2, 1, 15, 1], [-1, 2, -8, 4, 2, 3, 6, 18]), wolf: mob('wolf', [-2, -3, -2, 6, 6, 4, 0, 0], [-2, -5, 0, 2, 2, 1, 16, 14], [2, -5, 0, 2, 2, 1, 16, 14], [-.5, 0, -5, 3, 3, 4, 0, 10]), villager: mob('villager', [-4, -10, -4, 8, 10, 8, 0, 0], [-1, -3, -6, 2, 4, 2, 24, 0]),
  dirt: cube('dirt'), stone: cube('stone'), planks: cube('planks'), brick: cube('brick'), obsidian: cube('obsidian'), tnt: cube('tnt_side', 'tnt_side', 'tnt_top'), bookshelf: cube('bookshelf', 'bookshelf', 'planks'), crafting: cube('craft_front', 'craft_side', 'craft_top'), furnace: cube('furnace_front', 'furnace_side', 'furnace_top'),
  chest: { needs: 'chest_new', faces: [...chestBox(-7, -10, -7, 14, 10, 14, 0, 19), ...chestBox(-7, -14, -7, 14, 5, 14, 0, 0), ...chestBox(-1, -11, -8, 2, 4, 1, 0, 0)], yaw: 45, tilt: 30, light: [.84, .62, 1] },
  pumpkin: cube('jack', 'pumpkin_side', 'pumpkin_top'),
  portal: { faces: [[-32, 0], [16, 0], [-32, 64], [16, 64], [-16, 0], [0, 0], [-32, 16], [16, 16], [-32, 32], [16, 32], [-32, 48], [16, 48], [-16, 64], [0, 64]].flatMap(([x, y]) => block(x, y, -8, 16, 16, 16, 'obsidian', 'obsidian', 'obsidian')).concat([[-16, 16], [0, 16], [-16, 32], [0, 32], [-16, 48], [0, 48]].map(([x, y]) => block(x, y, -2, 16, 16, 4, 'portal', 'portal', 'portal')[0])), yaw: 32, tilt: 18, light: [.95, .62, 1] },
  lava: cube('lava'), ice: cube('ice'), iron: cube('iron'), gold: cube('gold'), diamond: cube('diamond'), emerald: cube('emerald'), netherite: cube('netherite'),
  ...Object.fromEntries('iron_ingot gold_ingot diamond_gem emerald_gem netherite_ingot redstone lapis coal apple golden_apple totem sword pickaxe meat enderpearl netherstar'.split(' ').map(k => [k, item(k)])), heart: item('heart_box', 'heart'),
};
const SHIPPED = 'grass creeper bee enderman wither witherskull dragon herobrine player zombie skeleton spider slime pig cow sheep chicken fox wolf villager dirt stone planks brick obsidian tnt bookshelf crafting furnace chest pumpkin portal lava ice iron gold diamond emerald netherite sword pickaxe heart meat enderpearl netherstar fabric forge neoforge quilt modrinth curseforge'.split(' ');
let gameTex = null; const iconCache = {};
const builtins = () => [...new Set([...Object.keys(MODEL).filter(k => SHIPPED.includes(k) || drawIcon(k)), ...SHIPPED, 'abn'])];
/** Names from older versions and unknown ones show the grass block. */
const builtinIcon = name => name === 'abn' ? 'logo.svg' : MODEL[name] && drawIcon(name) || (SHIPPED.includes(name) ? `icons/${name}.webp` : builtinIcon('grass'));

/** Reading the game file takes a moment, so the last result is kept for the next start. Says whether the pictures changed. */
async function loadGameTextures(kept) {
  if (kept) { if (localStorage.tex) await useTextures(JSON.parse(localStorage.tex)); return !!gameTex; }
  const got = await invoke('game_textures', { want: Object.fromEntries(Object.entries(TEX).map(([k, v]) => [k, v.split(' ')])) }), text = JSON.stringify(Object.entries(got).sort()); if (!Object.keys(got).length || gameTex && text === localStorage.tex) return false;
  await useTextures(JSON.parse(text)); try { localStorage.tex = text; } catch { /* full: read again next time */ } return true;
}
async function useTextures(list) {
  const all = {};
  await Promise.all(list.map(async ([k, b64]) => { const m = new Image(); m.src = 'data:image/png;base64,' + b64; await m.decode(); const c = Object.assign(document.createElement('canvas'), { width: m.width, height: m.height }), g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(m, 0, 0); all[k] = g.getImageData(0, 0, m.width, m.height); }));
  const tint = t => { for (let i = 0; i < t?.data.length; i += 4) [145, 189, 89].forEach((c, k) => t.data[i + k] = t.data[i + k] * c / 255); }; // grass is grey in the files; this is the green of the plains
  tint(all.grass_top); tint(all.grass_over);
  if (all.grass_over && all.grass_side) for (let i = 0, a = all.grass_side.data, b = all.grass_over.data; i < a.length; i += 4) if (b[i + 3]) a.set(b.subarray(i, i + 4), i);
  if (all.steve) { const s = all.steve, c = all.herobrine = new ImageData(new Uint8ClampedArray(s.data), s.width, s.height); for (const x of [9, 10, 13, 14]) c.data.set([255, 255, 255, 255], (12 * s.width + x) * 4); }
  gameTex = all; for (const k in iconCache) delete iconCache[k];
}
/** Draws one icon with a depth buffer. Returns '' when the game on this PC does not have its textures. */
function drawIcon(name) {
  if (!gameTex) return ''; if (name in iconCache) return iconCache[name];
  const m = MODEL[name], faces = [...m.faces || []];
  for (const [t, x, y, z, w, h, d, u, v, g = 0, flip] of m.boxes || []) faces.push(...sides(x - g, y - g, z - g, w + 2 * g, h + 2 * g, d + 2 * g, [t, u + d, v + d, w, h], [t, u + d + w, v + d, d, h], flip ? [t, u + d + w, v, -w, d] : [t, u + d, v, w, d]));
  for (const [layer, t] of (m.item || []).entries()) {
    const p = gameTex[t]; if (!p) return iconCache[name] = '';
    const n = p.width, solid = (x, y) => x >= 0 && y >= 0 && x < n && y < n && p.data[(y * n + x) * 4 + 3] > 20;
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) if (solid(x, y)) { const px = [t, x, y, 1, 1], f = sides(x, y, -layer * .1, 1, 1, n / 11 + layer * .2, px, px, px); faces.push(f[0]); if (!solid(x + 1, y)) faces.push(f[1]); if (!solid(x, y - 1)) faces.push(f[2]); }
  }
  if (m.needs && !gameTex[m.needs] || faces.some(f => !gameTex[f[0]] && !f[0].endsWith('_eyes'))) return iconCache[name] = '';
  const N = 176, a = m.yaw * Math.PI / 180, e = m.tilt * Math.PI / 180, [sa, ca, se, ce] = [Math.sin(a), Math.cos(a), Math.sin(e), Math.cos(e)];
  const at = ([x, y, z]) => [x * ca + z * sa, x * sa * se + y * ce - z * ca * se, x * sa * ce - y * se - z * ca * ce]; // right, down, towards the viewer
  const P = faces.map(f => [at(f[1]), at(f[2]), at(f[3])]), xs = [], ys = [];
  P.forEach(([o, u, v]) => { for (const [i, j] of [[0, 0], [1, 0], [0, 1], [1, 1]]) { xs.push(o[0] + u[0] * i + v[0] * j); ys.push(o[1] + u[1] * i + v[1] * j); } });
  const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys), k = (N - 8) * (m.zoom || 1) / Math.max(x1 - x0, y1 - y0), ox = (N - (x1 - x0) * k) / 2 - x0 * k, oy = (N - (y1 - y0) * k) / 2 - y0 * k;
  const out = new ImageData(N, N), D = out.data, depth = new Float32Array(N * N).fill(-1e9);
  faces.forEach(([t, , , , u0, v0, w, h, side], i) => {
    const tex = gameTex[t]; if (!tex) return;
    const [o, u, v] = P[i], q = (u[0] * v[1] - u[1] * v[0]) * k; if (Math.abs(q) < 1e-6) return;
    const X = [o[0], o[0] + u[0], o[0] + v[0], o[0] + u[0] + v[0]].map(c => c * k + ox), Y = [o[1], o[1] + u[1], o[1] + v[1], o[1] + u[1] + v[1]].map(c => c * k + oy), L = m.light[side];
    for (let y = Math.max(0, Math.floor(Math.min(...Y))); y < Math.min(N, Math.max(...Y)); y++) for (let x = Math.max(0, Math.floor(Math.min(...X))); x < Math.min(N, Math.max(...X)); x++) {
      const dx = x + .5 - ox - o[0] * k, dy = y + .5 - oy - o[1] * k, s = (dx * v[1] - dy * v[0]) / q, r = (dy * u[0] - dx * u[1]) / q; if (s < 0 || r < 0 || s >= 1 || r >= 1) continue;
      const tx = Math.floor(u0 + s * w), ty = Math.floor(v0 + r * h); if (tx < 0 || ty < 0 || tx >= tex.width || ty >= tex.height) continue;
      const c = (ty * tex.width + tx) * 4, al = tex.data[c + 3] / 255, z = o[2] + u[2] * s + v[2] * r, p = y * N + x; if (al < .08 || z < depth[p]) continue;
      const under = D[p * 4 + 3] / 255 * (1 - al), sum = al + under; for (let b = 0; b < 3; b++) D[p * 4 + b] = (tex.data[c + b] * L * al + D[p * 4 + b] * under) / sum;
      D[p * 4 + 3] = sum * 255; if (al > .98) depth[p] = z;
    }
  });
  const c = Object.assign(document.createElement('canvas'), { width: N, height: N }); c.getContext('2d').putImageData(out, 0, 0); return iconCache[name] = c.toDataURL();
}
