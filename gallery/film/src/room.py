"""The last shot's set. Run with Blender 4.3 in background mode.

The camera looks straight at a blank sheet of A2. The film places the
actual SVG in the frame so a change to the example needs no new render.
"""

import random
import sys
from math import cos, pi, sin, tau
from pathlib import Path

import bpy
from mathutils import Quaternion, Vector

output, width, samples = sys.argv[sys.argv.index("--") + 1 :]
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
rng = random.Random(149)
desk = -0.46


def link(obj):
    scene.collection.objects.link(obj)
    return obj


def material(name, rgb, roughness=0.6, metal=0, grain=None, depth=0.00015):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nodes, wire = mat.node_tree.nodes, mat.node_tree.links.new
    bsdf = nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*rgb, 1)
    bsdf.inputs["Metallic"].default_value = metal
    bsdf.inputs["Roughness"].default_value = roughness
    if name == "Leaf":
        transmission = nodes.new("ShaderNodeBsdfTranslucent")
        transmission.inputs[0].default_value = (*rgb, 1)
        blend = nodes.new("ShaderNodeMixShader")
        blend.inputs[0].default_value = 0.32
        wire(bsdf.outputs[0], blend.inputs[1])
        wire(transmission.outputs[0], blend.inputs[2])
        wire(blend.outputs[0], nodes.get("Material Output").inputs[0])
    if grain:
        stretch = nodes.new("ShaderNodeVectorMath")
        stretch.operation = "MULTIPLY"
        stretch.inputs[1].default_value = grain
        wire(nodes.new("ShaderNodeTexCoord").outputs["Object"], stretch.inputs[0])
        noise = nodes.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = 1
        noise.inputs["Detail"].default_value = 5
        noise.inputs["Roughness"].default_value = 0.65
        wire(stretch.outputs[0], noise.inputs["Vector"])
        tint = nodes.new("ShaderNodeValToRGB")
        for stop, k in zip(tint.color_ramp.elements, (0.55, 1.18)):
            stop.position = 0.15 if k < 1 else 0.85
            stop.color = (*(min(1, c * k) for c in rgb), 1)
        wire(noise.outputs["Fac"], tint.inputs[0])
        wire(tint.outputs[0], bsdf.inputs["Base Color"])
        bump = nodes.new("ShaderNodeBump")
        bump.inputs["Distance"].default_value = depth
        bump.inputs["Strength"].default_value = 0.55
        wire(noise.outputs["Fac"], bump.inputs["Height"])
        wire(bump.outputs[0], bsdf.inputs["Normal"])
    return mat


def finish(obj, mat, bevel=0):
    obj.data.materials.append(mat)
    if bevel:
        edge = obj.modifiers.new("Soft edge", "BEVEL")
        edge.width = bevel
        edge.segments = 4
        edge.harden_normals = True
    return obj


def box(p, dims, mat, bevel=0):
    bpy.ops.mesh.primitive_cube_add(size=1, location=p)
    cube = bpy.context.object
    cube.dimensions = dims
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    return finish(cube, mat, bevel)


def tube(points, r, mat, loop=False):
    curve = bpy.data.curves.new("Line", "CURVE")
    curve.dimensions = "3D"
    curve.bevel_depth, curve.bevel_resolution = r, 3
    spline = curve.splines.new("POLY")
    spline.points.add(len(points) - 1)
    for v, p in zip(spline.points, points):
        v.co = (*p, 1)
    spline.use_cyclic_u = loop
    return finish(link(bpy.data.objects.new("Line", curve)), mat)


def form(name, pts, faces, mat):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(pts, [], faces)
    for face in mesh.polygons:
        face.use_smooth = True
    return finish(link(bpy.data.objects.new(name, mesh)), mat)


def turned(at, profile, mat):
    pts, faces = [], []
    n = 96
    for r, h in profile:
        for j in range(n):
            a = tau * j / n
            k = len(pts)
            pts.append(Vector(at) + Vector((r * cos(a), r * sin(a), h)))
            if k >= n:
                m = k + 1 if j < n - 1 else k + 1 - n
                faces.append((k - n, m - n, m, k))
    obj = form("Turned", pts, faces, mat)
    obj.modifiers.new("Polish", "SUBSURF").render_levels = 2
    return obj


walnut = material("Walnut", (0.107, 0.043, 0.019), 0.32, grain=(4, 104, 96), depth=0.0003)
oak = material("Smoked oak", (0.043, 0.022, 0.018), 0.32, grain=(6, 120, 99))
bronze = material("Aged bronze", (0.31, 0.13, 0.055), 0.32, 0.8)
brass = material("Brass", (0.76, 0.42, 0.14), 0.27, 0.87, grain=(280,) * 3, depth=0.00003)
linen = material("Linen", (0.57, 0.503, 0.42), 0.87, grain=(1200,) * 3)
paper = material("Cotton paper", (0.92, 0.90, 0.84), 0.89)
wall = material("Midnight plaster", (0.017, 0.018, 0.041), 0.92, grain=(17,) * 3, depth=0.00054)
box((0, 0.073, 0.5), (6, 0.05, 4), wall)
box((0, -0.159, desk - 0.025), (4, 0.41, 0.05), walnut, 0.004)
box((0, -0.361, desk - 0.038), (4, 0.008, 0.003), brass, 0.0009)
box((0, -0.215, desk - 0.07), (4, 0.26, 0.044), oak, 0.006)

# The mat, two brass fillets and bevelled rails surround a 420 × 594 mm print.
box((0, 0.025, 0), (0.54, 0.043, 0.714), oak, 0.002)
box((0, 0.002, 0), (0.513, 0.003, 0.687), linen, 0.0006)
box((0, 0, 0), (0.420, 0.0007, 0.594), paper, 0.0003)
for side in (-1, 1):
    for x, y, w, d, mat in (
        (0.261, -0.008, 0.026, 0.039, oak),
        (0.271, -0.027, 0.002, 0.004, bronze),
        (0.250, -0.028, 0.003, 0.004, brass),
        (0.246, -0.013, 0.006, 0.021, bronze),
        (0.243, -0.011, 0.002, 0.018, brass),
        (0.217, -0.001, 0.001, 0.001, brass),
    ):
        box((side * x, y, 0), (w, d, 2 * x + 0.174 + w), mat, min(w / 4, 0.002))
        box((0, y, side * (x + 0.087)), (2 * x - w, d, w), mat, min(w / 4, 0.002))

# Cloth-bound books with raised spines and foil rules.
pages = material("Pages", (0.47, 0.34, 0.17), grain=(3, 3, 580))
height = desk
for i, rgb in enumerate(((0.055, 0.089, 0.123), (0.163, 0.052, 0.034), (0.028, 0.10, 0.105))):
    previous = set(scene.objects)
    binding = material("Cloth", rgb, 0.65, grain=(480,) * 3)
    h = [0.044, 0.033, 0.037][i]
    length = [0.305, 0.267, 0.245][i]
    x, y = -0.475 + (i % 2) * 0.014, -0.14 + i * 0.005
    for top in (0.003, h - 0.003):
        box((x, y, height + top), (length, 0.188, 0.006), binding, 0.0017)
    box((x, y, height + h / 2), (length - 0.011, 0.179, h - 0.006), pages, 0.002)
    box((x, y - 0.091, height + h / 2), (length, 0.013, h - 0.002), binding, 0.006)
    for side in [-1, 1]:
        for inset in [0.011, 0.015, 0.042]:
            u = x + side * (length / 2 - inset)
            box((u, y - 0.0975, height + h / 2), (0.0017, 0.001, h - 0.007), brass, 0.0005)
    for j in (-1, 0, 1):
        s = 0.005 if j else 0.009
        mark = box((x + j * 0.016, y - 0.0977, height + h / 2), (s, 0.001, s), brass, 0.0003)
        mark.rotation_euler.y = pi / 4
    twist = [0.024, -0.063, 0.018][i]
    centre = Vector((x, y, 0))
    for part in set(scene.objects) - previous:
        part.rotation_euler.z = twist
        part.location = centre + Quaternion((0, 0, 1), twist) @ (part.location - centre)
    height += h

# A brass orrery echoes the Rust example in the frame.
base = (-0.475, -0.123, height)
turned(
    base,
    [
        (0, 0),
        (0.061, 0),
        (0.063, 0.005),
        (0.061, 0.009),
        (0.05, 0.011),
        (0.049, 0.015),
        (0.037, 0.016),
        (0.019, 0.021),
        (0.012, 0.028),
        (0.009, 0.042),
        (0.013, 0.044),
        (0.009, 0.05),
        (0.005, 0.052),
    ],
    bronze,
)
turned(base, [(0.05, 0.011), (0.051, 0.013), (0.049, 0.015)], brass)
hub = Vector(base) + Vector((0, 0, 0.148))
axis = Vector((0.41, 0, 1)).normalized()
tube([hub - 0.107 * axis, hub + 0.107 * axis], 0.0016, bronze)


def bead(p, r, mat):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, radius=r, location=p)
    obj = finish(bpy.context.object, mat)
    for face in obj.data.polygons:
        face.use_smooth = True


bead(hub, 0.024, brass)
for side in (-1, 1):
    bead(hub + side * 0.105 * axis, 0.005, brass)
for j, (r, normal) in enumerate(
    [
        (0.1, (0, -1, 0)),
        (0.096, (1, -0.26, -0.4)),
        (0.089, (0, -0.2, 1)),
        (0.072, (0.45, 0.33, 0.89)),
        (0.053, (-0.89, 0.45, 0.23)),
    ]
):
    rotation = Vector(normal).to_track_quat("Z", "Y")
    orbit = [
        hub + rotation @ Vector((r * cos(a * tau / 160), r * sin(a * tau / 160), 0))
        for a in range(160)
    ]
    tube(orbit, 0.0031 if j == 0 else 0.0015, brass, True)
    if j >= 2:
        bead(orbit[13 * j], 0.0065, brass)

# Wheel-thrown celadon and cut branches.
pot = material("Celadon", (0.033, 0.125, 0.13), 0.2, grain=(68,) * 3, depth=0.00037)
origin = Vector((0.426, -0.14, desk))
turned(
    origin,
    [
        (0, 0),
        (0.055, 0),
        (0.055, 0.007),
        (0.072, 0.026),
        (0.079, 0.06),
        (0.08, 0.096),
        (0.076, 0.122),
        (0.068, 0.144),
        (0.05, 0.162),
        (0.035, 0.173),
        (0.029, 0.18),
        (0.027, 0.186),
        (0.027, 0.212),
        (0.029, 0.214),
        (0.028, 0.218),
        (0.023, 0.218),
        (0.022, 0.19),
        (0.032, 0.157),
        (0.03, 0.10),
        (0, 0.085),
    ],
    pot,
)
turned(origin, [(0.029, 0.214), (0.029, 0.216), (0.0285, 0.217)], brass)
twig = material("Bark", (0.117, 0.074, 0.026))
leaves = [
    material("Leaf", rgb, 0.55)
    for rgb in [
        (0.042, 0.135, 0.073),
        (0.048, 0.126, 0.092),
        (0.07, 0.155, 0.114),
        (0.114, 0.24, 0.142),
    ]
]


def leaf(base, tip, phase):
    along = tip - base
    across = along.cross(Vector((0.3, -1, 0.1))).normalized()
    across.rotate(Quaternion(along, phase))
    pts, faces, vein = [], [], []
    curl = rng.uniform(-0.027, 0.032)
    twist = rng.uniform(-0.75, 0.75)
    for i in range(13):
        t = i / 12
        u = base + t * along + Vector((0, curl, 0.017)) * sin(pi * t)
        vein.append(u)
        width = 0.21 * along.length * sin(t * pi) ** 0.8
        span = Quaternion(along, twist * t) @ across
        for j in (-1, 0, 1):
            pts.append(u + j * width * span + Vector((0, width * 0.28 * abs(j), 0)))
        for k in range(3 * i, 3 * i + 2) if i else ():
            faces.append((k - 3, k - 2, k + 1, k))
    form("Leaf", pts, faces, rng.choice(leaves))
    tube(vein, 0.00021, leaves[3])


def branch_stem(dx, dy, dz, count):
    def stem(t):
        return origin + Vector((dx * t**1.6, dy * t - 0.014 * sin(t * 7), 0.197 + dz * t))

    tube([origin + Vector((0, 0, 0.153))] + [stem(i / 40) for i in range(41)], 0.0018, twig)
    for i in range(count):
        t = 0.10 + 0.89 * i / (count - 1)
        angle = i * 2.4 + 15 * dx
        branch = Vector((0.049 * cos(angle), 0.038 * sin(angle), 0.003 + rng.random() * 0.06))
        base = stem(t)
        tube([base, base + branch * 0.36], 0.0009, twig)
        leaf(base + branch * 0.29, base + branch * 1.63, rng.uniform(-0.88, 0.88))


for dx, dy, dz, count in [
    (-0.107, 0.045, 0.391, 11),
    (0.103, 0.025, 0.49, 14),
    (0.097, -0.025, 0.315, 10),
    (-0.026, -0.029, 0.24, 7),
]:
    branch_stem(dx, dy, dz, count)


def lamp(p, aim, size, power, rgb):
    light = bpy.data.lights.new("Window", "AREA")
    light.color, light.energy, light.size = rgb, power, size
    light.shape = "DISK"
    obj = link(bpy.data.objects.new("Window", light))
    obj.location = p
    obj.rotation_euler = (Vector(aim) - Vector(p)).to_track_quat("-Z", "Y").to_euler()


lamp((1.65, -1.54, 1.85), (0, 0, 0), 0.37, 164, (1, 0.79, 0.52))
lamp((-0.85, -1.65, 0.34), (0, 0, -0.1), 1.55, 29, (0.53, 0.65, 1))
lamp((0.85, -0.88, 0.61), (0.3, 0, -0.16), 0.84, 17, (1, 0.72, 0.47))
# Evening light through the window at camera right.
for x, z, span, height in [(1.098, 1.24, 0.09, 3), (0.37, 1.24, 0.38, 3), (0.95, 1.21, 2, 0.095)]:
    bar = box((x, -0.79, z), (span, 0.02, height), oak)
    bar.rotation_euler.y = -0.4
    bar.visible_camera = False
scene.world = bpy.data.worlds.new("Blue hour")
scene.world.color = (0.093, 0.12, 0.177)

# At the paper plane the image covers 2.2 × 1.76 m. The print centre
# projects to (0.65, 0.625) measured from the top left.
cam = bpy.data.cameras.new("Lens")
scene.camera = link(bpy.data.objects.new("Camera", cam))
scene.camera.location = (0, -3, 0)
scene.camera.rotation_euler.x = pi / 2
cam.lens = cam.sensor_width * 3 / 2.2
cam.shift_x, cam.shift_y = -0.15, 0.1
scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.samples = int(samples)
scene.cycles.use_adaptive_sampling = True
scene.cycles.adaptive_threshold = 0.024
scene.cycles.use_denoising = False
scene.render.resolution_x = int(width)
scene.render.resolution_y = int(width) * 4 // 5
scene.render.resolution_percentage = 100
scene.view_settings.view_transform = "AgX"
scene.view_settings.look = "AgX - Medium High Contrast"
scene.render.image_settings.file_format = "WEBP"
scene.render.image_settings.quality = 93
scene.render.filepath = str(Path(output).resolve())
bpy.ops.render.render(write_still=True)
