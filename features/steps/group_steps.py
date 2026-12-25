"""Behave steps for groups: children, intersections and nested transforms."""

from behave import given, then, when

from group import add_child, group
from matrix import identity_matrix, scaling, translation
from ray import ray
from shape import intersect, set_transform
from sphere import sphere
from tuple import point, vector


@given("g ← group()")
def step_impl(context):
    context.g = group()


@then("g.transform = identity_matrix")
def step_impl(context):
    assert context.g.transform == identity_matrix()


@then("g is empty")
def step_impl(context):
    assert len(context.g.children) == 0


@when("add_child(g, s)")
def step_impl(context):
    add_child(context.g, context.s)


@then("g is not empty")
def step_impl(context):
    assert len(context.g.children) != 0


@then("g includes s")
def step_impl(context):
    assert context.s in context.g.children


@then("s.parent = g")
def step_impl(context):
    assert context.s.parent == context.g


@when("xs ← local_intersect(g, r)")
def step_impl(context):
    context.xs = context.g.local_intersect(context.g, context.r)


@given("s2 ← sphere()")
def step_impl(context):
    context.s2 = sphere()


@given("set_transform(s2, translation(0, 0, -3))")
def step_impl(context):
    set_transform(context.s2, translation(0, 0, -3))


@given("s3 ← sphere()")
def step_impl(context):
    context.s3 = sphere()


@given("set_transform(s3, translation(5, 0, 0))")
def step_impl(context):
    set_transform(context.s3, translation(5, 0, 0))


@given("add_child(g, s1)")
def step_impl(context):
    add_child(context.g, context.s1)


@given("add_child(g, s2)")
def step_impl(context):
    add_child(context.g, context.s2)


@given("add_child(g, s3)")
def step_impl(context):
    add_child(context.g, context.s3)


@when("r ← ray(point(0, 0, -5), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(0, 0, -5), vector(0, 0, 1))


@then("xs[0].object = s2")
def step_impl(context):
    assert context.xs[0].object == context.s2


@then("xs[1].object = s2")
def step_impl(context):
    assert context.xs[1].object == context.s2


@then("xs[2].object = s1")
def step_impl(context):
    assert context.xs[2].object == context.s1


@then("xs[3].object = s1")
def step_impl(context):
    assert context.xs[3].object == context.s1


@given("set_transform(g, scaling(2, 2, 2))")
def step_impl(context):
    set_transform(context.g, scaling(2, 2, 2))


@given("set_transform(s, translation(5, 0, 0))")
def step_impl(context):
    set_transform(context.s, translation(5, 0, 0))


@given("add_child(g, s)")
def step_impl(context):
    add_child(context.g, context.s)


@when("r ← ray(point(10, 0, -10), vector(0, 0, 1))")
def step_impl(context):
    context.r = ray(point(10, 0, -10), vector(0, 0, 1))


@when("xs ← intersect(g, r)")
def step_impl(context):
    context.xs = intersect(context.g, context.r)
