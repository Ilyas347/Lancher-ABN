// A small WebGL player model. Draws only when something changes, or at 30 fps while it moves.
const PARTS = [ // x, y, z, w, h, d, u, v, layer u, layer v: head, body, right arm, left arm, right leg, left leg
  [-4, 24, -4, 8, 8, 8, 0, 0, 32, 0], [-4, 12, -2, 8, 12, 4, 16, 16, 16, 32], [-8, 12, -2, 4, 12, 4, 40, 16, 40, 32],
  [4, 12, -2, 4, 12, 4, 32, 48, 48, 48], [-3.9, 0, -2, 4, 12, 4, 0, 16, 0, 32], [-.1, 0, -2, 4, 12, 4, 16, 48, 0, 48],
];
const PIVOT = [[0, 24, 0], [0, 24, 0], [-5, 22, 0], [5, 22, 0], [-1.9, 12, 0], [1.9, 12, 0]];
function loadSkin(url) {
  return new Promise((ok, no) => {
    const i = new Image(); i.onerror = no; i.src = url;
    i.onload = () => {
      const c = Object.assign(document.createElement('canvas'), { width: 64, height: 64 }), g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(i, 0, 0);
      if (i.height === 32) for (const [sx, sy, dx, dy] of [[40, 16, 32, 48], [0, 16, 16, 48]]) // old skins mirror the right limbs
        for (const [x, y, w, h, to] of [[4, 0, 4, 4, 4], [8, 0, 4, 4, 8], [0, 4, 4, 12, 8], [4, 4, 4, 12, 4], [8, 4, 4, 12, 0], [12, 4, 4, 12, 12]]) { g.save(); g.translate(dx + to + w, dy + y); g.scale(-1, 1); g.drawImage(i, sx + x, sy + y, w, h, 0, 0, w, h); g.restore(); }
      if (i.height === 32) { const d = g.getImageData(32, 0, 32, 16).data; let solid = true; for (let n = 3; n < d.length; n += 4) if (d[n] < 128) { solid = false; break; } if (solid) g.clearRect(32, 0, 32, 16); } // like the game: a hat without holes is an old filled background
      c.slim = i.height === 64 && g.getImageData(54, 20, 1, 1).data[3] === 0; ok(c);
    };
  });
}
/** ABN's own default player. */
let defaultSkinUrl;
function defaultSkin() {
  if (defaultSkinUrl) return defaultSkinUrl;
  const c = Object.assign(document.createElement('canvas'), { width: 64, height: 64 }), g = c.getContext('2d'), f = (col, x, y, w, h) => { g.fillStyle = col; g.fillRect(x, y, w, h); };
  const skin = '#d9a27c', hair = '#2a1c16', blue = '#1674ee', dark = '#0b3f94', navy = '#15223f', shoe = '#e8eef9';
  f(skin, 0, 8, 32, 8); f(hair, 8, 0, 8, 8); f(skin, 16, 0, 8, 8); f(hair, 0, 8, 8, 5); f(hair, 16, 8, 8, 5); f(hair, 24, 8, 8, 7); f(hair, 8, 8, 8, 2); f(hair, 8, 10, 1, 1); f(hair, 14, 10, 2, 1);
  f('#fff', 9, 12, 1, 1); f('#1c62d8', 10, 12, 1, 1); f('#1c62d8', 13, 12, 1, 1); f('#fff', 14, 12, 1, 1); f('#a86f52', 11, 14, 2, 1);
  f(blue, 16, 16, 24, 16); f(dark, 16, 30, 24, 2); f(dark, 23, 20, 2, 2); f('#dff0ff', 23, 23, 2, 1); f('#dff0ff', 22, 24, 1, 4); f('#dff0ff', 25, 24, 1, 4); f('#dff0ff', 23, 25, 2, 1);
  for (const [x, y] of [[40, 16], [32, 48]]) { f(blue, x, y, 16, 13); f(dark, x, y + 11, 16, 2); f(skin, x, y + 13, 16, 3); f(skin, x + 8, y, 4, 4); }
  for (const [x, y] of [[0, 16], [16, 48]]) { f(navy, x, y, 16, 13); f(shoe, x, y + 13, 16, 3); f('#8fa3c7', x, y + 15, 16, 1); f('#8fa3c7', x + 8, y, 4, 4); }
  return defaultSkinUrl = c.toDataURL();
}
function skinFront(img, headOnly) {
  const c = Object.assign(document.createElement('canvas'), { width: headOnly ? 8 : 16, height: headOnly ? 8 : 32 }), g = c.getContext('2d'), a = img.slim ? 3 : 4;
  const d = (x, y, w, h, X, Y) => g.drawImage(img, x, y, w, h, X, Y, w, h);
  if (headOnly) { d(8, 8, 8, 8, 0, 0); d(40, 8, 8, 8, 0, 0); return c.toDataURL(); }
  for (const o of [0, 1]) { d(8 + o * 32, 8, 8, 8, 4, 0); d(20, 20 + o * 16, 8, 12, 4, 8); d(44, 20 + o * 16, a, 12, 4 - a, 8); d(o ? 52 : 36, 52, a, 12, 12, 8); d(4, 20 + o * 16, 4, 12, 4, 20); d(o ? 4 : 20, 52, 4, 12, 8, 20); }
  return c.toDataURL();
}
const VERT = `attribute vec3 p;attribute vec3 n;attribute vec2 u;attribute float b;uniform mat4 bone[6];uniform vec4 view;uniform vec2 lens;varying vec2 v;varying vec3 l;
void main(){mat4 m=bone[int(b+.5)];vec4 w=m*vec4(p,1.);vec3 N=mat3(m[0].xyz,m[1].xyz,m[2].xyz)*n;
vec3 q=vec3(w.x*view.y+w.z*view.x,w.y-16.3,w.z*view.y-w.x*view.x);N=vec3(N.x*view.y+N.z*view.x,N.y,N.z*view.y-N.x*view.x);
float Y=q.y*view.w-q.z*view.z,Z=q.z*view.w+q.y*view.z,d=70.-Z;gl_Position=vec4(q.x*lens.x,Y*lens.y,(d-60.)*.8,d);v=u;
float key=max(dot(N,normalize(vec3(-.45,.65,.8))),0.),rim=max(dot(N,normalize(vec3(.95,.1,-.12))),0.),up=max(.35-N.y*.65,0.)*clamp(1.-w.y/20.,0.,1.);
l=vec3(.36,.41,.52)+key*vec3(.68,.64,.58)+rim*vec3(.05,.3,.62)+up*vec3(.02,.3,.62);}`;
const FRAG = 'precision mediump float;uniform sampler2D s;varying vec2 v;varying vec3 l;void main(){vec4 c=texture2D(s,v);if(c.a<.5)discard;gl_FragColor=vec4(c.rgb*l,1.);}';
class SkinView {
  /** motion: 'idle', 'walk' or 'still' */
  constructor(canvas, motion) {
    this.c = canvas; this.motion = motion; this.yaw = SkinView.yaw ?? -.45; this.mix = motion === 'walk' ? 1 : 0;
    const gl = this.gl = canvas.getContext('webgl', { alpha: true, antialias: true, premultipliedAlpha: false }); if (!gl) return;
    const sh = (t, src) => { const s = gl.createShader(t); gl.shaderSource(s, src); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(s)); return s; }, p = gl.createProgram();
    gl.attachShader(p, sh(gl.VERTEX_SHADER, VERT)); gl.attachShader(p, sh(gl.FRAGMENT_SHADER, FRAG));
    gl.linkProgram(p); gl.useProgram(p); gl.enable(gl.DEPTH_TEST); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    for (const [n, k, o] of [['p', 3, 0], ['n', 3, 12], ['u', 2, 24], ['b', 1, 32]]) { const l = gl.getAttribLocation(p, n); gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, k, gl.FLOAT, false, 36, o); }
    this.at = Object.fromEntries(['bone', 'view', 'lens'].map(n => [n, gl.getUniformLocation(p, n)]));
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture()); for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.NEAREST);
    for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE);
    let x = null; canvas.onpointerdown = e => { x = e.clientX; canvas.setPointerCapture(e.pointerId); }; canvas.onpointermove = e => { if (x === null) return; this.turn((e.clientX - x) * .012); x = e.clientX; }; canvas.onpointerup = canvas.onpointercancel = () => x = null;
    this.ro = new ResizeObserver(() => this.draw()); this.ro.observe(canvas);
  }
  turn(d) { this.yaw += d; SkinView.yaw = this.yaw; this.draw(); }
  face() { this.yaw = -.45; this.turn(0); }
  skin(img) {
    const gl = this.gl; if (!gl || this.dead) return; this.img = img; gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
    const out = [];
    PARTS.forEach(([x0, y0, z0, w0, h, d, u, v, lu, lv], i) => {
      const thin = img.slim && (i === 2 || i === 3), w = thin ? 3 : w0, bx = thin && i === 2 ? x0 + 1 : x0, [px, py, pz] = PIVOT[i];
      for (const [U, V, g] of [[u, v, i > 3 ? -i * .003 : 0], [lu, lv, i ? .27 - i * .006 : .5]]) {
        const X = [bx - g - px, bx + w + g - px], Y = [y0 - g - py, y0 + h + g - py], Z = [z0 - g - pz, z0 + d + g - pz];
        const quad = (n, q, tu, tv, tw, th) => { const e = .02, uv = [[tu + e, tv + e], [tu + tw - e, tv + e], [tu + tw - e, tv + th - e], [tu + e, tv + th - e]]; for (const k of [0, 1, 2, 0, 2, 3]) out.push(X[q[k][0]], Y[q[k][1]], Z[q[k][2]], ...n, uv[k][0] / 64, uv[k][1] / 64, i); };
        quad([0, 0, 1], [[0, 1, 1], [1, 1, 1], [1, 0, 1], [0, 0, 1]], U + d, V + d, w, h); quad([0, 0, -1], [[1, 1, 0], [0, 1, 0], [0, 0, 0], [1, 0, 0]], U + 2 * d + w, V + d, w, h);
        quad([-1, 0, 0], [[0, 1, 0], [0, 1, 1], [0, 0, 1], [0, 0, 0]], U, V + d, d, h); quad([1, 0, 0], [[1, 1, 1], [1, 1, 0], [1, 0, 0], [1, 0, 1]], U + d + w, V + d, d, h);
        quad([0, 1, 0], [[0, 1, 0], [1, 1, 0], [1, 1, 1], [0, 1, 1]], U + d, V, w, d); quad([0, -1, 0], [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]], U + d + w, V, w, d);
      }
    });
    this.n = out.length / 9; gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(out), gl.STATIC_DRAW); this.draw(); this.loop();
  }
  loop() {
    clearTimeout(this.timer); if (this.motion === 'still' || this.dead) return;
    this.timer = setTimeout(() => { if (!document.hidden) { const to = this.motion === 'walk' ? 1 : 0; this.mix += Math.max(-.12, Math.min(.12, to - this.mix)); this.draw(); } this.loop(); }, document.hidden ? 500 : 33);
  }
  move(m) { if (m === this.motion) return; this.motion = m; this.draw(); this.loop(); }
  dispose() { this.dead = true; clearTimeout(this.timer); this.ro?.disconnect(); this.gl?.getExtension('WEBGL_lose_context')?.loseContext(); }
  /** Position and rotation of every part now, as column-major matrices. */
  pose() {
    const now = this.motion === 'still' ? 0 : performance.now() / 1000, sample = m => { const f = now * m.fps, a = m.frames[Math.floor(f) % m.frames.length], b = m.frames[(Math.floor(f) + 1) % m.frames.length]; return a.map((x, i) => x + (b[i] - x) * (f % 1)); };
    let v = this.mix < 1 ? sample(MOTION.idle) : null; if (this.mix > 0) { const w = sample(MOTION.walk); v = v ? v.map((x, i) => x + (w[i] - x) * this.mix) : w; }
    const out = [];
    for (let i = 0; i < 6; i++) {
      let [x, y, z, a, b, c, d] = v.slice(i * 7, i * 7 + 7); const k = 1 / Math.hypot(a, b, c, d); a *= k; b *= k; c *= k; d *= k;
      out.push(1 - 2 * (b * b + c * c), 2 * (a * b + c * d), 2 * (a * c - b * d), 0, 2 * (a * b - c * d), 1 - 2 * (a * a + c * c), 2 * (b * c + a * d), 0, 2 * (a * c + b * d), 2 * (b * c - a * d), 1 - 2 * (a * a + b * b), 0, x / 1000, y / 1000, z / 1000, 1);
    }
    return out;
  }
  draw() {
    const { gl, c, img } = this; if (!gl || !img || this.dead || !(c.clientWidth || this.size)) return;
    const dpr = Math.min(devicePixelRatio, 2), [W, H] = this.size || [c.clientWidth * dpr | 0, c.clientHeight * dpr | 0]; if (c.width !== W || c.height !== H) { c.width = W; c.height = H; }
    gl.viewport(0, 0, W, H); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.uniformMatrix4fv(this.at.bone, false, this.pose()); gl.uniform4f(this.at.view, Math.sin(this.yaw), Math.cos(this.yaw), Math.sin(.2), Math.cos(.2)); gl.uniform2f(this.at.lens, 3.75 * H / W, 3.75);
    gl.drawArrays(gl.TRIANGLES, 0, this.n);
  }
}
/** A still 3D picture of a skin, for the Skins page. All pictures share one hidden canvas. */
let poser;
function skinPose(img) {
  if (!poser) { poser = new SkinView(document.createElement('canvas'), 'still'); poser.size = [260, 340]; }
  if (!poser.gl) return skinFront(img);
  poser.yaw = -.45; poser.skin(img); return poser.c.toDataURL();
}
