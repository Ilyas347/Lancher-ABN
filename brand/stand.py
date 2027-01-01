"""The round Lobby 2 stand, used by scene.py and room.py."""
import bpy, math

def build(link, mat):
    """link(object, name) puts an object in the scene; mat(name, color, rough, metal, emit) makes a material."""
    steel = mat('Stand steel', (.02, .05, .11), .3, .8, 0); dark = mat('Stand dark steel', (.008, .02, .05), .4, .6, 0); neon = mat('Stand neon', (.03, .5, 1), .4, 0, 7); core = mat('Stand top light', (.02, .22, .7), .25, 0, .7)
    def soft(o, w): b = o.modifiers.new('Bevel', 'BEVEL'); b.width = w; b.segments = 2
    def cyl(name, r1, r2, z0, z1, m, n=96):
        me = bpy.data.meshes.new(name); P = [(math.cos(2 * math.pi * i / n), math.sin(2 * math.pi * i / n)) for i in range(n)]
        me.from_pydata([(r1 * x, r1 * y, z0) for x, y in P] + [(r2 * x, r2 * y, z1) for x, y in P], [], [tuple(range(n))[::-1], tuple(range(n, 2 * n))] + [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)])
        me.materials.append(m); o = bpy.data.objects.new(name, me); link(o); soft(o, .03)
    def ring(name, r, z, w, parts=((0, 360),)):
        c = bpy.data.curves.new(name, 'CURVE'); c.dimensions = '3D'; c.bevel_depth = w; c.materials.append(neon)
        for a0, a1 in parts:
            s = c.splines.new('POLY'); n = max(8, int((a1 - a0) / 2)); s.points.add(n)
            for i in range(n + 1): a = math.radians(a0 + (a1 - a0) * i / n); s.points[i].co = (r * math.cos(a), r * math.sin(a), z, 1)
        link(bpy.data.objects.new(name, c))
    cyl('Stand base', 3.5, 3.35, 0, .28, dark); cyl('Stand slope', 3.05, 2.6, .28, .62, steel); cyl('Stand step', 2.5, 2.42, .62, .84, steel); cyl('Stand top', 2.12, 2.12, .84, .87, core)
    ring('Stand light base', 3.46, .14, .045, [(a + 6, a + 54) for a in range(-120, 240, 60)]); ring('Stand light edge', 2.46, .84, .04); ring('Stand ring outer', 1.62, .885, .028); ring('Stand ring inner', 1.05, .885, .016); ring('Stand light slope', 2.84, .45, .03, [(a + 10, a + 34) for a in range(0, 360, 45)])
    for i in range(8):
        a = math.radians(i * 45 + 22.5); x, y, z = .375, .25, .21; me = bpy.data.meshes.new('Stand block'); me.from_pydata([(p * x, q * y, r * z) for r in (-1, 1) for q in (-1, 1) for p in (-1, 1)], [], [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)])
        me.materials.append(dark); o = bpy.data.objects.new(f'Stand block {i + 1}', me); o.location = (2.98 * math.cos(a), 2.98 * math.sin(a), .33); o.rotation_euler = (0, 0, a); link(o); soft(o, .06)
