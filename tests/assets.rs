//! Checks that the published pictures exist, have the right size and are linked from the pages.
use ray_tracer::validate_jpeg;

/// The full-size and documentation copies of each classic picture are identical.
#[test]
fn gallery_pairs() {
    let readme = include_str!("../README.md");
    for name in "circle clock cones cubes groups patterns planes projectile reflections refractions scene shawdows sphere stripes teapot epsilon".split_whitespace(){
let path=format!("images/{name}.jpg");
let prod=std::fs::read(&path).unwrap();
assert_eq!(prod,std::fs::read(format!("docs/{path}")).unwrap(),"{name}");
assert!(readme.contains(&format!("docs/{path}")));
let (width,height)=match name{
"circle"|"sphere"=>(400,400),"clock"=>(600,600),"projectile"=>(900,550),
"teapot"=>(1600,800),"epsilon"=>(3840,2160),_=>(800,400)};
validate_jpeg(&prod,width,height).unwrap();
}
}

/// Every picture of both series has a card in `index.html`, a README link and two previews.
#[test]
fn offline_gallery_links() {
    let html = include_str!("../index.html");
    let readme = include_str!("../README.md");
    for (series, titles) in [
        ("noir", ray_tracer::noir::TITLES),
        ("folio", ray_tracer::folio::TITLES),
    ] {
        for (name, title) in titles {
            let path = format!("images/{series}/{name}.jpg");
            let (_, rest) = html.split_once(&format!("href=\"{path}\"")).unwrap();
            let (card, _) = rest.split_once("</a>").unwrap();
            assert!(card.contains(&format!("<h3>{title}</h3>")));
            assert!(card.contains(&format!("src=\"docs/{path}\"")));
            assert!(readme.contains(&format!("](docs/{path})]({path})")));
            for (suffix, width) in [("", 960), ("-hd", 1920)] {
                let bytes =
                    std::fs::read(format!("docs/images/{series}/{name}{suffix}.jpg")).unwrap();
                validate_jpeg(&bytes, width, width / 16 * 9).unwrap();
            }
        }
    }
}
