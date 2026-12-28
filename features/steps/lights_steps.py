"""Behave steps for the point light."""

from behave import given, then, when

from tuple import color, point, point_light


@given("intensity ← color(1, 1, 1)")
def step_impl(context):
    context.intensity = color(1, 1, 1)


@given("position ← point(0, 0, 0)")
def step_impl(context):
    context.position = point(0, 0, 0)


@when("light ← point_light(position, intensity)")
def step_impl(context):
    context.light = point_light(context.position, context.intensity)


@then("light.position = position")
def step_impl(context):
    assert context.light.position == context.position


@then("light.intensity = intensity")
def step_impl(context):
    assert context.light.intensity == context.intensity
