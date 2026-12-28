"""Behave steps for smooth triangles: corner normals and their interpolation.

`c` is the Behave context, which carries values from step to step.
"""

from behave import given, then, when

from ray import ray
from shape import intersection, intersections, normal_at
from triangle import smooth_triangle
from tuple import point, vector
from util import equals


@given("n{i:d} ← vector({x:d}, {y:d}, {z:d})")
def vertex_normal(c, i, x, y, z):
    setattr(c, f"n{i}", vector(x, y, z))


@when("tri ← smooth_triangle(p1, p2, p3, n1, n2, n3)")
def make_triangle(c):
    c.tri = smooth_triangle(c.p1, c.p2, c.p3, c.n1, c.n2, c.n3)


@then("tri.{field:w} = {name:w}")
def attribute(c, field, name):
    assert getattr(c.tri, field) == getattr(c, name)


@when("r ← ray(point(-0.2, 0.3, -2), vector(0, 0, 1))")
def smooth_ray(c):
    c.r = ray(point(-0.2, 0.3, -2), vector(0, 0, 1))


@when("xs ← local_intersect(tri, r)")
def smooth_hits(c):
    c.xs = c.tri.local_intersect(c.tri, c.r)


@then("xs[0].u = 0.45")
def check_u(c):
    assert equals(c.xs[0].u, 0.45)


@then("xs[0].v = 0.25")
def check_v(c):
    assert equals(c.xs[0].v, 0.25)


@when("i ← intersection_with_uv(1, tri, 0.45, 0.25)")
def make_hit(c):
    c.i = intersection(1, c.tri, 0.45, 0.25)


@when("n ← normal_at(tri, point(0, 0, 0), i)")
def interpolate(c):
    c.n = normal_at(c.tri, point(0, 0, 0), c.i)


@then("n = vector(-0.5547, 0.83205, 0)")
def verify_normal(c):
    assert c.n == vector(-0.5547, 0.83205, 0)


@when("xs ← intersections(i)")
def hit_list(c):
    c.xs = intersections(c.i)


@then("comps.normalv = vector(-0.5547, 0.83205, 0)")
def verify_comps(c):
    assert c.comps.normalv == vector(-0.5547, 0.83205, 0)
