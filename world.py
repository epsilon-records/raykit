"""Scene contents and light transport: from a ray to a colour.

`color_at` finds the first surface, `shade_hit` adds direct light to the reflected and
refracted light, and those two call `color_at` again until `LIMIT` is used up.
"""

from math import sqrt

from matrix import scaling
from pattern import pattern_at_shape
from ray import ray
from shape import hit, intersect, prepare_computations
from sphere import sphere
from tuple import color, dot, magnitude, normalize, point, point_light, reflect
from util import LIMIT


def default_world():
    """Return the two concentric spheres that the specification tests against."""
    w = world()
    w.light = point_light(point(-10, 10, -10), color(1, 1, 1))
    s1 = sphere()
    s1.material.color = color(0.8, 1.0, 0.6)
    s1.material.diffuse = 0.7
    s1.material.specular = 0.2
    w.objects.append(s1)
    s2 = sphere()
    s2.transform = scaling(0.5, 0.5, 0.5)
    w.objects.append(s2)
    return w


def intersect_world(world, ray):
    """Return the intersections with every object, sorted by `t`, including negative `t`."""
    s = []
    for o in world.objects:
        i = intersect(o, ray)
        if len(i) != 0:
            s.extend(i)
    s = sorted(s, key=lambda x: x.t)

    return s


def shade_hit(world, comps, remaining=LIMIT):
    """Return the colour at a prepared hit.

    Reflection and refraction are added to the surface colour, not traded against it. A
    surface with both shares them out by its Schlick reflectance. `remaining` is the
    number of further bounces allowed.
    """
    shadowed = is_shadowed(world, comps.over_point)
    surface = lighting(
        comps.object.material,
        comps.object,
        world.light,
        comps.over_point,
        comps.eyev,
        comps.normalv,
        shadowed,
    )
    reflected = reflected_color(world, comps, remaining)
    refracted = refracted_color(world, comps, remaining)

    material = comps.object.material
    if material.reflective > 0 and material.transparency > 0:
        reflectance = schlick(comps)
        return surface + reflected * reflectance + refracted * (1 - reflectance)
    else:
        return surface + reflected + refracted


def color_at(world, ray, remaining=LIMIT):
    """Return the colour seen along a ray, or black if it hits nothing.

    A hit must have `t` above 0 here, whereas `hit` also accepts 0.
    """
    xs = intersect_world(world, ray)
    if len(xs) == 0:
        return color(0, 0, 0)
    else:
        for i in xs:
            if i.t > 0:
                comps = prepare_computations(i, ray, xs)
                return shade_hit(world, comps, remaining)
    return color(0, 0, 0)


def is_shadowed(world, point):
    """Return whether anything lies between the point and the light.

    Transparent objects cast full shadows. Pass a point just off the surface, or the
    surface can shadow itself.
    """
    v = world.light.position - point
    distance = magnitude(v)
    direction = normalize(v)

    r = ray(point, direction)
    intersections = intersect_world(world, r)

    h = hit(intersections)
    return h is not None and h.t < distance


def reflected_color(world, comps, remaining=LIMIT):
    """Return the mirrored colour times `reflective`, or black at the bounce limit."""
    if remaining <= 0 or comps.object.material.reflective == 0:
        return color(0, 0, 0)
    else:
        reflect_ray = ray(comps.over_point, comps.reflectv)
        remaining -= 1
        c = color_at(world, reflect_ray, remaining)

        return c * comps.object.material.reflective


def refracted_color(world, comps, remaining):
    """Return the colour behind the surface times `transparency`.

    Snell's law gives the direction. The result is black for opaque surfaces, at the bounce
    limit and under total internal reflection.
    """
    if comps.object.material.transparency == 0 or remaining <= 0:
        return color(0, 0, 0)
    else:
        n_ratio = comps.n1 / comps.n2
        cos_i = dot(comps.eyev, comps.normalv)
        # sin(t)^2 from Snell's law. Above 1 no refracted ray exists.
        sin2_t = n_ratio**2 * (1 - cos_i**2)
        if sin2_t > 1:
            return color(0, 0, 0)
        else:
            cos_t = sqrt(1.0 - sin2_t)
            direction = comps.normalv * (n_ratio * cos_i - cos_t) - comps.eyev * n_ratio
            refract_ray = ray(comps.under_point, direction)
            c = (
                color_at(world, refract_ray, remaining - 1)
                * comps.object.material.transparency
            )
            return c


def schlick(comps):
    """Return Schlick's estimate of the reflected share of light, 0..1.

    It is 1 under total internal reflection. When light leaves the denser material, the
    formula needs the angle on the thinner side, so the cosine is replaced.
    """
    cos = dot(comps.eyev, comps.normalv)
    if comps.n1 > comps.n2:
        n = comps.n1 / comps.n2
        sin2_t = (n**2) * (1.0 - cos**2)
        if sin2_t > 1.0:
            return 1.0
        cos_t = sqrt(1.0 - sin2_t)
        cos = cos_t

    # The reflectance when looking straight at the surface.
    r0 = ((comps.n1 - comps.n2) / (comps.n1 + comps.n2)) ** 2
    return r0 + (1 - r0) * (1 - cos) ** 5


def lighting(material, obj, light, point, eyev, normalv, in_shawdow=False):
    """Return the Phong colour for one light: ambient, diffuse and specular.

    All vectors are unit vectors in world space that point away from the surface. In
    shadow only the ambient part remains. The highlight has the colour of the light.
    """
    if material.pattern is not None:
        c = pattern_at_shape(material.pattern, obj, point)
    else:
        c = material.color
    effective_color = c * light.intensity
    lightv = normalize(light.position - point)
    ambient = effective_color * material.ambient
    light_dot_normal = dot(lightv, normalv)
    black = color(0, 0, 0)
    # The light is behind the surface.
    if light_dot_normal < 0:
        diffuse = black
        specular = black
    else:
        diffuse = effective_color * material.diffuse * light_dot_normal
        reflectv = reflect(-lightv, normalv)
        reflect_dot_eye = dot(reflectv, eyev)
        if reflect_dot_eye <= 0:
            specular = black
        else:
            factor = reflect_dot_eye**material.shininess
            specular = light.intensity * material.specular * factor
    if in_shawdow:
        return ambient
    else:
        return ambient + diffuse + specular


class world:
    """A list of objects and one light. Shading fails while `light` is None."""

    def __init__(self):
        self.objects = []
        self.light = None
