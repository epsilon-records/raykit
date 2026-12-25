"""Behave steps for materials and Phong lighting."""

from math import sqrt

from behave import given, then, when

from material import material
from pattern import stripe_pattern
from sphere import sphere
from tuple import color, point, point_light, vector
from world import lighting


@given("m ← material()")
def step_impl(context):
    context.m = material()


@then("m.color = color(1, 1, 1)")
def step_impl(context):
    assert context.m.color == color(1, 1, 1)


@then("m.ambient = 0.1")
def step_impl(context):
    assert context.m.ambient == 0.1


@then("m.diffuse = 0.9")
def step_impl(context):
    assert context.m.diffuse == 0.9


@then("m.specular = 0.9")
def step_impl(context):
    assert context.m.specular == 0.9


@then("m.shininess = 200.0")
def step_impl(context):
    assert context.m.shininess == 200.0


@then("m.reflective = 0.0")
def step_impl(context):
    assert context.m.reflective == 0.0


@then("m.transparency = 0.0")
def step_impl(context):
    assert context.m.transparency == 0.0


@then("m.refractive_index = 1.0")
def step_impl(context):
    assert context.m.refractive_index == 1.0


@given("eyev ← vector(0, 0, -1)")
def step_impl(context):
    context.eyev = vector(0, 0, -1)


@given("normalv ← vector(0, 0, -1)")
def step_impl(context):
    context.normalv = vector(0, 0, -1)


@given("light ← point_light(point(0, 0, -10), color(1, 1, 1))")
def step_impl(context):
    context.light = point_light(point(0, 0, -10), color(1, 1, 1))


@when("result ← lighting(m, sphere(), light, position, eyev, normalv)")
def step_impl(context):
    context.result = lighting(
        context.m,
        sphere(),
        context.light,
        context.position,
        context.eyev,
        context.normalv,
    )


@then("result = color(1.9, 1.9, 1.9)")
def step_impl(context):
    assert context.result == color(1.9, 1.9, 1.9)


@given("eyev ← vector(0, √2/2, -√2/2)")
def step_impl(context):
    context.eyev = vector(0, sqrt(2) / 2, -sqrt(2) / 2)


@then("result = color(1.0, 1.0, 1.0)")
def step_impl(context):
    assert context.result == color(1.0, 1.0, 1.0)


@given("light ← point_light(point(0, 10, -10), color(1, 1, 1))")
def step_impl(context):
    context.light = point_light(point(0, 10, -10), color(1, 1, 1))


@then("result = color(0.7364, 0.7364, 0.7364)")
def step_impl(context):
    assert context.result == color(0.7364, 0.7364, 0.7364)


@given("eyev ← vector(0, -√2/2, -√2/2)")
def step_impl(context):
    context.eyev = vector(0, -sqrt(2) / 2, -sqrt(2) / 2)


@then("result = color(1.6364, 1.6364, 1.6364)")
def step_impl(context):
    assert context.result == color(1.6364, 1.6364, 1.6364)


@given("light ← point_light(point(0, 0, 10), color(1, 1, 1))")
def step_impl(context):
    context.light = point_light(point(0, 0, 10), color(1, 1, 1))


@then("result = color(0.1, 0.1, 0.1)")
def step_impl(context):
    assert context.result == color(0.1, 0.1, 0.1)


@given("in_shadow ← true")
def step_impl(context):
    context.in_shadow = True


@when("result ← lighting(m, sphere(), light, position, eyev, normalv, in_shadow)")
def step_impl(context):
    context.result = lighting(
        context.m,
        sphere(),
        context.light,
        context.position,
        context.eyev,
        context.normalv,
        context.in_shadow,
    )


@given("m.pattern ← stripe_pattern(color(1, 1, 1), color(0, 0, 0))")
def step_impl(context):
    context.m.pattern = stripe_pattern(color(1, 1, 1), color(0, 0, 0))


@given("m.diffuse ← 0")
def step_impl(context):
    context.m.diffuse = 0


@given("m.specular ← 0")
def step_impl(context):
    context.m.specular = 0


@when("c1 ← lighting(m, sphere(), light, point(0.9, 0, 0), eyev, normalv, false)")
def step_impl(context):
    context.c1 = lighting(
        context.m,
        sphere(),
        context.light,
        point(0.9, 0, 0),
        context.eyev,
        context.normalv,
        False,
    )


@when("c2 ← lighting(m, sphere(), light, point(1.1, 0, 0), eyev, normalv, false)")
def step_impl(context):
    context.c2 = lighting(
        context.m,
        sphere(),
        context.light,
        point(1.1, 0, 0),
        context.eyev,
        context.normalv,
        False,
    )


@then("c1 = color(1, 1, 1)")
def step_impl(context):
    assert context.c1 == color(1, 1, 1)


@then("c2 = color(0, 0, 0)")
def step_impl(context):
    assert context.c2 == color(0, 0, 0)
