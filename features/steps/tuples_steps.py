"""Behave steps for tuples: points, vectors, colours and their arithmetic."""

from math import sqrt

from behave import given, then, when

from tuple import (
    color,
    cross,
    dot,
    is_point,
    is_vector,
    magnitude,
    normalize,
    point,
    reflect,
    tuple,
    vector,
)


@given("a ← tuple(4.3, -4.2, 3.1, 1.0)")
def step_impl(context):
    context.a = tuple(4.3, -4.2, 3.1, 1.0)


@then("a.x = 4.3")
def step_impl(context):
    assert context.a.x == 4.3


@then("a.y = -4.2")
def step_impl(context):
    assert context.a.y == -4.2


@then("a.z = 3.1")
def step_impl(context):
    assert context.a.z == 3.1


@then("a.w = 1.0")
def step_impl(context):
    assert context.a.w == 1.0


@then("a is a point")
def step_impl(context):
    assert is_point(context.a) is True


@then("a is not a vector")
def step_impl(context):
    assert is_vector(context.a) is not True


@given("a ← tuple(4.3, -4.2, 3.1, 0.0)")
def step_impl(context):
    context.a = tuple(4.3, -4.2, 3.1, 0.0)


@then("a.w = 0.0")
def step_impl(context):
    assert context.a.w == 0.0


@then("a is not a point")
def step_impl(context):
    assert is_point(context.a) is not True


@then("a is a vector")
def step_impl(context):
    assert is_vector(context.a) is True


@given("p ← point(4, -4, 3)")
def step_impl(context):
    context.p = point(4, -4, 3)


@then("p = tuple(4, -4, 3, 1)")
def step_impl(context):
    assert context.p == tuple(4, -4, 3, 1)


@given("v ← vector(4, -4, 3)")
def step_impl(context):
    context.v = vector(4, -4, 3)


@then("v = tuple(4, -4, 3, 0)")
def step_impl(context):
    assert context.v == tuple(4, -4, 3, 0)


@given("a1 ← tuple(3, -2, 5, 1)")
def step_impl(context):
    context.a1 = tuple(3, -2, 5, 1)


@given("a2 ← tuple(-2, 3, 1, 0)")
def step_impl(context):
    context.a2 = tuple(-2, 3, 1, 0)


@then("a1 + a2 = tuple(1, 1, 6, 1)")
def step_impl(context):
    assert context.a1 + context.a2 == tuple(1, 1, 6, 1)


@given("p1 ← point(3, 2, 1)")
def step_impl(context):
    context.p1 = point(3, 2, 1)


@given("p2 ← point(5, 6, 7)")
def step_impl(context):
    context.p2 = point(5, 6, 7)


@then("p1 - p2 = vector(-2, -4, -6)")
def step_impl(context):
    assert context.p1 - context.p2 == vector(-2, -4, -6)


@given("p ← point(3, 2, 1)")
def step_impl(context):
    context.p = point(3, 2, 1)


@given("v ← vector(5, 6, 7)")
def step_impl(context):
    context.v = vector(5, 6, 7)


@then("p - v = point(-2, -4, -6)")
def step_impl(context):
    assert context.p - context.v == point(-2, -4, -6)


@given("v1 ← vector(3, 2, 1)")
def step_impl(context):
    context.v1 = vector(3, 2, 1)


@given("v2 ← vector(5, 6, 7)")
def step_impl(context):
    context.v2 = vector(5, 6, 7)


@then("v1 - v2 = vector(-2, -4, -6)")
def step_impl(context):
    assert context.v1 - context.v2 == vector(-2, -4, -6)


@given("zero ← vector(0, 0, 0)")
def step_impl(context):
    context.zero = vector(0, 0, 0)


@given("v ← vector(1, -2, 3)")
def step_impl(context):
    context.v = vector(1, -2, 3)


@then("zero - v = vector(-1, 2, -3)")
def step_impl(context):
    assert context.zero - context.v == vector(-1, 2, -3)


@given("a ← tuple(1, -2, 3, -4)")
def step_impl(context):
    context.a = tuple(1, -2, 3, -4)


@then("-a = tuple(-1, 2, -3, 4)")
def step_impl(context):
    assert -context.a == tuple(-1, 2, -3, 4)


@then("a * 3.5 = tuple(3.5, -7, 10.5, -14)")
def step_impl(context):
    assert context.a * 3.5 == tuple(3.5, -7, 10.5, -14)


@then("a * 0.5 = tuple(0.5, -1, 1.5, -2)")
def step_impl(context):
    assert context.a * 0.5 == tuple(0.5, -1, 1.5, -2)


@then("a / 2 = tuple(0.5, -1, 1.5, -2)")
def step_impl(context):
    assert context.a / 2 == tuple(0.5, -1, 1.5, -2)


@given("v ← vector(1, 0, 0)")
def step_impl(context):
    context.v = vector(1, 0, 0)


@then("magnitude(v) = 1")
def step_impl(context):
    assert magnitude(context.v) == 1


@given("v ← vector(0, 1, 0)")
def step_impl(context):
    context.v = vector(0, 1, 0)


@given("v ← vector(0, 0, 1)")
def step_impl(context):
    context.v = vector(0, 0, 1)


@given("v ← vector(1, 2, 3)")
def step_impl(context):
    context.v = vector(1, 2, 3)


@then("magnitude(v) = √14")
def step_impl(context):
    assert magnitude(context.v) == sqrt(14)


@given("v ← vector(-1, -2, -3)")
def step_impl(context):
    context.v = vector(-1, -2, -3)


@given("v ← vector(4, 0, 0)")
def step_impl(context):
    context.v = vector(4, 0, 0)


@then("normalize(v) = vector(1, 0, 0)")
def step_impl(context):
    assert normalize(context.v) == vector(1, 0, 0)


@then("normalize(v) = approximately vector(0.26726, 0.53452, 0.80178)")
def step_impl(context):
    assert normalize(context.v) == vector(0.26726, 0.53452, 0.80178)


@when("norm ← normalize(v)")
def step_impl(context):
    context.norm = normalize(context.v)


@then("magnitude(norm) = 1")
def step_impl(context):
    assert magnitude(context.norm) == 1


@given("a ← vector(1, 2, 3)")
def step_impl(context):
    context.a = vector(1, 2, 3)


@given("b ← vector(2, 3, 4)")
def step_impl(context):
    context.b = vector(2, 3, 4)


@then("dot(a, b) = 20")
def step_impl(context):
    assert dot(context.a, context.b) == 20


@then("cross(a, b) = vector(-1, 2, -1)")
def step_impl(context):
    assert cross(context.a, context.b) == vector(-1, 2, -1)


@then("cross(b, a) = vector(1, -2, 1)")
def step_impl(context):
    assert cross(context.b, context.a) == vector(1, -2, 1)


@given("c ← color(-0.5, 0.4, 1.7)")
def step_impl(context):
    context.c = color(-0.5, 0.4, 1.7)


@then("c.red = -0.5")
def step_impl(context):
    assert context.c.red == -0.5


@then("c.green = 0.4")
def step_impl(context):
    assert context.c.green == 0.4


@then("c.blue = 1.7")
def step_impl(context):
    assert context.c.blue == 1.7


@given("c1 ← color(0.9, 0.6, 0.75)")
def step_impl(context):
    context.c1 = color(0.9, 0.6, 0.75)


@given("c2 ← color(0.7, 0.1, 0.25)")
def step_impl(context):
    context.c2 = color(0.7, 0.1, 0.25)


@then("c1 + c2 = color(1.6, 0.7, 1.0)")
def step_impl(context):
    assert context.c1 + context.c2 == color(1.6, 0.7, 1.0)


@then("c1 - c2 = color(0.2, 0.5, 0.5)")
def step_impl(context):
    assert context.c1 - context.c2 == color(0.2, 0.5, 0.5)


@given("c ← color(0.2, 0.3, 0.4)")
def step_impl(context):
    context.c = color(0.2, 0.3, 0.4)


@then("c * 2 = color(0.4, 0.6, 0.8)")
def step_impl(context):
    assert context.c * 2 == color(0.4, 0.6, 0.8)


@given("c1 ← color(1, 0.2, 0.4)")
def step_impl(context):
    context.c1 = color(1, 0.2, 0.4)


@given("c2 ← color(0.9, 1, 0.1)")
def step_impl(context):
    context.c2 = color(0.9, 1, 0.1)


@then("c1 * c2 = color(0.9, 0.2, 0.04)")
def step_impl(context):
    assert context.c1 * context.c2 == color(0.9, 0.2, 0.04)


@given("v ← vector(1, -1, 0)")
def step_impl(context):
    context.v = vector(1, -1, 0)


@given("n ← vector(0, 1, 0)")
def step_impl(context):
    context.n = vector(0, 1, 0)


@when("r ← reflect(v, n)")
def step_impl(context):
    context.r = reflect(context.v, context.n)


@then("r = vector(1, 1, 0)")
def step_impl(context):
    assert context.r == vector(1, 1, 0)


@given("v ← vector(0, -1, 0)")
def step_impl(context):
    context.v = vector(0, -1, 0)


@given("n ← vector(√2/2, √2/2, 0)")
def step_impl(context):
    context.n = vector(sqrt(2) / 2, sqrt(2) / 2, 0)


@then("r = vector(1, 0, 0)")
def step_impl(context):
    assert context.r == vector(1, 0, 0)
