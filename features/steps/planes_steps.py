"""Behave steps for planes."""

from behave import given, then, when

from plane import plane
from ray import ray
from tuple import point, vector


@given("p ← plane()")
def step_impl(context):
    context.p = plane()


@when("n1 ← local_normal_at(p, point(0, 0, 0))")
def step_impl(context):
    context.n1 = context.p.local_normal_at(context.p, point(0, 0, 0))


@when("n2 ← local_normal_at(p, point(10, 0, -10))")
def step_impl(context):
    context.n2 = context.p.local_normal_at(context.p, point(10, 0, -10))


@when("n3 ← local_normal_at(p, point(-5, 0, 150))")
def step_impl(context):
    context.n3 = context.p.local_normal_at(context.p, point(-5, 0, 150))


@then("n1 = vector(0, 1, 0)")
def step_impl(context):
    assert context.n1 == vector(0, 1, 0)


@then("n2 = vector(0, 1, 0)")
def step_impl(context):
    assert context.n2 == vector(0, 1, 0)


@then("n3 = vector(0, 1, 0)")
def step_impl(context):
    assert context.n3 == vector(0, 1, 0)


@given("r ← ray(point(0, 10, 0), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(0, 10, 0), vector(0, 0, 1))


@when("xs ← local_intersect(p, r)")
def step_impl(context):
    context.xs = context.p.local_intersect(context.p, context.r)


@then("xs is empty")
def step_impl(context):
    assert len(context.xs) == 0


@given("r ← ray(point(0, 1, 0), vector(0, -1, 0))")
def step_impl(context):
    context.r = ray(point(0, 1, 0), vector(0, -1, 0))


@then("xs.count = 1")
def step_impl(context):
    assert len(context.xs) == 1


@then("xs[0].object = p")
def step_impl(context):
    assert context.xs[0].object == context.p


@given("r ← ray(point(0, -1, 0), vector(0, 1, 0))")
def step_impl(context):
    context.r = ray(point(0, -1, 0), vector(0, 1, 0))
