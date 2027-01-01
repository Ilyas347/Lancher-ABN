"""Renders a scene of the lobby file. "empty" leaves out the player and stand, which the launcher draws itself.
blender -b LOBBY.blend -P brand/render.py -- Room|Gate OUT.png [samples] [scale%] [empty]"""
import bpy, sys, os
name, out, *rest = sys.argv[sys.argv.index('--') + 1:]
sc = bpy.data.scenes[name]; sc.cycles.samples = int(rest[0]) if rest else 64; sc.render.resolution_percentage = int(rest[1]) if len(rest) > 1 else 100; sc.render.filepath = os.path.abspath(out)
pr = bpy.context.preferences.addons['cycles'].preferences
for kind in ('OPTIX', 'CUDA'):
    try:
        pr.compute_device_type = kind; pr.get_devices()
        if any(d.type == kind for d in pr.devices):
            for d in pr.devices: d.use = d.type == kind
            break
    except Exception as e: print(kind, e)
if 'empty' in rest:
    for c in ('Player', 'Stand'): bpy.data.collections[c].hide_render = True
    bpy.data.objects['Stand glow'].hide_render = True
bpy.ops.render.render(write_still=True, scene=name)
