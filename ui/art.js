// Original pixel landscapes, one per instance, so cards look good before a picture is chosen.
const SCENES = [
  ['#1b2a63','#e8795a','#ffd08a','#284a3a','#173026','#0d1f1c','#2c4f86'], ['#1a0b3a','#5a1f9c','#c65bff','#35205e','#22123f','#140a28','#3a1c6e'],
  ['#2f78d8','#8cc4f5','#f4fbff','#b9d3ea','#7ea4c8','#3f648c','#5d97cf'], ['#0a1840','#14509c','#5fd0ff','#17406e','#0e2a4e','#081a34','#0f3c78'],
  ['#2a0d14','#a3301c','#ffb03a','#5a1d1e','#3a1216','#22090d','#c2461c'], ['#0f3a52','#38a08a','#ffe9a0','#2b6b45','#1b4a33','#0f2f24','#1f7a86'],
];
const artCache = new Map();
function art(seed) {
  if (artCache.has(seed)) return artCache.get(seed);
  let n = 2166136261; for (const c of seed) n = Math.imul(n ^ c.charCodeAt(0), 16777619);
  const rnd = () => ((n = Math.imul(n ^ (n >>> 15), 2246822519) + 0x9e3779b9 | 0) >>> 0) / 4294967296;
  const W = 80, H = 44, c = Object.assign(document.createElement('canvas'), { width: W * 8, height: H * 8 }), g = c.getContext('2d');
  g.scale(8, 8); const p = SCENES[Math.floor(rnd() * SCENES.length)], water = 34;
  const sky = g.createLinearGradient(0, 0, 0, water); sky.addColorStop(0, p[0]); sky.addColorStop(1, p[1]);
  g.fillStyle = sky; g.fillRect(0, 0, W, H);
  const sx = 14 + rnd() * 50 | 0, sy = 9 + rnd() * 9 | 0;
  g.fillStyle = p[2]; g.globalAlpha = .22; g.fillRect(sx - 3, sy - 3, 13, 13); g.globalAlpha = 1; g.fillRect(sx, sy, 7, 7);
  g.fillStyle = '#fff'; g.globalAlpha = .3; for (let i = 0; i < 4; i++) g.fillRect(rnd() * W | 0, 3 + rnd() * 12 | 0, 8 + rnd() * 9 | 0, 1); g.globalAlpha = 1;
  for (let l = 0; l < 3; l++) {
    let y = 19 + l * 5; g.fillStyle = p[3 + l];
    for (let x = 0; x < W; x += 2) {
      if (rnd() < .45) y += rnd() < .5 ? -1 : 1; y = Math.max(14 + l * 5, Math.min(27 + l * 3, y));
      g.fillRect(x, y, 2, water - y);
      if (l && rnd() < .09) { g.fillRect(x, y - 5, 1, 5); g.fillRect(x - 2, y - 8, 5, 4); g.fillRect(x - 1, y - 9, 3, 1); }
    }
  }
  g.fillStyle = p[6]; g.fillRect(0, water, W, H - water);
  g.fillStyle = p[2]; g.globalAlpha = .4; for (let y = water; y < H; y += 2) g.fillRect(sx - 1 + rnd() * 4 | 0, y, 5, 1);
  const url = c.toDataURL(); artCache.set(seed, url); return url;
}
