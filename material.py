"""Surface properties for the Phong model, mirrors and glass."""

from tuple import color


class material:
    """How a surface looks. The defaults describe a white, matt-to-shiny, opaque surface.

    - `ambient`, `diffuse`, `specular`: Phong weights, normally 0..1.
    - `shininess`: Phong exponent. Larger values give a smaller, sharper highlight.
    - `reflective`: share of the mirrored colour that is added, 0..1.
    - `transparency`: share of the refracted colour that is added, 0..1.
    - `refractive_index`: 1 for vacuum, about 1.5 for glass.
    - `pattern`: replaces `color` when set.
    """

    def __init__(self):
        self.color = color(1, 1, 1)
        self.ambient = 0.1
        self.diffuse = 0.9
        self.specular = 0.9
        self.shininess = 200.0
        self.reflective = 0
        self.transparency = 0
        self.refractive_index = 1
        self.pattern = None

    def __eq__(self, other):
        """Compare colour, Phong terms and pattern.

        `reflective`, `transparency` and `refractive_index` do not take part.
        """
        return (
            self.color == other.color
            and self.ambient == other.ambient
            and self.diffuse == other.diffuse
            and self.specular == other.specular
            and self.shininess == other.shininess
            and self.pattern == other.pattern
        )
