"""Behave steps for cubes: hits on each face, misses and normals."""

from behave import given, then, when

from cube import cube
from ray import ray
from tuple import point, vector


@given("c ← cube()")
def step_impl(context):
    context.c = cube()


@given("r ← ray(point(5, 0.5, 0), vector(-1, 0, 0))")
def step_impl(context):
    context.r = ray(point(5, 0.5, 0), vector(-1, 0, 0))


@when("xs ← local_intersect(c, r)")
def step_impl(context):
    context.xs = context.c.local_intersect(context.c, context.r)


@then("xs[1].t = 6")
def step_impl(context):
    assert context.xs[1].t == 6


@given("r ← ray(point(-5, 0.5, 0), vector(1, 0, 0))")
def step_impl(context):
    context.r = ray(point(-5, 0.5, 0), vector(1, 0, 0))


@given("r ← ray(point(0.5, 5, 0), vector(0, -1, 0))")
def step_impl(context):
    context.r = ray(point(0.5, 5, 0), vector(0, -1, 0))


@given("r ← ray(point(0.5, -5, 0), vector(0, 1, 0))")
def step_impl(context):
    context.r = ray(point(0.5, -5, 0), vector(0, 1, 0))


@given("r ← ray(point(0.5, 0, 5), vector(0, 0, -1))")
def step_impl(context):
    context.r = ray(point(0.5, 0, 5), vector(0, 0, -1))


@given("r ← ray(point(0.5, 0, -5), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(0.5, 0, -5), vector(0, 0, 1))


@given("r ← ray(point(0, 0.5, 0), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(0, 0.5, 0), vector(0, 0, 1))


@then("xs[0].t = -1")
def step_impl(context):
    assert context.xs[0].t == -1


@then("xs[1].t = 1")
def step_impl(context):
    assert context.xs[1].t == 1


@given("r ← ray(point(-2, 0, 0), vector(0.2673, 0.5345, 0.8018))")
def step_impl(context):
    context.r = ray(point(-2, 0, 0), vector(0.2673, 0.5345, 0.8018))


@given("r ← ray(point(0, -2, 0), vector(0.8018, 0.2673, 0.5345))")
def step_impl(context):
    context.r = ray(point(0, -2, 0), vector(0.8018, 0.2673, 0.5345))


@given("r ← ray(point(0, 0, -2), vector(0.5345, 0.8018, 0.2673))")
def step_impl(context):
    context.r = ray(point(0, 0, -2), vector(0.5345, 0.8018, 0.2673))


@given("r ← ray(point(2, 0, 2), vector(0, 0, -1))")
def step_impl(context):
    context.r = ray(point(2, 0, 2), vector(0, 0, -1))


@given("r ← ray(point(0, 2, 2), vector(0, -1, 0))")
def step_impl(context):
    context.r = ray(point(0, 2, 2), vector(0, -1, 0))


@given("r ← ray(point(2, 2, 0), vector(-1, 0, 0))")
def step_impl(context):
    context.r = ray(point(2, 2, 0), vector(-1, 0, 0))


@given("p ← point(1, 0.5, -0.8)")
def step_impl(context):
    context.p = point(1, 0.5, -0.8)


@when("normal ← local_normal_at(c, p)")
def step_impl(context):
    context.normal = context.c.local_normal_at(context.c, context.p)


@then("normal = vector(1, 0, 0)")
def step_impl(context):
    assert context.normal == vector(1, 0, 0)


@given("p ← point(-1, -0.2, 0.9)")
def step_impl(context):
    context.p = point(-1, -0.2, 0.9)


@then("normal = vector(-1, 0, 0)")
def step_impl(context):
    assert context.normal == vector(-1, 0, 0)


@given("p ← point(-0.4, 1, -0.1)")
def step_impl(context):
    context.p = point(-0.4, 1, -0.1)


@then("normal = vector(0, 1, 0)")
def step_impl(context):
    assert context.normal == vector(0, 1, 0)


@given("p ← point(0.3, -1, -0.7)")
def step_impl(context):
    context.p = point(0.3, -1, -0.7)


@then("normal = vector(0, -1, 0)")
def step_impl(context):
    assert context.normal == vector(0, -1, 0)


@given("p ← point(-0.6, 0.3, 1)")
def step_impl(context):
    context.p = point(-0.6, 0.3, 1)


@then("normal = vector(0, 0, 1)")
def step_impl(context):
    assert context.normal == vector(0, 0, 1)


@given("p ← point(0.4, 0.4, -1)")
def step_impl(context):
    context.p = point(0.4, 0.4, -1)


@then("normal = vector(0, 0, -1)")
def step_impl(context):
    assert context.normal == vector(0, 0, -1)


@given("p ← point(1, 1, 1)")
def step_impl(context):
    context.p = point(1, 1, 1)


@given("p ← point(-1, -1, -1)")
def step_impl(context):
    context.p = point(-1, -1, -1)
