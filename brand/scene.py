"""Renders the Lobby 2 world and its stand. Everything is modelled here from code.
blender -b --factory-startup -P brand/scene.py -- world|stand OUT.png [samples] [scale%]"""
import bpy, sys, os, math, random
what, out, *rest = sys.argv[sys.argv.index('--') + 1:]
samples, scale = int(rest[0]) if rest else 160, int(rest[1]) if len(rest) > 1 else 100
bpy.ops.wm.read_factory_settings(use_empty=True)
R = random.Random(8); sc = bpy.context.scene; sc.render.engine = 'CYCLES'; cy = sc.cycles
cy.samples = samples; cy.use_denoising = True; cy.max_bounces = 6; cy.sample_clamp_indirect = 4
pr = bpy.context.preferences.addons['cycles'].preferences
for kind in ('OPTIX', 'CUDA'):
    try:
        pr.compute_device_type = kind; pr.get_devices(); gpus = [d for d in pr.devices if d.type == kind]
        if gpus:
            for d in pr.devices: d.use = d.type == kind
            cy.device = 'GPU'; break
    except Exception as e: print(kind, e)
sc.view_settings.view_transform = 'Standard'; sc.render.image_settings.file_format = 'PNG'; sc.render.filepath = out; sc.render.resolution_percentage = scale
FOG = (.012, .05, .19)

def hexc(h): return [((int(h[i:i + 2], 16) / 255) ** 2.2) for i in (1, 3, 5)]
def pixels(name, cols, glow=None):
    im = bpy.data.images.new(name, 8, 8); px = []
    for _ in range(64): px += [*(int(R.choice(cols)[i:i + 2], 16) / 255 for i in (1, 3, 5)), 1]
    im.pixels = px; im.pack(); return im
def mat(name, cols=None, emit=0, rough=.85, metal=0, fog=True, color=None):
    m = bpy.data.materials.new(name); m.use_nodes = True; t = m.node_tree; n = t.nodes; n.clear(); L = t.links.new
    o = n.new('ShaderNodeOutputMaterial'); b = n.new('ShaderNodeBsdfPrincipled'); b.inputs['Roughness'].default_value = rough; b.inputs['Metallic'].default_value = metal
    if cols:
        i = n.new('ShaderNodeTexImage'); i.image = pixels(name, cols); i.interpolation = 'Closest'; src = i.outputs['Color']; L(src, b.inputs['Base Color'])
        if emit: L(src, b.inputs['Emission Color'])
    else:
        b.inputs['Base Color'].default_value = (*color, 1)
        if emit: b.inputs['Emission Color'].default_value = (*color, 1)
    b.inputs['Emission Strength'].default_value = emit; end = b.outputs[0]
    if fog:
        c = n.new('ShaderNodeCameraData'); r = n.new('ShaderNodeMapRange'); r.inputs[1].default_value = 26; r.inputs[2].default_value = 92; r.inputs[4].default_value = .93
        e = n.new('ShaderNodeEmission'); e.inputs[0].default_value = (*FOG, 1); x = n.new('ShaderNodeMixShader'); L(c.outputs['View Distance'], r.inputs[0]); L(r.outputs[0], x.inputs[0]); L(end, x.inputs[1]); L(e.outputs[0], x.inputs[2]); end = x.outputs[0]
    L(end, o.inputs[0]); return m
def lamp(kind, loc, color, power, size=1, rot=(0, 0, 0), size_y=None):
    d = bpy.data.lights.new('l', kind); d.color = color; d.energy = power
    if kind == 'AREA':
        d.size = size
        if size_y: d.shape = 'RECTANGLE'; d.size_y = size_y
    elif kind == 'POINT': d.shadow_soft_size = size
    o = bpy.data.objects.new('l', d); o.location = loc; o.rotation_euler = rot; sc.collection.objects.link(o); return o
def camera(loc, target, lens):
    from mathutils import Vector
    c = bpy.data.cameras.new('c'); c.lens = lens; o = bpy.data.objects.new('c', c); o.location = loc; o.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler(); sc.collection.objects.link(o); sc.camera = o
def world(col, k):
    w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True; b = w.node_tree.nodes['Background']; b.inputs[0].default_value = (*col, 1); b.inputs[1].default_value = k; return w

if what == 'world':
    sc.render.resolution_x, sc.render.resolution_y = 1920, 1080
    V = {}
    def put(x, y, z, m): V[(int(x), int(y), int(z))] = m
    def hill(x0, x1, y0, y1, h, top='grass', seed=0):
        for x in range(x0, x1):
            for y in range(y0, y1):
                t = h(x, y)
                for z in range(0, t): put(x, y, z, top if z == t - 1 else 'dirt' if z > t - 3 and top == 'grass' else 'stone')
    def tree(x, y, z, h=5, r=2):
        for i in range(h): put(x, y, z + i, 'log')
        for dx in range(-r, r + 1):
            for dy in range(-r, r + 1):
                for dz in range(0, 4):
                    rr = r if dz < 2 else r - 1
                    if abs(dx) <= rr and abs(dy) <= rr and not (abs(dx) == rr and abs(dy) == rr and R.random() < .6): put(x + dx, y + dy, z + h - 2 + dz, 'leaf')
    def lantern(x, y, z): put(x, y, z, 'lamp'); lamp('POINT', (x + .5, y - .6, z + .6), (1, .42, .1), 130, .3)
    wave = lambda x, y, a: math.sin(x * .7 + a) + math.cos(y * .9 + a * 2)
    # right: cliff, waterfall, stairs and portal
    def cliff(x, y):
        e = (x - 12) * .75 + (y - 12) * .9 + wave(x, y, 1) * .8
        return max(0, min(15, int(e * 1.25) + 3)) if x >= 11 else 0
    hill(11, 34, 11, 30, cliff)
    for i in range(7):
        for x in range(12 + i // 3, 21):
            for z in range(0, 4 - i // 2 if i < 0 else 1): put(x, 5 + i, z, 'brick')
    for i in range(4):
        for x in range(13, 21):
            for y in range(6 + i * 1, 12): put(x, y, i, 'brick')
    for x in range(14, 20):
        for z in range(4, 11):
            edge = x in (14, 19) or z in (4, 10); put(x, 11, z, 'obsidian' if edge else 'portal')
            if edge: put(x, 12, z, 'obsidian')
    for x in (12, 21): 
        for z in range(4, 7): put(x, 10, z, 'brick')
        lantern(x, 10, 7)
    for z in range(0, 14):
        for x in (23, 24, 25): put(x, 11, z, 'water')
        for x in (22, 26):
            for y in (11, 12):
                if z < 13 or R.random() < .5: put(x, y, z, 'stone')
    for x in range(22, 27):
        for y in range(12, 16):
            for z in range(0, 14): put(x, y, z, 'water' if z == 13 and x in (23, 24, 25) else 'stone')
    for x in range(20, 30):
        for y in range(12, 22):
            if (x, y, 13) not in V and cliff(x, y) >= 11: put(x, y, 14, 'grass')
    tree(20, 17, 13, 6, 3); tree(28, 14, 14, 6, 3); tree(16, 18, 10, 5, 2); tree(32, 12, 13, 5, 2)
    # floating islands
    def isle(cx, cy, cz, r, t=False):
        for x in range(-r, r + 1):
            for y in range(-r, r + 1):
                d = math.hypot(x, y) + R.random() * .7
                if d <= r:
                    k = int((r - d) * 1.6 + R.random() * 1.5)
                    for z in range(-k, 1): put(cx + x, cy + y, cz + z, 'grass' if z == 0 else 'dirt' if z == -1 else 'stone')
        if t: tree(cx, cy, cz + 1, 4, 2)
    isle(10, 20, 13, 4, True); lantern(8, 17, 14)
    for z in range(0, 15):
        for x in (10, 11): put(x, 16, z, 'water')
    for y in range(16, 19): put(10, y, 14, 'water'); put(11, y, 14, 'water')
    lamp('AREA', (11, 14.5, 7), (.15, .6, 1), 900, 2, (math.pi / 2, 0, 0), 13); g = lamp('POINT', (11, 14.5, .8), (.2, .7, 1), 200, .6); g.visible_glossy = False
    isle(-17, 24, 15, 4, True); isle(-7, 40, 19, 3)
    # left: village on low hills
    hill(-34, -9, 14, 30, lambda x, y: max(0, int(1.5 + (-x - 9) * .28 + (y - 14) * .22 + wave(x, y, 3) * .7)))
    for (x, y, w, h) in [(-15, 15, 4, 6), (-22, 15, 5, 9), (-29, 16, 5, 7), (-12, 21, 4, 8), (-19, 24, 5, 12)]:
        for i in range(w):
            for j in range(w):
                for z in range(0, h): put(x + i, y + j, z, 'brick' if z < h - 1 else 'roof')
                if 0 < i < w - 1 or 0 < j < w - 1: put(x + i, y + j, h, 'roof')
        for z in range(3, h - 1, 3): put(x + 1, y, z, 'lamp'); put(x + w - 2, y, z, 'lamp'); lamp('POINT', (x + w / 2, y - .8, z + .5), (1, .42, .1), 90, .4)
    tree(-10, 14, 2, 4, 2); tree(-25, 13, 4, 5, 2)
    # far skyline
    for i in range(46):
        x, y, w = R.randint(-62, 60), R.randint(42, 66), R.randint(3, 7); h = int(R.randint(5, 17) * (.55 + min(1, abs(x) / 32) * .75))
        for a in range(w):
            for b in range(3):
                for z in range(h - (a in (0, w - 1)) * 2): put(x + a, y + b, z, 'stone')
        if R.random() < .5: put(x + w // 2, y - 1, h - 4, 'lamp')
    M = {'grass': mat('grass', ['#3f8a3c', '#4d9c46', '#357a38']), 'dirt': mat('dirt', ['#6b4a33', '#7a563c', '#5b3e2b']), 'stone': mat('stone', ['#5f6b80', '#6c7890', '#525d72', '#48536a']),
         'brick': mat('brick', ['#56627c', '#4a5670', '#66738f', '#3f4a63']), 'roof': mat('roof', ['#2f4a78', '#3a5789', '#263e68']), 'log': mat('log', ['#5a3f28', '#6b4c31', '#4a3320']), 'leaf': mat('leaf', ['#2c7a45', '#378c50', '#1f6238', '#184f30']),
         'obsidian': mat('obsidian', ['#1a1230', '#281a48', '#120c22'], rough=.35), 'portal': mat('portal', ['#6a1bd0', '#8a2bea', '#a24bff', '#5a14b8'], 1.05), 'water': mat('water', ['#2a8cf0', '#3f9ff8', '#58b2ff', '#2380e2'], .55, .2), 'lamp': mat('lamp', ['#ffb347', '#ff9430', '#ffd27a'], 9)}
    D = [((1, 0, 0), [(1, 0, 0), (1, 1, 0), (1, 1, 1), (1, 0, 1)]), ((-1, 0, 0), [(0, 1, 0), (0, 0, 0), (0, 0, 1), (0, 1, 1)]), ((0, 1, 0), [(1, 1, 0), (0, 1, 0), (0, 1, 1), (1, 1, 1)]), ((0, -1, 0), [(0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)]), ((0, 0, 1), [(0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)]), ((0, 0, -1), [(0, 1, 0), (1, 1, 0), (1, 0, 0), (0, 0, 0)])]
    for name, m in M.items():
        vs, fs, uv = [], [], []
        for (x, y, z), k in V.items():
            if k != name: continue
            for d, q in D:
                if (x + d[0], y + d[1], z + d[2]) in V: continue
                a, turn = len(vs), R.randrange(4); vs += [(x + p[0], y + p[1], z + p[2]) for p in q]; fs.append((a, a + 1, a + 2, a + 3)); uv += [((0, 0), (1, 0), (1, 1), (0, 1))[(i + turn) % 4] for i in range(4)]
        me = bpy.data.meshes.new(name); me.from_pydata(vs, [], fs); l = me.uv_layers.new(); [setattr(l.data[i], 'uv', c) for i, c in enumerate(uv)]; me.materials.append(m); o = bpy.data.objects.new(name, me); sc.collection.objects.link(o)
    # polished floor with light lines
    bpy.ops.mesh.primitive_plane_add(size=260, location=(0, 60, 0)); bpy.context.object.data.materials.append(mat('floor', color=(.006, .018, .05), rough=.16, metal=.35))
    line = mat('line', color=(.03, .42, 1), emit=5, fog=False)
    def strip(x, y, w, ln, a):
        bpy.ops.mesh.primitive_plane_add(size=1, location=(x, y, .02), rotation=(0, 0, a)); o = bpy.context.object; o.scale = (w, ln, 1); o.data.materials.append(line)
    for sx in (-1, 1): strip(sx * 8.2, -5.5, .05, 9, sx * .85); strip(sx * 14, 2.5, .06, 8, sx * 1.15); strip(sx * 5.5, -11, .03, 5, sx * .7)
    # moon and stars
    bpy.ops.mesh.primitive_cube_add(size=7, location=(31, 74, 40), rotation=(.35, .3, .55)); o = bpy.context.object; o.data.materials.append(mat('moon', ['#d9f1ff', '#bfe5ff', '#eaf8ff', '#a5d6fb'], .8, fog=False))
    star = mat('star', color=(.6, .85, 1), emit=2.2, fog=False)
    for _ in range(150):
        s = R.choice((.1, .13, .2)); bpy.ops.mesh.primitive_cube_add(size=s, location=(R.uniform(-75, 75), 90, R.uniform(14, 62))); bpy.context.object.data.materials.append(star)
    w = world((.01, .03, .1), 1); t = w.node_tree; g = t.nodes.new('ShaderNodeTexCoord'); s = t.nodes.new('ShaderNodeSeparateXYZ'); r = t.nodes.new('ShaderNodeValToRGB'); t.links.new(g.outputs['Generated'], s.inputs[0]); t.links.new(s.outputs['Z'], r.inputs[0]); t.links.new(r.outputs[0], t.nodes['Background'].inputs[0])
    r.color_ramp.elements[0].color = (*FOG, 1); r.color_ramp.elements[1].position = .5; r.color_ramp.elements[1].color = (.002, .006, .03, 1)
    lamp('SUN', (0, 0, 0), (.35, .62, 1), 1.5, rot=(.85, .25, .5)); lamp('AREA', (-22, -10, 22), (.2, .5, 1), 5200, 14, (.75, 0, -.8)); lamp('AREA', (26, -6, 20), (.25, .6, 1), 5200, 12, (.8, 0, .55))
    lamp('AREA', (17, 9.5, 7.5), (.6, .15, 1), 900, 4, (math.pi / 2, 0, 0), 5); lamp('AREA', (24.5, 9.8, 6), (.15, .6, 1), 700, 3, (math.pi / 2, 0, 0), 12); g = lamp('POINT', (0, -4, 1.4), (.05, .45, 1), 700, 1.4); g.visible_glossy = False
    camera((0, -25, 6.2), (0, 20, 7.9), 26)
else:
    sc.render.resolution_x, sc.render.resolution_y = 1200, 460; sc.render.film_transparent = True; world((.02, .07, .2), .6)
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import stand
    stand.build(sc.collection.objects.link, lambda n, c, r, m, e: mat(n, color=c, rough=r, metal=m, emit=e, fog=False))
    lamp('AREA', (-4, -6, 5), (.35, .65, 1), 500, 4, (.8, 0, -.6)); lamp('AREA', (4, 5, 5), (.2, .5, 1), 600, 4, (-.8, 0, -.6)); lamp('POINT', (0, 0, 1.8), (.1, .55, 1), 60, .4)
    e = math.radians(12); camera((0, -30 * math.cos(e), 30 * math.sin(e) + .35), (0, 0, .35), 135)
bpy.ops.render.render(write_still=True)
