import itertools
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

from generate_christmas import crossed_ribbon, gingerbread_man, make_christmas_materials
from generate_facility import Builder, Palette, reset_scene


def cross(a, b, p):
    return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])


def intersection_area(subject, clip):
    polygon = list(subject)
    if cross(*clip) < 0:
        clip = clip[::-1]
    for a, b in zip(clip, clip[1:] + clip[:1]):
        output = []
        for p, q in zip(polygon, polygon[1:] + polygon[:1]):
            dp, dq = cross(a, b, p), cross(a, b, q)
            if dp >= 0:
                output.append(p)
            if (dp < 0) != (dq < 0):
                t = dp / (dp - dq)
                output.append(tuple(p[k] + t * (q[k] - p[k]) for k in range(2)))
        polygon = output
        if not polygon:
            return 0
    return abs(sum(p[0] * q[1] - q[0] * p[1]
                   for p, q in zip(polygon, polygon[1:] + polygon[:1]))) / 2


def check_caps(mesh, material, height):
    triangles = []
    for face in mesh.polygons:
        if mesh.materials[face.material_index].name != material:
            continue
        points = [mesh.vertices[v].co for v in face.vertices]
        if all(abs(p.z - height) < 1e-7 for p in points):
            assert len(points) == 3
            triangles.append([(p.x, p.y) for p in points])
    assert triangles, (material, height)
    for a, b in itertools.combinations(triangles, 2):
        assert intersection_area(a, b) < 1e-10, (material, height, a, b)


reset_scene()
palette = Palette(make_christmas_materials(), 1, canonical=True)
cookie = gingerbread_man(palette)
check_caps(cookie, "gingerbread", 0)
check_caps(cookie, "gingerbread", 0.012)
ribbon = Builder("ribbon_test", palette)
crossed_ribbon(ribbon, 0.366, 0.326, 0.044, -0.003, 0.063, "ribbon_red")
assert all(edge.is_manifold for edge in ribbon.bm.edges)
mesh = ribbon.build()
check_caps(mesh, "ribbon_red", -0.003)
check_caps(mesh, "ribbon_red", 0.063)
print("Christmas cookie and ribbon caps have no overlapping triangles")
