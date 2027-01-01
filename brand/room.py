"""Builds the ABN lobby in one Blender file with two scenes: "Room" (plain) and "Gate" (the big A).
blender -b --factory-startup -P brand/room.py -- SKIN.png OUT.blend      then brand/render.py makes the pictures."""
import bpy, sys, math, random, json, re, os
from mathutils import Vector
skin, blend = sys.argv[sys.argv.index('--') + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
R = random.Random(5); sc = bpy.context.scene; sc.render.engine = 'CYCLES'; cy = sc.cycles
cy.samples = 64; cy.use_denoising = True; cy.max_bounces = 6; cy.sample_clamp_indirect = 3
sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = 1920, 1080, 100
sc.view_settings.view_transform = 'Standard'; sc.render.image_settings.file_format = 'PNG'; sc.render.fps = 24; sc.frame_end = 48
cy.device = 'GPU'; sc.name = 'Room'
COL = {}
for n in ('Room', 'Gate', 'Stand', 'Player', 'Lights'): COL[n] = bpy.data.collections.new(n); sc.collection.children.link(COL[n])

def add(name, data, col, loc=(0, 0, 0), rot=(0, 0, 0)):
    o = bpy.data.objects.new(name, data); o.location = loc; o.rotation_euler = rot; COL[col].objects.link(o); return o
def mat(name, color, rough=.4, metal=0, emit=0):
    m = bpy.data.materials.new(name); m.use_nodes = True; b = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    b.inputs['Base Color'].default_value = b.inputs['Emission Color'].default_value = (*color, 1); b.inputs['Roughness'].default_value = rough; b.inputs['Metallic'].default_value = metal; b.inputs['Emission Strength'].default_value = emit; return m
def prism(name, pts, h, m, col, bevel=.02, **k):
    """A flat outline (x, y) raised by h."""
    n = len(pts); me = bpy.data.meshes.new(name); me.from_pydata([(*p, 0) for p in pts] + [(*p, h) for p in pts], [], [tuple(range(n))[::-1], tuple(range(n, 2 * n))] + [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)])
    me.materials.append(m); o = add(name, me, col, **k)
    if bevel: b = o.modifiers.new('Bevel', 'BEVEL'); b.width = bevel; b.segments = 2
    return o
def lines(name, segs, w, m, col, **k):
    c = bpy.data.curves.new(name, 'CURVE'); c.dimensions = '3D'; c.bevel_depth = w; c.bevel_resolution = 1; c.materials.append(m)
    for pts in segs:
        s = c.splines.new('POLY'); s.points.add(len(pts) - 1)
        for p, q in zip(s.points, pts): p.co = (*q, 1)
    return add(name, c, col, **k)

NEON = mat('Neon cyan', (.02, .5, 1), emit=6); BLUE = mat('Neon blue', (.01, .16, 1), emit=5); GRID = mat('Wall grid', (.04, .25, .8), emit=.15); LINE = mat('Floor light line', (.3, .6, 1), emit=.8); DOT = mat('Wall dots', (.2, .6, 1), emit=.9)
STEEL = mat('Blue steel', (.03, .075, .19), .3, .7); DARK = mat('Dark steel', (.008, .02, .055), .38, .6); PANEL = mat('Wall panel', (.002, .006, .018), 1, 0, .34); q = next(n for n in PANEL.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'); q.inputs['Emission Color'].default_value = (.008, .085, .42, 1); q.inputs['Specular IOR Level'].default_value = 0; SHARD = mat('Shard light', (.01, .13, .75), emit=.55); PLATE = mat('Light plate', (.03, .4, 1), .2, emit=1.6)

def fade(m, low, high):
    """Makes a glow disappear towards the floor."""
    t = m.node_tree; b = next(n for n in t.nodes if n.type == 'BSDF_PRINCIPLED'); g, x, k = t.nodes.new('ShaderNodeNewGeometry'), t.nodes.new('ShaderNodeSeparateXYZ'), t.nodes.new('ShaderNodeMapRange')
    k.inputs[1].default_value = low; k.inputs[2].default_value = high; k.inputs[3].default_value = .01; k.inputs[4].default_value = b.inputs['Emission Strength'].default_value
    t.links.new(g.outputs['Position'], x.inputs[0]); t.links.new(x.outputs[2], k.inputs[0]); t.links.new(k.outputs[0], b.inputs['Emission Strength'])
fade(GRID, .5, 3.6); fade(DOT, .2, 3.4); fade(PANEL, .9, 4.2)

STREAK = mat('Reflected light', (.3, .6, 1), emit=4)

# ---- floor: worn, polished concrete ----
fl = mat('Floor', (.02, .05, .12)); t = fl.node_tree; N = t.nodes.new; L = t.links.new; b = next(n for n in t.nodes if n.type == 'BSDF_PRINCIPLED')
co = N('ShaderNodeTexCoord')
def noise(scale, detail, rough=.6):
    n = N('ShaderNodeTexNoise'); n.inputs['Scale'].default_value = scale; n.inputs['Detail'].default_value = detail; n.inputs['Roughness'].default_value = rough; L(co.outputs['Object'], n.inputs['Vector']); return n.outputs[0]
def ramp(src, stops):
    r = N('ShaderNodeValToRGB'); L(src, r.inputs[0]); e = r.color_ramp.elements
    for i, (p, c) in enumerate(stops):
        x = e[i] if i < 2 else e.new(p); x.position = p; x.color = (*c, 1)
    return r.outputs[0]
big, small = noise(.55, 9, .68), noise(8, 10, .74)
mx = N('ShaderNodeMix'); mx.data_type = 'RGBA'; mx.blend_type = 'MULTIPLY'; mx.inputs[0].default_value = .75
rgba = [s for s in mx.inputs if s.type == 'RGBA']
L(ramp(big, [(.38, (.006, .012, .028)), (.6, (.04, .068, .125))]), rgba[0]); L(ramp(small, [(.4, (.22, .22, .27)), (.58, (1, 1, 1))]), rgba[1])
L(next(s for s in mx.outputs if s.type == 'RGBA'), b.inputs['Base Color']); L(ramp(big, [(.38, (.2,) * 3), (.62, (.5,) * 3)]), b.inputs['Roughness'])
bp = N('ShaderNodeBump'); bp.inputs['Strength'].default_value = .35; bp.inputs['Distance'].default_value = .02; L(small, bp.inputs['Height']); L(bp.outputs[0], b.inputs['Normal']); b.inputs['Metallic'].default_value = .25
prism('Floor', [(-15, -11), (15, -11), (15, 6), (-15, 6)], .2, fl, 'Room', 0, loc=(0, 0, -.2))
lines('Floor line', [[(-9, 3.4, .003), (0, -2.35, .003), (9, 3.4, .003)]], .0045, LINE, 'Room')

# ---- walls: a back wall and two angled ones, covered by a triangle grid ----
H = 9.5
def wall(name, w, loc, turn):
    """The wall stands on its local x axis, facing -y."""
    o = prism(name, [(-w / 2, 0), (w / 2, 0), (w / 2, .3), (-w / 2, .3)], H, PANEL, 'Room', 0, loc=loc, rot=(0, 0, turn)); s, dy = .82, .71; seg, dots = [], bpy.data.meshes.new(name + ' dots'); V, F = [], []
    pt = lambda i, j: (-w / 2 + (i + (j % 2) * .5) * s, -.01, j * dy); ok = lambda p: abs(p[0]) <= w / 2 and p[2] <= H
    for j in range(int(H / dy) + 1):
        for i in range(int(w / s) + 1):
            p = pt(i, j)
            if not ok(p): continue
            for q in (pt(i + 1, j), pt(i + (j % 2), j + 1), pt(i - 1 + (j % 2), j + 1)):
                if ok(q): seg.append([p, q])
            a = len(V); r = .013; V += [(p[0] - r, -.03, p[2]), (p[0], -.03, p[2] - r), (p[0] + r, -.03, p[2]), (p[0], -.03, p[2] + r)]; F.append((a, a + 1, a + 2, a + 3))
    dots.from_pydata(V, [], F); dots.materials.append(DOT)
    for x in (lines(name + ' grid', seg, .003, GRID, 'Room'), add(name + ' dots', dots, 'Room')): x.parent = o
    lines(name + ' skirting', [[(-w / 2, -.03, .05), (w / 2, -.03, .02)]], .008, BLUE, 'Room').parent = o; return o
wall('Back wall', 18, (0, 5, 0), 0); wall('Left wall', 13, (-13.2, .05, 0), math.radians(50)); wall('Right wall', 13, (13.2, .05, 0), math.radians(-50))

# strips of light that only the polished floor sees, as in a studio
for i in range(13):
    x = -7 + i * 1.17 + R.uniform(-.3, .3); w = R.uniform(.05, .13); o = prism(f'Floor reflection {i + 1}', [(-w, 0), (w, 0), (w, .02), (-w, .02)], R.uniform(1.6, 3.4), STREAK, 'Room', 0, loc=(x, 4.9, .12)); o.visible_camera = o.visible_diffuse = False

# ---- the gate behind the player: an ABN "A" of light between two dark wings ----
up = (math.pi / 2, 0, 0)  # outlines are drawn as (x, height) and stood up
for s in (-1, 1):
    side = 'left' if s < 0 else 'right'; X = lambda *p: [(s * x, z) for x, z in p][::s]
    prism(f'Gate wing {side}', X((1.0, 6.9), (2.35, 6.9), (5.4, 0), (4.05, 0)), .5, DARK, 'Gate', .03, loc=(0, 6.9, 0), rot=up)
    prism(f'Gate inner {side}', X((0, 6.9), (.75, 6.9), (3.8, 0), (3.02, 0)), .3, STEEL, 'Gate', .03, loc=(0, 6.95, 0), rot=up)
    lines(f'Gate light {side}', [[(s * (.06 + d + 3.05 * (1 - z / 6.9)), 6.58, z) for z in (.15, 6.8)] for d in (.08, .24, .4)], .035, NEON, 'Gate')
    lines(f'Gate edge {side}', [[(s * (1.0 + 3.05 * (1 - z / 6.9)), 6.36, z) for z in (.05, 6.9)], [(s * (2.35 + 3.05 * (1 - z / 6.9)), 6.36, z) for z in (.05, 6.9)]], .03, BLUE, 'Gate')
    # broken dark shards floating at the sides
    for i in range(13):
        x, z, r, a = s * R.uniform(5.4, 10.5), R.uniform(1.2, 7.4), R.uniform(.14, .62), R.uniform(0, 6)
        prism(f'Shard {side} {i + 1}', [(r * k * math.cos(a + q), r * k * math.sin(a + q)) for q, k in ((0, 1.5), (2.2, .8), (3.6, 1))], .05, DARK if i % 3 else SHARD, 'Gate', .008, loc=(x, R.uniform(3.2, 5.2) - max(0, abs(x) - 8) * .9, z), rot=(up[0] + R.uniform(-.5, .5), R.uniform(-.5, .5), 0))
prism('Gate crossbar', [(-2.1, 2.6), (2.1, 2.6), (1.9, 3.05), (-1.9, 3.05)], .3, STEEL, 'Gate', .03, loc=(0, 6.95, 0), rot=up)
lines('Gate crossbar light', [[(-1.85, 6.58, z), (1.85, 6.58, z)] for z in (2.74, 2.91)], .032, NEON, 'Gate')

G = add('Gate', None, 'Gate', loc=(0, .66, 0)); G.scale = (.62,) * 3
for o in list(COL['Gate'].objects):
    if o != G: o.parent = G

# ---- the round stand ----
K = .38; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import stand
S = add('Stand', None, 'Stand'); S.scale = (K,) * 3
def on_stand(o): COL['Stand'].objects.link(o); o.parent = S
stand.build(on_stand, mat)

# ---- player: 1 unit = 16 skin pixels, moving with the launcher's own idle motion ----
im = bpy.data.images.load(skin); im.pack(); im.name = 'Skin'; im.filepath = '//skin.png'; W, HH = im.size; px = im.pixels[:]
slim = HH == 64 and px[((HH - 1 - 20) * W + 54) * 4 + 3] == 0
SK = bpy.data.materials.new('Skin'); SK.use_nodes = True; t = SK.node_tree; b = next(n for n in t.nodes if n.type == 'BSDF_PRINCIPLED'); i = t.nodes.new('ShaderNodeTexImage'); i.image = im; i.interpolation = 'Closest'; t.links.new(i.outputs['Color'], b.inputs['Base Color']); t.links.new(i.outputs['Alpha'], b.inputs['Alpha']); b.inputs['Roughness'].default_value = .75
PARTS = [('Head', -4, 24, -4, 8, 8, 8, 0, 0, 32, 0), ('Body', -4, 12, -2, 8, 12, 4, 16, 16, 16, 32), ('Right arm', -8, 12, -2, 4, 12, 4, 40, 16, 40, 32), ('Left arm', 4, 12, -2, 4, 12, 4, 32, 48, 48, 48), ('Right leg', -3.9, 0, -2, 4, 12, 4, 0, 16, 0, 32), ('Left leg', -.1, 0, -2, 4, 12, 4, 16, 48, 0, 48)]
PIVOT = [(0, 24, 0), (0, 24, 0), (-5, 22, 0), (5, 22, 0), (-1.9, 12, 0), (1.9, 12, 0)]
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'ui', 'motion.js'), encoding='utf8').read(); idle = json.loads(re.search(r'idle: \{ fps: \d+, frames: (\[\[.*?\]\])', src).group(1))
P = add('Player', None, 'Player', loc=(0, 0, .875 * K), rot=(0, 0, math.radians(-20))); P.empty_display_size = .4
for k, (name, x, y, z, w, h, d, u, v, lu, lv) in enumerate(PARTS):
    if slim and k in (2, 3): x, w = x + (k == 2), 3
    ax, ay, az = PIVOT[k]; V, F, UV = [], [], []
    for U, T, g in ((u, v, 0), (lu, lv, .5 if k == 0 else .27 - k * .006)):
        if HH == 32 and g: continue
        X, Y, Z = (x - g - ax, x + w + g - ax), (y - g - ay, y + h + g - ay), (z - g - az, z + d + g - az)
        for q, (tu, tv, tw, th) in [(((0, 1, 1), (1, 1, 1), (1, 0, 1), (0, 0, 1)), (U + d, T + d, w, h)), (((1, 1, 0), (0, 1, 0), (0, 0, 0), (1, 0, 0)), (U + 2 * d + w, T + d, w, h)), (((0, 1, 0), (0, 1, 1), (0, 0, 1), (0, 0, 0)), (U, T + d, d, h)), (((1, 1, 1), (1, 1, 0), (1, 0, 0), (1, 0, 1)), (U + d + w, T + d, d, h)), (((0, 1, 0), (1, 1, 0), (1, 1, 1), (0, 1, 1)), (U + d, T, w, d)), (((0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)), (U + d + w, T, w, d))]:
            a = len(V); V += [(X[i] / 16, -Z[l] / 16, Y[j] / 16) for i, j, l in q]; F.append((a + 3, a + 2, a + 1, a)); e = .02
            UV += [(c / W, 1 - r / HH) for c, r in ((tu + e, tv + th - e), (tu + tw - e, tv + th - e), (tu + tw - e, tv + e), (tu + e, tv + e))]
    me = bpy.data.meshes.new(name); me.from_pydata(V, [], F); l = me.uv_layers.new()
    for i, c in enumerate(UV): l.data[i].uv = c
    me.materials.append(SK); o = add(name, me, 'Player'); o.parent = P; o.rotation_mode = 'QUATERNION'
    for f in range(len(idle) + 1):
        a, bb, c, qx, qy, qz, qw = idle[f % len(idle)][k * 7:k * 7 + 7]; o.location = (a / 16000, -c / 16000, bb / 16000); o.rotation_quaternion = (qw / 1000, qx / 1000, -qz / 1000, qy / 1000)
        o.keyframe_insert('location', frame=1 + f * 3); o.keyframe_insert('rotation_quaternion', frame=1 + f * 3)

# ---- light and camera ----
def lamp(name, kind, loc, target, color, power, size=1, size_y=None):
    d = bpy.data.lights.new(name, kind); d.color = color; d.energy = power
    if kind == 'AREA':
        d.size = size
        if size_y: d.shape = 'RECTANGLE'; d.size_y = size_y
    else: d.shadow_soft_size = size
    return add(name, d, 'Lights', loc, (Vector(target) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler())
lamp('Key', 'AREA', (-3, -6, 4.2), (0, 0, 1.3), (.9, .95, 1), 260, 2); lamp('Fill', 'AREA', (4.2, -5, 2.2), (0, 0, 1.2), (.35, .6, 1), 90, 3)
lamp('Rim left', 'AREA', (-2.4, 2.6, 3.2), (0, 0, 1.4), (.1, .5, 1), 170, 1); lamp('Rim right', 'AREA', (2.4, 2.6, 3.2), (0, 0, 1.4), (.1, .4, 1), 170, 1)
lamp('Wall wash', 'AREA', (0, 3.4, 6), (0, 5, 3.6), (.05, .26, 1), 150, 11, .8); lamp('Floor glow', 'AREA', (0, 4.2, 3), (0, 0, 0), (.12, .4, 1), 45, 7, 1.5); lamp('Stand glow', 'POINT', (0, -.2, .75), (0, 0, 0), (.05, .45, 1), 18, .5)
w = bpy.data.worlds.new('World'); sc.world = w; w.use_nodes = True; g = next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND'); g.inputs[0].default_value = (.01, .035, .12, 1); g.inputs[1].default_value = .12
c = bpy.data.cameras.new('Camera'); c.lens = 50; c.shift_y = -.2135 * 9 / 16; o = add('Camera', c, 'Lights', (0, -8.6, 1.6), (math.pi / 2, 0, 0)); sc.camera = o
# bloom, inside the file so it shows in Blender too
g = bpy.data.node_groups.new('Bloom', 'CompositorNodeTree'); g.interface.new_socket('Image', in_out='OUTPUT', socket_type='NodeSocketColor'); a, b, c = g.nodes.new('CompositorNodeRLayers'), g.nodes.new('CompositorNodeGlare'), g.nodes.new('NodeGroupOutput')
for k, v in {'Type': 'Bloom', 'Quality': 'High', 'Threshold': 1.0, 'Strength': .32, 'Size': .55}.items(): b.inputs[k].default_value = v
g.links.new(a.outputs['Image'], b.inputs['Image']); g.links.new(b.outputs['Image'], c.inputs[0]); sc.compositing_node_group = g
# two scenes that share everything except the gate
sc.render.filepath = '//lobby_room.png'; sc.frame_set(1); g2 = sc.copy(); g2.name = 'Gate'; g2.use_fake_user = True; bloom = g.copy(); g2.compositing_node_group = bloom; next(n for n in bloom.nodes if n.type == 'R_LAYERS').scene = g2; g2.render.filepath = '//lobby_gate.png'; sc.collection.children.unlink(COL['Gate'])
bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(blend), compress=True)
