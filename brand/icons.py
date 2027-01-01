"""Models and renders the instance icons. The pixel textures are drawn here in the style of the game; no game files are copied.
blender -b --factory-startup -P brand/icons.py -- OUT_FOLDER [name ...]"""
import bpy, sys, os, math, random
from mathutils import Vector, Matrix
out, *only = sys.argv[sys.argv.index('--') + 1:]; os.makedirs(out, exist_ok=True)
R = random.Random(3); Q = []; GLOW = set()

def noise(*c): return lambda f, u, v: c[0] if (r := R.random()) < .55 or len(c) < 2 else c[1] if r < .8 or len(c) < 3 else c[2]
def box(x, y, z, w, d, h, paint, res=1):
    """A box from its lowest corner; paint(face, u, v) colours one pixel, counted from the top left of that face. None leaves a hole."""
    W, D, H = (max(1, round(k * res)) for k in (w, d, h)); X, Y, Z = x + w, y + d, z + h
    for f, o, a, b, nu, nv in (('F', (x, y, Z), (w, 0, 0), (0, 0, -h), W, H), ('R', (X, y, Z), (0, d, 0), (0, 0, -h), D, H), ('L', (x, Y, Z), (0, -d, 0), (0, 0, -h), D, H), ('T', (x, Y, Z), (w, 0, 0), (0, -d, 0), W, D), ('K', (X, Y, Z), (-w, 0, 0), (0, 0, -h), W, H), ('B', (x, y, z), (w, 0, 0), (0, d, 0), W, D)):
        o, a, b = Vector(o), Vector(a) / nu, Vector(b) / nv
        for v in range(nv):
            for u in range(nu):
                c = paint(f, u, v)
                if c: p = o + a * u + b * v; Q.append(((p, p + b, p + a + b, p + a), c))
def grid(rows, colors):
    rows = rows.split(); k = dict(zip('.abcdefghij', [None] + colors.split())); return lambda u, v: k[rows[v][u]]
def flat(rows, colors, depth=1):
    g = grid(rows, colors); n = len(rows.split()); m = len(rows.split()[0])
    for v in range(n):
        for u in range(m):
            if c := g(u, v): box(u - m / 2, 0, n - 1 - v, 1, depth, 1, lambda *_: c)
def cube(front, side=None, top=None, s=16, face=None):
    side = side or front; box(-s / 2, 0, 0, s, s, s, lambda f, u, v: (top or side)(f, u, v) if f in 'TB' else front(f, u, v) if f in (face or 'F') else side(f, u, v))
def head(rows, colors, side, top=None): g = grid(rows, colors); cube(lambda f, u, v: g(u, v), side, top, 8)
def edged(base, light, dark):
    n = noise(*base); return lambda f, u, v: light if (u == 0 or v == 0) and u < 15 and v < 15 else dark if u == 15 or v == 15 else n(f, u, v)
def human(hair, skin):
    n, m = noise(*hair), noise(*skin); return lambda f, u, v: n(f, u, v) if v < 2 or f == 'K' or (v < 4 and (u > 1 if f == 'R' else u < 6)) or (v == 4 and (u > 4 if f == 'R' else u < 3)) else m(f, u, v)
one = lambda c: lambda *_: c

DIRT, STONE, PLANK, LOG = noise('#79553a', '#8f6746', '#5f422d'), noise('#7d7f82', '#8c8e91', '#6d6f72'), None, noise('#6b5231', '#57421f', '#7d6240')
def planks(f, u, v): return '#7d5f35' if v % 4 == 3 or u == (4 if v // 4 % 2 else 11) else noise('#b08d55', '#c09c62', '#a37f49')(f, u, v)
GREEN = noise('#6fb544', '#82cb52', '#5c9c38')
def turf(f, u, v): return GREEN(f, u, v) if v < 3 or v == 3 and (u * 7 + ord(f)) % 5 < 3 or v == 4 and (u * 5 + ord(f)) % 7 < 2 else DIRT(f, u, v)
def brick(f, u, v): return '#c4b3a6' if v % 4 == 3 or u == (3 if v // 4 % 2 else 7) or u == (11 if v // 4 % 2 else 15) else noise('#a4513f', '#b65f4b', '#924636')(f, u, v)

def grass(): cube(turf, turf, GREEN)
def dirt(): cube(DIRT)
def stone(): cube(STONE)
def plank(): cube(planks)
def bricks(): cube(brick)
def ore(*c): cube(edged(*c))
def tnt():
    r = noise('#cf3524', '#e04d38', '#ab291b'); T = 'aaa.a..a.aaa .a..aa.a..a. .a..a.aa..a. .a..a..a..a.'.split()
    def s(f, u, v):
        if 5 <= v <= 10: return '#26201f' if 6 <= v <= 9 and 2 <= u <= 13 and T[v - 6][u - 2] == 'a' else '#ece7dd'
        return '#8a2015' if u % 4 == 3 else r(f, u, v)
    cube(s, s, lambda f, u, v: '#2b2624' if 6 <= u <= 9 and 6 <= v <= 9 else '#d9d2c4' if (u + v) % 5 == 0 else r(f, u, v))
def obsidian(): cube(noise('#1b1230', '#33214f', '#0e0919'))
def portal():
    o = noise('#1b1230', '#33214f', '#0e0919'); p = noise('#8a35ea', '#b066ff', '#6a1cc9'); GLOW.update(('#8a35ea', '#b066ff', '#6a1cc9'))
    for x, z, w, h in ((-8, 0, 16, 3), (-8, 17, 16, 3), (-8, 3, 3, 14), (5, 3, 3, 14)): box(x, 0, z, w, 4, h, o)
    box(-5, 1.5, 3, 10, 1, 14, p)
def lava(): GLOW.update(('#e8661c', '#ffb53a', '#c5400f')); cube(noise('#e8661c', '#ffb53a', '#c5400f'))
def ice(): cube(edged(('#8fb8f4', '#a9cbfa', '#7da9ea'), '#d3e6ff', '#6f9ce0'))
def bookshelf():
    C = ('#a33327', '#2f6db0', '#3f8a3c', '#7a4aa0', '#b98a2b')
    cube(lambda f, u, v: planks(f, u, v) if v % 8 in (0, 7) or u in (0, 15) else '#3c2a16' if (v % 8 == 1 and u % 3) or u % 5 == 4 else C[(u // 2 + v // 8 * 3) % 5], None, planks)
def table():
    def s(f, u, v): return '#5d4323' if v in (0, 1) or u in (0, 15) else '#c9cbd0' if 4 <= v <= 7 and u in (4, 5, 10) else '#7a5230' if 8 <= v <= 11 and u in (4, 10) else planks(f, u, v)
    cube(s, s, lambda f, u, v: '#5d4323' if u in (0, 15) or v in (0, 15) else '#8a6a3b' if u in (5, 10) or v in (5, 10) else '#c39e63')
def furnace():
    s = edged(('#7b7d80', '#8a8c8f', '#6b6d70'), '#9a9c9f', '#515356'); GLOW.update(('#ff9a2e', '#ffd05a'))
    cube(lambda f, u, v: '#2a2b2d' if 3 <= u <= 12 and v in (4, 5) else ('#ffd05a' if v > 11 and u % 3 else '#ff9a2e') if 4 <= u <= 11 and 10 <= v <= 13 and v > 9 + (u * 3) % 4 else '#2a2b2d' if 3 <= u <= 12 and 9 <= v <= 13 else s(f, u, v), s)
def chest():
    w = noise('#a5742c', '#b88437', '#946625'); e = lambda W, H: lambda f, u, v: '#4a3213' if u in (0, W - 1) or v in (0, H - 1) else w(f, u, v)
    box(-7, 0, 0, 14, 14, 10, lambda f, u, v: e(14, 10)(f, u, v)); box(-7, 0, 10, 14, 14, 5, lambda f, u, v: e(14, 14 if f == 'T' else 5)(f, u, v)); box(-1, -1, 7, 2, 1, 4, noise('#c9ced6', '#e6e9ee', '#9aa1ab'))
def pumpkin():
    p = lambda f, u, v: '#b8620f' if u % 4 == 3 else noise('#e38a1f', '#f09c33', '#cf7a17')(f, u, v); GLOW.update(('#ffd75e', '#ffeb9a'))
    M = '...aa......aa... ..aaaa....aaaa.. .aaaaa....aaaaa. ................ .......aa....... ................ .aa..........aa. .aaaa.aa.aaaaaa. ..aaaaaaaaaaaa.. ...aaa.aa.aaa...'.split()
    cube(lambda f, u, v: ('#ffeb9a' if v % 2 else '#ffd75e') if 3 <= v <= 12 and M[v - 3][u] == 'a' else p(f, u, v), p, p); box(-1.5, 6.5, 16, 3, 3, 3, noise('#6b7a2c', '#7d8d38'))

def creeper(): s = noise('#5bb350', '#79cf6a', '#418a3a'); head('babaabab ababbaba bccabccb accbaccb abaccaba baccccab abccccba bacaacab', '#5bb350 #79cf6a #0e1a0d', s)
def enderman(): GLOW.update(('#e57bff', '#b52fe0')); s = noise('#17161c', '#24222c', '#0f0e13'); head('aabaaaba abaaabaa aaaaabaa baaaaaaa cdcaacdc aabaaaba abaaaaab aaabaaaa', '#17161c #24222c #e57bff #b52fe0', s)
def person(eyes): head('aaaaaaaa aaaaaaaa abbbbbba bbbbbbbb bccbbccb bbbddbbb bbeeeebb bbbbbbbb', f'#3d2715 #c78f6c {eyes} #a86f50 #7d4c33', human(('#3d2715', '#4a301b', '#321f10'), ('#c78f6c', '#cf9874', '#b98260')), noise('#3d2715', '#4a301b', '#321f10'))
def herobrine(): GLOW.add('#ffffff'); person('#ffffff')
def player(): head('aaaaaaaa aaaaaaaa abbbbbba bbbbbbbb bcdbbdcb bbbeebbb bbffffbb bbbbbbbb', '#4a2f1b #d3a07c #fdfdfd #2c63d6 #b27c5b #8a5a41', human(('#4a2f1b', '#593a22', '#3c2514'), ('#d3a07c', '#dcaa86', '#c5926e')), noise('#4a2f1b', '#593a22', '#3c2514'))
def zombie(): head('abaabaab baaaabaa aaabaaaa abaaaaba accaacca aaabbaaa abaddaaa aaaaabaa', '#4f8f45 #447d3b #0f170e #376a30', noise('#4f8f45', '#5da152', '#447d3b'))
def skeleton(): head('aabaaaba abaaabaa aaaaaaab baaabaaa accaacca aaabbaaa adcdcdca abaaaaba', '#c6c9cc #b2b5b9 #26282b #7f8387', noise('#c6c9cc', '#d6d9dc', '#b2b5b9'))
def bones(x, y, z, s, eye):
    g = grid('aabaaaba abaaabaa aaaaaaab baaabaaa accaacca aaabbaaa adcdcdca abaaaaba', f'#232326 #2f2f33 {eye} #5c5c62'); n = noise('#232326', '#2f2f33', '#19191b'); box(x, y, z, s, s, s, lambda f, u, v: g(u, v) if f == 'F' else n(f, u, v), 8 / s)
def wither(): GLOW.update(('#eef6ff',)); bones(-4, 0, 6, 8, '#eef6ff'); bones(-11.2, 1.5, 3.6, 6, '#eef6ff'); bones(5.2, 1.5, 3.6, 6, '#eef6ff'); n = noise('#232326', '#2f2f33', '#19191b'); box(-10, 3, 1.2, 20, 3, 2.4, n); box(-1.5, 3, -6, 3, 3, 7.2, n); box(-5, 3, -1.6, 10, 2, 1.8, n); box(-4, 3, -4.8, 8, 2, 1.8, n)
def witherskull(): bones(-4, 0, 0, 8, '#050506')
def dragon():
    n = noise('#16151a', '#222027', '#0d0c10'); g = noise('#6d6b73', '#85838c', '#5a5860'); GLOW.update(('#f08bff', '#c42bf0'))
    box(-8, 12, 2, 16, 16, 16, lambda f, u, v: ('#f08bff' if u in (3, 12) else '#c42bf0') if f == 'F' and 5 <= v <= 6 and (2 <= u <= 4 or 11 <= u <= 13) else '#c42bf0' if f == 'R' and 5 <= v <= 6 and u < 3 else n(f, u, v))
    box(-6, -4, 6, 12, 16, 5, n); box(-6, -4, 0, 12, 16, 4, n); box(-5, -3, 4, 10, 15, 2, lambda f, u, v: '#d9d4cc' if (u % 2 == 0 and f in 'FRL') else '#4a1430')
    for x in (-5, 3): box(x, 18, 18, 2, 6, 4, g); box(x, -2, 11, 2, 4, 2, g)
def pig(): head('abaaabaa aaabaaab aaaaaaaa cdaaaadc aaaaaaaa abaaaaba aaabaaaa aaaaaaba', '#ee9f9c #e58d8a #ffffff #1b1b1b', noise('#ee9f9c', '#f5b1ae', '#e58d8a')); box(-2, -1, 1, 4, 1, 3, lambda f, u, v: '#8f4444' if f == 'F' and v == 1 and u in (0, 3) else '#f6bcb9')
def cow(): head('aabbbaaa aabbbbaa aabbbaaa cdabbadc aaabbaaa abbbbbba bbbbbbbb bbbbbbbb', '#4b3524 #e4e0da #ffffff #141414', noise('#4b3524', '#5a4130', '#3d2a1b')); box(-2.5, -.6, 0, 5, .6, 3, lambda f, u, v: '#7a5a52' if f == 'F' and v == 1 and u in (0, 4) else '#d9b8b0'); [box(x, 3, 7, 1, 1, 3, noise('#d8d2c4', '#efeadd')) for x in (-5, 4)]
def sheep(): w = noise('#e9e7e2', '#f7f5f0', '#d8d5ce'); box(-4.6, .8, -.4, 9.2, 8, 9, w); g = grid('aaaaaa abbbba cdbbdc bbbbbb bbeebb bbffbb', '#f2efe9 #d9b8a4 #ffffff #1b1b1b #e8a9a4 #b8867a'); box(-3, -.6, 1, 6, 6, 6, lambda f, u, v: g(u, v) if f == 'F' else '#cfae9a')
def wolf():
    n = noise('#cfcac6', '#dedad6', '#b9b3ae'); g = grid('aabbaa aaaaaa cdaadc aaaaaa abbbba bbbbbb', '#cfcac6 #b9b3ae #ffffff #1b1b1b'); box(-3, 0, 0, 6, 5, 6, lambda f, u, v: g(u, v) if f == 'F' else n(f, u, v)); box(-1.5, -4, 0, 3, 4, 3, lambda f, u, v: '#1b1b1b' if f == 'F' and v == 0 and u == 1 or f == 'T' and v == 3 and u == 1 else '#efe8dd' if v < 2 else '#cdbfae'); [box(x, 2, 6, 2, 1, 2, lambda f, u, v: '#8b7d74' if f == 'F' else '#b9b3ae') for x in (-3, 1)]
def fox():
    o = noise('#e8803a', '#f29148', '#d86f2c'); g = grid('aaaaaaaa aaaaaaaa abaaaaba bdaaaadb bbaaaabb bbbccbbb', '#e8803a #f6efe6 #f6efe6 #1a1a1a'); box(-4, 0, 0, 8, 6, 6, lambda f, u, v: g(u, v) if f == 'F' else '#f6efe6' if v > 3 and f in 'RL' else o(f, u, v)); box(-2, -3, 0, 4, 3, 2, lambda f, u, v: '#1a1a1a' if v == 0 and (f == 'F' and u in (1, 2)) or f == 'T' and v == 2 and u in (1, 2) else '#f6efe6'); [box(x, 1, 6, 2, 1, 2, lambda f, u, v: '#2b1a12' if v == 0 else '#e8803a') for x in (-4, 2)]
def chicken(): w = noise('#f1f0ec', '#ffffff', '#dddbd5'); box(-2, 0, 0, 4, 3, 6, lambda f, u, v: '#111111' if v == 1 and (f == 'F' and u in (0, 3)) else w(f, u, v)); box(-2, -2, 2, 4, 2, 2, lambda f, u, v: '#e8a22a' if f != 'F' or v == 0 else '#c9861b'); box(-1, -1, 0, 2, 1, 2, one('#d3281f'))
def bee():
    y, k = noise('#efb83a', '#f8cb52', '#e0a529'), noise('#3a2418', '#4a2f20', '#2c1a11')
    def s(f, u, v):
        d = v if f in 'T' else u
        if f == 'F': return '#241510' if u in (0, 6) and 2 <= v <= 4 else '#9fd8f0' if u in (1, 5) and v in (2, 3) else '#efb83a' if v else '#4a2f20'
        d = 9 - v if f == 'T' else u if f == 'R' else 9 - u; return k(f, u, v) if d in (3, 4, 7, 8) else y(f, u, v)
    box(-3.5, 0, 0, 7, 10, 7, s); [box(x, -3, 5, 1, 3, 2, one('#3a2418')) for x in (-2.5, 1.5)]; box(-.5, 10, 3, 1, 2, 1, one('#241510'))
    w = lambda f, u, v: '#dcecf5' if (u + v) % 3 else '#b9d6e8'; box(-7.5, 2.5, 7.2, 6, 5, .5, w); box(1.5, 2.5, 7.2, 6, 5, .5, w); [box(x, y0, -2, 1, 1, 2, one('#241510')) for x in (-2, 1) for y0 in (2, 5, 8)]
def spider(): n = noise('#33291f', '#433629', '#251d15'); g = grid('abaaaaba aaabaaaa abaaaaba acaaaaca accaacca aaccccaa abccccba aacaacaa', '#33291f #433629 #ff2b2b'); GLOW.add('#ff2b2b'); box(-4, 0, 0, 8, 8, 8, lambda f, u, v: g(u, v) if f == 'F' else n(f, u, v)); [box(x, -1.5, .4, 1.6, 1.5, 2.6, n) for x in (-2.6, 1)]
def slime():
    head('abaaaaba aaaaaaaa accaacca accaacca aaaaaaaa aaaacaaa aaaaaaaa abaaaaba', '#7ccb66 #6ab855 #24491d', lambda f, u, v: '#94dd7f' if u in (0, 7) or v in (0, 7) else '#7ccb66' if (u + v) % 4 else '#6ab855')
def villager(): s = noise('#c08f6f', '#ca9a7a', '#b28262'); box(-4, 0, 0, 8, 8, 10, lambda f, u, v: ('#4a2b1b' if v == 3 and 1 <= u <= 6 else '#ffffff' if v == 4 and u in (1, 6) else '#2f8f3f' if v == 4 and u in (2, 5) else '#7a4a35' if v == 8 and 2 <= u <= 5 else s(f, u, v)) if f == 'F' else s(f, u, v)); box(-1, -2, 1, 2, 2, 4, noise('#b27f60', '#a87456'))

SW = '.............bbb ............bcab ...........bcab. ..........bcab.. .........bcab... ........bcab.... .......bcab..... ..dd..bcab...... ..ded.cab....... ...deaab........ ....dedd........ ...fgded........ ..fgf.dd........ ddgf............ ded............. ddd.............'
def sword(): flat(SW, '#49d8e8 #1f7f8c #b9fbff #14525c #2ca3b3 #5a3d20 #86602f')
def pickaxe(): flat('.....ddddd...... ....dccccaad.... .....dddaaaad... ........dfaaad.. ........fgfaad.. .......fgf.daad. ......fgf..daad. .....fgf....dad. ....fgf.....dad. ...fgf......dad. ..fgf.......dd.. .fgf............ fgf............. gf..............', '#49d8e8 #1f7f8c #b9fbff #14525c #2ca3b3 #5a3d20 #86602f')
def heart(): flat('.ddd...ddd. daaadddaaad dacaaaaaaad daccaaaaaad daaaaaaaabd .daaaaaabd. ..daaaabd.. ...daabd... ....dbd.... .....d.....', '#ee2b3c #b3152a #ffb3ba #3b0710', 2)
def meat(): flat('.....ddddd... ...ddbbbaad.. ..dbbccbaaad. .dbbccbbaaaad .dbcbbbaaaaad .dbbbaaaaaad. .dbaaaaaaed.. ..dddaaaed... ....dddfgd... ......dfggd.. .......dggfgd ........dgggd .........ddd.', '#b5602e #d5813f #f2ab66 #3d1c0c #8a431d #d9d3c4 #f6f2e8', 2)
def netherstar(): flat('.......b....... .......b....... ......cac...... ......cac...... ...b..cac..b... ....bcaaacb.... ..cccaaaaaccc.. bbaaaaaaaaaaabb ..cccaaaaaccc.. ....bcaaacb.... ...b..cac..b... ......cac...... ......cac...... .......b....... .......b.......', '#eef3ff #8fa3c4 #ffe9a0', 1.4)
def ball():
    GLOW.update(('#5ff0d0',)); c = [noise('#0f5f56', '#17786c', '#0b4a44'), noise('#1fa08d', '#2bb8a1', '#17786c'), one('#5ff0d0')]
    for x in range(-6, 6):
        for y in range(-6, 6):
            for z in range(-6, 6):
                r = math.dist((x + .5, y + .5, z + .5), (0, 0, 0))
                if 4.7 < r < 6: k = math.dist((x, y, z), (2, -5, 1)); box(x, y, z, 1, 1, 1, c[2] if k < 2 else c[1] if k < 4 else c[0])
# ---- mod loaders and libraries ----
def anvil(a, b, c): n = noise(a, b, c); box(-6, 0, 0, 12, 10, 3, n); box(-4, 2, 3, 8, 6, 2, n); box(-3, 3, 5, 6, 4, 4, n); box(-10, 1, 9, 18, 8, 6, n); box(8, 2, 11, 4, 6, 4, n)
def forge(): anvil('#dfe5ee', '#f4f7fb', '#c3ccd9')
def fabric():
    c = lambda f, u, v: '#8d8266' if (u + v * 2) % 7 == 0 else noise('#dbd0b4', '#e9e0c8', '#c6bb9d')(f, u, v)
    for x0, x1, z0, z1 in ((2, 6, 0, 8), (1, 7, 1, 7), (0, 8, 2, 6)): box(-9, x0, z0 + 5, 18, x1 - x0, z1 - z0, lambda f, u, v: ('#7a6f55' if (u + v) % 2 else '#b5aa8c') if f in 'RL' else c(f, u, v))
    box(-7, -.6, -5, 14, 1.6, 14, lambda f, u, v: None if v == 13 and u % 3 == 1 else c(f, u, v))
def neoforge():
    o = noise('#d7742f', '#e6863d', '#bf6323'); g = grid('aabaabaa aaabbaaa aaaaaaaa aedaadea bbcaacbb bccccccb .bccccb. ..bddb..', '#e07d36 #a9531c #f3dcc2 #2a2f3a #8fe0ff'); box(-4, 0, 0, 8, 5, 8, lambda f, u, v: g(u, v) if f == 'F' else o(f, u, v)); [(box(x, 1, 8, 3, 2, 2, o), box(x + .5, 1, 10, 2, 2, 1.5, noise('#3a2a22', '#4b372c'))) for x in (-4, 1)]
def quilt():
    C = ['#9722ff', '#dc29dd', '#27a2fd', '#dc29dd', '#27a2fd', '#9722ff', '#27a2fd', '#9722ff', None]
    for i, c in enumerate(C):
        if c: box(-9 + i % 3 * 6.2, 0, 12.4 - i // 3 * 6.2, 5.6, 3, 5.6, lambda f, u, v: '#ffffff' if f == 'F' and (u in (0, 5) or v in (0, 5)) and (u + v) % 2 else c)
    for k in range(-3, 4): w = 3.6 - abs(k); box(6.2 - w, -.6, 2.8 + k - .5, w * 2, 3, 1, one('#9722ff')) if w > 0 else None
def svg(name, color):
    before = set(bpy.data.objects); bpy.ops.import_curve.svg(filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), 'logos', name + '.svg')); new = [o for o in bpy.data.objects if o not in before and o.type == 'CURVE']; m = bpy.data.materials.new(name); m.use_nodes = True; b = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'); b.inputs['Base Color'].default_value = (*lin(color), 1); b.inputs['Roughness'].default_value = .35
    for o in new:
        k = 16 / .00635 / 1.0; o.data.extrude = .0009; o.data.bevel_depth = .00012; o.data.materials.clear(); o.data.materials.append(m); o.matrix_world = Matrix.Rotation(math.pi / 2, 4, 'X') @ Matrix.Scale(k, 4) @ o.matrix_world
    return new

ICONS = {
    'grass': (grass, 45), 'creeper': creeper, 'bee': bee, 'enderman': enderman, 'wither': wither, 'dragon': dragon, 'herobrine': herobrine, 'player': player, 'zombie': zombie, 'skeleton': skeleton, 'witherskull': witherskull, 'spider': spider, 'slime': slime,
    'pig': pig, 'cow': cow, 'sheep': sheep, 'chicken': chicken, 'fox': fox, 'wolf': wolf, 'villager': villager,
    'dirt': (dirt, 45), 'stone': (stone, 45), 'planks': (plank, 45), 'brick': (bricks, 45), 'obsidian': (obsidian, 45), 'tnt': (tnt, 45), 'bookshelf': (bookshelf, 45), 'crafting': (table, 45), 'furnace': (furnace, 35), 'chest': (chest, 35), 'pumpkin': (pumpkin, 35), 'portal': portal, 'lava': (lava, 45), 'ice': (ice, 45),
    'iron': (lambda: ore(('#dcdcdc', '#e8e8e8', '#cfcfcf'), '#ffffff', '#a8a8a8'), 45), 'gold': (lambda: ore(('#f5cd3d', '#fbe06d', '#e8b92c'), '#fff3a8', '#c98f1b'), 45), 'diamond': (lambda: ore(('#5fe3dc', '#86f1ea', '#46cfc9'), '#c9fffb', '#2a9f9e'), 45), 'emerald': (lambda: ore(('#2fcb5e', '#56e37f', '#22ad4c'), '#a9ffc3', '#14803a'), 45), 'netherite': (lambda: ore(('#443f42', '#524c4f', '#383437'), '#6b6467', '#231f21'), 45),
    'sword': sword, 'pickaxe': pickaxe, 'heart': heart, 'meat': meat, 'enderpearl': ball, 'netherstar': netherstar,
    'fabric': fabric, 'forge': forge, 'neoforge': neoforge, 'quilt': quilt, 'modrinth': lambda: svg('modrinth', '#1bd96a'), 'curseforge': lambda: svg('curseforge', '#f16436'),
}
def lin(h): return [((int(h[i:i + 2], 16) / 255) ** 2.2) for i in (1, 3, 5)]
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene; sc.render.engine = 'CYCLES'; cy = sc.cycles; cy.samples = 40; cy.use_denoising = True; cy.device = 'GPU'; sc.render.use_persistent_data = False
try: bpy.ops.preferences.addon_enable(module='io_curve_svg')
except Exception as e: print('svg importer', e)
pr = bpy.context.preferences.addons['cycles'].preferences; pr.compute_device_type = 'CUDA'; pr.get_devices()
for d in pr.devices: d.use = d.type == 'CUDA'
sc.render.resolution_x = sc.render.resolution_y = 192; sc.render.film_transparent = True; sc.view_settings.view_transform = 'Standard'; sc.render.image_settings.file_format = 'PNG'; sc.render.image_settings.color_mode = 'RGBA'
mats = {}
for g in (0, 1):
    m = mats[g] = bpy.data.materials.new('pixels'); m.use_nodes = True; b = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'); a = m.node_tree.nodes.new('ShaderNodeVertexColor'); a.layer_name = 'c'; m.node_tree.links.new(a.outputs[0], b.inputs['Base Color']); b.inputs['Roughness'].default_value = .6; b.inputs['Specular IOR Level'].default_value = .25
    if g: m.node_tree.links.new(a.outputs[0], b.inputs['Emission Color']); b.inputs['Emission Strength'].default_value = .75
w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True; n = next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND'); n.inputs[0].default_value = (.75, .85, 1, 1); n.inputs[1].default_value = .55
def sun(rot, col, e): d = bpy.data.lights.new('s', 'SUN'); d.color = col; d.energy = e; d.angle = .2; o = bpy.data.objects.new('s', d); o.rotation_euler = rot; sc.collection.objects.link(o)
sun((math.radians(38), 0, math.radians(-28)), (1, .97, .92), 3.1); sun((math.radians(75), 0, math.radians(75)), (.35, .6, 1), 1.2)
cam = bpy.data.cameras.new('c'); cam.type = 'ORTHO'; co = bpy.data.objects.new('c', cam); sc.collection.objects.link(co); sc.camera = co
for name, f in ICONS.items():
    if only and name not in only: continue
    f, yaw = f if isinstance(f, tuple) else (f, 28); Q.clear(); GLOW.clear(); R.seed(name); made = f() or []; pts = []
    if Q:
        me = bpy.data.meshes.new(name); me.from_pydata([p for q, _ in Q for p in q], [], [tuple(range(i * 4, i * 4 + 4)) for i in range(len(Q))]); me.materials.append(mats[0]); me.materials.append(mats[1]); l = me.color_attributes.new('c', 'FLOAT_COLOR', 'CORNER')
        for i, (_, c) in enumerate(Q):
            me.polygons[i].material_index = c in GLOW; k = (*lin(c), 1)
            for j in range(4): l.data[i * 4 + j].color = k
        o = bpy.data.objects.new(name, me); sc.collection.objects.link(o); made = [o]; pts = [v.co.copy() for v in me.vertices]
    else: bpy.context.view_layer.update(); pts = [o.matrix_world @ Vector(c) for o in made for c in o.bound_box]
    a, e = math.radians(yaw), math.radians(26); back = Vector((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e))); rot = back.to_track_quat('Z', 'Y'); rx, up = rot @ Vector((1, 0, 0)), rot @ Vector((0, 1, 0))
    xs, ys = [p.dot(rx) for p in pts], [p.dot(up) for p in pts]; zs = [p.dot(back) for p in pts]; co.rotation_euler = rot.to_euler(); co.location = rx * (max(xs) + min(xs)) / 2 + up * (max(ys) + min(ys)) / 2 + back * (max(zs) + 50); cam.clip_end = 1000; cam.ortho_scale = max(max(xs) - min(xs), max(ys) - min(ys)) * 1.05
    sc.render.filepath = os.path.join(os.path.abspath(out), name + '.png'); bpy.ops.render.render(write_still=True)
    for o in made: bpy.data.objects.remove(o)
