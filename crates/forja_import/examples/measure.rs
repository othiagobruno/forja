//! Mede um FBX: unidade do arquivo, caixa das malhas no mundo e altura dos ossos. Usage: cargo run -p forja_import --example measure -- file.fbx
fn main() {
    let p = std::env::args().nth(1).unwrap();
    for conv in [false, true] {
        let opts = if conv { ufbx::LoadOpts { target_axes: ufbx::CoordinateAxes::right_handed_y_up(), target_unit_meters: 1.0, space_conversion: ufbx::SpaceConversion::ModifyGeometry, geometry_transform_handling: ufbx::GeometryTransformHandling::ModifyGeometry, ..Default::default() } } else { Default::default() };
        let s = ufbx::load_file(&p, opts).unwrap();
        let st = &s.settings;
        println!("== convertido={conv} unit_meters={} original_unit_meters={} up={:?}", st.unit_meters, st.original_unit_meters, st.axes.up);
        for n in s.nodes.iter() {
            let Some(m) = &n.mesh else { continue };
            let g = &n.geometry_to_world;
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
            for v in m.vertices.iter() {
                let w = [g.m00 * v.x + g.m01 * v.y + g.m02 * v.z + g.m03, g.m10 * v.x + g.m11 * v.y + g.m12 * v.z + g.m13, g.m20 * v.x + g.m21 * v.y + g.m22 * v.z + g.m23];
                for k in 0..3 { lo[k] = lo[k].min(w[k]); hi[k] = hi[k].max(w[k]); }
            }
            println!("malha {} no mundo: y {:.3}..{:.3} (altura {:.3}), so a geometria crua y {:.3}..{:.3}", &*n.element.name, lo[1], hi[1], hi[1] - lo[1],
                m.vertices.iter().map(|v| v.y).fold(f64::MAX, f64::min), m.vertices.iter().map(|v| v.y).fold(f64::MIN, f64::max));
        }
        for name in ["mixamorig:Hips", "mixamorig:Head", "mixamorig:HeadTop_End", "mixamorig:LeftToeBase"] {
            if let Some(b) = ufbx::find_node(&s, name) { println!("osso {name}: y no mundo {:.3}", b.node_to_world.m13); }
        }
    }
}
