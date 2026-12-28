"""Behave steps for the OBJ reader."""

from behave import given, then, when

from parser import obj_to_group, parse_obj_file
from tuple import point


@given("gibberish ← a file containing:")
def given_u_gibberish_a_file_containing(context):
    context.gibberish = context.text


@when("parser ← parse_obj_file(gibberish)")
def when_u_parser_parse_obj_file_gibberish(context):
    context.parser = parse_obj_file(context.gibberish)


@then("parser should have ignored 5 lines")
def then_u_parser_should_have_ignored_5_lines(context):
    assert context.parser.ignored == 5


@given("file ← a file containing:")
def given_u_file_a_file_containing(context):
    context.file = context.text


@when("parser ← parse_obj_file(file)")
def when_u_parser_parse_obj_file_file(context):
    context.parser = parse_obj_file(context.file)


@then("parser.vertices[1] = point(-1, 1, 0)")
def then_u_parser_vertices_1_point_1_1_0(context):
    assert context.parser.vertices[1] == point(-1, 1, 0)


@then("parser.vertices[2] = point(-1, 0.5, 0)")
def then_u_parser_vertices_2_point_1_0_5_0(context):
    assert context.parser.vertices[2] == point(-1, 0.5, 0)


@then("parser.vertices[3] = point(1, 0, 0)")
def then_u_parser_vertices_3_point_1_0_0(context):
    assert context.parser.vertices[3] == point(1, 0, 0)


@then("parser.vertices[4] = point(1, 1, 0)")
def then_u_parser_vertices_4_point_1_1_0(context):
    assert context.parser.vertices[4] == point(1, 1, 0)


@when("g ← parser.default_group")
def when_u_g_parser_default_group(context):
    context.g = context.parser.groups["default_group"]


@when("t1 ← first child of g")
def when_u_t1_first_child_of_g(context):
    context.t1 = context.g[0]


@when("t2 ← second child of g")
def when_u_t2_second_child_of_g(context):
    context.t2 = context.g[1]


@then("t1.p1 = parser.vertices[1]")
def then_u_t1_p1_parser_vertices_1(context):
    assert context.t1.p1 == context.parser.vertices[1]


@then("t1.p2 = parser.vertices[2]")
def then_u_t1_p2_parser_vertices_2(context):
    assert context.t1.p2 == context.parser.vertices[2]


@then("t1.p3 = parser.vertices[3]")
def then_u_t1_p3_parser_vertices_3(context):
    assert context.t1.p3 == context.parser.vertices[3]


@then("t2.p1 = parser.vertices[1]")
def then_u_t2_p1_parser_vertices_1(context):
    assert context.t2.p1 == context.parser.vertices[1]


@then("t2.p2 = parser.vertices[3]")
def then_u_t2_p2_parser_vertices_3(context):
    assert context.t2.p2 == context.parser.vertices[3]


@then("t2.p3 = parser.vertices[4]")
def then_u_t2_p3_parser_vertices_4(context):
    assert context.t2.p3 == context.parser.vertices[4]


@when("t3 ← third child of g")
def when_u_t3_third_child_of_g(context):
    context.t3 = context.g[2]


@then("t3.p1 = parser.vertices[1]")
def then_u_t3_p1_parser_vertices_1(context):
    assert context.t3.p1 == context.parser.vertices[1]


@then("t3.p2 = parser.vertices[4]")
def then_u_t3_p2_parser_vertices_4(context):
    assert context.t3.p2 == context.parser.vertices[4]


@then("t3.p3 = parser.vertices[5]")
def then_u_t3_p3_parser_vertices_5(context):
    assert context.t3.p3 == context.parser.vertices[5]


@given('file ← the file "triangles.obj"')
def given_u_file_the_file_triangles_obj(context):
    with open("files/triangles.obj") as f:
        context.file = f.read()


@when('g1 ← "FirstGroup" from parser')
def when_u_g1_firstgroup_from_parser(context):
    context.g1 = context.parser.groups["FirstGroup"]


@when('g2 ← "SecondGroup" from parser')
def when_u_g2_secondgroup_from_parser(context):
    context.g2 = context.parser.groups["SecondGroup"]


@when("t1 ← first child of g1")
def when_u_t1_first_child_of_g1(context):
    context.t1 = context.g1[0]


@when("t2 ← first child of g2")
def when_u_t2_first_child_of_g2(context):
    context.t2 = context.g2[0]


@given("parser ← parse_obj_file(file)")
def given_u_parser_parse_obj_file_file(context):
    context.parser = parse_obj_file(context.file)


@when("g ← obj_to_group(parser)")
def when_u_g_obj_to_group_parser(context):
    context.g = obj_to_group(context.parser)


@then('g includes "FirstGroup" from parser')
def then_u_g_includes_firstgroup_from_parser(context):
    for tri in context.parser.groups["FirstGroup"]:
        assert tri in context.g.children


@then('g includes "SecondGroup" from parser')
def then_u_g_includes_secondgroup_from_parser(context):
    for tri in context.parser.groups["SecondGroup"]:
        assert tri in context.g.children


@then("parser should have {n:d} vertices")
def then_u_parser_should_have_n_d_vertices(context, n):
    assert len(context.parser.vertices) - 1 == n


@then("g should have {n:d} triangles")
def then_u_g_should_have_n_d_triangles(context, n):
    assert len(context.g) == n


@then("t1.p1 = parser.vertices[2]")
def then_u_t1_p1_parser_vertices_2(context):
    assert context.t1.p1 == context.parser.vertices[2]


@then("t1.p2 = parser.vertices[4]")
def then_u_t1_p2_parser_vertices_4(context):
    assert context.t1.p2 == context.parser.vertices[4]


@then("t1.p3 = parser.vertices[5]")
def then_u_t1_p3_parser_vertices_5(context):
    assert context.t1.p3 == context.parser.vertices[5]


@then("t2.p1 = parser.vertices[2]")
def then_u_t2_p1_parser_vertices_2(context):
    assert context.t2.p1 == context.parser.vertices[2]


@then("t2.p2 = parser.vertices[5]")
def then_u_t2_p2_parser_vertices_5(context):
    assert context.t2.p2 == context.parser.vertices[5]


@then("t2.p3 = parser.vertices[6]")
def then_u_t2_p3_parser_vertices_6(context):
    assert context.t2.p3 == context.parser.vertices[6]


@then("every child of g has g as its parent")
def then_u_every_child_of_g_has_g_as_its_parent(context):
    assert len(context.g.children) > 0
    for child in context.g.children:
        assert child.parent is context.g


@then("parser.vertices[2] = point(1, 0, 0)")
def then_u_parser_vertices_2_point_1_0_0(context):
    assert context.parser.vertices[2] == point(1, 0, 0)


@then("parser.normals[{i:d}] = vector({x:g}, {y:g}, {z:g})")
def check_normal(context, i, x, y, z):
    """Compare a normal by its number in the file, which counts from 1."""
    from tuple import vector

    assert context.parser.normals[i] == vector(x, y, z)


@then("t1.n{i:d} = parser.normals[{j:d}]")
def check_corner(context, i, j):
    """Compare corner `i` of the first triangle with normal `j` of the file."""
    assert getattr(context.t1, f"n{i}") == context.parser.normals[j]


@then("t2 = t1")
def check_faces(context):
    """Compare all corners: texture numbers in a face must not change the result."""
    for attr in ("p1", "p2", "p3", "n1", "n2", "n3"):
        assert getattr(context.t1, attr) == getattr(context.t2, attr)
