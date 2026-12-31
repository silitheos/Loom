use loom_compiler::{Options, libraries::Libraries};
use loom_runtime::{binary::DecodeProfile, document::decode, session::Session};
use loom_scene_3d::{DocumentScene, NoPhysics, Rest, Trust};
fn pixels(nodes: &str) -> Vec<u8> {
    let source = format!(r##"Scene3D(camera: .ortho(size: 4, position: [0, 10, 0.01], target: [0, 0, 0]), background: "#000000", shadows: false) {{ {nodes} }}.frame(width: 64, height: 64)"##);
    let libs = Libraries::standard();
    let opts = Options { trust: loom_compiler::Trust::App, prelude: None, libraries: &libs, resolver: None, source_id: None, lints: false, pixels: false };
    let bytes = loom_compiler::compile(&source, &opts).unwrap().document.encoded().unwrap();
    let session = Session::open(decode(&bytes, DecodeProfile::Bundled).unwrap(), loom_runtime::model::Trust::App).unwrap();
    let root = session.instances().iter().position(|e| e.kind == 24).unwrap();
    let mut scene = DocumentScene::new(Trust::App);
    let f = scene.frame_session(&session, 1, root, 0., [64.; 2], &mut NoPhysics, &mut Rest).unwrap();
    loom_raster_3d::Renderer::default().draw(f.picture, 64, 64).unwrap().pixels.to_vec()
}
#[test]
fn ee_a_page_with_a_negative_scale_shows_its_plane() {
    let plane = |more: &str| pixels(&format!(r##"Mesh(.plane).size([2, 1, 2]).color("#00ff00"){more}"##));
    let plain = plane("");
    let lit = |p: &[u8]| p.as_chunks::<4>().0.iter().filter(|c| c[1] > 40).count();
    println!("EE plain {}", lit(&plain));
    assert!(lit(&plain) > 500);
    let mut bad = vec![];
    for s in ["[-1, 1, 1]", "[1, 1, -1]", "[-1, 1, -1]"] {
        let shown = plane(&format!(".scale({s})"));
        println!("EE {s} {} same {}", lit(&shown), shown == plain);
        if shown != plain { bad.push(s) }
    }
    let grouped = pixels(r##"Group { Mesh(.plane).size([2, 1, 2]).color("#00ff00").scale([-1, 1, 1]) }.scale([1, 1, -1])"##);
    let once = pixels(r##"Group { Mesh(.plane).size([2, 1, 2]).color("#00ff00") }.scale([1, 1, -1])"##);
    if grouped != plain { bad.push("both") }
    if once != plain { bad.push("group") }
    assert!(bad.is_empty(), "{bad:?}");
}
