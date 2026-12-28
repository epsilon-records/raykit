"""Behave steps for patterns and their transforms."""

from behave import given, then, when

from matrix import identity_matrix, scaling, translation
from pattern import (
    checkers_pattern,
    gradient_pattern,
    pattern_at_shape,
    ring_pattern,
    set_pattern_transform,
    stripe_pattern,
    test_pattern,
)
from shape import set_transform
from sphere import sphere
from tuple import color, point


@given("black ← color(0, 0, 0)")
def step_impl(context):
    context.black = color(0, 0, 0)


@given("white ← color(1, 1, 1)")
def step_impl(context):
    context.white = color(1, 1, 1)


@given("pattern ← stripe_pattern(white, black)")
def step_impl(context):
    context.pattern = stripe_pattern(context.white, context.black)


@then("pattern.a = white")
def step_impl(context):
    assert context.pattern.a == context.white


@then("pattern.b = black")
def step_impl(context):
    assert context.pattern.b == context.black


@then("stripe_at(pattern, point(0, 0, 0)) = white")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0, 0, 0)) == context.white


@then("stripe_at(pattern, point(0, 1, 0)) = white")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0, 1, 0)) == context.white


@then("stripe_at(pattern, point(0, 2, 0)) = white")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0, 2, 0)) == context.white


@then("stripe_at(pattern, point(0, 0, 1)) = white")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0, 0, 1)) == context.white


@then("stripe_at(pattern, point(0, 0, 2)) = white")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0, 0, 2)) == context.white


@then("stripe_at(pattern, point(0.9, 0, 0)) = white")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(0.9, 0, 0)) == context.white
    )


@then("stripe_at(pattern, point(1, 0, 0)) = black")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(1, 0, 0)) == context.black


@then("stripe_at(pattern, point(-0.1, 0, 0)) = black")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(-0.1, 0, 0)) == context.black
    )


@then("stripe_at(pattern, point(-1, 0, 0)) = black")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(-1, 0, 0)) == context.black


@then("stripe_at(pattern, point(-1.1, 0, 0)) = white")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(-1.1, 0, 0)) == context.white
    )


@given("object ← sphere()")
def step_impl(context):
    context.object = sphere()


@given("set_transform(object, scaling(2, 2, 2))")
def step_impl(context):
    set_transform(context.object, scaling(2, 2, 2))


@when("c ← stripe_at_object(pattern, object, point(1.5, 0, 0))")
def step_impl(context):
    context.c = pattern_at_shape(context.pattern, context.object, point(1.5, 0, 0))


@then("c = white")
def step_impl(context):
    assert context.c == context.white


@given("set_pattern_transform(pattern, scaling(2, 2, 2))")
def step_impl(context):
    set_pattern_transform(context.pattern, scaling(2, 2, 2))


@given("set_pattern_transform(pattern, translation(0.5, 0, 0))")
def step_impl(context):
    set_pattern_transform(context.pattern, translation(0.5, 0, 0))


@when("c ← stripe_at_object(pattern, object, point(2.5, 0, 0))")
def step_impl(context):
    context.c = pattern_at_shape(context.pattern, context.object, point(2.5, 0, 0))


@given("pattern ← test_pattern()")
def step_impl(context):
    context.pattern = test_pattern()


@then("pattern.transform = identity_matrix")
def step_impl(context):
    assert context.pattern.transform == identity_matrix()


@when("set_pattern_transform(pattern, translation(1, 2, 3))")
def step_impl(context):
    set_pattern_transform(context.pattern, translation(1, 2, 3))


@then("pattern.transform = translation(1, 2, 3)")
def step_impl(context):
    assert context.pattern.transform == translation(1, 2, 3)


@given("set_transform(shape, scaling(2, 2, 2))")
def step_impl(context):
    set_transform(context.shape, scaling(2, 2, 2))


@when("c ← pattern_at_shape(pattern, shape, point(2, 3, 4))")
def step_impl(context):
    context.c = pattern_at_shape(context.pattern, context.shape, point(2, 3, 4))


@then("c = color(1, 1.5, 2)")
def step_impl(context):
    assert context.c == color(1, 1.5, 2)


@given("set_pattern_transform(pattern, translation(0.5, 1, 1.5))")
def step_impl(context):
    set_pattern_transform(context.pattern, translation(0.5, 1, 1.5))


@when("c ← pattern_at_shape(pattern, shape, point(2.5, 3, 3.5))")
def step_impl(context):
    context.c = pattern_at_shape(context.pattern, context.shape, point(2.5, 3, 3.5))


@then("c = color(0.75, 0.5, 0.25)")
def step_impl(context):
    assert context.c == color(0.75, 0.5, 0.25)


@given("pattern ← gradient_pattern(white, black)")
def step_impl(context):
    context.pattern = gradient_pattern(context.white, context.black)


@then("pattern_at(pattern, point(0, 0, 0)) = white")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0, 0, 0)) == context.white


@then("pattern_at(pattern, point(0.25, 0, 0)) = color(0.75, 0.75, 0.75)")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0.25, 0, 0)) == color(
        0.75, 0.75, 0.75
    )


@then("pattern_at(pattern, point(0.5, 0, 0)) = color(0.5, 0.5, 0.5)")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0.5, 0, 0)) == color(
        0.5, 0.5, 0.5
    )


@then("pattern_at(pattern, point(0.75, 0, 0)) = color(0.25, 0.25, 0.25)")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0.75, 0, 0)) == color(
        0.25, 0.25, 0.25
    )


@given("pattern ← ring_pattern(white, black)")
def step_impl(context):
    context.pattern = ring_pattern(context.white, context.black)


@then("pattern_at(pattern, point(1, 0, 0)) = black")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(1, 0, 0)) == context.black


@then("pattern_at(pattern, point(0, 0, 1)) = black")
def step_impl(context):
    assert context.pattern.pattern_at(context.pattern, point(0, 0, 1)) == context.black


@then("pattern_at(pattern, point(0.708, 0, 0.708)) = black")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(0.708, 0, 0.708))
        == context.black
    )


@given("pattern ← checkers_pattern(white, black)")
def step_impl(context):
    context.pattern = checkers_pattern(context.white, context.black)


@then("pattern_at(pattern, point(0.99, 0, 0)) = white")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(0.99, 0, 0)) == context.white
    )


@then("pattern_at(pattern, point(1.01, 0, 0)) = black")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(1.01, 0, 0)) == context.black
    )


@then("pattern_at(pattern, point(0, 0.99, 0)) = white")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(0, 0.99, 0)) == context.white
    )


@then("pattern_at(pattern, point(0, 1.01, 0)) = black")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(0, 1.01, 0)) == context.black
    )


@then("pattern_at(pattern, point(0, 0, 0.99)) = white")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(0, 0, 0.99)) == context.white
    )


@then("pattern_at(pattern, point(0, 0, 1.01)) = black")
def step_impl(context):
    assert (
        context.pattern.pattern_at(context.pattern, point(0, 0, 1.01)) == context.black
    )
