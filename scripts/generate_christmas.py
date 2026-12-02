import argparse
import hashlib
import json
import math
import pathlib
import random
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import bmesh
import bpy
from mathutils import Matrix, Vector

from generate_facility import (
    DOOR_H,
    DOOR_W,
    FUSE_PICKUP_R,
    KIT_UV_PERIOD,
    POST,
    SLAB_T,
    SNAPS,
    TILE,
    WALL_H,
    WALL_T,
    Builder,
    Palette,
    export_glb,
    glyph_text,
    kit_point,
    material,
    mesh_bounds,
    reset_scene,
    text_width,
)
from generate_halloween import frustum


def parse_args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", required=True)
    parser.add_argument("--out", required=True)
    return parser.parse_args(argv)


def make_christmas_materials():
    mats = {
        "candy_red": material("candy_red", (0.72, 0.03, 0.04), roughness=0.3),
        "candy_white": material("candy_white", (0.92, 0.9, 0.86), roughness=0.3),
        "cellophane": material("cellophane", (0.85, 0.92, 0.95), roughness=0.1, alpha=0.35),
        "conduit": material("conduit", (0.32, 0.33, 0.31), metallic=0.85, roughness=0.4),
        "steel_dark": material("steel_dark", (0.07, 0.075, 0.08), metallic=0.8, roughness=0.45),
        "pine": material("pine", (0.03, 0.16, 0.06), roughness=0.85),
        "pine_dark": material("pine_dark", (0.02, 0.1, 0.04), roughness=0.9),
        "bark": material("bark", (0.22, 0.13, 0.06), roughness=0.9),
        "wood_dark": material("wood_dark", (0.12, 0.06, 0.03), roughness=0.6),
        "paint_red": material("paint_red", (0.45, 0.04, 0.04), roughness=0.55),
        "gold": material("gold", (0.85, 0.6, 0.18), metallic=0.9, roughness=0.3),
        "silver": material("silver", (0.75, 0.76, 0.78), metallic=0.95, roughness=0.2),
        "bauble_red": material("bauble_red", (0.6, 0.02, 0.03), metallic=0.6, roughness=0.18),
        "bauble_gold": material("bauble_gold", (0.8, 0.55, 0.12), metallic=0.8, roughness=0.18),
        "bauble_blue": material("bauble_blue", (0.05, 0.12, 0.5), metallic=0.6, roughness=0.18),
        "bauble_green": material("bauble_green", (0.04, 0.35, 0.12), metallic=0.6, roughness=0.18),
        "bauble_shard": material("bauble_shard", (0.6, 0.02, 0.03), metallic=0.6, roughness=0.18),
        "star_glow": material("star_glow", (1.0, 0.82, 0.35), roughness=0.3,
                              emission=(1.0, 0.75, 0.3), strength=6.0),
        "bulb_red": material("bulb_red", (1.0, 0.1, 0.08), roughness=0.3,
                             emission=(1.0, 0.08, 0.05), strength=5.0),
        "bulb_green": material("bulb_green", (0.15, 1.0, 0.25), roughness=0.3,
                               emission=(0.1, 1.0, 0.2), strength=5.0),
        "bulb_amber": material("bulb_amber", (1.0, 0.6, 0.1), roughness=0.3,
                               emission=(1.0, 0.5, 0.05), strength=5.0),
        "bulb_blue": material("bulb_blue", (0.2, 0.35, 1.0), roughness=0.3,
                              emission=(0.15, 0.3, 1.0), strength=5.0),
        "cable": material("cable", (0.03, 0.08, 0.04), roughness=0.6),
        "paper_red": material("paper_red", (0.55, 0.04, 0.05), roughness=0.45),
        "paper_green": material("paper_green", (0.03, 0.28, 0.1), roughness=0.45),
        "paper_gold": material("paper_gold", (0.75, 0.55, 0.2), metallic=0.6, roughness=0.35),
        "paper_white": material("paper_white", (0.85, 0.85, 0.82), roughness=0.5),
        "ribbon_red": material("ribbon_red", (0.65, 0.03, 0.05), roughness=0.3, metallic=0.2),
        "ribbon_gold": material("ribbon_gold", (0.85, 0.62, 0.2), roughness=0.3, metallic=0.7),
        "ribbon_white": material("ribbon_white", (0.9, 0.9, 0.88), roughness=0.3, metallic=0.1),
        "void": material("void", (0.01, 0.01, 0.012), roughness=1.0),
        "tinsel_silver": material("tinsel_silver", (0.85, 0.87, 0.9), metallic=0.6, roughness=0.25,
                                  emission=(0.8, 0.85, 0.9), strength=0.25),
        "tinsel_gold": material("tinsel_gold", (0.95, 0.7, 0.25), metallic=0.6, roughness=0.25,
                                emission=(1.0, 0.7, 0.25), strength=0.3),
                "globe_glass": material("globe_glass", (0.75, 0.85, 0.9), roughness=0.05, alpha=0.22),
        "snow": material("snow", (0.88, 0.9, 0.93), roughness=0.85),
        "concrete": material("concrete", (0.4, 0.4, 0.38), roughness=0.9),
        "window_glow": material("window_glow", (1.0, 0.25, 0.1), roughness=0.4,
                                emission=(1.0, 0.2, 0.05), strength=4.0),
        "berry": material("berry", (0.6, 0.02, 0.03), roughness=0.3),
        "berry_white": material("berry_white", (0.9, 0.9, 0.82), roughness=0.4),
        "felt_red": material("felt_red", (0.5, 0.03, 0.04), roughness=0.95),
        "felt_green": material("felt_green", (0.03, 0.25, 0.08), roughness=0.95),
        "fur_white": material("fur_white", (0.86, 0.85, 0.82), roughness=1.0),
        "label_ink": material("label_ink", (0.05, 0.05, 0.06), roughness=0.8),
        "gingerbread": material("gingerbread", (0.45, 0.22, 0.07), roughness=0.8),
        "icing": material("icing", (0.93, 0.92, 0.88), roughness=0.5),
        "wax_red": material("wax_red", (0.55, 0.04, 0.05), roughness=0.6),
        "wick": material("wick", (0.05, 0.04, 0.03), roughness=0.9),
        "flame": material("flame", (1.0, 0.7, 0.12), roughness=0.3,
                          emission=(1.0, 0.48, 0.06), strength=5.0),
        "leather": material("leather", (0.2, 0.09, 0.04), roughness=0.7),
    }
    mats["bauble_shard"].use_backface_culling = False
    return mats


def new_verts(b, before):
    return [v for v in b.bm.verts if v not in before]


def transform_new(b, before, matrix):
    bmesh.ops.transform(b.bm, matrix=matrix, verts=new_verts(b, before))


def placed(b, matrix, build):
    before = set(b.bm.verts)
    build()
    transform_new(b, before, matrix)


def orient_face(face, outward_from):
    face.normal_update()
    if face.normal.dot(face.calc_center_median() - outward_from) < 0:
        face.normal_flip()


def add_face(b, verts, mat, outward_from, smooth=True):
    face = b.bm.faces.new(verts)
    face.material_index = b.slot(mat)
    face.smooth = smooth
    orient_face(face, outward_from)
    return face


def sphere(b, center, radius, mat, scale=(1.0, 1.0, 1.0), u=12, v=8):
    geom = bmesh.ops.create_uvsphere(b.bm, u_segments=u, v_segments=v, radius=1.0)
    m = Matrix.Translation(center) @ Matrix.Diagonal((radius * scale[0], radius * scale[1], radius * scale[2], 1.0))
    bmesh.ops.transform(b.bm, matrix=m, verts=geom["verts"])
    b._finish(geom["verts"], mat, 0.0, smooth=True)


def oriented_box(b, center, size, rot, mat):
    geom = bmesh.ops.create_cube(b.bm, size=1.0)
    m = Matrix.Translation(center) @ rot.to_4x4() @ Matrix.Diagonal((*size, 1.0))
    bmesh.ops.transform(b.bm, matrix=m, verts=geom["verts"])
    b._finish(geom["verts"], mat, 0.0)


def frames(points):
    pts = [Vector(p) for p in points]
    n = len(pts)
    tangents = []
    for i in range(n):
        a = pts[max(i - 1, 0)]
        c = pts[min(i + 1, n - 1)]
        tangents.append((c - a).normalized())
    t0 = tangents[0]
    ref = Vector((0, 0, 1)) if abs(t0.z) < 0.9 else Vector((1, 0, 0))
    normal = t0.cross(ref).normalized()
    out = []
    for i in range(n):
        if i > 0:
            normal = tangents[i - 1].rotation_difference(tangents[i]) @ normal
            normal = (normal - normal.dot(tangents[i]) * tangents[i]).normalized()
        out.append((pts[i], tangents[i], normal, tangents[i].cross(normal)))
    return out


def tube(b, points, radius, mat, segments=10, caps=True, phase=0.0):
    fr = frames(points)
    n = len(fr)
    rings = []
    for i, (p, _t, nrm, bi) in enumerate(fr):
        r = radius(i / (n - 1)) if callable(radius) else radius
        r = max(r, 0.0006)
        ring = []
        for j in range(segments):
            a = phase + 2 * math.pi * j / segments
            ring.append(b.bm.verts.new(p + r * (math.cos(a) * nrm + math.sin(a) * bi)))
        rings.append(ring)
    for i in range(n - 1):
        mid = (fr[i][0] + fr[i + 1][0]) / 2
        for j in range(segments):
            k = (j + 1) % segments
            m = mat(i, j) if callable(mat) else mat
            add_face(b, (rings[i][j], rings[i + 1][j], rings[i + 1][k], rings[i][k]), m, mid)
    if caps:
        for i, inward in ((0, 1), (n - 1, n - 2)):
            p = fr[i][0]
            centre = b.bm.verts.new(p)
            outward = p + (p - fr[inward][0])
            for j in range(segments):
                k = (j + 1) % segments
                m = mat(min(i, n - 2), j) if callable(mat) else mat
                face = b.bm.faces.new((centre, rings[i][j], rings[i][k]))
                face.material_index = b.slot(m)
                face.normal_update()
                if face.normal.dot(outward - p) < 0:
                    face.normal_flip()


def spiral_stripes(first, second, sectors, twist):
    def pick(i, j):
        return first if int(math.floor(j * sectors / SPIRAL_SEGMENTS + i * twist)) % 2 == 0 else second
    return pick


SPIRAL_SEGMENTS = 16


def torus(b, center, major, minor, mat, axis=(0, 0, 1), u=20, v=8, lump=0.0, seed=0, smooth=True):
    rng = random.Random(seed)
    rot = Vector((0, 0, 1)).rotation_difference(Vector(axis).normalized()).to_matrix()
    c = Vector(center)
    rings = []
    for i in range(u):
        a = 2 * math.pi * i / u
        bump = 1.0 + lump * (rng.random() * 2 - 1)
        ring = []
        for j in range(v):
            t = 2 * math.pi * j / v
            r = major + minor * bump * math.cos(t)
            local = Vector((r * math.cos(a), r * math.sin(a), minor * bump * math.sin(t)))
            ring.append(b.bm.verts.new(c + rot @ local))
        rings.append(ring)
    for i in range(u):
        ni = (i + 1) % u
        a = 2 * math.pi * (i + 0.5) / u
        core = c + rot @ Vector((major * math.cos(a), major * math.sin(a), 0.0))
        for j in range(v):
            nj = (j + 1) % v
            add_face(b, (rings[i][j], rings[ni][j], rings[ni][nj], rings[i][nj]), mat, core, smooth)


def star(b, center, r_out, r_in, depth, mat, points=5):
    c = Vector(center)
    front, back = [], []
    for k in range(points * 2):
        a = math.pi / 2 + k * math.pi / points
        r = r_out if k % 2 == 0 else r_in
        p = Vector((r * math.cos(a), 0.0, r * math.sin(a)))
        front.append(b.bm.verts.new(c + p + Vector((0, depth / 2, 0))))
        back.append(b.bm.verts.new(c + p - Vector((0, depth / 2, 0))))
    fc = b.bm.verts.new(c + Vector((0, depth, 0)))
    bc = b.bm.verts.new(c - Vector((0, depth, 0)))
    n = len(front)
    for k in range(n):
        m = (k + 1) % n
        add_face(b, (fc, front[k], front[m]), mat, c, smooth=False)
        add_face(b, (bc, back[k], back[m]), mat, c, smooth=False)
        add_face(b, (front[k], back[k], back[m], front[m]), mat, c, smooth=False)


def disc(b, center, rx, ry, height, mat, angle=0.0, segments=14):
    before = set(b.bm.verts)
    geom = bmesh.ops.create_cone(
        b.bm, cap_ends=True, cap_tris=b.canonical, segments=segments,
        radius1=1.0, radius2=1.0, depth=height,
    )
    m = (Matrix.Translation(center) @ Matrix.Rotation(angle, 4, "Z")
         @ Matrix.Diagonal((rx, ry, 1.0, 1.0)))
    bmesh.ops.transform(b.bm, matrix=m, verts=new_verts(b, before))
    b._finish(geom["verts"], mat, 0.0, smooth=True)


def catenary(x0, x1, z, sag, steps):
    pts = []
    for i in range(steps + 1):
        t = i / steps
        pts.append((x0 + (x1 - x0) * t, z - sag * 4 * t * (1 - t)))
    return pts


def tinsel_strand(b, points, mat, width=0.07, spacing=0.025, seed=0):
    rng = random.Random(seed)
    fr = frames(points)
    length = sum((fr[i + 1][0] - fr[i][0]).length for i in range(len(fr) - 1))
    count = max(2, int(length / spacing))
    cum = [0.0]
    for i in range(len(fr) - 1):
        cum.append(cum[-1] + (fr[i + 1][0] - fr[i][0]).length)
    seg = 0
    for k in range(count + 1):
        d = length * k / count
        while seg < len(fr) - 2 and cum[seg + 1] < d:
            seg += 1
        span = cum[seg + 1] - cum[seg] or 1.0
        t = (d - cum[seg]) / span
        p = fr[seg][0].lerp(fr[seg + 1][0], t)
        tan = fr[seg][1]
        nrm = fr[seg][2]
        twist = rng.random() * math.pi
        for s in range(3):
            a = twist + s * math.pi / 3
            across = (math.cos(a) * nrm + math.sin(a) * tan.cross(nrm)).normalized()
            thin = tan.cross(across).normalized()
            rot = Matrix((tan, across, thin)).transposed()
            oriented_box(b, p, (spacing * 1.3, width * (0.8 + 0.4 * rng.random()), 0.002), rot, mat)


CANE_R = 0.026
CANE_X = 0.055
CANE_CAP_X = 0.075
CANE_BLADE_X = 0.1


def candy_cane_fuse(palette):
    b = Builder("candy_cane_fuse", palette)
    z = FUSE_PICKUP_R
    pts = [(-CANE_X + 2 * CANE_X * i / 24, 0.0, z) for i in range(25)]
    tube(b, pts, CANE_R, spiral_stripes("candy_white", "candy_red", 6, 0.5), segments=SPIRAL_SEGMENTS)
    for s in (-1.0, 1.0):
        b.cylinder((s * CANE_X, 0.0, z), (s * CANE_CAP_X, 0.0, z), FUSE_PICKUP_R, "conduit", segments=16)
        lo, hi = sorted((s * CANE_CAP_X, s * CANE_BLADE_X))
        b.box((lo, -0.003, z - 0.016), (hi, 0.003, z + 0.016), "conduit", bevel=0.001)
    return b.build()


MINT_R = FUSE_PICKUP_R
MINT_HALF_T = 0.011


def peppermint_disc(b, center, radius, half_t, axis_y=True, sectors=8, rings=4, segments=32, twist=0.9):
    c = Vector(center)

    def colour(j, r):
        return "candy_red" if int(math.floor(j * sectors / segments + r * twist)) % 2 == 0 else "candy_white"

    for side in (-1.0, 1.0):
        centre = b.bm.verts.new(c + Vector((0, side * half_t * 1.15, 0)))
        grid = []
        for r in range(1, rings + 1):
            rr = radius * r / rings
            bulge = half_t * (1.15 - 0.15 * (r / rings) ** 2)
            grid.append([b.bm.verts.new(c + Vector((rr * math.cos(2 * math.pi * j / segments), side * bulge,
                                                    rr * math.sin(2 * math.pi * j / segments))))
                         for j in range(segments)])
        for j in range(segments):
            k = (j + 1) % segments
            add_face(b, (centre, grid[0][j], grid[0][k]), colour(j, 0), c)
            for r in range(rings - 1):
                add_face(b, (grid[r][j], grid[r + 1][j], grid[r + 1][k], grid[r][k]), colour(j, r + 1), c)
        if side < 0:
            back = grid[-1]
        else:
            front = grid[-1]
    for j in range(segments):
        k = (j + 1) % segments
        add_face(b, (back[j], front[j], front[k], back[k]), colour(j, rings), c)


def peppermint_fuse(palette):
    b = Builder("peppermint_fuse", palette)
    z = FUSE_PICKUP_R
    peppermint_disc(b, (0, 0, z), MINT_R, MINT_HALF_T)
    for s in (-1.0, 1.0):
        frustum(b, (s * 0.028, 0, z), (s * 0.048, 0, z), 0.011, 0.004, "cellophane", segments=12)
        frustum(b, (s * 0.048, 0, z), (s * 0.075, 0, z), 0.004, 0.024, "cellophane", segments=12)
        lo, hi = sorted((s * 0.07, s * CANE_BLADE_X))
        b.box((lo, -0.003, z - 0.016), (hi, 0.003, z + 0.016), "conduit", bevel=0.001)
    return b.build()


TREE_TIERS = ((0.42, 1.05, 0.62), (0.82, 1.4, 0.5), (1.18, 1.7, 0.37), (1.5, 1.9, 0.23))
TREE_STAR_Z = 1.98
TREE_LIGHT_COLOR = (1.0, 0.75, 0.3)
BAUBLE_MATS = ("bauble_red", "bauble_gold", "bauble_blue", "bauble_red", "bauble_green", "bauble_gold")
BULB_MATS = ("bulb_red", "bulb_green", "bulb_amber", "bulb_blue")


def tree_tier(b, z0, z1, radius, mat, points=16, jag=0.78, twist=0.0):
    rim = []
    for k in range(points):
        a = twist + 2 * math.pi * k / points
        r = radius if k % 2 == 0 else radius * jag
        dz = 0.0 if k % 2 == 0 else 0.04 * radius
        rim.append(b.bm.verts.new((r * math.cos(a), r * math.sin(a), z0 + dz)))
    apex = b.bm.verts.new((0, 0, z1))
    under = b.bm.verts.new((0, 0, z0 + 0.12 * (z1 - z0)))
    axis = Vector((0, 0, (z0 + z1) / 2))
    for k in range(points):
        m = (k + 1) % points
        add_face(b, (apex, rim[k], rim[m]), mat, axis, smooth=False)
        face = b.bm.faces.new((under, rim[m], rim[k]))
        face.material_index = b.slot("pine_dark")
        face.normal_update()
        if face.normal.z > 0:
            face.normal_flip()


def tree_radius(z, tiers, s):
    best = 0.0
    for z0, z1, r in tiers:
        z0, z1, r = z0 * s, z1 * s, r * s
        if z0 <= z <= z1:
            best = max(best, r * (z1 - z) / (z1 - z0))
    return best


def christmas_tree_parts(b, s, tiers, baubles_per_tier, lights=True, garland=True, small=False):
    if small:
        b.cylinder((0, 0, 0), (0, 0, 0.09 * s / 0.3), 0.07 * s / 0.3, "paint_red", segments=12)
        b.cylinder((0, 0, 0.08 * s / 0.3), (0, 0, 0.095 * s / 0.3), 0.075 * s / 0.3, "gold", segments=12)
    else:
        b.cylinder((0, 0, 0), (0, 0, 0.3), 0.24, "paint_red", segments=16)
        b.cylinder((0, 0, 0.27), (0, 0, 0.31), 0.25, "gold", segments=16)
    b.cylinder((0, 0, 0.2 * s), (0, 0, tiers[0][0] * s + 0.05 * s), 0.05 * s, "bark", segments=8)
    for n, (z0, z1, r) in enumerate(tiers):
        tree_tier(b, z0 * s, z1 * s, r * s, "pine", twist=n * 0.2)
    star(b, (0, 0, TREE_STAR_Z * s), 0.11 * s, 0.045 * s, 0.03 * s, "star_glow")
    b.cylinder((0, 0, tiers[-1][1] * s - 0.03 * s), (0, 0, TREE_STAR_Z * s - 0.08 * s), 0.012 * s, "gold", segments=8)
    for n, (z0, z1, r) in enumerate(tiers):
        for k in range(baubles_per_tier):
            a = n * 0.2 + 2 * math.pi * (2 * k) / 16 * (16 // (2 * baubles_per_tier)) + 0.07 * n
            rr = r * s * 0.97
            br = max(0.035 * s, 0.012)
            sphere(b, (rr * math.cos(a), rr * math.sin(a), z0 * s + 0.01 * s - br * 0.6), br,
                   BAUBLE_MATS[(k + n) % len(BAUBLE_MATS)], u=10, v=6)
    z_lo, z_hi = tiers[0][0] * s + 0.08 * s, tiers[-1][1] * s - 0.12 * s
    if garland:
        pts = []
        for i in range(90):
            t = i / 89
            z = z_lo + (z_hi - z_lo) * t
            a = t * 2 * math.pi * 3.2 + 1.0
            r = tree_radius(z, tiers, s) * 0.88 + 0.012 * s
            pts.append((r * math.cos(a), r * math.sin(a), z))
        tube(b, pts, 0.012 * s, "tinsel_gold", segments=6)
    if lights:
        count = 34 if not small else 14
        for i in range(count):
            t = (i + 0.5) / count
            z = z_lo + (z_hi - z_lo) * t
            a = t * 2 * math.pi * 3.2 + 2.6
            r = tree_radius(z, tiers, s) * 0.86 + 0.01 * s
            sphere(b, (r * math.cos(a), r * math.sin(a), z), max(0.016 * s, 0.007),
                   BULB_MATS[i % len(BULB_MATS)], u=6, v=4)


def christmas_tree(palette):
    b = Builder("christmas_tree", palette)
    christmas_tree_parts(b, 1.0, TREE_TIERS, 4)
    return b.build()


SMALL_TREE_S = 0.28


def christmas_tree_small(palette):
    b = Builder("christmas_tree_small", palette)
    christmas_tree_parts(b, SMALL_TREE_S, TREE_TIERS[:3] + ((1.5, 1.9, 0.23),), 3, garland=True, small=True)
    return b.build()


def bow(b, top, size, mat):
    x, y, z = top
    for side in (-1.0, 1.0):
        loop_pts = []
        for i in range(13):
            a = 2 * math.pi * i / 12
            loop_pts.append((x + side * size * (0.55 + 0.5 * math.cos(a)), y + 0.0,
                             z + size * 0.35 + size * 0.35 * math.sin(a)))
        tube(b, loop_pts, size * 0.14, mat, segments=6, caps=False)
        tail = [(x, y, z + size * 0.05), (x + side * size * 0.5, y - side * size * 0.2, z + 0.004),
                (x + side * size * 0.85, y - side * size * 0.35, z + 0.002)]
        tube(b, tail, size * 0.1, mat, segments=4)
    sphere(b, (x, y, z + size * 0.2), size * 0.2, mat, u=8, v=6)


def crossed_ribbon(b, w, d, rw, bottom, top, mat):
    x, y, r = w / 2, d / 2, rw / 2
    outline = [(-r, -y), (r, -y), (r, -r), (x, -r), (x, r), (r, r),
               (r, y), (-r, y), (-r, r), (-x, r), (-x, -r), (-r, -r)]
    lower = [b.bm.verts.new((vx, vy, bottom)) for vx, vy in outline]
    upper = [b.bm.verts.new((vx, vy, top)) for vx, vy in outline]
    caps = ((2, 5, 8, 11), (0, 1, 2, 11), (2, 3, 4, 5), (5, 6, 7, 8), (8, 9, 10, 11))
    faces = []
    for indices in caps:
        faces.append(b.bm.faces.new([upper[i] for i in indices]))
        faces.append(b.bm.faces.new([lower[i] for i in indices[::-1]]))
    for i in range(len(outline)):
        j = (i + 1) % len(outline)
        faces.append(b.bm.faces.new((lower[i], lower[j], upper[j], upper[i])))
    for face in faces:
        face.material_index = b.slot(mat)


def present_box(b, w, d, h, paper, ribbon, bow_size=None, z=0.0, ribbon_w=None):
    rw = ribbon_w or min(w, d) * 0.14
    b.box((-w / 2, -d / 2, z), (w / 2, d / 2, z + h), paper, bevel=0.004)
    e = 0.003
    b.box((-rw / 2, -d / 2 - e, z - 0.0), (rw / 2, d / 2 + e, z + h + e), ribbon)
    b.box((-w / 2 - e, -rw / 2, z - 0.0), (w / 2 + e, rw / 2, z + h + e), ribbon)
    if bow_size:
        bow(b, (0, 0, z + h + e), bow_size, ribbon)


def present_small(palette):
    b = Builder("present_small", palette)
    present_box(b, 0.26, 0.26, 0.2, "paper_red", "ribbon_gold", bow_size=0.07)
    return b.build()


def present_tall(palette):
    b = Builder("present_tall", palette)
    present_box(b, 0.28, 0.24, 0.46, "paper_green", "ribbon_red", bow_size=0.08)
    return b.build()


def present_stack(palette):
    b = Builder("present_stack", palette)
    present_box(b, 0.52, 0.42, 0.3, "paper_red", "ribbon_gold")
    placed(b, Matrix.Rotation(math.radians(22), 4, "Z"),
           lambda: present_box(b, 0.34, 0.3, 0.22, "paper_green", "ribbon_white", z=0.303))
    placed(b, Matrix.Translation((0.02, -0.01, 0)) @ Matrix.Rotation(math.radians(-14), 4, "Z"),
           lambda: present_box(b, 0.2, 0.2, 0.17, "paper_gold", "ribbon_red", bow_size=0.06, z=0.526))
    return b.build()


def present_open(palette):
    b = Builder("present_open", palette)
    w, d, h, t = 0.34, 0.3, 0.26, 0.012
    b.box((-w / 2, -d / 2, 0), (w / 2, d / 2, t), "paper_white")
    for x0, x1 in ((-w / 2, -w / 2 + t), (w / 2 - t, w / 2)):
        b.box((x0, -d / 2, 0), (x1, d / 2, h), "paper_white")
    for y0, y1 in ((-d / 2, -d / 2 + t), (d / 2 - t, d / 2)):
        b.box((-w / 2 + t, y0, 0), (w / 2 - t, y1, h), "paper_white")
    b.box((-w / 2 + t, -d / 2 + t, t), (w / 2 - t, d / 2 - t, t + 0.002), "void")
    for x0, x1 in ((-w / 2 - 0.002, -w / 2), (w / 2, w / 2 + 0.002)):
        b.box((x0, -0.022, 0), (x1, 0.022, h), "ribbon_red")
    for y0, y1 in ((-d / 2 - 0.002, -d / 2), (d / 2, d / 2 + 0.002)):
        b.box((-0.022, y0, 0), (0.022, y1, h), "ribbon_red")
    lid = Matrix.Translation((w / 2 + 0.12, 0.05, 0)) @ Matrix.Rotation(math.radians(70), 4, "Y") \
        @ Matrix.Rotation(math.radians(30), 4, "Z")

    def build_lid():
        lw, ld, lh = w + 0.02, d + 0.02, 0.06
        b.box((-lw / 2, -ld / 2, 0), (lw / 2, ld / 2, lh), "paper_white", bevel=0.003)
        crossed_ribbon(b, lw + 0.006, ld + 0.006, 0.044, -0.003, lh + 0.003, "ribbon_red")
        bow(b, (0, 0, lh + 0.003), 0.07, "ribbon_red")

    before = set(b.bm.verts)
    build_lid()
    verts = new_verts(b, before)
    bmesh.ops.transform(b.bm, matrix=lid, verts=verts)
    low = min(v.co.z for v in verts)
    bmesh.ops.translate(b.bm, verts=verts, vec=(0, 0, -low))
    rng = random.Random(7)
    for _ in range(9):
        x = rng.uniform(-0.35, 0.35)
        y = rng.uniform(-0.3, 0.3)
        if abs(x) < w / 2 + 0.02 and abs(y) < d / 2 + 0.02:
            continue
        rot = Matrix.Rotation(rng.uniform(0, math.pi), 3, "Z")
        oriented_box(b, (x, y, 0.001), (rng.uniform(0.04, 0.09), rng.uniform(0.03, 0.06), 0.002), rot, "paper_white")
    return b.build()


GLOBE_BASE_H = 0.045
GLOBE_R = 0.075


def snow_globe(palette):
    b = Builder("snow_globe", palette)
    frustum(b, (0, 0, 0), (0, 0, GLOBE_BASE_H), 0.085, 0.07, "wood_dark", segments=20)
    b.cylinder((0, 0, GLOBE_BASE_H - 0.008), (0, 0, GLOBE_BASE_H + 0.004), 0.072, "gold", segments=20)
    cz = GLOBE_BASE_H + GLOBE_R * 0.86
    sphere(b, (0, 0, cz), GLOBE_R, "globe_glass", u=20, v=12)
    sphere(b, (0, 0, GLOBE_BASE_H + 0.004), 0.062, "snow", scale=(1, 1, 0.28), u=16, v=6)
    b.box((-0.03, -0.012, GLOBE_BASE_H + 0.01), (0.012, 0.022, GLOBE_BASE_H + 0.042), "concrete")
    b.box((-0.032, -0.014, GLOBE_BASE_H + 0.042), (0.014, 0.024, GLOBE_BASE_H + 0.046), "steel_dark")
    for x in (-0.022, -0.008):
        b.box((x, -0.0125, GLOBE_BASE_H + 0.024), (x + 0.007, -0.0115, GLOBE_BASE_H + 0.032), "window_glow")
    frustum(b, (0.03, 0.0, GLOBE_BASE_H + 0.012), (0.03, 0.0, GLOBE_BASE_H + 0.075), 0.017, 0.001, "pine", segments=8)
    rng = random.Random(3)
    for _ in range(26):
        while True:
            p = Vector((rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(-0.2, 1)))
            if p.length < 1:
                break
        sphere(b, (p.x * GLOBE_R * 0.8, p.y * GLOBE_R * 0.8, cz + p.z * GLOBE_R * 0.8), 0.0025, "snow", u=4, v=3)
    return b.build()


def bauble(b, center, radius, mat, hook=True):
    x, y, z = center
    sphere(b, (x, y, z), radius, mat, u=14, v=10)
    b.cylinder((x, y, z + radius * 0.85), (x, y, z + radius * 1.18), radius * 0.26, "gold", segments=10)
    if hook:
        torus(b, (x, y, z + radius * 1.3), radius * 0.13, radius * 0.03, "gold", axis=(0, 1, 0), u=10, v=4)


def bauble_set(palette):
    b = Builder("bauble_set", palette)
    frustum(b, (0, 0, 0), (0, 0, 0.03), 0.13, 0.16, "silver", segments=20)
    for (x, y), mat in zip(((-0.06, -0.03), (0.06, -0.025), (0.0, 0.065)), ("bauble_red", "bauble_gold", "bauble_blue")):
        r = 0.05
        bauble(b, (x, y, 0.03 + r * 0.7), r, mat, hook=False)
    return b.build()


def bauble_hanging(palette):
    b = Builder("bauble_hanging", palette)
    r = 0.06
    b.cylinder((0, 0.08, -0.004), (0, 0.08, 0.0), 0.01, "steel_dark", segments=8)
    tube(b, [(0, 0.08, -0.004), (0, 0.08, -0.18)], 0.0015, "ribbon_gold", segments=4)
    bauble(b, (0, 0.08, -0.18 - r * 1.35), r, "bauble_red")
    return b.build()


def shell_piece(b, center, radius, mat, theta, phi, u=6, v=4, jitter=0.0, seed=0):
    rng = random.Random(seed)
    c = Vector(center)
    grid = []
    for i in range(v + 1):
        row = []
        for j in range(u + 1):
            th = theta[0] + (theta[1] - theta[0]) * i / v
            ph = phi[0] + (phi[1] - phi[0]) * j / u
            if 0 < i < v and 0 < j < u:
                th += jitter * (rng.random() - 0.5)
            p = Vector((math.sin(th) * math.cos(ph), math.sin(th) * math.sin(ph), math.cos(th))) * radius
            row.append(b.bm.verts.new(c + p))
        grid.append(row)
    for i in range(v):
        for j in range(u):
            add_face(b, (grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]), mat, c)


def bauble_shattered(palette):
    b = Builder("bauble_shattered", palette)
    r = 0.06
    before = set(b.bm.verts)
    shell_piece(b, (0, 0, 0), r, "bauble_shard", (0.0, 2.1), (0.0, 3.6), u=9, v=6, jitter=0.25, seed=1)
    b.cylinder((0, 0, r * 0.85), (0, 0, r * 1.18), r * 0.26, "gold", segments=10)
    verts = new_verts(b, before)
    bmesh.ops.transform(b.bm, matrix=Matrix.Rotation(math.radians(-100), 4, "X"), verts=verts)
    low = min(v.co.z for v in verts)
    bmesh.ops.translate(b.bm, verts=verts, vec=(0, 0, -low))
    rng = random.Random(5)
    for k in range(10):
        a = rng.uniform(0, 2 * math.pi)
        d = rng.uniform(0.09, 0.28)
        x, y = d * math.cos(a), d * math.sin(a)
        size = rng.uniform(0.012, 0.03)
        rot = Matrix.Rotation(rng.uniform(0, math.pi), 3, "Z") @ Matrix.Rotation(rng.uniform(-0.3, 0.3), 3, "X")
        oriented_box(b, (x, y, 0.004), (size, size * rng.uniform(0.4, 0.9), 0.002), rot, "bauble_shard")
    return b.build()


def tinsel_swag(palette):
    b = Builder("tinsel_swag", palette)
    for k, (x0, x1) in enumerate(((-1.0, 0.0), (0.0, 1.0))):
        pts = [(x, 0.045, z) for x, z in catenary(x0, x1, 0.0, 0.28, 24)]
        tinsel_strand(b, pts, "tinsel_silver", seed=k)
    for x in (-1.0, 0.0, 1.0):
        b.cylinder((x, 0.0, 0.0), (x, 0.05, 0.0), 0.008, "steel_dark", segments=8)
    return b.build()


def sign_tinsel(palette):
    b = Builder("sign_tinsel", palette)
    hx, hz, y = 0.63, 0.12, 0.05
    corners = [(-hx, hz), (hx, hz), (hx, -hz), (-hx, -hz)]
    for k in range(4):
        (x0, z0), (x1, z1) = corners[k], corners[(k + 1) % 4]
        n = max(2, int(math.hypot(x1 - x0, z1 - z0) / 0.06))
        pts = [(x0 + (x1 - x0) * i / n, y, z0 + (z1 - z0) * i / n) for i in range(n + 1)]
        tinsel_strand(b, pts, "tinsel_gold", width=0.045, spacing=0.02, seed=10 + k)
    return b.build()


def string_lights(palette):
    b = Builder("string_lights", palette)
    y = 0.03
    count = 0
    for x0, x1 in ((-1.0, 0.0), (0.0, 1.0)):
        line = catenary(x0, x1, 0.0, 0.16, 30)
        tube(b, [(x, y, z) for x, z in line], 0.003, "cable", segments=5, caps=False)
        for i in range(1, 8):
            t = i / 8
            x = x0 + (x1 - x0) * t
            z = -0.16 * 4 * t * (1 - t)
            b.cylinder((x, y, z), (x, y, z - 0.02), 0.006, "cable", segments=6)
            sphere(b, (x, y, z - 0.038), 0.012, BULB_MATS[count % len(BULB_MATS)], scale=(1, 1, 1.6), u=8, v=6)
            count += 1
    for x in (-1.0, 0.0, 1.0):
        b.cylinder((x, 0.0, 0.0), (x, 0.035, 0.0), 0.006, "steel_dark", segments=8)
    return b.build()


def wreath(palette):
    b = Builder("wreath", palette)
    cy = 0.09
    torus(b, (0, cy, 0), 0.19, 0.06, "pine", axis=(0, 1, 0), u=24, v=8, lump=0.35, seed=2, smooth=False)
    torus(b, (0, cy + 0.015, 0), 0.19, 0.045, "pine_dark", axis=(0, 1, 0), u=18, v=6, lump=0.5, seed=9, smooth=False)
    rng = random.Random(4)
    for k in range(7):
        a = 2 * math.pi * k / 7 + 0.3
        for _ in range(3):
            da = rng.uniform(-0.12, 0.12)
            dr = rng.uniform(-0.03, 0.03)
            r = 0.19 + dr
            sphere(b, (r * math.cos(a + da), cy + 0.065, r * math.sin(a + da)), 0.013, "berry", u=6, v=4)
    bow(b, (0, cy + 0.07, -0.19), 0.08, "ribbon_red")
    b.cylinder((0, 0.0, 0.2), (0, 0.04, 0.2), 0.006, "steel_dark", segments=6)
    return b.build()


def stocking(palette):
    b = Builder("stocking", palette)
    b.box((-0.075, 0.0, -0.4), (0.075, 0.09, -0.1), "felt_red", bevel=0.025)
    b.box((-0.075, 0.0, -0.52), (0.17, 0.09, -0.35), "felt_red", bevel=0.04)
    b.box((0.1, -0.0, -0.52), (0.175, 0.092, -0.38), "fur_white", bevel=0.03)
    b.box((-0.08, 0.0, -0.51), (-0.02, 0.092, -0.43), "fur_white", bevel=0.02)
    b.box((-0.076, 0.0, -0.27), (0.076, 0.091, -0.23), "felt_green")
    b.box((-0.09, 0.0, -0.12), (0.09, 0.105, 0.0), "fur_white", bevel=0.02)
    tag_w = text_width("YOU", px=0.007) + 0.02
    b.box((-tag_w / 2, 0.105, -0.095), (tag_w / 2, 0.11, -0.025), "paper_white")
    glyph_text(b, "YOU", tag_w / 2 - 0.01, -0.06, 0.11, 0.113, "label_ink", px=0.007)
    torus(b, (0.0, 0.05, 0.03), 0.025, 0.005, "fur_white", axis=(1, 0, 0), u=10, v=4)
    return b.build()


def leaf(b, center, length, width, direction, mat):
    rot = Vector((0, 0, 1)).rotation_difference(Vector(direction).normalized()).to_matrix().to_4x4()
    placed(b, Matrix.Translation(center) @ rot @ Matrix.Translation(Vector(center) * -1),
           lambda: sphere(b, center, 1.0, mat, scale=(width, width * 0.35, length), u=8, v=5))


def mistletoe(palette):
    b = Builder("mistletoe", palette)
    y = 0.09
    b.cylinder((0, 0.0, 0.0), (0, y + 0.01, 0.0), 0.006, "steel_dark", segments=6)
    tube(b, [(0, y, 0.0), (0, y, -0.1)], 0.004, "ribbon_red", segments=4)
    bow(b, (0, y, -0.1), 0.03, "ribbon_red")
    rng = random.Random(8)
    hub = Vector((0, y, -0.115))
    for k in range(8):
        phi = 2 * math.pi * k / 8 + rng.uniform(-0.2, 0.2)
        tilt = math.radians(rng.uniform(35, 65))
        d = Vector((math.cos(phi) * math.sin(tilt), 0.7 * math.sin(phi) * math.sin(tilt), -math.cos(tilt)))
        length = rng.uniform(0.07, 0.1)
        tip = hub + d * length
        tube(b, [hub, tip], 0.0025, "pine_dark", segments=4)
        side = d.cross(Vector((0, 1, 0))).normalized() * 0.012
        for s in (-1.0, 1.0):
            leaf(b, tip + side * s + d * 0.012, 0.03, 0.012, d + side * s * 20, "pine")
    for _ in range(10):
        sphere(b, (rng.uniform(-0.018, 0.018), y + rng.uniform(-0.018, 0.018), -0.125 - rng.uniform(0, 0.03)),
               0.008, "berry_white", u=6, v=4)
    return b.build()


def gingerbread_man(palette):
    b = Builder("gingerbread_man", palette)
    h = 0.012
    z = h / 2
    parts = (
        ((0, 0.065, z), 0.033, 0.033, 0.0),
        ((0, 0.0, z), 0.036, 0.045, 0.0),
        ((-0.05, 0.015, z), 0.032, 0.015, -0.35),
        ((0.05, 0.015, z), 0.032, 0.015, 0.35),
        ((-0.022, -0.06, z), 0.016, 0.038, -0.3),
        ((0.02, -0.045, z), 0.016, 0.022, 0.3),
    )
    body = None
    for center, rx, ry, angle in parts:
        part = Builder("cookie_part", palette)
        disc(part, center, rx, ry, h, "gingerbread", angle=angle)
        obj = bpy.data.objects.new("cookie_part", part.build())
        bpy.context.scene.collection.objects.link(obj)
        if body is None:
            body = obj
            continue
        modifier = body.modifiers.new("Join cookie silhouette", "BOOLEAN")
        modifier.operation = "UNION"
        modifier.solver = "MANIFOLD"
        modifier.object = obj
        bpy.context.view_layer.objects.active = body
        bpy.ops.object.modifier_apply(modifier=modifier.name)
        mesh = obj.data
        bpy.data.objects.remove(obj, do_unlink=True)
        bpy.data.meshes.remove(mesh)
    b.slot("gingerbread")
    b.bm.from_mesh(body.data)
    bmesh.ops.dissolve_limit(b.bm, angle_limit=0.0001, verts=b.bm.verts[:], edges=b.bm.edges[:])
    assert all(edge.is_manifold for edge in b.bm.edges), "cookie body must be watertight"
    mesh = body.data
    bpy.data.objects.remove(body, do_unlink=True)
    bpy.data.meshes.remove(mesh)
    top = h + 0.002
    for x in (-0.012, 0.012):
        sphere(b, (x, 0.072, top), 0.004, "icing", scale=(1, 1, 0.5), u=6, v=4)
    smile = [(0.016 * math.cos(a), 0.06 + 0.016 * math.sin(a), top) for a in
             (math.radians(d) for d in range(210, 331, 20))]
    tube(b, smile, 0.0022, "icing", segments=4)
    for k, mat in enumerate(("berry", "felt_green", "berry")):
        sphere(b, (0, 0.022 - k * 0.02, top), 0.0055, mat, scale=(1, 1, 0.6), u=6, v=4)
    for s in (-1.0, 1.0):
        x = s * 0.07
        pts = [(x - s * 0.002 * ((i % 2) * 2 - 1), 0.022 - 0.004 * s - i * 0.006, top) for i in range(4)]
        tube(b, pts, 0.002, "icing", segments=4)
    pts = [(-0.033 + i * 0.004, -0.085 + (i % 2) * 0.006, top) for i in range(5)]
    tube(b, pts, 0.002, "icing", segments=4)
    for i in range(5):
        a = 0.6 + i * 0.35
        sphere(b, (0.02 + 0.016 * math.cos(a), -0.062 + 0.01 * math.sin(a), z), 0.004, "gingerbread", u=6, v=4)
    return b.build()


def candy_cane(palette):
    b = Builder("candy_cane", palette)
    r = 0.014
    pts = [(0.0, -0.18 + 0.36 * i / 30, r) for i in range(31)]
    hook_r = 0.05
    for i in range(1, 17):
        a = math.pi * i / 16
        pts.append((hook_r - hook_r * math.cos(a), 0.18 + hook_r * math.sin(a), r))
    tube(b, pts, r, spiral_stripes("candy_white", "candy_red", 4, 0.45), segments=SPIRAL_SEGMENTS)
    return b.build()


def advent_wreath(palette):
    b = Builder("advent_wreath", palette)
    torus(b, (0, 0, 0.06), 0.17, 0.045, "pine", u=24, v=8, lump=0.3, seed=11, smooth=False)
    torus(b, (0, 0, 0.07), 0.17, 0.035, "pine_dark", u=16, v=6, lump=0.45, seed=12, smooth=False)
    rng = random.Random(13)
    for k in range(8):
        a = 2 * math.pi * (k + 0.5) / 8
        sphere(b, (0.17 * math.cos(a) + rng.uniform(-0.01, 0.01), 0.17 * math.sin(a), 0.105), 0.012, "berry", u=6, v=4)
    for k, (lit, h) in enumerate(((True, 0.17), (True, 0.13), (True, 0.11), (False, 0.19))):
        a = 2 * math.pi * k / 4 + math.pi / 4
        x, y = 0.17 * math.cos(a), 0.17 * math.sin(a)
        b.cylinder((x, y, 0.08), (x, y, 0.08 + h), 0.022, "wax_red", segments=12)
        top = 0.08 + h
        b.cylinder((x, y, top), (x, y, top + 0.012), 0.0018, "wick", segments=4)
        if lit:
            frustum(b, (x, y, top + 0.004), (x, y, top + 0.05), 0.012, 0.001, "flame", segments=10)
    return b.build()


def santa_hat(palette):
    b = Builder("santa_hat", palette)
    torus(b, (0, 0, 0.03), 0.1, 0.025, "fur_white", u=20, v=8, lump=0.12, seed=21)
    pts = [(0, 0, 0.01), (0, 0, 0.09), (0.02, 0, 0.17), (0.07, 0, 0.225), (0.13, 0, 0.225), (0.17, 0, 0.18)]
    smooth = []
    for i in range(len(pts) - 1):
        a, c = Vector(pts[i]), Vector(pts[i + 1])
        for k in range(4):
            smooth.append(a.lerp(c, k / 4))
    smooth.append(Vector(pts[-1]))
    tube(b, smooth, lambda t: 0.095 * (1 - t) ** 1.2 + 0.01, "felt_red", segments=16)
    sphere(b, (0.175, 0, 0.16), 0.032, "fur_white", u=10, v=8)
    return b.build()


def hand_bell(palette):
    b = Builder("hand_bell", palette)
    profile = [(0.0, 0.058), (0.004, 0.06), (0.012, 0.056), (0.03, 0.048), (0.06, 0.04), (0.09, 0.034),
               (0.11, 0.026), (0.12, 0.012), (0.123, 0.001)]
    pts = [(0, 0, z) for z, _ in profile]
    radii = [r for _, r in profile]
    tube(b, pts, lambda t: radii[min(int(round(t * (len(radii) - 1))), len(radii) - 1)], "gold", segments=20)
    b.cylinder((0, 0, 0.123), (0, 0, 0.14), 0.01, "gold", segments=10)
    frustum(b, (0, 0, 0.14), (0, 0, 0.23), 0.012, 0.018, "wood_dark", segments=10)
    sphere(b, (0, 0, 0.235), 0.02, "wood_dark", u=10, v=6)
    sphere(b, (0.025, 0, 0.012), 0.012, "steel_dark", u=8, v=6)
    return b.build()


def sleigh_bells(palette):
    b = Builder("sleigh_bells", palette)
    y = 0.012
    b.box((-0.4, 0.0, -0.02), (0.4, 2 * y, 0.02), "leather", bevel=0.004)
    for x in (-0.4, 0.4):
        b.cylinder((x, 0.0, 0.0), (x, 0.03, 0.0), 0.007, "gold", segments=8)
    for k in range(7):
        x = -0.33 + k * 0.11
        sphere(b, (x, 2 * y + 0.022, 0.0), 0.026, "gold", u=12, v=8)
        b.box((x - 0.013, 2 * y + 0.044, -0.0025), (x + 0.013, 2 * y + 0.0475, 0.0025), "steel_dark")
    return b.build()


CHRISTMAS_KIT = {
    "candy_cane_fuse": ("prop", "floor", None, None),
    "peppermint_fuse": ("prop", "floor", None, None),
    "christmas_tree": ("decoration", "floor", ((0, 0, TREE_STAR_Z), TREE_LIGHT_COLOR), None),
    "christmas_tree_small": ("decoration", "surface", ((0, 0, TREE_STAR_Z * SMALL_TREE_S), TREE_LIGHT_COLOR), None),
    "present_small": ("decoration", "floor", None, None),
    "present_tall": ("decoration", "floor", None, None),
    "present_stack": ("decoration", "floor", None, None),
    "present_open": ("decoration", "floor", None, None),
    "snow_globe": ("decoration", "surface", None, None),
    "bauble_set": ("decoration", "surface", None, None),
    "bauble_hanging": ("decoration", "wall_mount", None, None),
    "bauble_shattered": ("decoration", "floor", None, None),
    "tinsel_swag": ("decoration", "wall_mount", None, None),
    "sign_tinsel": ("decoration", "wall_mount", None, None),
    "string_lights": ("decoration", "wall_mount", None, None),
    "wreath": ("decoration", "wall_mount", None, None),
    "stocking": ("decoration", "wall_mount", None, None),
    "mistletoe": ("decoration", "wall_mount", None, None),
    "gingerbread_man": ("decoration", "surface", None, None),
    "candy_cane": ("decoration", "surface", None, None),
    "advent_wreath": ("decoration", "surface", ((0, 0, 0.24), (1.0, 0.65, 0.15)), None),
    "santa_hat": ("decoration", "surface", None, None),
    "hand_bell": ("decoration", "surface", None, None),
    "sleigh_bells": ("decoration", "wall_mount", None, None),
}

CHRISTMAS_MAKERS = {
    "candy_cane_fuse": candy_cane_fuse,
    "peppermint_fuse": peppermint_fuse,
    "christmas_tree": christmas_tree,
    "christmas_tree_small": christmas_tree_small,
    "present_small": present_small,
    "present_tall": present_tall,
    "present_stack": present_stack,
    "present_open": present_open,
    "snow_globe": snow_globe,
    "bauble_set": bauble_set,
    "bauble_hanging": bauble_hanging,
    "bauble_shattered": bauble_shattered,
    "tinsel_swag": tinsel_swag,
    "sign_tinsel": sign_tinsel,
    "string_lights": string_lights,
    "wreath": wreath,
    "stocking": stocking,
    "mistletoe": mistletoe,
    "gingerbread_man": gingerbread_man,
    "candy_cane": candy_cane,
    "advent_wreath": advent_wreath,
    "santa_hat": santa_hat,
    "hand_bell": hand_bell,
    "sleigh_bells": sleigh_bells,
}


def export_christmas_kit(scene, mats, out_dir):
    out_dir.mkdir(parents=True, exist_ok=True)
    stale = {p.name for p in out_dir.glob("*.glb")} - {f"{name}.glb" for name in CHRISTMAS_KIT}
    if stale:
        raise SystemExit(f"unexpected module files in {out_dir}: {sorted(stale)}")
    palette = Palette(mats, KIT_UV_PERIOD, canonical=True)
    modules = {}
    for name in CHRISTMAS_KIT:
        mesh = CHRISTMAS_MAKERS[name](palette)
        obj = bpy.data.objects.new(name, mesh)
        scene.collection.objects.link(obj)
        bpy.context.view_layer.update()
        path = out_dir / f"{name}.glb"
        export_glb(path)
        bpy.data.objects.remove(obj, do_unlink=True)
        category, snap, light, extra = CHRISTMAS_KIT[name]
        lo, hi = mesh_bounds(mesh)
        entry = {
            "file": path.name,
            "category": category,
            "snap": snap,
            "triangles": sum(len(p.vertices) - 2 for p in mesh.polygons),
            "materials": [mat.name for mat in mesh.materials],
            "textured": False,
            "bounds_bevy": {"min": kit_point((lo.x, hi.y, lo.z)), "max": kit_point((hi.x, lo.y, hi.z))},
        }
        if light:
            anchor, color = light
            entry["light_anchor_bevy"] = kit_point(anchor)
            entry["light_color_linear"] = list(color) if color else None
        if extra:
            entry.update(extra)
        entry["glb_sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
        entry["glb_bytes"] = path.stat().st_size
        modules[name] = entry
    data = {
        "generator": "scripts/generate_christmas.py",
        "blender": bpy.app.version_string,
        "units": "1 unit = 1 meter (scene.unit_settings.scale_length = 1.0)",
        "axes": "glTF +Y up. The front of each module faces -Z. bevy = (x, z, -y) from Blender",
        "grid": {"tile_m": TILE, "wall_height_m": WALL_H, "wall_thickness_m": WALL_T, "post_m": POST, "door_opening_m": [DOOR_W, DOOR_H], "slab_m": SLAB_T, "uv_period_m": KIT_UV_PERIOD},
        "snaps": SNAPS,
        "modules": modules,
    }
    (out_dir / "modules.manifest.json").write_text(json.dumps(data, indent=2) + "\n")
    print(f"wrote {len(modules)} modules to {out_dir}")


def main():
    args = parse_args()
    out = pathlib.Path(args.out).resolve()
    scene = reset_scene()
    mats = make_christmas_materials()
    export_christmas_kit(scene, mats, out)


if __name__ == "__main__":
    main()
