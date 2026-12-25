"""Unit tests for the OBJ reader. Run from the repository root."""

import unittest
from pathlib import Path

from group import add_child, group
from matrix import scaling
from parser import obj_to_group, parse_obj_file
from ray import ray
from shape import intersect, prepare_computations
from tuple import normalize, point, vector

# One triangle's vertices. Tests add records after them.
BASE = "v 0 1 0\nv -1 0 0\nv 1 0 0\n"


class Obj(unittest.TestCase):
    """Cases that the Gherkin specification does not cover."""

    # Interpolated normals from the file, through a mesh inside a scaled group.
    def test_smooth(self):
        p = parse_obj_file(
            BASE + "vn 0 1 0\nvn -1 0 0\nvn 1 0 0\nf -3//-3 -2//-2 -1//-1"
        )
        g = obj_to_group(p, True)
        root = group()
        add_child(root, g)
        root.transform = scaling(2, 1, 1)
        r = ray(point(-0.4, 0.3, -2), vector(0, 0, 1))
        (h,) = intersect(root, r)
        self.assertAlmostEqual(h.u, 0.45)
        self.assertAlmostEqual(h.v, 0.25)
        self.assertEqual(
            prepare_computations(h, r).normalv, normalize(vector(-0.1, 0.3, 0))
        )

    # Each record alone must fail and the message must name a line.
    def test_invalid(self):
        for record in (
            "f 0 2 3",
            "f -4 2 3",
            "f 1 2 4",
            "f 1 2 3/1",
            "f 1 2 3//1",
            "f 1 1 2",
            "f 1 2",
            "f 1 2/ 3",
            "v nan 0 0",
            "vn 0 0 0",
            "s -1",
            "v 0 0 1\nf 1 2 3 4",
            "v 1 1 0\nf 1 3 2 4",
        ):
            with self.assertRaisesRegex(ValueError, "line"):
                parse_obj_file(BASE + record)

    # Groups, objects, smoothing, texture coordinates, a continued line and a comment.
    def test_metadata(self):
        p = parse_obj_file(
            BASE
            + "vt 1e-2\no A\ng a b\ns 2\nf 1/-1 2/1 \\\n3/1 # ok\ng a\ns off\nf 1 2 3\nusemtl x"
        )
        self.assertEqual(len(p.groups["a"]), 2)
        self.assertEqual(len(obj_to_group(p).children), 2)
        self.assertEqual(p.groups["b"][0].uv, [(0.01,)] * 3)
        self.assertEqual(p.faces[0].object_name, "A")
        self.assertFalse(hasattr(p.faces[1], "n1"))
        self.assertEqual(p.ignored, 1)

    # A concave pentagon in both directions: three triangles that face the same way.
    def test_ears(self):
        for order in ("1 2 3 4 5", "5 4 3 2 1"):
            p = parse_obj_file(
                "v 0 0 0\nv 2 0 0\nv 2 2 0\nv 1 1 0\nv 0 2 0\nf " + order
            )
            self.assertEqual(len(p.faces), 3)
            self.assertEqual(len({t.normal.z for t in p.faces}), 1)

    # The bundled teapot has quads that are not flat and is smooth throughout.
    def test_model(self):
        p = parse_obj_file(Path("files/teapot-low.obj").read_text(), warped_quads=True)
        self.assertEqual(len(p.faces), 4428)
        self.assertTrue(all(hasattr(t, "n1") for t in p.faces))
