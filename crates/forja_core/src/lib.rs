//! Formato de projeto e de cena da Forja. Nao depende do motor grafico: a CLI e o MCP usam so isto.
pub mod glb;
pub mod animator;
pub mod bc7;
pub mod bench;
pub mod capture;
pub mod compact;
pub mod curve;
pub mod data;
pub mod files;
pub mod history;
pub mod lang;
pub mod lightmap;
pub mod live;
pub mod merge;
pub mod native;
pub mod material_lib;
pub mod services;
pub mod ops;
pub mod material;
pub mod particles;
pub mod physics;
pub mod prefab;
pub mod project;
pub mod ready;
pub mod rename;
#[cfg(feature = "room")]
pub mod room;
pub mod rhai_lex;
pub mod shader;
pub mod store;
pub mod probe;
pub mod decal;
pub mod scatter;
pub mod shader_graph;
pub mod script_api;
pub mod simplify;
pub mod style;
pub mod terrain;
pub mod texture;
pub mod tiles;
pub mod timeline;
pub mod validate;
pub mod visual;
#[cfg(feature = "watch")]
pub mod watch;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub use visual::{Antialias, Flicker, Quality, Sky, Tonemap, Visual, VisualPreset};
pub use material::{MaterialSpec, Materials};
pub use shader::CustomShader;
pub use particles::{Blend, EmitFrom, EmitShape, ParticlePreset, ParticleTexture, Particles};
pub use terrain::{GroundLayer, Lod, LodLevel, Terrain};

pub type V3 = [f32; 3];

fn yes() -> bool { true }
fn one() -> f32 { 1.0 }
fn v1() -> V3 { [1.0; 3] }
fn white() -> String { "#ffffff".into() }
fn is_true(b: &bool) -> bool { *b }
fn is_zero_u8(v: &u8) -> bool { *v == 0 }
fn is_zero(v: &V3) -> bool { *v == [0.0; 3] }
fn is_one(v: &V3) -> bool { *v == [1.0; 3] }

/// `forja.json`, at the project root.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    /// App id in the stores, for example com.studio.game
    pub bundle_id: String,
    #[serde(default = "version")]
    pub version: String,
    /// Name of the first scene, without folder or extension
    pub start_scene: String,
    #[serde(default)]
    pub orientation: Orientation,
    /// App icon: square PNG inside the project (ideally 1024x1024), such as images/icon.png
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Base language of the game (code of `languages/<code>.json`): used when a translation is missing
    /// or when the device uses a language the game doesn't have.
    #[serde(default = "pt", skip_serializing_if = "is_pt")]
    pub main_language: String,
    /// Launch screen (background color and logo), between tapping the icon and the first frame
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub splash: Option<native::Splash>,
    /// App name in other languages (language code -> name). Without the device language, `name` is used
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub names: std::collections::BTreeMap<String, String>,
    /// Android app settings (minimum version, permissions, libraries, links...)
    #[serde(default, skip_serializing_if = "native::Android::is_default")]
    pub android: native::Android,
    /// iPhone app settings (minimum version, devices, permissions, Info.plist...)
    #[serde(default, skip_serializing_if = "native::Ios::is_default")]
    pub ios: native::Ios,
    /// Phone services: Firebase (Analytics, Crashlytics, Remote Config, messages), AdMob, in-app purchases,
    /// sign-in and notifications (docs/MOBILE_SERVICES.md)
    #[serde(default, skip_serializing_if = "services::Services::is_default")]
    pub services: services::Services,
    /// Baked light (lightmap): density and memory cap
    #[serde(default, skip_serializing_if = "is_default")]
    pub lightmap: lightmap::Settings,
    /// How see-through screen items mix with what is behind them. linear (default) = physically right;
    /// gamma = like Unity in a Gamma color space project: a dark glass at the same alpha looks darker
    #[serde(default, skip_serializing_if = "is_default")]
    pub ui_blend: UiBlend,
    /// What the app build (phone and computer) leaves out
    #[serde(default, skip_serializing_if = "is_default")]
    pub build: BuildSettings,
}
/// `build` in forja.json. The app takes every project folder except hidden ones, build outputs and source files
/// (.psd, .blend...); `exclude` leaves out more.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BuildSettings {
    /// Project folders or files that do not go into the app, like "docs" or "art/raw", or "*.ext" for a kind of file
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude: Vec<String>,
    /// Games for Mac, Windows and Linux: the textures of 3D objects go compressed, with 4 times less video memory or better
    /// and faster loading, in a bigger download. false = as they are. Phones have their own (android.compress_textures,
    /// ios.compress_textures)
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub compress_textures: bool,
    /// The models go into the app in about a quarter of their size, with the same look, and load faster. On phones and
    /// computers. false = as they are, and without lighter versions (auto_lod)
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub compress_models: bool,
    /// The engine makes lighter versions of the models, and shows them when an object is so far away that nobody can tell.
    /// Goes with compress_models. false = every object is drawn with all its triangles at any distance
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub auto_lod: bool,
}
impl Default for BuildSettings { fn default() -> Self { Self { exclude: vec![], compress_textures: true, compress_models: true, auto_lod: true } } }
impl BuildSettings {
    /// On a computer, the game reads some files in a version made ready for it (forja_core::ready).
    pub fn ready(&self) -> bool { self.compress_textures || self.compress_models }
    /// The project file (path from the project folder, with /) is left out by `exclude`.
    pub fn excludes(&self, rel: &str) -> bool {
        self.exclude.iter().any(|e| {
            let e = e.trim().trim_end_matches('/');
            match e.strip_prefix("*.") {
                Some(ext) => rel.rsplit('/').next().and_then(|n| n.rsplit_once('.')).is_some_and(|(_, x)| x.eq_ignore_ascii_case(ext)),
                None => !e.is_empty() && (rel == e || rel.starts_with(&format!("{e}/"))),
            }
        })
    }
}
/// Mixing of see-through screen items (`ui_blend` in forja.json).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UiBlend { #[default] Linear, Gamma }
fn version() -> String { "0.1.0".into() }
fn pt() -> String { "pt".into() }
fn is_pt(s: &String) -> bool { s == "pt" }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Orientation { #[default] Portrait, Landscape }

/// `scenes/<name>.scene.json`
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    #[serde(default)]
    pub settings: SceneSettings,
    #[serde(default)]
    pub objects: Vec<GameObject>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct SceneSettings {
    pub gravity: V3,
    pub sky_color: String,
    pub ambient_color: String,
    /// Ambient light. 80 = dark, 400 = bright day
    pub ambient_brightness: f32,
    /// Distance where the fog covers everything. null = no fog
    pub fog_end: Option<f32>,
    /// Old scene brightness. Prefer the visual component on the camera
    pub bloom: bool,
    /// color = a single color; gradient = fades to the horizon; atmosphere = real sky (high quality)
    #[serde(skip_serializing_if = "is_default")]
    pub sky: Sky,
    /// Sky color at the horizon line (gradient). null = the lightened sky
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizon_color: Option<String>,
    /// Distance where the fog starts. null = 40% of fog_end
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fog_start: Option<f32>,
    /// Fog color. null = horizon color, which follows the time of day
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fog_color: Option<String>,
    /// Ambient light follows the sky: darker at night and warmer at sunset
    #[serde(skip_serializing_if = "is_default")]
    pub ambient_from_sky: bool,
    /// Light that comes from the sky, on top of the ambient light: the sky's color from above, the horizon's from the
    /// sides and a little off the ground from below. Shadows stay soft instead of black. 0 = off, 1 = like a real sky,
    /// 2 = twice as strong
    #[serde(skip_serializing_if = "is_zero_f")]
    pub sky_light: f32,
    /// How far from the camera the sun's shadow goes, in meters (1 to 1000); it fades out near the end. Raise it for a
    /// camera high above the ground or an open place (softer shadow, costs more); lower it for a sharper shadow in a
    /// small place. null = by quality: 30 on low, 45 on medium, 60 on high
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow_distance: Option<f32>,
    /// Wind in meters per second (x, y, z): carries smoke, leaves, snow and rain. Script: set_wind(x, y, z)
    #[serde(skip_serializing_if = "is_default")]
    pub wind: V3,
    /// Scene built around the camera: regions loaded and unloaded by distance, and far objects that sleep.
    /// null = everything always present and awake
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regions: Option<Regions>,
    /// Skips drawing what is completely hidden behind something solid (a wall, a house, a hill made of a model)
    #[serde(skip_serializing_if = "is_true")]
    pub occlusion: bool,
    /// Fog thickness per meter (0.02 = light haze, 0.1 = thick). With it, the fog grows with distance like real air
    /// (from fog_start) and lights up towards the sun. 0 = only the linear fog of fog_end
    #[serde(skip_serializing_if = "is_zero_f")]
    pub fog_density: f32,
    /// Fog by height: up to this height (meters, world Y) the fog is full; above it, it thins out (valley, mist on the
    /// ground). null = the same at every height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fog_height: Option<f32>,
    /// With fog_height: meters above it for the fog to thin to about a third. Small = a thin layer on the ground
    #[serde(skip_serializing_if = "is_fog_thickness")]
    pub fog_thickness: f32,
    /// How much the sun lights the air, from 0 to 1 (light shafts, volumetric light): a wall, a tree or a cloud in its way
    /// leaves a shade in the air, so its light comes in rays through windows and between leaves. 0 = off; 0.3 = a light
    /// haze; 1 = a place full of dust. With fog_density the air is the fog. Needs a sun with shadows. Medium and high
    /// quality only
    #[serde(skip_serializing_if = "is_zero_f")]
    pub light_shafts: f32,
    /// Seconds of the smooth change between virtual cameras that don't set their own blend. 0 = hard cut
    #[serde(skip_serializing_if = "is_one_f")]
    pub camera_blend: f32,
    /// Pace of that change: smooth, linear and the other curves
    #[serde(skip_serializing_if = "is_default")]
    pub camera_curve: curve::Curve,
    /// Collider layers that pass through each other, in pairs: [["curb", "body"]]. The collider `layer` names them;
    /// a collider without layer is "default". Rays see every layer unless they ask for a few (raycast `layers`)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ignore_collision: Vec<[String; 2]>,
}

/// Scene in regions (piece 20). The objects of each ground square (x, z) appear when the camera comes near and leave
/// when it moves away, with files read in the background and freed from memory. Always kept: objects with the tag
/// `always`, the camera, sunlight, terrain, path network, crowd and any object bigger than a region. Scripts
/// get on_region(region, "entrou" or "saiu")
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Regions {
    /// Side of each region, in meters. 0 = no regions (everything present), only the sleeping below
    pub size: f32,
    /// Distance from the camera within which regions stay loaded, in meters. They unload at 1.25 x this
    pub load: f32,
    /// Beyond this distance the object sleeps: physics, on_update and animation stop and resume where they were. 0 = nobody sleeps
    pub sleep: f32,
    /// In the editor everything stays loaded; with more objects than this, the editor loads the regions around its camera
    /// (selecting an object outside loads its region; saving never loses the ones not loaded)
    pub editor_limit: u32,
}
impl Default for Regions { fn default() -> Self { Self { size: 64.0, load: 160.0, sleep: 0.0, editor_limit: 5000 } } }
/// Etiqueta de quem nunca sai nem dorme com as regioes (jogador, gerentes do jogo).
pub const ALWAYS_TAG: &str = "always";
fn is_default<T: Default + PartialEq>(v: &T) -> bool { *v == T::default() }
impl SceneSettings {
    /// Settings of a 3D scene that is born now (new project, new scene in the editor): a sky with a horizon that also
    /// lights the scene. A file without these fields keeps the look it always had (`Default`).
    pub fn fresh() -> Self { Self { sky: Sky::Gradient, sky_light: 1.0, ambient_brightness: 80.0, ..Default::default() } }
}
impl Default for SceneSettings {
    fn default() -> Self {
        Self { gravity: [0.0, -9.81, 0.0], sky_color: "#87b9e8".into(), ambient_color: white(),
            ambient_brightness: 300.0, fog_end: None, bloom: false, sky: Sky::Color, horizon_color: None, fog_start: None, fog_color: None,
            ambient_from_sky: false, sky_light: 0.0, shadow_distance: None, wind: [0.0; 3], regions: None, occlusion: true, fog_density: 0.0, fog_height: None, fog_thickness: 4.0, light_shafts: 0.0, camera_blend: 1.0, camera_curve: curve::Curve::Smooth, ignore_collision: vec![] }
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GameObject {
    /// Unique name in the scene. Scripts and commands use this name
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// false = doesn't show in the game, but works as a template for `create(id, x, y, z)` in scripts
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub active: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Meters, Y up, -Z forward
    #[serde(default, skip_serializing_if = "is_zero")]
    pub position: V3,
    /// Degrees in X, Y, Z
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: V3,
    #[serde(default = "v1", skip_serializing_if = "is_one")]
    pub scale: V3,
    /// Doesn't move in the game: gets the baked light (lightmap) of lights with `baked`. Bake: editor (Light, Bake light).
    /// Needs a shape (box, plane or sphere) or a model with a second UV (TEXCOORD_1)
    #[serde(default, rename = "static", skip_serializing_if = "is_false")]
    pub fixed: bool,
    /// false = casts no shadow (glowing strip, sign, halo), on its mesh and model parts. It still receives shadows
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub cast_shadows: bool,
    /// Render layer, from 0 to 31 (0 = the normal one). A camera or reflection probe with render_layers only draws the
    /// objects of those layers: one object only in the reflection, another only in the camera
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub render_layer: u8,
    #[serde(default)]
    pub components: Components,
    /// Instance of `prefabs/<name>.prefab.json`, on the instance root. The other parts come from the file, with ids
    /// `<this id>/<part id>`. In scripts, create and take also take a prefab name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefab: Option<String>,
    /// Scene file only: what this instance changed in the prefab parts, by part id (JSON Merge Patch; null = part removed).
    /// The root's own changes are its fields above
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<String, serde_json::Value>,
}

macro_rules! components {
    ($($(#[$m:meta])* $name:ident : $ty:ty),* $(,)?) => {
        /// Each component appears at most once per object.
        #[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
        #[serde(deny_unknown_fields)]
        pub struct Components {
            $($(#[$m])* #[serde(default, skip_serializing_if = "Option::is_none")] pub $name: Option<$ty>,)*
        }
        impl Components {
            pub fn names(&self) -> Vec<&'static str> {
                let mut v = vec![]; $(if self.$name.is_some() { v.push(stringify!($name)); })* v
            }
        }
    };
}
components! {
    /// Simple 3D shape with a material
    mesh: Mesh,
    /// 3D model .glb or .gltf
    model: Model,
    /// 2-bone IK: hand or foot held to an object, or stepping on the ground. Needs model
    ik: Ik,
    /// Bones that sway by themselves (hair, tail, ears, antenna, strap): they lag behind, swing and come back to the pose of
    /// the animation. Needs model. In scripts: set_spring
    spring_bones: physics::SpringBones,
    /// State machine for the model's animations: states, parameters, transitions, blend trees (1D/2D), layers
    /// with a bone mask and events. Needs model. In scripts: set_param, set_trigger, state, set_layer_weight
    animator: animator::Animator,
    /// Material per model part (node or material of the .glb; "*" = all; on a mesh, "*"). Changes color, metallic,
    /// roughness, clearcoat, glow, transparency and texture. In scripts: set_material(id, part, map) and reset_material
    materials: Materials,
    /// Project shader (.wgsl) instead of the material: water, sky, glow, whatever the file draws. Parameters
    /// declared in the file (// @param) show up here. In scripts: set_shader_param(id, name, value)
    shader: CustomShader,
    /// This object is a part of another object's model (a .glb node: door, lid, turret, propeller). It leaves its place in the
    /// model and becomes a normal object: moves, turns, takes a script, body, collision and joint. In scripts: split_part
    model_part: ModelPart,
    /// Follows a bone of the model of the parent object (hand, head, back): a sword, a hat or a camera, in this object or
    /// inside it. The bone gives the place and the turn; the scale stays the object's own
    bone_attachment: BoneAttachment,
    /// 2D image in the world, without light
    sprite: Sprite,
    /// 2D map made of tiles from an image. Already has collision, no collider needed
    tilemap: Tilemap,
    /// Terrain from a height image (light = high), with up to 4 blended textures and simpler pieces far away.
    /// Already has collision. In scripts: terrain_height(id, x, z)
    terrain: Terrain,
    /// Lighter versions of the 3D model, swapped by camera distance on their own, with a smooth transition
    lod: Lod,
    /// Copies of this object's mesh or model spread over an area (grass, stones, trees, debris), on the ground, by a mask,
    /// and fewer far from the camera. All drawn together: thousands cost little. The object itself is not drawn
    scatter: scatter::Scatter,
    light: Light,
    /// Reflection probe: metal and glass inside the box reflect this place (not only the sky). Calculate saves it
    /// to probes/<scene>/<id>.probe; without the file the game captures it when the scene starts
    reflection_probe: probe::ReflectionProbe,
    /// Decal: a project image projected down (the object's -Y) onto what is inside the box: stain, mark, footprint,
    /// painted sign. In scripts: add_decal
    decal: decal::Decal,
    camera: Camera,
    /// Camera look profile (on the same object): tonemapping, glow, color, vignette, blur and ready-made styles
    visual: Visual,
    /// Cinema camera, on the same object as the camera: follows smoothly with limits, looks at an object and opens the scene
    /// with a fade. In scripts: camera_follow, camera_look_at, shake, camera_zoom, camera_to and fade_screen
    camera_rig: CameraRig,
    /// Camera rail: a ride through points, for intros and showcases. In scripts: play_rail(id) and stop_rail()
    camera_rail: CameraRail,
    /// Virtual camera: a spot the game camera goes to. The active one with the highest priority wins, with a smooth change
    /// (blend). Goes on any object (it can be empty). In scripts: camera_priority, camera_use; set_visible turns it off
    virtual_camera: VirtualCamera,
    /// Extra camera that draws into an image on the screen (rear-view mirror, top-down map, security camera, window
    /// inside the screen). Goes on any object: points where the object points. set_visible shows and hides it
    camera_view: CameraView,
    rigidbody: Rigidbody,
    collider: Collider,
    /// Car. Needs a dynamic rigidbody, a collider and wheels as child objects
    vehicle: Vehicle,
    /// Holds this body to another object or to a point in the world
    joint: Joint,
    /// Ragdoll from the model's skeleton: bodies and joints with a person's limits. The script switches between the
    /// animation and physics with ragdoll(id, on); ragdoll_hit pushes one bone. Needs model
    ragdoll: physics::Ragdoll,
    /// Cloth (flag, cape, curtain): falls, swings in the wind and goes around spheres and capsules of the character.
    /// Draws itself. In scripts: set_cloth_wind(id, x, y, z) and cloth_pin(id, on)
    cloth: physics::Cloth,
    /// Walks on its own to a point or after another object, going around what is standing still
    nav_agent: NavAgent,
    /// Shared with the other players in a multiplayer room: whoever owns it moves it, the others see it move smoothly.
    /// Scene objects belong to the room host; net_spawn copies to who made them. In scripts: net_join, net_mine, net_take
    net_sync: NetSync,
    /// Something agents walk around (door, crate, parked car): they step aside while it moves, and once it stops it
    /// cuts a hole in the walkable area, so paths go around it; the hole closes when it leaves. Needs a collider
    nav_obstacle: NavObstacle,
    /// Path network: linked points that any object walks along (person, vehicle, animal, enemy).
    /// Goes on any object. In scripts: roam, travel, find_path and hold_path
    path_graph: PathGraph,
    /// Fills a path network around the camera with copies of templates, always the same ones, reused:
    /// whoever is far reappears nearby, out of view. In scripts: set_crowd(id, amount)
    crowd: Crowd,
    script: Script,
    audio: Audio,
    /// The echo of a place (a cave, a hall, a bathroom, a forest): the sounds heard while the camera is inside it echo.
    /// A ball of `radius`, or a box of `area`, with an edge where it fades out
    reverb_zone: ReverbZone,
    particles: Particles,
    /// Ribbon left where the object went: tire, sword, projectile
    trail: Trail,
    /// Animation with keyframes per field: position, rotation, scale, color, light and transparency
    timeline: timeline::Timeline,
    /// Text on the screen
    text: Text,
    /// Touch button on the screen
    button: Button,
    /// Virtual joystick on the screen
    joystick: Joystick,
    /// Device tilt read as a joystick: axis(action) gives x and y from -1 to 1
    tilt: Tilt,
    /// Progress bar on the screen (health, energy)
    bar: Bar,
    /// Image on the screen. With slice, the corners keep the same size at any size (9-slice). Screen
    /// children stay inside it
    image: UiImage,
    /// Panel on the screen: background, rounded corners and padding. Screen children stay inside and move with it; on top of the
    /// game, it blocks touches on what is behind. set_visible shows and hides it with its children
    panel: Panel,
    /// List that scrolls with the finger: repeats a template for each item of set_list, and only draws the visible ones.
    /// In scripts: set_list, list_tapped and scroll_to
    list: List,
    /// Text field on the screen: tap and type. In scripts: field_text, set_field_text and field_done
    text_field: TextField,
    /// Tabs: a row of buttons that shows one page (object) at a time. In scripts: tab and set_tab
    tabs: Tabs,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Shape { Box, Sphere, Capsule, Cylinder, Cone, Plane, Torus }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mesh {
    pub shape: Shape,
    /// Width, height, depth in meters
    #[serde(default = "v1")]
    pub size: V3,
    /// #rrggbb or #rrggbbaa
    #[serde(default = "white")]
    pub color: String,
    #[serde(default)]
    pub metallic: f32,
    #[serde(default = "rough")]
    pub roughness: f32,
    /// Own glow. 0 = none; above 1 it shows with bloom
    #[serde(default)]
    pub emissive: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
    /// Meters per texture repeat: a 20 m floor with 2 repeats the image 10 x 10 times. 0 = stretches the image over the object
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub texture_tile: f32,
    /// Plane only: pieces on each side, so a shader that moves the surface (waves, flag) has points to move, up to 256. Empty = 1
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divisions: Option<u32>,
    /// Ready-made material applied (materials/<name>.material.json or the library). Only a label: the values are
    /// in the fields above, and changing them later marks the object "Custom"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
}
fn rough() -> f32 { 0.7 }
/// Most pieces on each side of a plane (`mesh.divisions`).
pub const MAX_DIVISIONS: u32 = 256;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub path: String,
    /// Animation from the file that plays in a loop, by name (or number, from 0)
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "name_or_number")]
    #[schemars(with = "Option<String>")]
    pub animation: Option<String>,
    /// 1 = normal, 2 = twice as fast
    #[serde(default = "one")]
    pub animation_speed: f32,
    /// Other .glb files with animations only (Mixamo "Without Skin") that play on this model, matching bones by name.
    /// The file is read once and shared by all objects. Repeated name: the model's own wins
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations_from: Vec<String>,
    /// Animation sets swappable by name: each one is a .glb with animations only, as in animations_from.
    /// The animations of the active set override those with the same name ("walk" done another way). All are read
    /// at the start, so the swap is instant, with blending. In scripts: set_animation_set(id, name)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub animation_sets: BTreeMap<String, String>,
    /// Active set at the start, by name. Empty = none
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation_set: Option<String>,
    /// Blend shapes (morph targets of the .glb: smile, blink, a door that bends) by name, from 0 to 1. An
    /// animation that moves the same shape wins. In scripts: set_blend_shape(id, name, weight)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub blend_shapes: BTreeMap<String, f32>,
}
impl Default for Model {
    fn default() -> Self { Self { path: String::new(), animation: None, animation_speed: 1.0, animations_from: vec![], animation_sets: BTreeMap::new(), animation_set: None, blend_shapes: BTreeMap::new() } }
}
impl Model {
    /// Arquivos de animacao alem do modelo: animations_from e depois os conjuntos.
    pub fn animation_files(&self) -> impl Iterator<Item = &String> { self.animations_from.iter().chain(self.animation_sets.values()) }
}

/// 2-bone IK: the tip (hand or foot) goes to an object or steps on the ground, bending the two bones above it
/// (elbow and shoulder, knee and thigh) in the same plane the animation already bends. Runs after the animation, only on
/// objects with this component. In scripts: set_ik(id, bone, options)
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ik {
    #[serde(default)]
    pub chains: Vec<IkChain>,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IkChain {
    /// Tip bone, by its name in the .glb (hand or foot). "mixamorig:RightHand" and "RightHand" are the same
    pub bone: String,
    /// Object the tip follows. Empty = steps on the ground under it, tilting with the slope (the hips go down if
    /// needed)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// From 0 to 1: 0 = animation only, 1 = tip on the target
    #[serde(default = "one")]
    pub weight: f32,
    /// Meters added to the target point, in the target's space (on the ground: up)
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset: V3,
}
/// Position, rotation and scale come from the model; the object's own only count if the part doesn't exist.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModelPart {
    /// id of the object that has the model
    #[serde(default)]
    pub of: String,
    /// Node name in the .glb file
    #[serde(default)]
    pub part: String,
}
/// Where the object sits on the bone. Its own position and rotation do not count while it follows the bone.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BoneAttachment {
    /// Name of the bone in the model of the parent object, like RightHand or Head
    #[serde(default)]
    pub bone: String,
    /// Distance from the bone, in meters, along the bone's own axes
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset: V3,
    /// Turn from the bone, in degrees (x, y, z)
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: V3,
}
/// Cenas antigas guardavam o numero da animacao.
fn name_or_number<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum X { N(u32), S(String) }
    Ok(Option::<X>::deserialize(d)?.map(|x| match x { X::N(n) => n.to_string(), X::S(s) => s }))
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sprite {
    pub image: String,
    #[serde(default = "one")]
    pub width: f32,
    #[serde(default = "one")]
    pub height: f32,
    #[serde(default = "white")]
    pub color: String,
    /// Mirrors horizontally. Scripts change it with set_flip
    #[serde(default)]
    pub flip_x: bool,
    #[serde(default)]
    pub flip_y: bool,
    /// Sharp pixels, no blur. For pixel art
    #[serde(default)]
    pub pixel_art: bool,
    /// Frames side by side in the image
    #[serde(default = "one_u")]
    pub columns: u32,
    /// Rows of frames in the image
    #[serde(default = "one_u")]
    pub rows: u32,
    /// Frames per second
    #[serde(default = "fps")]
    pub fps: f32,
    /// Named sequences, such as walk and jump. With none, all frames play
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations: Vec<Frames>,
    /// Which sequence plays at the start. Empty = the first one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<String>,
}
fn one_u() -> u32 { 1 }
fn fps() -> f32 { 10.0 }
/// Old default name of an unnamed sprite animation (now "walk"). Asking for it still finds "walk", so old projects keep playing.
pub const OLD_WALK: &str = "andar";
impl Sprite {
    pub fn frames(&self) -> u32 { self.columns.max(1) * self.rows.max(1) }
    /// Animation by name. "andar" also finds "walk": unnamed animations were called "andar" before.
    pub fn animation(&self, name: &str) -> Option<&Frames> {
        self.animations.iter().find(|f| f.name == name).or_else(|| if name == OLD_WALK { self.animations.iter().find(|f| f.name == "walk") } else { None })
    }
}

/// Sequence of frames from an image. Frames count left to right and top to bottom, from 0.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Frames {
    pub name: String,
    pub from: u32,
    pub to: u32,
}
impl Default for Frames { fn default() -> Self { Self { name: "walk".into(), from: 0, to: 0 } } }

/// Tile map on the XY plane. The object's position is the top-left corner; the map goes right and down.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tilemap {
    /// Image with the tiles, side by side
    pub image: String,
    /// Tiles side by side in the image
    #[serde(default = "one_u")]
    pub columns: u32,
    /// Rows of tiles in the image
    #[serde(default = "one_u")]
    pub rows: u32,
    /// Side of each tile in the game, in meters
    #[serde(default = "one")]
    pub tile_size: f32,
    /// One line of text per map row, top to bottom. Each character is a tile from the image, counted left to
    /// right and top to bottom: . = empty, 0 to 9 = tiles 0 to 9, a to z = 10 to 35, A to Z = 36 to 61
    #[serde(default)]
    pub map: Vec<String>,
    /// Characters of the tiles that block, such as "012a". Without this, all block; empty, none
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solid_tiles: Option<String>,
    #[serde(default = "half")]
    pub friction: f32,
    /// Sharp pixels, no blur
    #[serde(default = "yes")]
    pub pixel_art: bool,
}

/// Drives its own body: with a dynamic rigidbody it pushes and falls; kinematic or without a body, it follows the ground.
/// In scripts: go_to(id, x, y, z), follow(id, id2) and stop(id); on_arrive() and on_no_path() report the result.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct NavAgent {
    /// id of who it chases from the start. Without this, it waits for the script
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<String>,
    /// Meters per second
    pub speed: f32,
    /// Meters from the center to the side. It only goes where it fits
    pub agent_radius: f32,
    /// Free height it needs to pass, in meters
    pub agent_height: f32,
    /// Stops at this distance from the target, in meters
    pub stop_distance: f32,
    /// Highest step it climbs, in meters
    pub max_climb: f32,
    /// Steepest slope it climbs, in degrees
    pub max_slope: f32,
    /// Turns to face where it walks. In a 2D game it doesn't turn
    pub turn: bool,
    /// Steps aside from other agents and from bodies that move (player, car, crate) instead of walking into them
    pub avoid: bool,
    /// When two agents meet, the bigger one keeps its way and the other steps aside more (0 up to 100)
    pub priority: f32,
}
impl Default for NavAgent {
    fn default() -> Self { Self { follow: None, speed: 3.0, agent_radius: 0.4, agent_height: 1.8, stop_distance: 0.5, max_climb: 0.3, max_slope: 45.0, turn: true, avoid: true, priority: 50.0 } }
}

/// See the component list: agents step aside from it while it moves and go around it once it stops.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct NavObstacle {
    /// Seconds standing still before it cuts the walkable area
    pub still_time: f32,
    /// Cuts the walkable area when it stops. Off: agents only step aside from it
    pub carve: bool,
}
impl Default for NavObstacle {
    fn default() -> Self { Self { still_time: 0.5, carve: true } }
}

/// Shares the object's position and rotation in a multiplayer room (net_join). Its owner sends them; the others draw
/// it a little in the past, between two updates, so it moves smoothly even with a bad connection.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct NetSync {
    /// Updates sent per second while it moves (1 to 60). Still objects send nothing
    pub rate: f32,
    /// Seconds the others see it in the past, to draw it between two updates (0 to 1). More = smoother, later
    pub delay: f32,
    /// Another player can take it with net_take (a ball, a door). Off: only the owner moves it
    pub transfer: bool,
    /// Fields of the object's script that go along (this.hp, this.state): the others get the owner's values
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<String>,
    /// The others see the animation the owner plays
    pub animation: bool,
    /// A net_spawn copy whose maker leaves the room: removed for everyone, or kept by the room host
    pub on_leave: NetLeave,
}
impl Default for NetSync {
    fn default() -> Self { Self { rate: 15.0, delay: 0.1, transfer: true, fields: vec![], animation: true, on_leave: NetLeave::Remove } }
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum NetLeave { #[default] Remove, Host }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum LightKind { Directional, Point, Spot }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Light {
    pub kind: LightKind,
    #[serde(default = "white")]
    pub color: String,
    /// directional: lux (10000 = day). point and spot: lumens (100000 = strong)
    pub intensity: f32,
    #[serde(default = "range")]
    pub range: f32,
    /// Spot opening in degrees
    #[serde(default = "angle")]
    pub angle: f32,
    #[serde(default)]
    pub shadows: bool,
    /// Directional only: world point the sun points at. Moving the object changes where light and shadow come from.
    /// null = the object's rotation is used; without rotation, it points at [0, 0, 0]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<V3>,
    /// Directional only: time of day, from 0 to 24 (6 sunrise, 12 noon, 18 sunset). Turns the sun and changes its color; the
    /// object's Y rotation picks where it rises. null = the sun keeps the object's rotation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_of_day: Option<f32>,
    /// Seconds for a whole day to pass (with time_of_day). 0 = time stands still
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub day_seconds: f32,
    /// Flickering light: torch, pulse, broken or siren (police light). A glowing mesh
    /// (emissive) on the same object flickers along
    #[serde(default, skip_serializing_if = "is_default")]
    pub flicker: Flicker,
    /// Times per second the light flickers
    #[serde(default = "flicker_speed", skip_serializing_if = "is_flicker_speed")]
    pub flicker_speed: f32,
    /// How much the light drops when flickering: 0 = steady, 1 = goes fully dark
    #[serde(default = "half", skip_serializing_if = "is_half")]
    pub flicker_amount: f32,
    /// Delay in the flicker cycle, from 0 to 1: for a police light, red with 0 and blue with 0.5 take turns
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub flicker_offset: f32,    /// Light baked onto `static` objects (lightmap): on them the diffuse light and shadow come from the baked file, and in the game
    /// only the shine remains. On other objects it stays real-time
    #[serde(default, skip_serializing_if = "is_false")]
    pub baked: bool,
}
fn range() -> f32 { 20.0 }
fn is_one_f(v: &f32) -> bool { *v == 1.0 }
fn is_zero_f(v: &f32) -> bool { *v == 0.0 }
fn is_fog_thickness(v: &f32) -> bool { *v == 4.0 }
fn flicker_speed() -> f32 { 4.0 }
fn is_flicker_speed(v: &f32) -> bool { *v == 4.0 }
fn is_half(v: &f32) -> bool { *v == 0.5 }
fn angle() -> f32 { 45.0 }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Camera {
    /// Vertical degrees
    pub fov: f32,
    /// Visible height in meters; turns on the 2D (orthographic) camera
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orthographic: Option<f32>,
    /// id of the object to follow, keeping the starting distance
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<String>,
    /// How fast it follows. Higher = closer
    pub follow_speed: f32,
    /// Render layers this camera draws (the objects' render_layer, 0 to 31). Empty = all
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub render_layers: Vec<u8>,
    /// Lens shift [x, y]: moves the picture on the screen without turning the camera, in screen units (-1 to 1 is the
    /// whole screen; 0.3 = 15% of the screen). Positive y = the picture goes up, positive x = right. Keeps lines
    /// straight (no tilt), like a panel at the bottom that should not cover the subject. Unity: projection
    /// matrix m02/m12 = -x/-y (Camera.lensShift s = -2 s)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lens_shift: Option<[f32; 2]>,
}
impl Default for Camera {
    fn default() -> Self { Self { fov: 60.0, orthographic: None, follow: None, follow_speed: 8.0, lens_shift: None, render_layers: vec![] } }
}

/// Cinema camera. Goes on the object that has `camera`; with it, `camera.follow` no longer applies.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct CameraRig {
    /// id of the object the camera follows
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<String>,
    /// Distance from the camera to the target, in meters. Without this, keeps the starting distance. With behind, it counts in front of the
    /// target: [0, 2.5, 7] = 7 m behind and 2.5 m above
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<V3>,
    /// Stays behind the target and turns with it when it turns (chase camera)
    pub behind: bool,
    /// With behind: seconds for the camera to follow the target's turn. Higher = more lag in curves
    pub turn_smooth: f32,
    /// Degrees the camera leans in curves, like in a real car. 0 = no lean
    pub lean: f32,
    /// Seconds to catch up with the target. 0 = locked, 0.3 = smooth, 1 = lazy
    pub smooth: f32,
    /// Slack in meters: the target moves this much without the camera moving
    pub dead_zone: f32,
    /// Seconds of lead: the camera goes ahead, to where the target is heading. 0 = no lead
    pub look_ahead: f32,
    /// Minimum corner the camera doesn't pass (x, y, z)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<V3>,
    /// Maximum corner the camera doesn't pass (x, y, z)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<V3>,
    /// id of the object the camera looks at
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look_at: Option<String>,
    /// Height above the target's center to look at, in meters (the head, not the feet)
    pub look_height: f32,
    /// Seconds to turn toward the target. 0 = instantly
    pub look_smooth: f32,
    /// Seconds of fade from black when the scene starts. 0 = no fade
    pub fade_in: f32,
    /// Doesn't go through walls: gets closer to the target when something is in between and slowly moves back
    pub collide: bool,
    /// Objects between the camera and the target turn see-through instead (the camera stays where it is). Objects with the
    /// tag `never_fade` (the ground) stay solid
    #[serde(skip_serializing_if = "is_false")]
    pub see_through: bool,
    /// With see_through: how much of them still shows, 0 to 1 (0 = gone, 1 = solid)
    #[serde(skip_serializing_if = "is_see_through_alpha")]
    pub see_through_alpha: f32,
    /// The player turns the camera around the target by dragging a finger (or the mouse) outside the controls; pinch zooms
    pub player_orbit: bool,
    /// Joystick (action) that turns the camera around the target
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look_action: Option<String>,
    /// Seconds without touching the camera before it goes back behind the target on its own when it moves. 0 = never
    pub recenter: f32,
    /// With blur (visual.depth_of_field), the focus follows the target and moves from one to the other on cuts
    pub auto_focus: bool,
    /// id of the object in focus. Without this, the target of the shot, of look_at or of follow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
}
impl Default for CameraRig {
    fn default() -> Self {
        Self { follow: None, offset: None, behind: false, turn_smooth: 0.4, lean: 0.0, smooth: 0.3, dead_zone: 0.0, look_ahead: 0.0, min: None, max: None, look_at: None, look_height: 0.0, look_smooth: 0.15, fade_in: 0.0,
            collide: true, see_through: false, see_through_alpha: SEE_THROUGH_ALPHA, player_orbit: false, look_action: None, recenter: 2.0, auto_focus: true, focus: None }
    }
}

/// A camera shot: a ready-made type that follows a target, or an object in the scene. Used in the `shots` list of run and in
/// `camera_shot` in scripts.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CameraShot {
    /// Seconds from the start of the run when the shot begins (only in the `shots` list)
    #[serde(default)]
    pub at: f32,
    /// chase (behind, with lag), side, top, low (close to the ground), orbit (circles around), fixed (still,
    /// looking at the target), dolly (moves closer), crane (rises), mount (attached to the target, no lag, at the `point` offset) or
    /// free (free: turns with the finger around a point that moves with the `action` joystick); or the id of an object (viewpoint, or a rail with
    /// camera_rail); or the camera's own id, to go back to normal
    pub camera: String,
    /// id of the object the shot follows (ready-made types)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// cut = hard cut; blend = smooth change over `secs`
    #[serde(default)]
    pub transition: Transition,
    /// Seconds of the smooth change (blend)
    #[serde(default = "one")]
    pub secs: f32,
    /// Distance to the target, in meters. Without this, each type's own
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<f32>,
    /// Height above the target, in meters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    /// Lens: vertical degrees (smaller = closer, like a telephoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fov: Option<f32>,
    /// dolly: final distance; crane: final height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<f32>,
    /// dolly and crane: seconds of the move; orbit: degrees per second when nobody touches it (0 = still)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
    /// fixed: world point where the camera stays (without this, a point in front of the target); mount: offset on the target,
    /// in meters (x, y, z; -z is forward)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point: Option<V3>,
    /// Image tilt in degrees (Dutch angle)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<f32>,
    /// free: joystick (action) that moves the camera center along the ground
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Slow motion from this shot on: 1 = normal, 0.3 = slow. Without this, keeps the previous one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_scale: Option<f32>,
}
impl Default for CameraShot {
    fn default() -> Self { Self { at: 0.0, camera: "chase".into(), target: None, transition: Transition::Cut, secs: 1.0, distance: None, height: None, fov: None, to: None, speed: None, point: None, roll: None, action: None, time_scale: None } }
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Transition { #[default] Cut, Blend }
/// Tipos prontos de plano.
pub const SHOT_KINDS: [&str; 10] = ["chase", "side", "top", "low", "orbit", "fixed", "dolly", "crane", "mount", "free"];

/// Virtual camera: the game camera goes to it when it has the highest priority among the active ones (Cinemachine style).
/// Without `kind`, the camera stands where the object is (child of a car, moves with it) and looks at `target`; with `kind`,
/// it is a ready-made shot around `target`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct VirtualCamera {
    /// Higher wins. 0 or less = standby: only camera_use and the timeline call it. Turned off (set_visible false) does not count
    pub priority: i32,
    /// Seconds of the smooth change when this camera takes over. 0 = hard cut. Without this, camera_blend of the scene
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blend: Option<f32>,
    /// Pace of the change: smooth, linear and the other curves. Without this, camera_curve of the scene
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve: Option<curve::Curve>,
    /// id of an object whose box (position, rotation and scale; scale 1 = 1 m) is this camera's zone: it only counts while
    /// the target (or, without one, whoever the game camera follows) is inside. Entering switches, leaving goes back
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    /// id of the object this camera watches
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Ready-made shot around the target: chase, side, top, low, orbit, fixed, dolly, crane, mount or free.
    /// Without this, the camera stands where the object is
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// With kind: distance to the target, in meters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<f32>,
    /// With kind: height above the target, in meters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    /// Lens: vertical degrees. Without this, the lens of the game camera
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fov: Option<f32>,
    /// Lens shift [x, y] while this camera is on screen, blended in the change like the lens (see camera.lens_shift).
    /// Without this, the one of the game camera
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lens_shift: Option<[f32; 2]>,
    /// Doesn't go through walls: gets closer to the target when something is in between
    pub collide: bool,
    /// Objects between the camera and the target turn see-through instead (the camera stays where it is). Objects with the
    /// tag `never_fade` (the ground) stay solid
    #[serde(skip_serializing_if = "is_false")]
    pub see_through: bool,
    /// With see_through: how much of them still shows, 0 to 1 (0 = gone, 1 = solid)
    #[serde(skip_serializing_if = "is_see_through_alpha")]
    pub see_through_alpha: f32,
}
impl Default for VirtualCamera {
    fn default() -> Self { Self { priority: 10, blend: None, curve: None, zone: None, target: None, kind: None, distance: None, height: None, fov: None, lens_shift: None, collide: true, see_through: false, see_through_alpha: SEE_THROUGH_ALPHA } }
}
/// Transparencia padrao de quem fica entre a camera e o alvo.
pub const SEE_THROUGH_ALPHA: f32 = 0.25;
/// Etiqueta de quem nunca fica transparente na frente da camera (o chao).
pub const NEVER_FADE_TAG: &str = "never_fade";
fn is_see_through_alpha(v: &f32) -> bool { *v == SEE_THROUGH_ALPHA }

/// Extra camera that draws into an image on the screen. It only runs on the frames it redraws (`fps`), without
/// edge smoothing, into a small image: it stays light.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct CameraView {
    /// Vertical degrees
    pub fov: f32,
    /// Visible height in meters; turns on the 2D (orthographic) camera, like a map seen from above
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orthographic: Option<f32>,
    /// id of the object the camera follows. Without this, it stays where its object is (child of a car, moves with it)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<String>,
    /// With follow: distance to the target, in meters. [0, 100, 0] = 100 m above
    pub follow_offset: V3,
    /// With follow: turns with the target (only the sideways turn, no tilt)
    pub follow_turn: bool,
    /// Screen corner
    pub anchor: Anchor,
    /// Offset from the corner, in screen points (positive x goes right: in the right corner, use negative)
    pub offset: [f32; 2],
    /// Width and height on the screen, in points
    pub size: [f32; 2],
    /// Round
    pub round: bool,
    /// Mirrored sideways, like a rear-view mirror
    pub mirror: bool,
    /// Border color. "" = no border
    pub border_color: String,
    /// Times per second it redraws. Fewer = lighter; 0 = every frame
    pub fps: f32,
    /// Image pixels in height (the width follows the shape of size)
    pub resolution: u32,
}
impl Default for CameraView {
    fn default() -> Self {
        Self { fov: 60.0, orthographic: None, follow: None, follow_offset: [0.0; 3], follow_turn: false, anchor: Anchor::TopRight, offset: [-16.0, 16.0], size: [200.0, 200.0],
            round: false, mirror: false, border_color: "#ffffffc0".into(), fps: 10.0, resolution: 256 }
    }
}

/// Camera rail. Goes on any object (it can be empty); points count from its position,
/// so moving the object moves the whole rail. The camera passes through all points on a smooth curve.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct CameraRail {
    /// Points the camera passes through, in order, in meters from the object. Needs at least 2
    pub points: Vec<V3>,
    /// Seconds from start to end
    pub duration: f32,
    /// Starts on its own when the scene opens
    pub autoplay: bool,
    /// Goes back to the start and repeats until stop_rail()
    pub looped: bool,
    /// id of the object the camera looks at during the ride. Without this, it looks where the rail goes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look_at: Option<String>,
    /// Pace of the ride: linear, smooth (starts and ends slowly) and the other curves
    pub curve: curve::Curve,
    /// Seconds to go back to the normal camera at the end. 0 = stays still at the last point
    pub blend_time: f32,
}
impl Default for CameraRail {
    fn default() -> Self { Self { points: vec![], duration: 6.0, autoplay: true, looped: false, look_at: None, curve: curve::Curve::Smooth, blend_time: 1.0 } }
}
impl CameraRail {
    /// Caminho suave por todos os pontos, `seg` pedacos por trecho, nas coordenadas do objeto do trilho.
    pub fn curve(&self, seg: usize) -> Vec<V3> { catmull_rom(&self.points, seg) }
}
/// Curva Catmull-Rom que passa por todos os pontos: o caminho do trilho de camera, no jogo e no editor.
pub fn catmull_rom(pts: &[V3], seg: usize) -> Vec<V3> {
    let n = pts.len();
    if n < 2 { return pts.to_vec(); }
    let seg = seg.max(1);
    let mut out = Vec::with_capacity((n - 1) * seg + 1);
    for i in 0..n - 1 {
        let p = |j: isize| pts[(i as isize + j).clamp(0, n as isize - 1) as usize];
        let (p0, p1, p2, p3) = (p(-1), p(0), p(1), p(2));
        for k in 0..seg {
            let (t, t2, t3) = { let t = k as f32 / seg as f32; (t, t * t, t * t * t) };
            out.push(std::array::from_fn(|a| 0.5 * (2.0 * p1[a] + (p2[a] - p0[a]) * t + (2.0 * p0[a] - 5.0 * p1[a] + 4.0 * p2[a] - p3[a]) * t2 + (3.0 * p1[a] - p0[a] - 3.0 * p2[a] + p3[a]) * t3)));
        }
    }
    out.push(pts[n - 1]);
    out
}

/// Path network. Whoever walks on it keeps distance from whoever is ahead, waits for their turn at crossings and goes around
/// what is standing in the way.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct PathGraph {
    /// Points in meters from the object, at ground height. A point's number is its position in the list, from 0
    pub points: Vec<V3>,
    /// Which point links to which
    pub links: Vec<PathLink>,
    /// Meters to the right of the line for whoever walks on a two-way link (negative = left). 0 = everyone on the line
    pub side: f32,
    /// Meters before the point where the curve starts; also where they wait for their turn at crossings
    pub corner: f32,
    /// How many meters it can leave the line to go around an obstacle. 0 = only waits
    pub room: f32,
}
impl Default for PathGraph {
    fn default() -> Self { Self { points: vec![], links: vec![], side: 1.0, corner: 3.0, room: 1.5 } }
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct PathLink {
    /// Number of one of the points, from 0
    pub a: u32,
    /// Number of the other point
    pub b: u32,
    /// One way: only from a to b
    #[serde(default, skip_serializing_if = "is_false")]
    pub one_way: bool,
    /// Top speed on this stretch, in meters per second
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
    /// At crossings, whoever comes from the link with the higher number goes first. Equal: whoever arrived first
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub priority: i32,
}
fn is_false(v: &bool) -> bool { !v }
fn is_zero_i(v: &i32) -> bool { *v == 0 }

/// People, vehicles or animals on a path network, only around the player.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Crowd {
    /// id of the object with path_graph
    pub graph: String,
    /// ids of the templates, picked at random (scene objects with active false)
    pub templates: Vec<String>,
    /// How many at the same time. Also the most that exist in memory
    pub count: u32,
    /// Meters: nobody appears closer than this, so they don't pop up in the player's face
    pub near: f32,
    /// Meters: farther than this, it leaves and reappears closer
    pub far: f32,
    /// id of the object at the center. Without this, the camera
    #[serde(skip_serializing_if = "Option::is_none")]
    pub around: Option<String>,
    /// Minimum and maximum speed in meters per second: each one picks its own
    pub speed: [f32; 2],
    /// Template animation while walking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_animation: Option<String>,
    /// Template animation while waiting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_animation: Option<String>,
}
impl Default for Crowd {
    fn default() -> Self { Self { graph: String::new(), templates: vec![], count: 20, near: 25.0, far: 80.0, around: None, speed: [1.2, 1.8], move_animation: None, idle_animation: None } }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BodyKind { Dynamic, Static, Kinematic }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rigidbody {
    pub kind: BodyKind,
    #[serde(default = "one")]
    pub mass: f32,
    #[serde(default = "one")]
    pub gravity_scale: f32,
    #[serde(default)]
    pub linear_damping: f32,
    #[serde(default)]
    pub angular_damping: f32,
    #[serde(default)]
    pub lock_rotation: bool,
    /// Locks the body to the XY plane, for 2D games
    #[serde(default)]
    pub lock_2d: bool,
    /// Center of mass, in meters from the object's center (its own axes). Empty = the middle of the collider.
    /// Lower = harder to tip over (a car: about a third of the height below the middle)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center_of_mass: Option<V3>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Fit { Hull, Exact }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Collider {
    /// Without this field, uses the shape and size of the mesh, or the outline of the model
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<Shape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<V3>,
    /// How to follow the model: hull (default; outline without holes, light) or exact (every triangle; only for what is not dynamic).
    /// Animated character: prefer shape capsule
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit: Option<Fit>,
    /// true = detects contact without blocking (coin, finish line)
    #[serde(default)]
    pub sensor: bool,
    #[serde(default = "half")]
    pub friction: f32,
    /// 0 = doesn't bounce, 1 = bounces fully
    #[serde(default)]
    pub bounce: f32,
    /// Collision layer (any name, up to 32 per game). The scene's ignore_collision says which layers pass through each
    /// other. Empty = "default"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
}
fn half() -> f32 { 0.5 }

/// Joint between this body and another. In the scene, put both already where they are held together.
/// In scripts: attach(id, id2) holds, detach(id) lets go and set_motor(id, speed) moves.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Joint {
    pub kind: JointKind,
    /// id of the other object, which also needs a rigidbody. Without this, holds to the world
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Held point, in meters from this object's center. On a door, the hinge edge
    #[serde(default)]
    pub anchor: V3,
    /// Held point on the other object, from its center. Without this, uses the same place as anchor
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_anchor: Option<V3>,
    /// hinge: which axis it turns around. slider: which way it slides
    #[serde(default = "up")]
    pub axis: V3,
    /// Lower limit: degrees on the hinge, meters on the slider
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f32>,
    /// Upper limit: degrees on the hinge, meters on the slider
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f32>,
    /// rope and spring: length in meters. Without this, the distance they have in the scene
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<f32>,
    /// Turns on the motor: degrees per second on the hinge, meters per second on the slider. 0 = holds still
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motor_speed: Option<f32>,
    /// Maximum motor force. Without this, nothing holds the motor back
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motor_force: Option<f32>,
    /// Spring swings per second. 1 = soft, 4 = stiff. Doesn't depend on mass
    #[serde(default = "spring_hz")]
    pub spring_hz: f32,
    /// 0 = swings forever, 0.3 = normal, 1 = doesn't swing
    #[serde(default = "spring_damping")]
    pub spring_damping: f32,
    /// Breaks when the force goes above this, in newtons. Holding 1 kg takes about 10
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub break_force: Option<f32>,
    /// The two objects collide with each other
    #[serde(default)]
    pub collide: bool,
}
fn up() -> V3 { [0.0, 1.0, 0.0] }
fn spring_hz() -> f32 { 2.0 }
fn spring_damping() -> f32 { 0.3 }

/// fixed = glued; hinge = turns on one axis; slider = rail, slides on one axis; rope; spring; ball = tow
/// hitch, turns every way
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JointKind { Fixed, Hinge, Slider, Rope, Spring, Ball }

/// Car with suspension. Forward is -Z. Use drive(id, throttle, steering, brake) in scripts.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Vehicle {
    /// Wheels: child objects without a collider, where they sit with the car standing still
    pub wheels: Vec<Wheel>,
    #[serde(default = "wheel_radius")]
    pub wheel_radius: f32,
    /// Total motor force, in newtons. 8 times the mass = normal car; 15 times = sports car
    #[serde(default = "engine_force")]
    pub engine_force: f32,
    #[serde(default = "brake_force")]
    pub brake_force: f32,
    /// Meters per second. 30 = 108 km/h
    #[serde(default = "max_speed")]
    pub max_speed: f32,
    /// Maximum steering angle, in degrees
    #[serde(default = "max_steer")]
    pub max_steer: f32,
    /// Tire grip. 0.5 = ice, 1.5 = asphalt, 3 = arcade
    #[serde(default = "grip")]
    pub grip: f32,
    /// How far the wheel rises over a bump, in meters
    #[serde(default = "travel")]
    pub suspension_travel: f32,
    /// Stiffness: 1.5 = soft, 2.5 = normal, 4 = stiff. Doesn't depend on mass
    #[serde(default = "suspension_hz")]
    pub suspension_hz: f32,
    /// 0.2 = bounces a lot, 0.6 = normal, 1 = no bounce
    #[serde(default = "suspension_damping")]
    pub suspension_damping: f32,
    /// Grip left when the tire is already sliding: 1 = the same, 0.5 = half (the rear stays loose)
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub slide_grip: f32,
    /// Stability control: degrees the vehicle can go sideways before straightening on its own. 0 = off
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub stability: f32,
    /// 2-wheel vehicle: stays upright and leans into curves up to this angle, in degrees (motorcycle and bicycle: 45). 0 = off
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub balance: f32,
    /// Gears: up to what part of top speed each one goes, in order. Empty = 5 normal gears
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gears: Vec<f32>,
    /// Engine revs per minute when idle and at the limit
    #[serde(default = "rpm", skip_serializing_if = "is_rpm")]
    pub rpm: [f32; 2],
    /// Engine curve: points [revs from 0 to 1, force from 0 to 1]. Empty = same force at all revs
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub engine_curve: Vec<[f32; 2]>,
}
fn rpm() -> [f32; 2] { [900.0, 7000.0] }
fn is_rpm(v: &[f32; 2]) -> bool { *v == rpm() }
fn wheel_radius() -> f32 { 0.35 }
fn engine_force() -> f32 { 9000.0 }
fn brake_force() -> f32 { 14000.0 }
fn max_speed() -> f32 { 30.0 }
fn max_steer() -> f32 { 32.0 }
fn grip() -> f32 { 1.8 }
fn travel() -> f32 { 0.2 }
fn suspension_hz() -> f32 { 2.2 }
fn suspension_damping() -> f32 { 0.6 }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Wheel {
    /// id of the child object shown as the wheel
    pub object: String,
    /// Turns with the steering
    #[serde(default)]
    pub steer: bool,
    /// Gets the motor force
    #[serde(default)]
    pub drive: bool,
    /// How much this wheel turns, in degrees. Empty = max_steer; negative = turns the other way (rear axle of a truck)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steer_angle: Option<f32>,
    /// Radius of this wheel, in meters. Empty = wheel_radius
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    /// Width, in times the wheel model's
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub width: f32,
    /// Moves the wheel away from the body, in meters
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub wheel_offset: f32,
    /// Suspension stiffness of this wheel. Empty = the vehicle's
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspension_hz: Option<f32>,
    /// How much this wheel's suspension holds the bounce. Empty = the vehicle's
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspension_damping: Option<f32>,
    /// Suspension travel of this wheel, in meters. Empty = the vehicle's
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspension_travel: Option<f32>,
    /// Camber in degrees: negative = the top of the wheel tilts inward
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub camber: f32,
    /// Grip of this wheel, in times: 0.7 = 30% less than the others
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub grip: f32,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Script {
    /// Path of the .rhai file
    pub path: String,
    /// Values read in the script as this.params.name
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Audio {
    /// .ogg or .wav
    pub path: String,
    #[serde(default = "one")]
    pub volume: f32,
    #[serde(default)]
    pub looped: bool,
    /// Pitch: 1 = the file's, 2 = one octave up and twice as fast
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub pitch: f32,
    /// Volume channel: effects, music, voice or a name from the game. In scripts: channel_volume(channel, volume)
    #[serde(default = "effects", skip_serializing_if = "is_effects")]
    pub channel: String,
    /// Meters where the sound fades out. 0 = plays the same anywhere
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub far: f32,
    /// Meters up to which it is still at full volume
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub near: f32,
    /// Distance curve: 1 = straight, 2 = drops fast up close, 0.5 = holds and fades at the end
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub falloff: f32,
    /// How much the sound loses highs far away: 0 = nothing, 1 = very muffled
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub far_muffle: f32,
    /// Seconds to rise from silence at the start
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub fade_in: f32,
    /// Beats per minute, so sound_info counts the beat. Empty = the BPM tag of the .ogg, if any
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bpm: Option<f32>,
    /// How much the pitch rises while it comes closer and drops while it goes away (Doppler): 0 = never, 1 = as in real
    /// life. Needs `far`
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub doppler: f32,
    /// How much of it goes into the echo of the place (`reverb_zone`): 0 = none, 1 = all. Empty = all for a sound in the
    /// world (with `far`), none for the others (music, screens)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reverb: Option<f32>,
}
fn effects() -> String { "effects".into() }

/// The echo of a place. Where zones meet, their echoes blend by how far inside each one the camera is.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ReverbZone {
    /// Meters around the object where the echo is whole (a ball). Not used with `area`
    #[serde(default = "ten", skip_serializing_if = "is_ten")]
    pub radius: f32,
    /// Size of the place as a box, in meters (width, height, depth), turning with the object. Empty = a ball of `radius`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<V3>,
    /// Meters past the edge where the echo fades out
    #[serde(default = "three", skip_serializing_if = "is_three")]
    pub fade: f32,
    /// How big the place sounds: 0 = a small room, 1 = a huge cave
    #[serde(default = "half", skip_serializing_if = "is_half")]
    pub room: f32,
    /// How much the walls swallow the highs: 0 = stone and tiles, 1 = curtains, plants and snow
    #[serde(default = "half", skip_serializing_if = "is_half")]
    pub damping: f32,
    /// Volume of the echo: 0 = none, 1 = as loud as the sound
    #[serde(default = "reverb_level", skip_serializing_if = "is_reverb_level")]
    pub level: f32,
}
impl Default for ReverbZone {
    fn default() -> Self { ReverbZone { radius: 10.0, area: None, fade: 3.0, room: 0.5, damping: 0.5, level: 0.3 } }
}
fn ten() -> f32 { 10.0 }
fn is_ten(v: &f32) -> bool { *v == 10.0 }
fn three() -> f32 { 3.0 }
fn is_three(v: &f32) -> bool { *v == 3.0 }
fn reverb_level() -> f32 { 0.3 }
fn is_reverb_level(v: &f32) -> bool { *v == 0.3 }
fn is_effects(v: &String) -> bool { v == "effects" }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Trail {
    /// Seconds until it fades
    pub lifetime: f32,
    /// Width at the new end, in meters
    pub width: f32,
    /// Width at the old end, before it fades
    pub width_end: f32,
    pub color: String,
    /// Own glow. Above 0 it shows with bloom
    pub emissive: f32,
    /// true = lying on the ground, like a tire mark. false = facing the camera
    pub flat: bool,
    /// Starts on. The script turns it on and off with set_trail(id, on)
    pub on: bool,
}
impl Default for Trail {
    fn default() -> Self { Self { lifetime: 0.5, width: 0.3, width_end: 0.0, color: "#ffffff".into(), emissive: 0.0, flat: false, on: true } }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    #[default] TopLeft, Top, TopRight, Left, Center, Right, BottomLeft, Bottom, BottomRight,
}
impl Anchor {
    /// Fracao da tela, com 0,0 no canto superior esquerdo
    pub fn fraction(self) -> [f32; 2] {
        use Anchor::*;
        let x = match self { TopLeft | Left | BottomLeft => 0.0, Top | Center | Bottom => 0.5, _ => 1.0 };
        let y = match self { TopLeft | Top | TopRight => 0.0, Left | Center | Right => 0.5, _ => 1.0 };
        [x, y]
    }
}

/// Lado menor da tela, em pontos de projeto. Toda interface e escalada a partir dele.
pub const UI_SHORT_SIDE: f32 = 390.0;

/// Margem [cima, direita, baixo, esquerda] livre de entalhe e barra do sistema.
/// Estimada pelo formato da tela; telas alongadas sao tratadas como telas com entalhe.
pub fn safe_insets(screen: [f32; 2]) -> [f32; 4] {
    let k = screen[0].min(screen[1]) / UI_SHORT_SIDE;
    if screen[0].max(screen[1]) / screen[0].min(screen[1]) < 1.9 { [0.0; 4] }
    else if screen[1] > screen[0] { [54.0 * k, 0.0, 30.0 * k, 0.0] }
    else { [0.0, 54.0 * k, 20.0 * k, 54.0 * k] }
}

/// Retangulo [x, y, largura, altura] em pixels logicos, ja dentro da area segura.
pub fn ui_rect(anchor: Anchor, offset: [f32; 2], size: [f32; 2], screen: [f32; 2]) -> [f32; 4] {
    let k = screen[0].min(screen[1]) / UI_SHORT_SIDE;
    let [t, r, b, l] = safe_insets(screen);
    let f = anchor.fraction();
    let (w, h) = (size[0] * k, size[1] * k);
    [l + f[0] * (screen[0] - l - r - w) + offset[0] * k, t + f[1] * (screen[1] - t - b - h) + offset[1] * k, w, h]
}

/// Axes on which a panel or image stretches to the edges of its parent (or of the screen).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stretch { X, Y, Both }
impl Stretch {
    /// Estica no eixo `a` (0 = x, 1 = y).
    pub fn on(self, a: usize) -> bool { matches!((self, a), (Stretch::Both, _) | (Stretch::X, 0) | (Stretch::Y, 1)) }
}
/// Retangulo [x, y, largura, altura] esticado nos eixos de `s` ate a regiao [x, y, largura, altura], com `margin`
/// de cada borda. Mesma unidade nos tres (pontos ou pixels).
pub fn ui_stretch(mut r: [f32; 4], s: Stretch, region: [f32; 4], margin: [f32; 2]) -> [f32; 4] {
    for a in 0..2 { if s.on(a) { r[a] = region[a] + margin[a]; r[a + 2] = (region[a + 2] - 2.0 * margin[a]).max(0.0); } }
    r
}

/// Item de tela dentro de um panel ou image: retangulo [x, y, largura, altura] em pontos, a partir do canto do
/// pai. `parent` e o tamanho do pai e `padding` a margem dele, em pontos; sem area segura. Para pixels, multiplique
/// tudo pelo k da tela (lado menor / 390).
pub fn ui_rect_in(anchor: Anchor, offset: [f32; 2], size: [f32; 2], parent: [f32; 2], padding: f32) -> [f32; 4] {
    let f = anchor.fraction();
    let (iw, ih) = ((parent[0] - 2.0 * padding).max(0.0), (parent[1] - 2.0 * padding).max(0.0));
    [padding + f[0] * (iw - size[0]) + offset[0], padding + f[1] * (ih - size[1]) + offset[1], size[0], size[1]]
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub text: String,
    #[serde(default = "font")]
    pub size: f32,
    #[serde(default = "white")]
    pub color: String,
    /// Corner or side of the screen (or panel) it sits at. Without width, the text stays 16 points in from the left
    /// and right sides of the screen (not inside a panel), so top_left text starts 16 points further in than an
    /// image; with width, the box sits exactly like an image
    #[serde(default)]
    pub anchor: Anchor,
    /// Offset in points (screen = 390 on the short side). Y grows downward
    #[serde(default)]
    pub offset: [f32; 2],
    /// Project style (styles/<name>.style.json) or library style. Wins over the color and size written here
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Box width in points: long lines break inside it, and the anchor places the box like an image. 0 = no box: one
    /// line per line written, 16 points in from the screen side (not inside a panel). In scripts: set_size(id, w, h)
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub width: f32,
    /// Box height in points, for valign. 0 = the whole height of the screen or panel
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub height: f32,
    /// Lines to the left, center or right. Empty = follows the anchor
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<TextAlign>,
    /// Text at the top, middle or bottom of the box. Empty = follows the anchor
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valign: Option<TextValign>,
    /// Space between lines: 1 = normal, 2 = double
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub line_spacing: f32,
    /// Shadow behind the letters, {color, offset}. null = no shadow
    #[serde(default = "text_shadow", skip_serializing_if = "is_text_shadow")]
    pub shadow: Option<TextShade>,
    /// Outline around the letters, {color, width}
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outline: Option<TextOutline>,
    /// Turn in degrees around the item center; positive = counter-clockwise (like Unity). Touch follows the turned shape.
    /// In scripts: set_rotation(id, degrees) and ui_to(id, #{rotation: ...}, secs)
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub rotation: f32,
}
fn font() -> f32 { 24.0 }
/// Text shadow.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TextShade {
    #[serde(default = "shadow_color")]
    pub color: String,
    /// Distance in points [right, down]
    #[serde(default = "shadow_offset")]
    pub offset: [f32; 2],
}
fn shadow_color() -> String { "#00000073".into() }
fn shadow_offset() -> [f32; 2] { [1.5, 1.5] }
fn text_shadow() -> Option<TextShade> { Some(TextShade { color: shadow_color(), offset: shadow_offset() }) }
fn is_text_shadow(v: &Option<TextShade>) -> bool { *v == text_shadow() }
/// Text outline.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TextOutline {
    #[serde(default = "black")]
    pub color: String,
    /// Thickness in points
    #[serde(default = "one")]
    pub width: f32,
}
fn black() -> String { "#000000".into() }
/// Lines of a text inside its box.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign { Left, Center, Right }
/// Text inside its box, top to bottom.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TextValign { Top, Middle, Bottom }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Button {
    /// Name read in pressed(name), just_pressed(name)
    pub action: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "btn")]
    pub size: [f32; 2],
    #[serde(default = "btn_color")]
    pub color: String,
    /// Matching key on the computer, for example Space
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Project style (styles/<name>.style.json) or library style. Wins over the color and size written here
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Off: doesn't respond to touch and uses the style's disabled look. In scripts: set_enabled(id, on)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
    /// Turn in degrees around the item center; positive = counter-clockwise (like Unity). Touch follows the turned shape.
    /// In scripts: set_rotation(id, degrees) and ui_to(id, #{rotation: ...}, secs)
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub rotation: f32,
}
fn btn() -> [f32; 2] { [88.0, 88.0] }
fn btn_color() -> String { "#2f6fedcc".into() }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Joystick {
    /// Name read in axis(name). On the computer it responds to WASD and arrow keys
    pub action: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    /// Diameter
    #[serde(default = "joy")]
    pub size: f32,
}
fn joy() -> f32 { 130.0 }

/// Device tilt as a joystick, with nothing on the screen: axis(action) returns x (right positive) and y (forward
/// positive: top of the device down) from -1 to 1. Zero is how the person holds the device at the start.
/// The sensor only turns on with this component in the scene. On the computer it responds to I, J, K and L; in run, to bot_axis and axis inputs
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tilt {
    /// Name read in axis(name)
    #[serde(default = "tilt_action")]
    pub action: String,
    /// 1 = tilting 30 degrees goes all the way; 2 = 15 degrees is enough
    #[serde(default = "one")]
    pub sensitivity: f32,
    /// Starting part that doesn't count, from 0 to 0.9: ignores a shaky hand
    #[serde(default = "tilt_dead")]
    pub dead_zone: f32,
}
impl Default for Tilt { fn default() -> Self { Self { action: tilt_action(), sensitivity: 1.0, dead_zone: tilt_dead() } } }
fn tilt_action() -> String { "tilt".into() }
fn tilt_dead() -> f32 { 0.08 }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bar {
    /// 0 to 1
    #[serde(default = "one")]
    pub value: f32,
    #[serde(default = "bar_color")]
    pub color: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "bar_size")]
    pub size: [f32; 2],
    /// Project style (styles/<name>.style.json) or library style. Wins over the color and size written here
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}
fn bar_color() -> String { "#3ecf6b".into() }
fn bar_size() -> [f32; 2] { [160.0, 16.0] }

/// Image on the screen (button, frame, icon, panel background).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiImage {
    /// .png or .jpg file of the project
    pub path: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "img_size")]
    pub size: [f32; 2],
    /// Tint multiplied into the image; alpha makes it transparent
    #[serde(default = "white")]
    pub color: String,
    /// 9-slice: [top, right, bottom, left] in image pixels. Corners don't stretch, edges stretch
    /// one way only and the middle stretches both ways
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slice: Option<[f32; 4]>,
    /// Corner size: screen points per image pixel
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub slice_scale: f32,
    /// Style from styles/<name>.style.json
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Stretches to the edges of the parent panel or image (of the screen, without a parent, ignoring the safe area)
    /// on one axis or both: x, y or both. offset becomes the margin from those edges, and children anchored to the
    /// right or bottom follow the new size. For backgrounds and bars that fill a long phone
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stretch: Option<Stretch>,
    /// Turn in degrees around the item center; positive = counter-clockwise (like Unity). Touch follows the turned shape.
    /// In scripts: set_rotation(id, degrees) and ui_to(id, #{rotation: ...}, secs)
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub rotation: f32,
}
fn img_size() -> [f32; 2] { [100.0, 100.0] }

/// Panel: groups screen items (pause menu, shop, dialog box).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Panel {
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "panel_size")]
    pub size: [f32; 2],
    #[serde(default = "panel_color")]
    pub color: String,
    /// Corner radius, in points
    #[serde(default = "panel_radius")]
    pub radius: f32,
    /// Padding, in points: children count their anchor from it
    #[serde(default = "panel_radius")]
    pub padding: f32,
    /// Touches on the panel don't pass to what is behind (buttons, joystick, game touches)
    #[serde(default = "yes")]
    pub block: bool,
    /// Layer: higher is on top. Same layer: what comes later in the scene is on top
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub layer: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Cuts what is inside to the panel rectangle: a card past the edge only shows up to the edge, and a touch
    /// outside the panel does not reach it
    #[serde(default, skip_serializing_if = "is_false")]
    pub clip: bool,
    /// Stretches to the edges of the parent panel or image (of the screen, without a parent, ignoring the safe area)
    /// on one axis or both: x, y or both. offset becomes the margin from those edges, and children anchored to the
    /// right or bottom follow the new size. For backgrounds and bars that fill a long phone
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stretch: Option<Stretch>,
    /// Turn in degrees around the item center; positive = counter-clockwise (like Unity). Touch follows the turned shape.
    /// In scripts: set_rotation(id, degrees) and ui_to(id, #{rotation: ...}, secs)
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub rotation: f32,
}
fn panel_size() -> [f32; 2] { [300.0, 200.0] }
fn panel_color() -> String { "#14161ccc".into() }
fn panel_radius() -> f32 { 12.0 }

/// Scrolling list: each item is a copy of the template with the item's fields.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct List {
    /// Template object (active: false) with screen items: panel, image, text, button. A text "{name}" shows the
    /// item's name field; a path "{icon}" swaps the image; "{index}" is the row number
    pub item: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "list_size")]
    pub size: [f32; 2],
    /// Size of each item, in points
    #[serde(default = "list_item")]
    pub item_size: [f32; 2],
    /// Vertical scrolls up and down; horizontal scrolls sideways (cards in a row)
    #[serde(default, skip_serializing_if = "ListDirection::is_vertical")]
    pub direction: ListDirection,
    /// Columns: 1 = list, 2 to 4 = grid. In a horizontal list, rows
    #[serde(default = "one_u")]
    pub columns: u32,
    /// Space between items, in points
    #[serde(default = "list_spacing")]
    pub spacing: f32,
    /// List background
    #[serde(default = "clear")]
    pub color: String,
    /// Thin bar on the right (at the bottom, horizontal) showing where the list is (only when there is something to scroll)
    #[serde(default, skip_serializing_if = "is_false")]
    pub scrollbar: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}
/// Which way a list scrolls.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ListDirection { #[default] Vertical, Horizontal }
impl ListDirection { fn is_vertical(&self) -> bool { *self == ListDirection::Vertical } }
fn list_size() -> [f32; 2] { [300.0, 400.0] }
fn list_item() -> [f32; 2] { [300.0, 64.0] }
fn list_spacing() -> f32 { 8.0 }
fn clear() -> String { "#00000000".into() }

/// Text field: player name, search, code.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TextField {
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "field_size")]
    pub size: [f32; 2],
    /// Starting text
    #[serde(default)]
    pub text: String,
    /// Shown dimmed while the field is empty
    #[serde(default)]
    pub placeholder: String,
    /// Maximum letters
    #[serde(default = "field_max")]
    pub max_length: u32,
    #[serde(default = "field_color")]
    pub color: String,
    #[serde(default = "field_text_color")]
    pub text_color: String,
    #[serde(default = "field_font")]
    pub font_size: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Phone keyboard: letters or numbers
    #[serde(default, skip_serializing_if = "Keyboard::is_text")]
    pub keyboard: Keyboard,
    /// Shows a dot for each letter. The script still reads the real text with field_text
    #[serde(default, skip_serializing_if = "is_false")]
    pub password: bool,
}
/// Keyboard the phone opens in the text field.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Keyboard { #[default] Text, Number }
impl Keyboard { fn is_text(&self) -> bool { *self == Keyboard::Text } }
fn field_size() -> [f32; 2] { [260.0, 48.0] }
fn field_max() -> u32 { 24 }
fn field_color() -> String { "#ffffffee".into() }
fn field_text_color() -> String { "#1b1d22".into() }
fn field_font() -> f32 { 20.0 }

/// Tabs: a row of buttons; each one shows its page and hides the others.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tabs {
    /// Text of each tab
    #[serde(default)]
    pub labels: Vec<String>,
    /// Object shown by each tab, in the same order
    #[serde(default)]
    pub pages: Vec<String>,
    /// Tab open at the start, from 0
    #[serde(default)]
    pub open: u32,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    /// Size of the whole row
    #[serde(default = "tabs_size")]
    pub size: [f32; 2],
    #[serde(default = "tabs_color")]
    pub color: String,
    #[serde(default = "btn_color")]
    pub selected_color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}
fn tabs_size() -> [f32; 2] { [300.0, 44.0] }
fn tabs_color() -> String { "#00000066".into() }

/// Converte #rrggbb ou #rrggbbaa em RGBA de 0 a 1.
pub fn parse_color(s: &str) -> Option<[f32; 4]> {
    let h = s.strip_prefix('#')?;
    if !h.is_ascii() || (h.len() != 6 && h.len() != 8) { return None; }
    let b = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok().map(|v| v as f32 / 255.0);
    Some([b(0)?, b(2)?, b(4)?, if h.len() == 8 { b(6)? } else { 1.0 }])
}

/// A change made while the game is running.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct LiveEdit {
    pub frame: u32,
    /// New objects, or only the fields that change, with `id`
    pub upsert: Vec<serde_json::Value>,
    /// ids that leave, with everything inside them
    pub remove: Vec<String>,
}
/// Script of an automatic run: inputs, captures and checks.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct RunPlan {
    /// Changes to the scene while the game is already running, like in the editor: doesn't restart or save to disk
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<LiveEdit>,
    /// Scene to run. Without this, uses the first scene
    pub scene: Option<String>,
    /// Frames to simulate, at 60 per second
    pub frames: u32,
    /// Most seconds of real time the run may take (default 120, from 10 to 3600). Long plans, or a busy computer,
    /// need more: for example 600
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_s: Option<u32>,
    /// Plays at the speed of the computer clock, 60 frames per second, instead of as fast as it can. For a game that talks
    /// to a server or to another copy of itself. The wait uses no CPU; a script that waits in a loop uses a whole core.
    /// The files that the game asks for while it plays come some frames later, as for the player; without this, the run waits for them
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub real_time: bool,
    /// Seed for random(): same seed, same result
    pub seed: u64,
    /// Fake date and time for now() and today(): seconds since 1970 (UTC) at the start, moving with the game.
    /// To prove a daily reward, a dated event and a countdown. Empty = the computer clock
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<i64>,
    pub inputs: Vec<InputEvent>,
    /// Rhai code of an automatic player, with fn on_update(dt). It sees the game with the script functions
    /// and plays with bot_axis(action, x, y) and bot_press(action). Better than inputs when the game has randomness or moving targets
    pub bot: Option<String>,
    /// Ends before frames when this expression becomes true, for example get_var("state") == "win"
    pub until: Option<String>,
    /// Frames when the screen is saved as PNG. A run with no pictures, video or profile plays without the video card:
    /// faster, and a big scene takes about a fifth of the memory. Ask for pictures only to look at them
    pub screenshots: Vec<u32>,
    /// Paints in blue, in the captures, where each nav_agent can walk
    pub show_nav: bool,
    /// Width and height of the captures, in pixels
    pub screen: [u32; 2],
    /// ids whose position goes into the report every 10 frames
    pub track: Vec<String>,
    /// Frames when the report lists what is on the screen: each visible object with world position, point and
    /// box on the screen, and each text, button, joystick and bar with box and text. Screen from 0 to 1 from the
    /// top-left corner, the same system as touch: the center of a box is a good point to tap it
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inspect: Vec<u32>,
    /// Close-up photos of an object or its UI, cropped from that frame's capture
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub closeups: Vec<Closeup>,
    /// List of shots: changes the camera at set times, with ready-made types (chase, side, top, low, orbit, fixed,
    /// dolly, crane), scene viewpoints, rails and slow motion per stretch
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shots: Vec<CameraShot>,
    /// Records an MP4 video of the screen, with the game sound, in .forja/videos/. For TikTok, use screen [1080, 1920]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<Video>,
    /// Records the match sound to audio.wav in the output folder (with video, it already goes along)
    #[serde(default)]
    pub audio: bool,
    /// Script expressions that must be true at the end, for example get_var("score") >= 3
    pub expect: Vec<String>,
    /// Game language for this run, such as "en" (file languages/en.json). Without this, uses the base language
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Effects quality for this run: low, medium or high. Without this, the device's
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<Quality>,
    /// Draws like a simpler graphics card, to see in the pictures what those devices show: phone, old_phone or browser. Without
    /// this, the card of this computer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<SimpleCard>,
    /// Acts like a phone with this memory, processors and graphics card: device_info() answers with them, and without
    /// quality the game opens with the one of that phone. The pictures still come from the card of this computer (see card)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<PhoneLike>,
    /// Measures the game like the editor's Performance tab: time per part (scripts per file and function, physics,
    /// drawing, screens, sound, animation), memory and draw calls. The report gets a "profile" summary (the most
    /// expensive parts and the spikes) and the output folder a profile.json the editor opens
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub profile: bool,
}
impl Default for RunPlan {
    fn default() -> Self {
        Self { edits: vec![], scene: None, frames: 120, timeout_s: None, real_time: false, seed: 1, clock: None, inputs: vec![], bot: None, until: None, audio: false, screenshots: vec![], show_nav: false, screen: [390, 844], track: vec![], inspect: vec![], closeups: vec![], shots: vec![], video: None, expect: vec![], language: None, quality: None, card: None, device: None, profile: false }
    }
}

/// The phone that a run acts like.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PhoneLike {
    /// android (the usual) or ios
    #[serde(default)]
    pub platform: PhoneSystem,
    /// Name that the maker gives, such as "SM-A155M" or "iPhone12,1"
    #[serde(default)]
    pub model: String,
    /// Memory in MB, as the system counts it: about 3700 on a phone of 4 GB
    pub memory_mb: u32,
    /// Processors: 8 on most phones
    #[serde(default = "eight")]
    pub cores: u32,
    /// Name of the graphics card, such as "Adreno (TM) 610", "Mali-G57" or "Apple A13 GPU". Empty = unknown
    #[serde(default)]
    pub gpu: String,
}
fn eight() -> u32 { 8 }
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PhoneSystem { #[default] Android, Ios }

/// A graphics card that does less than the one of a computer.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SimpleCard {
    /// What many phones have: no lists of textures, no smoothing of images with 32 bits per color and no images with 16
    Phone,
    /// Most Android phones of today: what a phone lacks, and the processor prepares every object for the card in each frame
    OldPhone,
    /// The least that a browser promises: what a phone lacks, and only 16 images in each shader
    Browser,
}

impl RunPlan {
    /// Real-time limit of the run in seconds: `timeout_s`, or 120.
    pub fn timeout(&self) -> u32 { self.timeout_s.unwrap_or(120) }
}

/// Filmed stretch of a run.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Video {
    /// First filmed frame (default 1)
    pub from: u32,
    /// Last filmed frame. Without this, until the end
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<u32>,
    /// Video frames per second: 30 (default) or 60
    pub fps: u32,
    /// Length in seconds from `from`. Stretches the run's `frames` if needed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f32>,
    /// Ready-made format that replaces `screen`: vertical (1080x1920, TikTok, Reels, Shorts), horizontal (1920x1080, YouTube) or square (1080x1080)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<VideoFormat>,
    /// high (default, for posting) or normal (smaller file, faster)
    pub quality: VideoQuality,
    /// File name in .forja/videos/, without extension. Without this, video-<time>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VideoFormat { Vertical, Horizontal, Square }
impl VideoFormat {
    pub fn size(self) -> [u32; 2] { match self { Self::Vertical => [1080, 1920], Self::Horizontal => [1920, 1080], Self::Square => [1080, 1080] } }
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VideoQuality { #[default] High, Normal }
impl Default for Video { fn default() -> Self { Self { from: 1, to: None, fps: 30, seconds: None, format: None, quality: VideoQuality::High, name: None } } }
impl Video {
    /// Ajusta o roteiro ao video: formato vira `screen`; duracao vira `to` e estica `frames`.
    pub fn fit(plan: &mut RunPlan) {
        let Some(v) = plan.video.as_mut() else { return };
        if let Some(f) = v.format { plan.screen = f.size(); }
        if let Some(s) = v.seconds {
            let to = v.from.max(1) + (s.max(0.0) * 60.0).round() as u32 - 1;
            v.to = Some(to);
            plan.frames = plan.frames.max(to);
        }
    }
    /// Quadros do jogo (60 por segundo) que entram no video de uma execucao com `frames` quadros.
    pub fn frames(&self, frames: u32) -> impl Iterator<Item = u32> {
        let step = if self.fps >= 60 { 1 } else { 2 };
        (self.from.max(1)..=self.to.unwrap_or(frames).min(frames)).step_by(step)
    }
}

/// Close-up photo of an object (or of its text, button or bar) in a frame.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Closeup { pub frame: u32, pub id: String }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum InputEvent {
    /// Real touch on the screen; x and y from 0 to 1
    Touch { frame: u32, x: f32, y: f32, #[serde(default = "tap")] frames: u32,
        /// Drags to this point during the touch
        #[serde(default)] to: Option<[f32; 2]> },
    /// Holds a button by the action name
    Button { frame: u32, action: String, #[serde(default = "tap")] frames: u32 },
    /// Holds a joystick by the action name; x and y from -1 to 1, positive y = up
    Axis { frame: u32, action: String, x: f32, y: f32, frames: u32 },
    /// Holds a computer key by name: KeyW, KeyA, KeyS, KeyD, ArrowUp, ArrowLeft, Space, Enter, Escape, ShiftLeft, Digit1...
    Key { frame: u32, key: String, #[serde(default = "tap")] frames: u32 },
    /// Types into the open text field (tap it first). "\n" confirms, like Enter
    Text { frame: u32, text: String },
    /// Mouse wheel at point x, y (0 to 1): dy in points, positive scrolls the list down
    Scroll { frame: u32, x: f32, y: f32, dy: f32 },
}
fn tap() -> u32 { 3 }
