"""Behave steps for cones: wall hits, caps and normals."""

from math import sqrt

from behave import given, then, when

from cone import cone
from ray import ray
from tuple import normalize, point, vector
from util import equals


@given("shape ← cone()")
def given_u_shape_cone(context):
    context.shape = cone()


@when("xs ← local_intersect(shape, r)")
def when_u_xs_local_intersect_shape_r(context):
    context.xs = context.shape.local_intersect(context.shape, context.r)


@then("xs[0].t = 8.66025")
def then_u_xs_0_t_8_66025(context):
    assert equals(context.xs[0].t, 8.66025)


@then("xs[1].t = 8.66025")
def then_u_xs_1_t_8_66025(context):
    assert equals(context.xs[1].t, 8.66025)


@given("direction ← normalize(vector(-0.5, -1, 1))")
def given_u_direction_normalize_vector_0_5_1_1(context):
    context.direction = normalize(vector(-0.5, -1, 1))


@given("r ← ray(point(1, 1, -5), direction)")
def given_u_r_ray_point_1_1_5_direction(context):
    context.r = ray(point(1, 1, -5), context.direction)


@then("xs[0].t = 4.55006")
def then_u_xs_0_t_4_55006(context):
    assert equals(context.xs[0].t, 4.55006)


@then("xs[1].t = 49.44994")
def then_u_xs_1_t_49_44994(context):
    assert equals(context.xs[1].t, 49.44994)


@given("r ← ray(point(0, 0, -1), direction)")
def given_u_r_ray_point_0_0_1_direction(context):
    context.r = ray(point(0, 0, -1), context.direction)


@then("xs[0].t = 0.70711")
def then_u_xs_0_t_0_70711(context):
    assert equals(context.xs[0].t, 0.70711)


@given("shape.minimum ← -0.5")
def given_u_shape_minimum_0_5(context):
    context.shape.minimum = -0.5


@given("shape.maximum ← 0.5")
def given_u_shape_maximum_0_5(context):
    context.shape.maximum = 0.5


@given("shape.closed ← true")
def given_u_shape_closed_true(context):
    context.shape.closed = True


@given("r ← ray(point(0, 0, -0.25), direction)")
def given_u_r_ray_point_0_0_0_25_direction(context):
    context.r = ray(point(0, 0, -0.25), context.direction)


@when("n ← local_normal_at(shape, point(0, 0, 0))")
def when_u_n_local_normal_at_shape_point_0_0_0(context):
    context.n = context.shape.local_normal_at(context.shape, point(0, 0, 0))


@then("n = vector(0, 0, 0)")
def then_u_n_vector_0_0_0(context):
    assert context.n == vector(0, 0, 0)


@when("n ← local_normal_at(shape, point(1, 1, 1))")
def when_u_n_local_normal_at_shape_point_1_1_1(context):
    context.n = context.shape.local_normal_at(context.shape, point(1, 1, 1))


@then("n = vector(1, -√2, 1)")
def then_u_n_vector_1_2_1(context):
    assert context.n == vector(1, -sqrt(2), 1)


@when("n ← local_normal_at(shape, point(-1, -1, 0))")
def when_u_n_local_normal_at_shape_point_1_1_0(context):
    context.n = context.shape.local_normal_at(context.shape, point(-1, -1, 0))


@then("n = vector(-1, 1, 0)")
def then_u_n_vector_1_1_0(context):
    assert context.n == vector(-1, 1, 0)
