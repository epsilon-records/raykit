//! `features/patterns.feature`: the pattern functions and their object and pattern transforms.
use super::*;
/// White and black stripes, the default colours.
fn stripe() -> Material {
    Material {
        pattern: Pattern::Stripe,
        ..mat()
    }
}
/// The test pattern that returns the position as a colour.
fn coords() -> Material {
    Material {
        pattern: Pattern::Coordinates,
        ..mat()
    }
}
/// Colour at the world point `p` of a sphere with transform `obj` and pattern transform `patt`.
fn sample(mut m: Material, obj: M, patt: M, p: V) -> V {
    m.pattern_inverse = patt.inverse();
    Object::new(Shape::Sphere, obj, m).color_at(p)
}
/// Checks that the checker pattern changes colour after one unit along `axis`.
fn check(axis: V) {
    let m = Material {
        pattern: Pattern::Checker,
        ..mat()
    };
    assert_eq!(m.at(V::ZERO), V::ONE);
    assert_eq!(m.at(axis * 0.99), V::ONE);
    assert_eq!(m.at(axis * 1.01), V::ZERO)
}
#[test]
fn line_7_creating_a_stripe_pattern() {
    let m = stripe();
    assert_eq!((m.color, m.second), (V::ONE, V::ZERO))
}
#[test]
fn line_12_a_stripe_pattern_is_constant_in_y() {
    for y in [0., 1., 2.] {
        assert_eq!(stripe().at(V::Y * y), V::ONE)
    }
}
#[test]
fn line_18_a_stripe_pattern_is_constant_in_z() {
    for z in [0., 1., 2.] {
        assert_eq!(stripe().at(V::Z * z), V::ONE)
    }
}
#[test]
fn line_24_a_stripe_pattern_alternates_in_x() {
    for x in [0., 0.9, -1.1] {
        assert_eq!(stripe().at(V::X * x), V::ONE)
    }
    for x in [1., -0.1, -1.] {
        assert_eq!(stripe().at(V::X * x), V::ZERO)
    }
}
#[test]
fn line_33_stripes_with_an_object_transformation() {
    vec_near(sample(stripe(), splat(2.), I, 1.5 * V::X), V::ONE)
}
#[test]
fn line_40_stripes_with_a_pattern_transformation() {
    vec_near(sample(stripe(), I, splat(2.), 1.5 * V::X), V::ONE)
}
#[test]
fn line_47_stripes_with_both_an_object_and_a_pattern_transformation() {
    vec_near(
        sample(stripe(), splat(2.), t(0.5, 0., 0.), 2.5 * V::X),
        V::ONE,
    )
}
#[test]
fn line_55_the_default_pattern_transformation() {
    assert_eq!(coords().pattern_inverse, I)
}
#[test]
fn line_59_assigning_a_transformation() {
    let m = Material {
        pattern_inverse: t(1., 2., 3.).inverse(),
        ..coords()
    };
    assert_eq!(m.pattern_inverse.inverse(), t(1., 2., 3.))
}
#[test]
fn line_64_a_pattern_with_an_object_transformation() {
    vec_near(
        sample(coords(), splat(2.), I, v(2., 3., 4.)),
        v(1., 1.5, 2.),
    )
}
#[test]
fn line_71_a_pattern_with_a_pattern_transformation() {
    vec_near(
        sample(coords(), I, splat(2.), v(2., 3., 4.)),
        v(1., 1.5, 2.),
    )
}
#[test]
fn line_78_a_pattern_with_both_an_object_and_a_pattern_transformation() {
    vec_near(
        sample(coords(), splat(2.), t(0.5, 1., 1.5), v(2.5, 3., 3.5)),
        v(0.75, 0.5, 0.25),
    )
}
#[test]
fn line_86_a_gradient_linearly_interpolates_between_colors() {
    let m = Material {
        pattern: Pattern::Gradient,
        ..mat()
    };
    for x in [0., 0.25, 0.5, 0.75] {
        vec_near(m.at(V::X * x), V::splat(1. - x))
    }
}
#[test]
fn line_93_a_ring_should_extend_in_both_x_and_z() {
    let m = Material {
        pattern: Pattern::Ring,
        ..mat()
    };
    assert_eq!(m.at(V::ZERO), V::ONE);
    for p in [V::X, V::Z, v(0.708, 0., 0.708)] {
        assert_eq!(m.at(p), V::ZERO)
    }
}
#[test]
fn line_101_checkers_should_repeat_in_x() {
    check(V::X)
}
#[test]
fn line_107_checkers_should_repeat_in_y() {
    check(V::Y)
}
#[test]
fn line_113_checkers_should_repeat_in_z() {
    check(V::Z)
}
