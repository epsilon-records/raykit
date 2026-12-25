"""Behave steps for spheres: intersections, normals and materials."""

from math import pi, sqrt

from behave import given, then, when

from material import material
from matrix import identity_matrix, rotation_z, scaling, translation
from ray import ray
from shape import set_transform
from sphere import glass_sphere, normalize, sphere
from tuple import point, vector


@given("r ← ray(point(0, 0, -5), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(0, 0, -5), vector(0, 0, 1))


@given("s ← sphere()")
def step_impl(context):
    context.s = sphere()


@when("xs ← local_intersect(s, r)")
def step_impl(context):
    context.xs = context.s.local_intersect(context.s, context.r)


@then("xs.count = 2")
def step_impl(context):
    assert len(context.xs) == 2


@then("xs[0].t = 4.0")
def step_impl(context):
    assert context.xs[0].t == 4.0


@then("xs[1].t = 6.0")
def step_impl(context):
    assert context.xs[1].t == 6.0


@given("r ← ray(point(0, 1, -5), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(0, 1, -5), vector(0, 0, 1))


@then("xs[0].t = 5.0")
def step_impl(context):
    assert context.xs[0].t == 5.0


@then("xs[1].t = 5.0")
def step_impl(context):
    assert context.xs[1].t == 5.0


@given("r ← ray(point(0, 2, -5), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(0, 2, -5), vector(0, 0, 1))


@then("xs.count = 0")
def step_impl(context):
    print(len(context.xs))
    assert len(context.xs) == 0


@given("r ← ray(point(0, 0, 0), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(0, 0, 0), vector(0, 0, 1))


@then("xs[0].t = -1.0")
def step_impl(context):
    assert context.xs[0].t == -1.0


@then("xs[1].t = 1.0")
def step_impl(context):
    assert context.xs[1].t == 1.0


@given("r ← ray(point(0, 0, 5), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(0, 0, 5), vector(0, 0, 1))


@then("xs[0].t = -6.0")
def step_impl(context):
    assert context.xs[0].t == -6.0


@then("xs[1].t = -4.0")
def step_impl(context):
    assert context.xs[1].t == -4.0


@then("xs[0].object = s")
def step_impl(context):
    assert context.xs[0].object == context.s


@then("xs[1].object = s")
def step_impl(context):
    assert context.xs[1].object == context.s


@then("s.transform = identity_matrix")
def step_impl(context):
    assert context.s.transform == identity_matrix()


@given("t ← translation(2, 3, 4)")
def step_impl(context):
    context.t = translation(2, 3, 4)


@when("set_transform(s, t)")
def step_impl(context):
    set_transform(context.s, context.t)


@then("s.transform = t")
def step_impl(context):
    assert context.s.transform == context.t


@when("set_transform(s, scaling(2, 2, 2))")
def step_impl(context):
    set_transform(context.s, scaling(2, 2, 2))


# @then(u'xs[0].t = 3')
# def step_impl(context):
#     assert context.xs[0].t == 3


# @then(u'xs[1].t = 7')
# def step_impl(context):
#     assert context.xs[1].t == 7


@when("set_transform(s, translation(5, 0, 0))")
def step_impl(context):
    set_transform(context.s, translation(5, 0, 0))


@when("n ← local_normal_at(s, point(1, 0, 0))")
def step_impl(context):
    context.n = context.s.local_normal_at(context.s, point(1, 0, 0))


@then("n = vector(1, 0, 0)")
def step_impl(context):
    assert context.n == vector(1, 0, 0)


@when("n ← local_normal_at(s, point(0, 1, 0))")
def step_impl(context):
    context.n = context.s.local_normal_at(context.s, point(0, 1, 0))


@then("n = vector(0, 1, 0)")
def step_impl(context):
    assert context.n == vector(0, 1, 0)


@when("n ← local_normal_at(s, point(0, 0, 1))")
def step_impl(context):
    context.n = context.s.local_normal_at(context.s, point(0, 0, 1))


@then("n = vector(0, 0, 1)")
def step_impl(context):
    assert context.n == vector(0, 0, 1)


@when("n ← local_normal_at(s, point(√3/3, √3/3, √3/3))")
def step_impl(context):
    context.n = context.s.local_normal_at(
        context.s, point(sqrt(3) / 3, sqrt(3) / 3, sqrt(3) / 3)
    )


@then("n = vector(√3/3, √3/3, √3/3)")
def step_impl(context):
    assert context.n == vector(sqrt(3) / 3, sqrt(3) / 3, sqrt(3) / 3)


@then("n = normalize(n)")
def step_impl(context):
    assert context.n == normalize(context.n)


@given("set_transform(s, translation(0, 1, 0))")
def step_impl(context):
    set_transform(context.s, translation(0, 1, 0))


@when("n ← local_normal_at(s, point(0, 1.70711, -0.70711))")
def step_impl(context):
    context.n = context.s.local_normal_at(context.s, point(0, 1.70711, -0.70711))


@then("n = vector(0, 0.70711, -0.70711)")
def step_impl(context):
    assert context.n == vector(0, 0.70711, -0.70711)


@given("m ← scaling(1, 0.5, 1) * rotation_z(π/5)")
def step_impl(context):
    context.m = scaling(1, 0.5, 1) * rotation_z(pi / 5)


@given("set_transform(s, m)")
def step_impl(context):
    set_transform(context.s, context.m)


@when("n ← local_normal_at(s, point(0, √2/2, -√2/2))")
def step_impl(context):
    context.n = context.s.local_normal_at(
        context.s, point(0, sqrt(2) / 2, -sqrt(2) / 2)
    )


@then("n = vector(0, 0.97014, -0.24254)")
def step_impl(context):
    assert context.n == vector(0, 0.97014, -0.24254)


@when("m ← s.material")
def step_impl(context):
    context.m = context.s.material


@then("m = material()")
def step_impl(context):
    assert context.m == material()


# @given(u'm ← material()')
# def step_impl(context):
#     context.m = material()


@given("m.ambient ← 1")
def step_impl(context):
    context.m.ambient = 1


@when("s.material ← m")
def step_impl(context):
    context.s.material = context.m


@then("s.material = m")
def step_impl(context):
    assert context.s.material == context.m


@given("s ← glass_sphere()")
def step_impl(context):
    context.s = glass_sphere()


@then("s.material.transparency = 1.0")
def step_impl(context):
    assert context.s.material.transparency == 1.0


@then("s.material.refractive_index = 1.5")
def step_impl(context):
    assert context.s.material.refractive_index == 1.5
