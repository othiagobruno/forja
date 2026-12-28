//! Every integration test of the engine in one program.
//!
//! Each file in tests/ used to be its own program, linked again after every engine change: 41
//! programs. A new test file gets a line here. Only what cannot share a process stays apart (Cargo.toml).
//! Run one file: `cargo test -p forja_runtime --test all camera::`.
mod ambient_occlusion;
mod animation;
mod animation_scene;
mod auto_exposure;
mod auto_lod;
#[cfg(feature = "bake")]
mod baked_light;
mod basic;
mod body;
mod camera;
mod contact_shadows;
mod cutout;
mod data;
mod decal_script;
mod draws;
mod driver;
mod fingers;
mod first_look;
mod fog;
mod hidden;
mod image_bits;
mod joint;
mod languages;
mod late_files;
mod life;
#[cfg(feature = "bake")]
mod light_grid;
mod live_edit;
mod look;
mod model_collider;
mod model_missing_texture;
mod model_vertices;
mod light_shafts;
mod motion_blur;
mod nav;
mod one_pass;
mod paths;
mod phone;
mod physics;
mod pinch;
mod prefab;
mod profiler;
mod regions;
mod render_scale;
mod retarget;
mod scatter;
mod scene_switch;
mod screens;
mod script_modules;
mod script_rules;
mod script_tools;
mod services;
mod shader_fix;
mod shader_moves;
mod shadow_scene_change;
mod shapes;
mod shine;
mod simple_card;
mod sleep;
mod sound;
mod spring_bones;
mod bone_attachment;
mod additive_layers;
mod styles;
mod temporal;
mod terrain;
mod texture;
mod tilemap;
mod tire_smoke;
mod tween;
mod vehicle;
