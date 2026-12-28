"""Behave steps for cylinders: wall hits, limits, caps and normals."""

from behave import given, then, when

from cylinder import cylinder
from ray import ray
from tuple import normalize, point, vector
from util import equals


@given("cyl ← cylinder()")
def step_impl(context):
    context.cyl = cylinder()


@given("direction ← normalize(vector(0, 1, 0))")
def step_impl(context):
    context.direction = normalize(vector(0, 1, 0))


@given("r ← ray(point(1, 0, 0), direction)")
def step_impl(context):
    context.r = ray(point(1, 0, 0), context.direction)


@when("xs ← local_intersect(cyl, r)")
def step_impl(context):
    context.xs = context.cyl.local_intersect(context.cyl, context.r)


@given("r ← ray(point(0, 0, 0), direction)")
def step_impl(context):
    context.r = ray(point(0, 0, 0), context.direction)


@given("direction ← normalize(vector(1, 1, 1))")
def step_impl(context):
    context.direction = normalize(vector(1, 1, 1))


@given("r ← ray(point(0, 0, -5), direction)")
def step_impl(context):
    context.r = ray(point(0, 0, -5), context.direction)


@given("direction ← normalize(vector(0, 0, 1))")
def step_impl(context):
    context.direction = normalize(vector(0, 0, 1))


@given("r ← ray(point(1, 0, -5), direction)")
def step_impl(context):
    context.r = ray(point(1, 0, -5), context.direction)


@then("xs[0].t = 5")
def step_impl(context):
    assert context.xs[0].t == 5


@then("xs[1].t = 5")
def step_impl(context):
    assert context.xs[1].t == 5


@given("direction ← normalize(vector(0.1, 1, 1))")
def step_impl(context):
    context.direction = normalize(vector(0.1, 1, 1))


@given("r ← ray(point(0.5, 0, -5), direction)")
def step_impl(context):
    context.r = ray(point(0.5, 0, -5), context.direction)


@then("xs[0].t = 6.80798")
def step_impl(context):
    assert equals(context.xs[0].t, 6.80798)


@then("xs[1].t = 7.08872")
def step_impl(context):
    assert equals(context.xs[1].t, 7.08872)


@when("n ← local_normal_at(cyl, point(1, 0, 0))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(1, 0, 0))


@when("n ← local_normal_at(cyl, point(0, 5, -1))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(0, 5, -1))


@then("n = vector(0, 0, -1)")
def step_impl(context):
    assert context.n == vector(0, 0, -1)


@when("n ← local_normal_at(cyl, point(0, -2, 1))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(0, -2, 1))


@when("n ← local_normal_at(cyl, point(-1, 1, 0))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(-1, 1, 0))


@then("n = vector(-1, 0, 0)")
def step_impl(context):
    assert context.n == vector(-1, 0, 0)


@then("cyl.minimum = -infinity")
def step_impl(context):
    assert context.cyl.minimum == -float("inf")


@then("cyl.maximum = infinity")
def step_impl(context):
    assert context.cyl.maximum == float("inf")


@given("cyl.minimum ← 1")
def step_impl(context):
    context.cyl.minimum = 1


@given("cyl.maximum ← 2")
def step_impl(context):
    context.cyl.maximum = 2


@given("direction ← normalize(vector(0.1, 1, 0))")
def step_impl(context):
    context.direction = normalize(vector(0.1, 1, 0))


@given("r ← ray(point(0, 1.5, 0), direction)")
def step_impl(context):
    context.r = ray(point(0, 1.5, 0), context.direction)


@given("r ← ray(point(0, 3, -5), direction)")
def step_impl(context):
    context.r = ray(point(0, 3, -5), context.direction)


@given("r ← ray(point(0, 2, -5), direction)")
def step_impl(context):
    context.r = ray(point(0, 2, -5), context.direction)


@given("r ← ray(point(0, 1, -5), direction)")
def step_impl(context):
    context.r = ray(point(0, 1, -5), context.direction)


@given("r ← ray(point(0, 1.5, -2), direction)")
def step_impl(context):
    context.r = ray(point(0, 1.5, -2), context.direction)


@then("cyl.closed = false")
def step_impl(context):
    assert not context.cyl.closed


@given("cyl.closed ← true")
def step_impl(context):
    context.cyl.closed = True


@given("direction ← normalize(vector(0, -1, 0))")
def step_impl(context):
    context.direction = normalize(vector(0, -1, 0))


@given("r ← ray(point(0, 3, 0), direction)")
def step_impl(context):
    context.r = ray(point(0, 3, 0), context.direction)


@given("direction ← normalize(vector(0, -1, 2))")
def step_impl(context):
    context.direction = normalize(vector(0, -1, 2))


@given("r ← ray(point(0, 3, -2), direction)")
def step_impl(context):
    context.r = ray(point(0, 3, -2), context.direction)


@given("direction ← normalize(vector(0, -1, 1))")
def step_impl(context):
    context.direction = normalize(vector(0, -1, 1))


@given("r ← ray(point(0, 4, -2), direction)")
def step_impl(context):
    context.r = ray(point(0, 4, -2), context.direction)


@given("direction ← normalize(vector(0, 1, 2))")
def step_impl(context):
    context.direction = normalize(vector(0, 1, 2))


@given("r ← ray(point(0, 0, -2), direction)")
def step_impl(context):
    context.r = ray(point(0, 0, -2), context.direction)


@given("direction ← normalize(vector(0, 1, 1))")
def step_impl(context):
    context.direction = normalize(vector(0, 1, 1))


@given("r ← ray(point(0, -1, -2), direction)")
def step_impl(context):
    context.r = ray(point(0, -1, -2), context.direction)


@when("n ← local_normal_at(cyl, point(0, 1, 0))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(0, 1, 0))


@then("n = vector(0, -1, 0)")
def step_impl(context):
    assert context.n == vector(0, -1, 0)


@when("n ← local_normal_at(cyl, point(0.5, 1, 0))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(0.5, 1, 0))


@when("n ← local_normal_at(cyl, point(0, 1, 0.5))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(0, 1, 0.5))


@when("n ← local_normal_at(cyl, point(0, 2, 0))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(0, 2, 0))


@when("n ← local_normal_at(cyl, point(0.5, 2, 0))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(0.5, 2, 0))


@when("n ← local_normal_at(cyl, point(0, 2, 0.5))")
def step_impl(context):
    context.n = context.cyl.local_normal_at(context.cyl, point(0, 2, 0.5))
