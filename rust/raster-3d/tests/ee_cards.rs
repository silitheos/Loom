#![forbid(unsafe_code)]
use loom_raster_3d::{Binding, IDENTITY, Instance, Mesh, Renderer, Scene, Surface, Vertex};
#[test]
fn ee_mirrored_cards_keep_their_light() {
    let v = Vertex { position: [0., 0., 0.5], normal: [0., 0., 1.], color: u32::MAX, uv: [0.; 2] };
    let cards = [[-512, -512], [512, -512], [512, 512], [-512, 512]].map(|card| Binding { card, ..Default::default() });
    let mesh = Mesh::model(vec![v; 4], vec![0, 1, 2, 0, 2, 3], cards.into()).unwrap();
    let draw = |mesh: Mesh, x: f32| {
        let mut transform = IDENTITY;
        transform[0][0] = x;
        let surface = Surface { culls: false, flips_back: true, ..Surface::new(1, 128, 0) };
        let mut scene = Scene { instances: vec![Instance { mesh, transform, color: u32::MAX, surface }], ..Scene::default() };
        scene.view.light.ambient = [0.2; 3];
        scene.view.light.sun = [0.7; 3];
        scene.view.light.towards_sun = [0., 0., 1.];
        Renderer::default().draw(&scene, 16, 16).unwrap().pixels.to_vec()
    };
    let plain = draw(mesh.clone(), 1.);
    let mirrored = draw(mesh.mirrored(), -1.);
    println!("EE middle plain {:?} mirrored {:?}", &plain[544..548], &mirrored[544..548]);
    assert_eq!(plain, mirrored);
}
