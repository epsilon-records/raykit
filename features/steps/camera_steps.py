"""Behave steps for the camera: pixel size, rays through pixels and a rendered image."""

from math import pi, sqrt

from behave import given, then, when

from camera import camera, ray_for_pixel, render
from canvas import pixel_at
from matrix import identity_matrix, rotation_y, translation, view_transform
from tuple import color, point, vector
from util import equals


@given("hsize ← 160")
def step_impl(context):
    context.hsize = 160


@given("vsize ← 120")
def step_impl(context):
    context.vsize = 120


@given("field_of_view ← π/2")
def step_impl(context):
    context.field_of_view = pi / 2


@when("c ← camera(hsize, vsize, field_of_view)")
def step_impl(context):
    context.c = camera(context.hsize, context.vsize, context.field_of_view)


@then("c.hsize = 160")
def step_impl(context):
    assert context.c.hsize == 160


@then("c.vsize = 120")
def step_impl(context):
    assert context.c.vsize == 120


@then("c.field_of_view = π/2")
def step_impl(context):
    assert context.c.field_of_view == pi / 2


@then("c.transform = identity_matrix")
def step_impl(context):
    assert context.c.transform == identity_matrix()


@given("c ← camera(200, 125, π/2)")
def step_impl(context):
    context.c = camera(200, 125, pi / 2)


@then("c.pixel_size = 0.01")
def step_impl(context):
    assert equals(context.c.pixel_size, 0.01)


@given("c ← camera(125, 200, π/2)")
def step_impl(context):
    context.c = camera(125, 200, pi / 2)


@given("c ← camera(201, 101, π/2)")
def step_impl(context):
    context.c = camera(201, 101, pi / 2)


@when("r ← ray_for_pixel(c, 100, 50)")
def step_impl(context):
    context.r = ray_for_pixel(context.c, 100, 50)


@then("r.origin = point(0, 0, 0)")
def step_impl(context):
    assert context.r.origin == point(0, 0, 0)


@then("r.direction = vector(0, 0, -1)")
def step_impl(context):
    assert context.r.direction == vector(0, 0, -1)


@when("r ← ray_for_pixel(c, 0, 0)")
def step_impl(context):
    context.r = ray_for_pixel(context.c, 0, 0)


@then("r.direction = vector(0.66519, 0.33259, -0.66851)")
def step_impl(context):
    assert context.r.direction == vector(0.66519, 0.33259, -0.66851)


@when("c.transform ← rotation_y(π/4) * translation(0, -2, 5)")
def step_impl(context):
    context.c.transform = rotation_y(pi / 4) * translation(0, -2, 5)


@then("r.origin = point(0, 2, -5)")
def step_impl(context):
    assert context.r.origin == point(0, 2, -5)


@then("r.direction = vector(√2/2, 0, -√2/2)")
def step_impl(context):
    assert context.r.direction == vector(sqrt(2) / 2, 0, -sqrt(2) / 2)


@given("c ← camera(11, 11, π/2)")
def step_impl(context):
    context.c = camera(11, 11, pi / 2)


@given("from ← point(0, 0, -5)")
def step_impl(context):
    context.frm = point(0, 0, -5)


@given("c.transform ← view_transform(from, to, up)")
def step_impl(context):
    context.c.transform = view_transform(context.frm, context.to, context.up)


@when("image ← render(c, w)")
def step_impl(context):
    context.image = render(context.c, context.w)


@then("pixel_at(image, 5, 5) = color(0.38066, 0.47583, 0.2855)")
def step_impl(context):
    assert pixel_at(context.image, 5, 5) == color(0.38066, 0.47583, 0.2855)
