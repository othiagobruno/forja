//! Personagem do Mixamo com animacoes separadas. Os arquivos sao grandes e ficam fora do repositorio:
//! FORJA_MIXAMO=<pasta com o personagem .fbx e as animacoes .fbx>. Sem a pasta, o teste so avisa.
use forja_import::{Options, mixamo_group, to_glb};
use std::path::PathBuf;

#[test]
fn personagem_mais_animacoes_viram_um_glb() {
    let Some(dir) = std::env::var_os("FORJA_MIXAMO").map(PathBuf::from) else { eprintln!("FORJA_MIXAMO sem pasta: pulei"); return };
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().filter_map(|e| Some(e.ok()?.path())).filter(|p| p.extension().is_some_and(|e| e == "fbx")).collect();
    files.sort();
    let g = mixamo_group(&files).expect("reconhece o personagem e as animacoes");
    let mut all = vec![g.skin.clone()];
    all.extend(g.clips.iter().cloned());
    let out = std::env::temp_dir().join(format!("forja-mixamo-{}.glb", std::process::id()));
    for in_place in [false, true] {
        let r = to_glb(&all, &out, &Options { merge_animations: true, in_place, ..Default::default() }).unwrap();
        println!("{}", serde_json::to_string_pretty(&r).unwrap());
        assert!(r.bones > 20 && r.meshes >= 1, "{r:?}");
        assert_eq!(r.clips.len(), g.clips.len(), "um clipe por arquivo de animacao; a pose T de 1 quadro fica de fora: {:?}", r.clips);
        assert!(r.turned, "personagem olha para -Z");
        assert!((1.0..2.5).contains(&r.size[1]), "altura de gente em metros: {:?}", r.size);
        assert_eq!(r.source_unit_m, Some(0.01), "Mixamo vem em centimetros");
        if in_place { assert!(r.root_motion.is_empty()); }
    }
    let _ = std::fs::remove_file(out);
}
