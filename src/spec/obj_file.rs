//! `features/obj_file.feature`: reading vertices, normals, faces and groups from Wavefront OBJ text.
use super::*;
/// Asserts that the corners of the model's triangles have the positions of these vertices, numbered
/// from 1 as in the file. Vertices that share a position cannot be told apart.
fn faces(m: &obj::Model, indices: &[[usize; 3]]) {
    assert_eq!(m.faces.len(), indices.len());
    for (f, ids) in m.faces.iter().zip(indices) {
        assert_eq!(f.points, ids.map(|i| m.positions[i - 1]))
    }
}
#[test]
fn line_3_ignoring_unrecognized_lines() {
    let m=obj::load("There was a young lady named Bright\nwho traveled much faster than light.\nShe set out one day\nin a relative way,\nand came back the previous night.",false).unwrap();
    assert_eq!(m.ignored, 5)
}
#[test]
fn line_15_vertex_records() {
    let m = obj::load("v -1 1 0\nv -1.0000 0.5000 0.0000\nv 1 0 0\nv 1 1 0", false).unwrap();
    assert_eq!(
        m.positions,
        [v(-1., 1., 0.), v(-1., 0.5, 0.), V::X, v(1., 1., 0.)]
    )
}
#[test]
fn line_29_parsing_triangle_faces() {
    let m = obj::load(
        "v -1 1 0\nv -1 0 0\nv 1 0 0\nv 1 1 0\n\nf 1 2 3\nf 1 3 4",
        false,
    )
    .unwrap();
    faces(&m, &[[1, 2, 3], [1, 3, 4]])
}
#[test]
fn line_51_triangulating_polygons() {
    let m = obj::load(
        "v -1 1 0\nv -1 0 0\nv 1 0 0\nv 1 1 0\nv 0 2 0\n\nf 1 2 3 4 5",
        false,
    )
    .unwrap();
    faces(&m, &[[1, 2, 3], [1, 3, 4], [1, 4, 5]])
}
#[test]
fn line_77_triangles_in_groups() {
    let m = obj::load(include_str!("../../files/triangles.obj"), false).unwrap();
    faces(&m, &[[1, 2, 3], [1, 3, 4]]);
    assert_eq!(m.faces[0].groups, ["FirstGroup"]);
    assert_eq!(m.faces[1].groups, ["SecondGroup"])
}
#[test]
fn line_91_converting_an_obj_file_to_a_group() {
    let m = obj::load(include_str!("../../files/triangles.obj"), false).unwrap();
    let g = m.group(mat());
    assert_eq!(g.shapes.len(), 2);
    for (f, (shape, _, _)) in m.faces.iter().zip(g.shapes) {
        let Shape::Face(q) = shape else { panic!() };
        assert_eq!([q.a, q.a + q.e, q.a + q.f], f.points)
    }
}
#[test]
fn line_98_vertex_normal_records() {
    let m = obj::load("vn 0 0 1\nvn 0.707 0 -0.707\nvn 1 2 3", false).unwrap();
    assert_eq!(m.normals, [V::Z, v(0.707, 0., -0.707), xyz()])
}
#[test]
fn line_110_faces_with_normals() {
    let m=obj::load("v 0 1 0\nv -1 0 0\nv 1 0 0\n\nvn -1 0 0\nvn 1 0 0\nvn 0 1 0\n\nf 1//3 2//1 3//2\nvt 0\nf 1/1/3 2/1/1 3/1/2",false).unwrap();
    faces(&m, &[[1, 2, 3], [1, 2, 3]]);
    for f in m.faces {
        assert_eq!(f.normals, Some(TRI))
    }
}
#[test]
fn line_137_vertex_records_with_extra_whitespace_alongside_vt_and_vn_records() {
    let m = obj::load(
        "v  -1.0000 1.0000 0.0000\nvt 0.5 0.5 0.0\nvn 0 0 1\nv\t1\t0\t0",
        false,
    )
    .unwrap();
    assert_eq!(m.positions, [v(-1., 1., 0.), V::X]);
    assert_eq!(m.textures, [v(0.5, 0.5, 0.)])
}
#[test]
fn line_150_faces_with_texture_and_normal_indices() {
    let m=obj::load("v -1 1 0\nv -1 0 0\nv 1 0 0\nvt 0\nvt 1\nvt 2\nvn 0 0 1\nvn 0 0 1\nvn 0 0 1\nf 1/1/1 2/2/2 3/3/3",false).unwrap();
    faces(&m, &[[1, 2, 3]]);
    assert_eq!(m.faces[0].normals, Some([V::Z; 3]));
    assert!(m.faces[0].uv.iter().all(Option::is_some))
}
#[test]
fn line_172_triangulating_a_polygon_uses_only_that_face_s_vertices() {
    let m = obj::load(
        "v 9 9 9\nv -1 1 0\nv 9 9 9\nv -1 0 0\nv 1 0 0\nv 1 1 0\nf 2 4 5 6",
        false,
    )
    .unwrap();
    faces(&m, &[[2, 4, 5], [2, 5, 6]])
}
#[test]
fn line_195_converting_an_obj_file_to_a_group_sets_each_triangle_s_parent() {
    let m = obj::load(include_str!("../../files/triangles.obj"), false).unwrap();
    let mut g = m.group(mat());
    g.transform = splat(2.);
    let w = compile(g);
    assert_eq!(w.objects.len(), 2);
    assert!(w.objects.iter().all(|o| o.inv == splat(0.5)))
}
