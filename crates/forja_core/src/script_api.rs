//! Funcoes que os scripts Rhai enxergam. Fonte unica: o motor confere o registro contra esta lista
//! (teste em forja_runtime), e o manual da IA, o autocompletar do editor e a validacao saem daqui.
//!
//! Nome de parametro diz o tipo: `id`, `id2` e `molde` sao ids de objeto; `acao` e nome de botao ou
//! joystick; `funcao` e uma funcao do proprio script; `curva` e um nome de curva; `tag`, `arquivo`, `nome` (variavel ou progresso) e `cena` sao textos de outro tipo.

/// Uma funcao de script. Funcoes com o mesmo nome e numero diferente de parametros sao entradas separadas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Func {
    pub name: &'static str,
    pub params: &'static [&'static str],
    /// O que devolve, em palavras curtas. Vazio = nada
    pub returns: &'static str,
    pub doc: &'static str,
    pub group: &'static str,
}

impl Func {
    /// `nome(a, b)`
    pub fn signature(&self) -> String { format!("{}({})", self.name, self.params.join(", ")) }
    /// Posicoes dos parametros que recebem id de objeto.
    pub fn object_params(&self) -> impl Iterator<Item = usize> + '_ {
        self.params.iter().enumerate().filter(|(_, p)| matches!(**p, "id" | "id2" | "template")).map(|(i, _)| i)
    }
}

const fn f(group: &'static str, name: &'static str, params: &'static [&'static str], returns: &'static str, doc: &'static str) -> Func {
    Func { name, params, returns, doc, group }
}
const XYZ: &[&str] = &["id", "x", "y", "z"];

pub const FUNCS: &[Func] = &[
    f("Object", "position", &["id"], "#{x, y, z}", "Object position in meters."),
    f("Object", "rotation", &["id"], "#{x, y, z}", "Object rotation in degrees."),
    f("Object", "alpha", &["id"], "number", "How visible the object is: 1 = fully, 0 = invisible (changes with fade_to)."),
    f("Object", "set_position", XYZ, "", "Teleports the object, without physics."),
    f("Object", "translate", XYZ, "", "Moves the object by adding x, y, z to its position, without physics."),
    f("Object", "set_rotation", XYZ, "", "Turns the object to these degrees."),
    f("Object", "set_scale", XYZ, "", "Changes the size; 1 = original. Minimum 0.001."),
    f("Object", "world_position", &["id"], "#{x, y, z}", "Position in the world, even for a child (position of a child is relative to its parent)."),
    f("Object", "forward", &["id"], "#{x, y, z}", "Direction the object points to (its -z), with length 1."),
    f("Object", "look_at", XYZ, "", "Turns the object's front toward this point in the world. To keep it upright, pass its own y."),
    f("Smooth motion", "move_to", &["id", "x", "y", "z", "seconds"], "", "Takes the object to this position, smooth at the start and the end. A kinematic body carries and pushes what touches it."),
    f("Smooth motion", "move_to", &["id", "x", "y", "z", "seconds", "curve"], "", "With a curve: linear, smooth, in, out, in_out, cubic_in, cubic_out, cubic_in_out, back_in, back, back_in_out, elastic_in, elastic, bounce_in or bounce."),
    f("Smooth motion", "rotate_to", &["id", "x", "y", "z", "seconds"], "", "Turns to these degrees the shortest way. Full turns: set_spin."),
    f("Smooth motion", "rotate_to", &["id", "x", "y", "z", "seconds", "curve"], "", "The same, with a curve."),
    f("Smooth motion", "scale_to", &["id", "x", "y", "z", "seconds"], "", "Changes the size little by little."),
    f("Smooth motion", "scale_to", &["id", "x", "y", "z", "seconds", "curve"], "", "The same, with a curve."),
    f("Smooth motion", "fade_to", &["id", "alpha", "seconds"], "", "Fades out or in: alpha 0 = invisible, 1 = fully visible. Applies to the object, its children and its UI."),
    f("Smooth motion", "fade_to", &["id", "alpha", "seconds", "curve"], "", "The same, with a curve."),
    f("Smooth motion", "color_to", &["id", "color", "seconds"], "", "Changes the color (#rrggbb) little by little, in everything that set_color paints."),
    f("Smooth motion", "color_to", &["id", "color", "seconds", "curve"], "", "The same, with a curve."),
    f("Smooth motion", "light_to", &["id", "intensity", "seconds"], "", "Changes the light strength little by little (lux for the sun, lumens for point and spot lights)."),
    f("Smooth motion", "light_to", &["id", "intensity", "seconds", "curve"], "", "The same, with a curve."),
    f("Smooth motion", "tween", &["id", "field", "value", "seconds"], "", "Animates a field: position, rotation, scale ([x, y, z]), color (\"#rrggbb\"), intensity or alpha (number)."),
    f("Smooth motion", "tween", &["id", "field", "value", "seconds", "options"], "", "The same, with #{curve: \"bounce\", delay: 0.5, repeat: 3, yoyo: true, name: \"jump\"}. repeat 0 = forever; yoyo = there and back. At the end it calls on_tween_end(name)."),
    f("Smooth motion", "sequence", &["id", "steps"], "", "Steps one after the other: #{field: \"scale\", to: 1.2, secs: 0.2, curve: \"back\"}, #{wait: 0.5}, or a list of steps that run together. At the end it calls on_tween_end(\"sequence\")."),
    f("Smooth motion", "sequence", &["id", "steps", "options"], "", "The same, with the tween options (curve applies to steps without a curve; repeat and yoyo apply to the whole sequence)."),
    f("Smooth motion", "tweening", &["id"], "true or false", "An animation (tween, move_to, sequence or timeline) is running on the object."),
    f("Smooth motion", "stop", &["id"], "", "Stops go_to, follow, move_to, rotate_to, scale_to, fade_to, color_to, light_to, tween, sequence and the timeline where they are."),
    f("Timeline", "play_timeline", &["id"], "", "Plays the object's timeline (timeline component) from the start. At the end, without loop, it calls on_timeline_end()."),
    f("Timeline", "stop_timeline", &["id"], "", "Stops the timeline where it is."),
    f("Object", "color", &["id"], "text", "Current color (#rrggbb) of what set_color paints, even in the middle of color_to."),
    f("Object", "intensity", &["id"], "number", "Current strength of the object's light."),
    f("Camera", "camera_follow", &["id"], "", "The camera follows the object smoothly, keeping the current distance. \"\" stops following. Fine-tune it in the camera_rig component."),
    f("Camera", "camera_follow", &["id", "x", "y", "z"], "", "The same, at this distance from the object, in meters."),
    f("Camera", "camera_look_at", &["id"], "", "The camera turns and keeps looking at the object. \"\" stops looking."),
    f("Camera", "shake", &["strength", "seconds"], "", "Shakes the camera: strength from 0 to 1 (0.3 = light, 1 = explosion), fading until the time ends."),
    f("Camera", "camera_zoom", &["times", "seconds"], "", "Smooth zoom: 1 = normal, 2 = twice as close, 0.5 = farther."),
    f("Camera", "camera_to", &["id", "seconds"], "", "Moves smoothly to another object's point of view (another camera or an empty object) and stays there. 0 = hard cut. The camera's own id goes back to normal."),
    f("Camera", "camera_to", &["id", "seconds", "curve"], "", "The same, with a curve."),
    f("Camera", "camera_shot", &["id", "kind"], "", "Hard cut to a ready-made shot that follows the object: chase (behind, with delay), side, top, low (close to the ground), orbit (circles around), fixed (stands still and watches, like a street camera), dolly (moves closer), crane (rises), mount (attached to the object, no delay) or free (free camera: drag turns, pinch zooms, joystick moves)."),
    f("Camera", "camera_shot", &["id", "kind", "seconds"], "", "The same, blending over this many seconds (0 = hard cut)."),
    f("Camera", "camera_shot", &["id", "kind", "seconds", "options"], "", "The same, with #{distance: 8, height: 2, fov: 40, to: 3, speed: 4, point: [0, 3, 10], roll: 10, action: \"move\"}: to is the final distance of dolly or the final height of crane; speed is the seconds of the move (orbit: degrees per second when nobody touches it; dragging a finger turns and pinch zooms); point is the spot of fixed or the offset of mount on the object (-z is the front); roll tilts the image; action is the joystick that moves the free camera."),
    f("Camera", "shake", &["name"], "", "Ready-made shake: \"explosion\", \"step\", \"earthquake\" (holds for 3 s), \"hit\" or \"light\"."),
    f("Camera", "hit_stop", &["seconds"], "", "Freezes the game for an instant on impact (0.05 to 0.15 s gives weight to a hit) and goes back to the speed it had."),
    f("Camera", "camera_director", &["id"], "", "Auto director: the camera picks its own cuts between the ready-made shots following the object, with slow motion in tight turns. \"\" turns it off."),
    f("Camera", "camera_director", &["id", "options"], "", "The same, with #{shots: [\"chase\", \"side\", \"top\"], min: 2.5, max: 4.5, slow_motion: true, rivals: [\"police1\"]}: min and max are the seconds of each shot; rivals passing very close also get slow motion."),
    f("Camera", "camera_focus", &["id"], "", "Puts this object in focus (with blur turned on in the camera's visual). \"\" goes back to auto focus on the target."),
    f("Camera", "set_time_scale", &["value"], "", "Slow motion: 1 = normal, 0.3 = slow, 2 = fast. 0 = pauses the world: physics, animations and the clock stop, but screens and scripts keep going (on_update with dt 0) so the pause screen responds. Applies to the whole game until changed again."),
    f("Camera", "play_rail", &["id"], "", "The camera travels along this object's rail (camera_rail); at the end it goes back to normal in blend_time seconds."),
    f("Camera", "stop_rail", &[], "", "Stops the rail and the camera goes back to normal."),
    f("Camera", "set_lens_shift", &["id", "x", "y"], "", "Lens shift of the game camera or of a virtual camera: moves the picture on the screen without turning the camera, in screen units (-2 to 2; 0.3 = up 15% of the screen). A virtual camera that is not on screen uses it on its next switch. Read it with camera_info().lens_shift."),
    f("Camera", "set_lens_shift", &["id", "x", "y", "seconds"], "", "The same, with a smooth change from what shows now."),
    f("Camera", "camera_priority", &["id", "priority"], "", "Changes the priority of this virtual camera (virtual_camera): the active one with the highest priority takes the game camera, with a smooth change of its blend seconds; 0 or less = standby (only camera_use and the timeline call it). set_visible(id, false) turns it off; with none active, the camera goes back to normal."),
    f("Camera", "camera_use", &["id"], "", "The game camera goes to this virtual camera ahead of the priorities, with its blend. \"\" goes back to the priorities."),
    f("Camera", "camera_use", &["id", "seconds"], "", "The same, with this many seconds of smooth change (0 = hard cut)."),
    f("Camera", "shake_at", &["id", "name", "radius"], "", "Ready-made shake (\"explosion\", \"step\", \"earthquake\", \"hit\", \"light\") born at this object: full strength with the camera on top of it, weaker farther away, nothing beyond radius meters."),
    f("Camera", "shake_at", &["id", "strength", "seconds", "radius"], "", "The same, with strength from 0 to 1 and seconds."),
    f("Camera", "screenshot", &[], "text", "Saves the next frame of the screen as PNG and returns the file path. In forja run it goes to the output folder and shows up in screenshots; in the game, to the captures folder."),
    f("Camera", "screenshot", &["name"], "text", "The same, with the file name (without .png)."),
    f("Camera", "fade_screen", &["color", "alpha", "seconds"], "", "Covers the screen with a color (#000000 black, #ffffff white): alpha 1 = whole screen, 0 = gone. Good between two scenes."),
    f("Camera", "camera_info", &[], "#{zoom, shake, fade, view, follow, look, rail, time_scale, director, focus, orbit, pulled, live, see_through, lens_shift}", "Camera state: zoom, shake, how much the screen is covered, which shot is showing, who it follows and looks at, rail, time speed, director on, focus distance, player turn (degrees), whether a wall pulled the camera closer, the virtual camera in charge (\"\" = none), how many objects are see-through in front of the target and the lens shift [x, y] showing now."),
    f("Light and look", "set_visual", &["name"], "", "Changes the camera style: \"day\", \"golden_hour\", \"sunset\", \"night\", \"retro\" or \"neutro\" (the plain look). A sun with time_of_day moves to the style's hour too."),
    f("Light and look", "set_time_of_day", &["hours"], "", "Changes the sun's hour (directional light with time_of_day), from 0 to 24: 6 sunrise, 12 noon, 18 sunset. Sky and fog follow."),
    f("Light and look", "time_of_day", &[], "number", "Current sun hour, from 0 to 24 (moves by itself with day_seconds). -1 = the scene has no sun with time_of_day."),
    f("Light and look", "light_flicker", &["id", "strength", "speed"], "", "The light flickers like a torch: strength from 0 to 1 (1 = goes fully dark), speed in times per second. light_flicker(id, 0, 0) stops it."),
    f("Light and look", "light_flicker", &["id", "strength", "speed", "name"], "", "The same, with a style: \"torch\", \"pulse\", \"broken\" or \"siren\" (two lights that take turns, with flicker_offset 0 and 0.5)."),
    f("Light and look", "set_quality", &["name"], "", "Effects quality on this device: \"low\", \"medium\" or \"high\". For an options menu; on phones it starts at medium."),
    f("Light and look", "set_render_scale", &["scale"], "", "Part of the screen's resolution the 3D is drawn at on this device, from 0.25 to 1 (0.75 = 75%), over the camera's render_scale. Lower = lighter for the graphics card; the screens (UI) stay sharp. For an options menu. 0 = back to the camera's, and to its render_scale_min."),
    f("Light and look", "set_max_fps", &["fps"], "", "The most frames per second the game draws on this device, from 10 to 240, for an options menu: 30 saves battery and heat, 60 is the usual. 0 = back to the engine's own (60 on phones and in exported games). Above 60 depends on the screen. The game runs at the same speed with any number. Not saved: call it in on_start with the player's choice. The editor and run keep their own pace."),
    f("Light and look", "max_fps", &[], "number", "The limit asked for with set_max_fps; 0 = the engine's own."),
    f("Light and look", "fps", &[], "number", "Frames per second being drawn now, measured twice per second (in run it is always 60)."),
    f("Light and look", "render_scale", &[], "number", "Part of the screen's resolution the 3D is drawn at now, up to 1 = full. With render_scale_min on the camera it changes by itself."),
    f("Light and look", "add_decal", &["image", "x", "y", "z"], "", "Projects an image down onto what is under the point (ground, models, terrain relief): tire mark, footprint, stain, scorch. Past the maximum of the same image (50), the oldest one fades out in 1 s."),
    f("Light and look", "add_decal", &["image", "x", "y", "z", "options"], "", "Like add_decal(image, x, y, z), with #{size: 2 or [width, reach, length], angle: degrees around Y, color: \"#rrggbb\", opacity: 0 to 1, max: per image}."),
    f("Light and look", "clear_decals", &[], "", "Removes the decals made by scripts (the decal components of the scene stay). A new round of the scene also clears them."),
    f("Bring to life", "go_path", &["id", "points"], "", "Any object follows the path [[x, y, z], ...]: a car drives, a character (nav_agent) walks around walls, and the rest (bird, drone, fish, platform, ball) flies or glides in smooth curves, facing where it goes. Last point equal to the first = loops forever; otherwise it stops at the end and gets on_arrive(). Asking again does not restart. stop(id) stops it."),
    f("Bring to life", "go_path", &["id", "points", "speed"], "", "The same, with speed in meters per second."),
    f("Bring to life", "chase", &["id", "id2"], "", "Chases the other object, each in its own way: a car drives and follows the trail behind buildings, a character walks around obstacles, a bird or drone flies. on_arrive() comes every time it catches up. Lasts until stop(id)."),
    f("Bring to life", "chase", &["id", "id2", "meters"], "", "The same, with the distance it keeps (0 = touches). Without it: car 7, character its stop_distance, the rest 1.5."),
    f("Bring to life", "chase", &["id", "id2", "meters", "speed"], "", "The same, with top speed in meters per second."),
    f("Bring to life", "flee", &["id", "id2"], "", "Runs away from the other object along the clearest way, without hitting walls; a bird climbs a little. At 25 meters away it rests (a car does not stop), and flees again if the other comes close."),
    f("Bring to life", "flee", &["id", "id2", "speed"], "", "The same, with top speed in meters per second."),
    f("Bring to life", "wander", &["id", "meters"], "", "Roams on its own, without stopping, up to this distance from where it was: a person walks and rests, a car drives, a bird glides in curves. Brings the background of the scene to life. Lasts until stop(id)."),
    f("Bring to life", "wander", &["id", "meters", "speed"], "", "The same, with speed in meters per second."),
    f("Path network", "roam", &["id", "graph"], "", "The object moves nonstop through the network (an object with path_graph), picking at random at each point. It keeps distance from whoever is ahead, waits its turn at crossings and goes around what is standing still; stuck for 3 seconds, its script gets on_blocked(id). A person walks, a vehicle drives, the rest glides. Lasts until stop(id)."),
    f("Path network", "roam", &["id", "graph", "speed"], "", "The same, with speed in meters per second."),
    f("Path network", "travel", &["id", "graph", "point"], "", "Goes through the network, by the fastest route, to the point: its number or a place [x, y, z] (the nearest point). At the end it gets on_arrive(); with no link to it, on_no_path()."),
    f("Path network", "travel", &["id", "graph", "point", "speed"], "", "The same, with speed in meters per second."),
    f("Path network", "hold_path", &["graph", "from", "to", "still"], "", "true: whoever goes from point `from` to point `to` waits at the end of this link (traffic light, gate, barrier). false: lets them go."),
    f("Path network", "find_path", &["graph", "from", "to"], "list of numbers", "Points of the fastest route between two points; [] = none."),
    f("Path network", "path_point", &["graph", "point"], "#{x, y, z}", "Where the point is in the world."),
    f("Path network", "nearest_path_point", &["graph", "place"], "number", "Point of the network nearest to [x, y, z] or position(id)."),
    f("Path network", "path_links", &["graph", "point"], "list of numbers", "Which points you can go to straight from this one."),
    f("Path network", "set_crowd", &["id", "amount"], "", "Changes how many the crowd keeps nearby; 0 empties it little by little, out of view."),
    f("Pathfinding", "go_to", &["id", "x", "y", "z"], "", "Goes to this point: with nav_agent it walks around walls; a car drives; the rest flies or glides. At the end, the object's script gets on_arrive() or on_no_path(). Asking again does not restart: it can stay in on_update."),
    f("Pathfinding", "go_to", &["id", "x", "y", "z", "speed"], "", "The same, with another speed in meters per second."),
    f("Pathfinding", "follow", &["id", "id2"], "", "Chases another object around walls, until stop(id) (the same as chase). on_arrive() comes every time it catches up."),
    f("Pathfinding", "follow", &["id", "id2", "speed"], "", "The same, with another speed."),
    f("Pathfinding", "going", &["id"], "true or false", "It is carrying out a move request (go_to, go_path, follow, chase, flee, wander, drive_to or drive_path); false after arriving, with no path, or stopped."),
    f("Timers", "after", &["seconds", "function"], "", "Calls a function of this script with no parameters once, after this time: after(2, \"explode\"). Each call schedules one more."),
    f("Timers", "every", &["seconds", "function"], "", "Calls the function of this script again and again. Asking the same again does not reset the count."),
    f("Timers", "cancel", &["function"], "", "Cancels after and every for this function on this object."),
    f("Physics", "velocity", &["id"], "#{x, y, z}", "Velocity in meters per second."),
    f("Physics", "set_velocity", XYZ, "", "Sets the velocity of a dynamic or kinematic body. force and force_at of the same step still count, before or after it (an impulse is instant: set_velocity after it replaces it)."),
    f("Physics", "angular_velocity", &["id"], "#{x, y, z}", "Spin in degrees per second, on the world axes."),
    f("Physics", "set_angular_velocity", XYZ, "", "Sets the spin once, in degrees per second on the world axes; then physics carries on (collisions, damping). The same as set_spin. force_at of the same step still counts. From Unity's rad/s: multiply by 57.3."),
    f("Physics", "impulse", XYZ, "", "Instant push; heavier bodies change less."),
    f("Physics", "impulse_at", &["id", "point", "force"], "", "Push at a point in the world, which also makes it spin: impulse_at(id, position(\"wheel\"), [0, 300, 0]). point and force are [x, y, z]."),
    f("Physics", "force", XYZ, "", "Continuous force in newtons (wind, rocket, magnet, boost): call it in on_update while it lasts."),
    f("Physics", "force_at", &["id", "point", "force"], "", "The same, at a point in the world: force_at(id, world_position(\"wheel\"), [0, 3000, 0])."),
    f("Physics", "set_physics", &["id", "on"], "", "Turns off (false) or on (true) the object's body and collider: so it can be carried, ride a vehicle or sit. When turned on, it starts still where it is."),
    f("Physics", "ragdoll", &["id", "on"], "", "Ragdoll on (true): the animation stops and the character falls with the pose and speed it had. Off (false): stands up where the pelvis fell and blends back to the animation (ragdoll component, blend seconds)."),
    f("Physics", "ragdoll_hit", &["id", "part", "x", "y", "z"], "", "Pushes one part of the ragdoll with an impulse in N·s (70 kg person: 200 is a strong punch). Part: pelvis, chest, head, upper_arm_left, forearm_left, upper_arm_right, forearm_right, thigh_left, shin_left, thigh_right, shin_right, or a bone name. Turns the ragdoll on."),
    f("Physics", "is_ragdoll", &["id"], "bool", "true while the character is a ragdoll (fallen, physics on)."),
    f("Physics", "set_cloth_wind", &["id", "x", "y", "z"], "", "Wind on this cloth, in m/s in the world (replaces the component's wind). 0, 0, 0 = no wind."),
    f("Physics", "cloth_pin", &["id", "on"], "", "Holds (true) or lets go (false) the cloth's fixed points: a flag torn from the pole, a cape that falls."),
    f("Physics", "set_spin", XYZ, "", "Spin in degrees per second, the same as set_angular_velocity: a kinematic body keeps turning; a dynamic one then follows physics (collisions, damping)."),
    f("Physics", "grounded", &["id"], "true or false", "There is ground right below (only objects with a script and a body)."),
    f("Vehicle", "drive", &["id", "throttle", "steering", "brake"], "", "Controls a car (vehicle): throttle -1 to 1 (negative = reverse), steering -1 to 1 (positive = right), brake 0 to 1. Lasts until the next call."),
    f("Vehicle", "drive_to", &["id", "point"], "", "The car drives itself to the point ([x, y, z] or position(id)), going around what is ahead, and brakes on arrival: its script gets on_arrive(). Works for AI cars and for the player's car in a video or test. drive() or stop() take the driver out."),
    f("Vehicle", "drive_to", &["id", "point", "speed"], "", "The same, with top speed in meters per second."),
    f("Vehicle", "drive_path", &["id", "points"], "", "Like go_path: the car follows the path [[x, y, z], ...], brakes before turns and takes them with real steering. It only avoids what moves."),
    f("Vehicle", "drive_path", &["id", "points", "speed"], "", "The same, with top speed in meters per second."),
    f("Vehicle", "speed", &["id"], "number", "Meters per second toward the object's front; negative = in reverse."),
    f("Vehicle", "set_wheel", &["id", "wheel", "options"], "", "Changes the wheel while the game runs: #{radius: 0.4, width: 1.2, camber: -8, offset: 0.05, pressure: 0, grip: 0.7, brake: 1, suspension_hz: 3, suspension_damping: 0.6, suspension_travel: 0.3, drive: true, steer: true, steer_angle: -8, model: \"models/wheel2.glb\"}. roda: \"all\", \"front\", \"rear\", \"left\", \"right\" or its id. radius in meters; width and grip as multipliers; camber in degrees (negative = top tilted in); offset pushes it out; pressure: 1 = full, 0 = flat; brake: this wheel's own brake, from 0 to 1. Each call changes only what it brings."),
    f("Vehicle", "set_vehicle", &["id", "options"], "", "Changes the vehicle while the game runs, with the vehicle fields: #{engine_force: 14000, max_speed: 45, grip: 2, slide_grip: 0.5, stability: 35, suspension_hz: 3}. Each call changes only what it brings. Good for boost, parts, wet track, damage."),
    f("Vehicle", "vehicle_info", &["id"], "#{rpm, gear, slip, wheels, pressure, throttle}", "Engine RPM, gear (0 = stopped, -1 = reverse), slip (degrees it moves sideways), wheels on the ground, pressure of the flattest tire and throttle."),
    f("Vehicle", "wheel_info", &["id", "wheel"], "#{on_ground, ground, load, skid, spin, radius, grip, x, y, z}", "What the wheel feels (the first one, if the name fits several): whether it touches the ground and on which object, load in newtons, skid from 0 (grips) to 1 (at the limit, slides), turns per second, radius, grip and the contact point. Good for sound and tire marks, ice, mud and dirt."),
    f("Vehicle", "set_ride_height", &["id", "meters"], "", "Raises (positive) or lowers (negative) the car."),
    f("Appearance", "set_material", &["id", "part", "map"], "", "Changes the material of a model part, by the node or material name in the .glb (\"*\" = all; on a simple shape, \"*\"): #{color: \"#ff0000\", metallic: 0.5, roughness: 0.4, clearcoat: 1.0, clearcoat_roughness: 0.05, emissive: 2.0, emissive_color: \"#ffffff\", opacity: 0.4, texture: \"images/x.png\", unlit: false}. Only the given fields change; it switches at once, without reloading."),
    f("Appearance", "reset_material", &["id", "part"], "", "Puts the part (or \"*\") back to the model's original material."),
    f("Appearance", "set_shader_param", &["id", "name", "value"], "", "Changes a parameter of the object's shader (a // @param line in the .wgsl): number, color \"#rrggbb\", list [x, y, z] or image path (texture parameter); position(id) works too. It only writes the value, so it can run every frame."),
    f("Joints", "attach", &["id", "id2"], "", "Attaches an object with joint to another, where both are now (tow, hook, ride)."),
    f("Joints", "attach", &["id", "id2", "options"], "", "Creates the joint on the spot, with the joint fields: attach(\"door\", \"wall\", #{kind: \"hinge\", anchor: [-0.5, 0, 0], axis: [0, 1, 0], min: 0, max: 100, motor_speed: 60, motor_force: 200}). kind: fixed (glued, the default), hinge, slider, rope, spring or ball. id2 \"\" = attaches to the world. Both need a rigidbody."),
    f("Joints", "detach", &["id"], "", "Releases the object's joint: cuts the rope, unhooks the tow."),
    f("Joints", "set_motor", &["id", "speed"], "", "Moves the joint: degrees per second on a hinge, meters per second on a slider. 0 holds it still."),
    f("Joints", "split_part", &["id", "part"], "new id", "Turns a model part (a node of the .glb: door, lid, propeller) into an object, where it is now. Returns its id (\"car/door\"), which accepts everything an object accepts."),
    f("Joints", "split_part", &["id", "part", "components"], "new id", "The same, already with components: split_part(\"chest\", \"lid\", #{rigidbody: #{kind: \"dynamic\", mass: 5}, collider: #{}, joint: #{kind: \"hinge\", to: \"chest\", axis: [1, 0, 0]}}). With an empty collider, the collision comes from the part's shape."),
    f("Search", "exists", &["id"], "true or false", "The object exists in the scene."),
    f("Search", "has_tag", &["id", "tag"], "true or false", "The object has this tag."),
    f("Search", "find_tag", &["tag"], "list of ids", "All objects with this tag."),
    f("Search", "distance", &["id", "id2"], "number", "Meters between two objects."),
    f("Search", "nearby", &["id", "meters"], "list of ids", "Objects within this distance, nearest first, not counting itself."),
    f("Search", "raycast", &["id", "x", "y", "z", "meters"], "#{hit, id, distance, x, y, z, normal}", "Ray from the object's center in direction x, y, z: tells the first collider on the way. Does not count itself, its children or sensors. Nothing hit: hit = false."),
    f("Search", "raycast_from", &["x", "y", "z", "dx", "dy", "dz", "meters"], "#{hit, id, distance, x, y, z, normal}", "The same, from a point in the world."),
    f("Search", "raycast", &["id", "x", "y", "z", "meters", "options"], "#{hit, id, distance, x, y, z, normal}", "With #{layers: [\"curb\", \"default\"]}: only colliders of these layers (collider.layer; no layer = \"default\")."),
    f("Search", "raycast_from", &["x", "y", "z", "dx", "dy", "dz", "meters", "options"], "#{hit, id, distance, x, y, z, normal}", "The same, from a point, only these layers: raycast_from(x, y, z, 0, -1, 0, 1, #{layers: [\"curb\"]})."),
    f("Search", "sees", &["id", "id2"], "true or false", "There is no collider between the centers of the two."),
    f("Create", "create", &["template", "x", "y", "z"], "new id", "Creates a copy of a prefab (prefabs/<name>.prefab.json) or, when there is no prefab with that name, of a template in the scene (object with active: false), with its children. Children of the copy are \"<id>/<child>\"."),
    f("Create", "destroy", &["id"], "", "Removes the object and its children."),
    f("Object", "take", &["template", "x", "y", "z"], "id", "Like create, but reuses an object handed back with give_back, with no cost to build another. For what appears and disappears all the time: projectile, enemy, coin. Its script starts over (on_start); color, scale and transparency changed by the script stay."),
    f("Object", "give_back", &["id"], "", "Keeps the object made with take or create for the next take: it leaves the scene and stops costing, without being destroyed."),
    f("Appearance", "set_text", &["id", "value"], "", "Changes the text of a text or button."),
    f("Appearance", "set_text", &["id", "key", "values"], "", "Screen text with a key and values, which changes along with the language: set_text(\"score\", \"@points\", #{n: 5})."),
    f("Appearance", "set_color", &["id", "color"], "", "Changes the color (#rrggbb) of a mesh, sprite, light, text or screen item: the words of a button, the tint of an image, the full part of a bar, the background of a panel, a list, a text field or tabs. It stays over the style until set_style."),
    f("Appearance", "set_bar", &["id", "value"], "", "Fills a bar from 0 to 1."),
    f("Screen", "set_list", &["id", "items"], "", "Fills a list: one item of the template for each element, for example [#{name: \"Sword\", price: 30}]. In the template, \"{name}\" shows the name field and \"{index}\" the row number."),
    f("Screen", "list_tapped", &["id"], "number", "List item tapped in this step (0 and up), or -1. A button inside the item also counts in just_pressed(action)."),
    f("Screen", "scroll_to", &["id", "index"], "", "Scrolls the list to this item."),
    f("Screen", "field_text", &["id"], "text", "What is written in the text_field."),
    f("Screen", "set_field_text", &["id", "text"], "", "Changes the text of the text_field (cut at max_length)."),
    f("Screen", "field_done", &["id"], "true or false", "The player confirmed the text_field (Enter) in this step."),
    f("Screen", "tab", &["id"], "number", "Open tab of the tabs, from 0 up."),
    f("Screen", "set_tab", &["id", "index"], "", "Opens this tab: shows its page and hides the others."),
    f("Screen", "set_size", &["id", "w", "h"], "", "Changes the size of the screen item, in points like its size field: panel, image, button and bar (also list and text; a text gets a box of that width and breaks lines in it). For tags that grow with the text and bars that grow with the value. Children of a panel count from the new size."),
    f("Screen", "set_image", &["id", "path"], "", "Swaps the picture of the object's image item at runtime: set_image(\"wheel\", \"images/wheel_red.png\"). Size, slice and tint stay. Inside a list, put \"{field}\" in the template path instead."),
    f("Screen", "set_rotation", &["id", "degrees"], "", "Turns the screen item (panel, image, button or text) around its center, in degrees; positive = counter-clockwise, like Unity. Children of a panel turn with it and touch follows the turned shape. For a steering wheel or a dial."),
    f("Screen", "ui_to", &["id", "options", "seconds"], "", "Animates the object's screen items (with the children of a panel) in real time, even with the game paused: #{offset: [0, -40], alpha: 0, scale: 1.2, size: [200, 48], rotation: 90}. To slide, appear, grow, resize and turn. At the end it calls on_tween_end(\"ui\")."),
    f("Screen", "ui_to", &["id", "options", "seconds", "curve"], "", "The same, with a curve (back, bounce, elastic...)."),
    f("Appearance", "set_part", &["id", "part", "options"], "", "Moves a part of the model, by its name in the .glb (door, lid, turret): #{rotation: [0, 65, 0], position: [0, 0.2, 0], scale: 1, visible: true, secs: 0.4}. Counts from the pose in the file: rotation [0, 0, 0] puts it back."),
    f("Object", "set_parent", &["id", "id2"], "", "Puts the object inside another, without moving it: it then moves along with it. \"\" releases it. With a body, call set_physics(id, false) first."),
    f("Appearance", "set_model", &["id", "file"], "", "Swaps the object's 3D model for another .glb of the project, while the game runs (wheel, car, outfit). Asking for the same one does not reload."),
    f("Appearance", "set_visible", &["id", "visible"], "", "Shows (true) or hides (false) the object, with its children and their screen: on a panel, opens and closes the whole screen."),
    f("Appearance", "set_style", &["id", "style"], "", "Changes the style of the object's screen item (styles/<name>.style.json of the project or the library: button_primary, panel, card, bar, badge...). What is inside of a panel, an image or a list keeps its own style. The screen is not rebuilt."),
    f("Appearance", "set_theme", &["theme"], "", "Changes the screens' theme (styles/<name>.theme.json, like light or dark): every style that uses $color changes at once."),
    f("Appearance", "set_enabled", &["id", "on"], "", "Turns the button on (true) or off (false): off, it does not respond to touch and uses the style's disabled look."),
    f("Appearance", "emit", &["id", "n"], "", "Releases n particles from the object (up to 500)."),
    f("Appearance", "emit", &["id", "style"], "", "Releases a ready-made effect once where the object is: fire, smoke, sparks, dust, rain, explosion or water. The object does not need particles."),
    f("Appearance", "set_emitter", &["id", "style"], "", "Swaps the object's particles for a ready-made style; the ones already out finish."),
    f("Appearance", "emitter_on", &["id", "on"], "", "Turns the object's continuous particle output on (true) or off (false)."),
    f("Appearance", "particle_count", &["id"], "number", "How many of the object's particles are alive now (its own and those from emit(id, style))."),
    f("Appearance", "set_wind", &["x", "y", "z"], "", "Scene wind in meters per second: carries smoke, leaves, snow and rain. set_wind(0, 0, 0) stops it."),
    f("Appearance", "set_trail", &["id", "on"], "", "Turns the object's trail on (true) or off (false)."),
    f("Animation", "play_animation", &["id", "animation"], "", "Plays an animation of the model or sprite in a loop, with 0.2 s of blending. Asking again does not restart: it can stay in on_update. With an animator, goes to the first layer's state of that name."),
    f("Animation", "play_animation", &["id", "animation", "seconds"], "", "The same, with another blend time between poses (model only)."),
    f("Animation", "play_once", &["id", "animation"], "", "Plays once and stops on the last pose. At the end, the object's script gets on_animation_end(animation)."),
    f("Animation", "play_once", &["id", "animation", "seconds"], "", "The same, with another blend time."),
    f("Animation", "set_animation_speed", &["id", "value"], "", "Animation speed: 1 = normal, 2 = twice as fast, 0 = stopped."),
    f("Animation", "animation", &["id"], "text", "Name of the current animation, or empty."),
    f("Animation", "set_animation_set", &["id", "name"], "", "Swaps the model's animation set (animation_sets) by name: the animation playing switches at once to the new set's version, with 0.2 s of blending. \"\" goes back to the model's own animations."),
    f("Animation", "set_ik", &["id", "bone", "options"], "", "Changes an ik chain (by its tip bone) while the game runs: #{target: \"lever\", weight: 0.5, offset: [0, 0.1, 0]}. target \"\" = steps on the ground; weight from 0 (animation only) to 1 (tip on the target). Only the given fields change."),
    f("Animation", "set_spring", &["id", "bone", "options"], "", "Changes a chain of spring_bones (by its first bone; \"*\" = all of them) while the game runs: #{stiffness: 0.2, damping: 0.5, gravity: 1, wind: 1, max_angle: 60, push: [0, 3, 0]}. push gives the chain a speed in m/s, like a hit. Only the given fields change."),
    f("Animation", "set_param", &["id", "name", "value"], "", "Changes a parameter of the object's animator (a number, or true/false): the transitions and blend trees read it on the next step. Can stay in on_update."),
    f("Animation", "set_trigger", &["id", "name"], "", "Turns on a trigger of the animator (like jump): the first transition that uses it fires and turns it off."),
    f("Animation", "state", &["id"], "text", "Current state of the animator's first layer, like \"run\"."),
    f("Animation", "set_layer_weight", &["id", "layer", "weight"], "", "How much an animator layer covers the ones before it, from 0 to 1 (layer by name or number). 0 turns it off."),
    f("Animation", "set_blend_shape", &["id", "name", "weight"], "", "Weight of a blend shape (morph target of the .glb, like smile or blink) from 0 to 1. An animation that moves the same shape wins."),
    f("Animation", "set_flip", &["id", "x", "y"], "", "Mirrors the sprite: x horizontally, y vertically (true or false)."),
    f("Terrain", "terrain_height", &["id", "x", "z"], "number", "Height of the terrain ground at this point in the world, in meters: to put something on top of it or to know if a point is high up."),
    f("Tile map", "tile", &["id", "column", "row"], "number", "Which tile is in this cell of the tilemap: 0 and up, or -1 if empty. Column 0 is the leftmost; row 0, the top one."),
    f("Tile map", "tile_at", &["id", "x", "y"], "#{column, row, tile}", "The tilemap cell under this point in the world."),
    f("Tile map", "tile_center", &["id", "column", "row"], "#{x, y, z}", "The center of this cell in the world: to create a coin or release particles there."),
    f("Tile map", "set_tile", &["id", "column", "row", "tile"], "", "Changes the tile in the cell; -1 erases. Drawing and collision change together."),
    f("Sound", "play_sound", &["file"], "number", "Plays a sound effect (.ogg or .wav). Returns this sound's number, for set_sound, stop_sound and sound_info."),
    f("Sound", "play_sound", &["file", "volume"], "number", "Plays a sound effect with volume from 0 to 1."),
    f("Sound", "play_sound", &["file", "options"], "number", "The same, with #{volume: 1, pitch: 1.2, looped: true, channel: \"voice\", secs: 0.5, start: 2, at: \"campfire\", near: 2, far: 30, falloff: 1, far_muffle: 0.7, muffle: 0, bpm: 120, doppler: 1, reverb: 1}: pitch 2 = one octave up; secs = rises from silence; at = object it follows or a point [x, y, z], and the sound fades until it is gone at far meters (without it, 40); doppler = the pitch rises while it comes closer and drops while it goes away (0 = never, 1 = as in real life); reverb = how much of it echoes in a reverb_zone (0 to 1; with at, 1)."),
    f("Sound", "set_sound", &["sound", "options"], "", "Changes a sound that is playing, without a click: #{volume: 0.5, pitch: 1.3, muffle: 0.6, paused: false, secs: 0.2}. som is the number from play_sound or the id of an object with audio. It can stay in on_update: mixing engine loops, wind by speed, voice under water (muffle)."),
    f("Sound", "stop_sound", &["sound"], "", "Stops the sound, without a click."),
    f("Sound", "stop_sound", &["sound", "seconds"], "", "Fades down to a stop, in this time."),
    f("Sound", "sound_info", &["sound"], "#{file, playing, position, length, volume, pitch, level, beat, beat_phase, doppler}", "Sound state: the second it is at, level = its strength now (0 to 1, before volume) and the beat by bpm (beat counts from the start of the file; beat_phase goes from 0 to 1 between one beat and the next). length 0 = streamed, with no known duration. doppler = the pitch the Doppler gives it now (1 = none)."),
    f("Sound", "play_music", &["file"], "", "Plays the music in a loop, replacing whatever is playing over 1 second. Keeps playing when the scene changes. Asking for the same one again does not restart."),
    f("Sound", "play_music", &["file", "seconds"], "", "The same, with the crossfade time: one goes down while the other goes up."),
    f("Sound", "play_music", &["file", "options"], "", "The same, with #{secs: 2, volume: 0.8, bpm: 120, start: 0, looped: true, pitch: 1, muffle: 0}."),
    f("Sound", "stop_music", &[], "", "Fades the music down to a stop, in 1 second."),
    f("Sound", "stop_music", &["seconds"], "", "The same, in this time."),
    f("Sound", "music_info", &[], "#{file, playing, position, length, volume, pitch, level, beat, beat_phase}", "The same as sound_info, for the music that is playing; empty file = none."),
    f("Sound", "channel_volume", &["channel"], "number", "Channel volume, from 0 to 1: effects, music, voice, master (everything) or a name of your own, used in channel."),
    f("Sound", "channel_volume", &["channel", "volume"], "", "Changes the channel volume, also for what is already playing, and saves it for the next time the game opens. For the options menu."),
    f("Sound", "channel_volume", &["channel", "volume", "seconds"], "", "Changes it little by little and does not save: lowering the music while someone talks."),
    f("Sound", "sound_volume", &["volume"], "", "The same as channel_volume(\"effects\", volume): all effects, except music."),
    f("Sound", "sound_volume", &[], "number", "Current effects volume, from 0 to 1."),
    f("Sound", "music_volume", &["volume"], "", "The same as channel_volume(\"music\", volume)."),
    f("Sound", "music_volume", &[], "number", "Current music volume, from 0 to 1."),
    f("Sound", "pause_sounds", &["still"], "", "true: all sounds and the music stop where they are (pause menu). false: they go on."),
    f("Controls", "axis", &["action"], "#{x, y}", "Joystick: x and y from -1 to 1, positive y = up."),
    f("Controls", "pressed", &["action"], "true or false", "The button is held down."),
    f("Controls", "just_pressed", &["action"], "true or false", "The button was pressed in this step."),
    f("Controls", "touch", &[], "#{x, y, down}", "Free finger on the screen; x and y from 0 to 1."),
    f("Controls", "pinch", &[], "#{scale, dx, dy, active}", "Two-finger pinch since the last frame: scale > 1 = fingers apart (zoom in), < 1 = together, 1 = none; dx, dy = how the fingers' middle moved, 0 to 1 of the screen like touch(); active = two fingers down. On the computer: the mouse wheel (not over a list) and the trackpad pinch. Zoom: dist = dist / pinch().scale."),
    f("Controls", "screen_size", &[], "#{w, h, aspect, safe, pixels_w, pixels_h}", "Screen size: w and h in points (the unit of screen items), aspect = w / h, safe = [left, top, right, bottom], the points at each side that the notch and the system bar may cover, estimated from the shape of the screen (the anchors of screen items already skip them), pixels_w and pixels_h in real pixels. A finger move by the screen height, like many camera scripts: touch() x is a fraction of the width, so dx * aspect."),
    f("Data", "get_var", &["name"], "value", "Global game value, kept between scenes. No value: ()."),
    f("Data", "get_var", &["name", "default"], "value", "Global game value, or the default if it does not exist."),
    f("Data", "set_var", &["name", "value"], "", "Stores a global game value."),
    f("Languages", "t", &["key"], "text", "Text of the key in the current language, from languages/<language>.json. Missing in that language: uses the base language. Missing in all: \"[key]\"."),
    f("Languages", "t", &["key", "values"], "text", "The same, replacing {name} with the values: t(\"level.n\", #{n: 3}) with \"level.n\": \"Level {n}\"."),
    f("Languages", "language", &[], "text", "Current language, like \"pt\" or \"en\"."),
    f("Languages", "languages", &[], "list", "Languages the game has (the files in the languages folder)."),
    f("Languages", "set_language", &["language"], "", "Changes the game language at once; the choice is saved on the device. Texts with @key change by themselves."),
    f("Data", "save", &["name", "value"], "", "Saves progress on the device (it stays after the app closes)."),
    f("Data", "load", &["name", "default"], "value", "Reads saved progress, or the default."),
    f("Data", "app_file_exists", &["name"], "true or false", "A file in the app's own data folder exists, like one left by an older version of the app (another engine) with the same store id. On the computer and in run: the project's .forja/app_files/ folder."),
    f("Data", "read_app_file", &["name"], "text or ()", "Text of a file in the app's own data folder (Android: files and the app's external files folder; iPhone: Documents). No file: (). Only names inside that folder: no .. and no / at the start."),
    f("Data", "delete_app_file", &["name"], "true or false", "Deletes that file after you moved what you need into save(). true if there was one. The game's own progress cannot be deleted."),
    f("Data", "parse_json", &["text"], "map, list or ()", "Turns JSON text into a map or list. Invalid JSON: ()."),
    f("Scene", "load_scene", &["scene"], "", "Changes scene at the end of the step."),
    f("Utilities", "time", &[], "number", "Seconds since the scene started."),
    f("Utilities", "random", &["min", "max"], "number", "Random number between min and max; repeatable with the same seed."),
    f("Utilities", "log", &["value"], "", "Writes to the console."),
    f("Network", "http_get", &["url"], "request number", "Fetches an https:// address without freezing the game. The answer arrives in on_http(request, status, body); a JSON body becomes a map or list."),
    f("Network", "http_get", &["url", "headers"], "request number", "Like http_get(url), with headers: #{\"Authorization\": \"Bearer ...\"}."),
    f("Network", "http_post", &["url", "body"], "request number", "Sends data: a map or list goes as JSON, text goes as text. The answer arrives in on_http."),
    f("Network", "http_post", &["url", "body", "headers"], "request number", "Like http_post(url, body), with headers."),
    f("Network", "http_put", &["url", "body"], "request number", "Like http_post, with PUT: replaces what is at the address (a save in the cloud). The answer arrives in on_http."),
    f("Network", "http_put", &["url", "body", "headers"], "request number", "Like http_put(url, body), with headers."),
    f("Network", "http_patch", &["url", "body"], "request number", "Like http_post, with PATCH: changes only the fields you send. The answer arrives in on_http."),
    f("Network", "http_patch", &["url", "body", "headers"], "request number", "Like http_patch(url, body), with headers."),
    f("Network", "http_delete", &["url"], "request number", "Erases what is at the address (DELETE, no body). The answer arrives in on_http."),
    f("Network", "http_delete", &["url", "headers"], "request number", "Like http_delete(url), with headers."),
    f("Network", "ws_connect", &["url"], "connection number", "Opens a WebSocket (wss:// or ws://). Tells you in on_ws(connection, \"open\", ()) and reconnects by itself if it drops. Up to 4 open; closes when the scene changes."),
    f("Network", "ws_send", &["connection", "value"], "", "Sends text, a map or list (becomes JSON) or a blob (bytes, for a car position). While reconnecting, it keeps up to 256 messages."),
    f("Network", "ws_close", &["connection"], "true or false", "Closes the connection for good; on_ws gets \"closed\"."),
    f("Network", "ws_connected", &["connection"], "true or false", "Whether the connection is open now."),
    f("Multiplayer", "net_join", &["url", "room"], "", "Joins a room on a multiplayer server (ws:// or wss://, protocol in docs/MULTIPLAYER.md; `forja room-server` runs one). on_net(\"joined\", #{me, host, peers}) comes when it is in. Reconnects by itself; changing scene leaves the room."),
    f("Multiplayer", "net_join", &["url", "room", "name"], "", "The same, with the player's name, which the others see in net_peers()."),
    f("Multiplayer", "net_create", &["url", "room"], "", "Like net_join, but only if the room does not exist yet; otherwise on_net(\"error\", ...)."),
    f("Multiplayer", "net_create", &["url", "room", "name"], "", "The same, with the player's name."),
    f("Multiplayer", "net_rooms", &["url"], "", "Asks the server for its rooms: on_net(\"rooms\", [#{room, players: [#{id, name}]}]). Works before joining."),
    f("Multiplayer", "net_leave", &[], "", "Leaves the room. Shared objects go back to being normal objects."),
    f("Multiplayer", "net_joined", &[], "true or false", "Already in a room (after on_net \"joined\")."),
    f("Multiplayer", "net_me", &[], "text", "This player's id in the room (\"p3\"), or \"\" outside a room."),
    f("Multiplayer", "net_is_host", &[], "true or false", "This player is the room host: the oldest one, who owns the scene objects with net_sync. When the host leaves, the next one takes over."),
    f("Multiplayer", "net_peers", &[], "list of #{id, name}", "Everyone in the room, this player included, in the order they came in."),
    f("Multiplayer", "net_send", &["value"], "", "Sends text, a number, a map or a list to everyone else in the room: they get on_net(\"message\", #{from, data})."),
    f("Multiplayer", "net_send_to", &["player", "value"], "", "The same, to one player (id from net_peers)."),
    f("Multiplayer", "net_spawn", &["template", "x", "y", "z"], "new id", "Like create, and the copy also appears for everyone in the room, owned by this player (its character, a projectile). destroy removes it for everyone. Leaving the room removes it for the others."),
    f("Multiplayer", "net_take", &["id"], "", "Asks to own a shared object (net_sync with transfer): it is ours at once (no wait) and the others get on_net(\"owner\", #{id, owner}). If the server gives it to someone else, it follows them."),
    f("Multiplayer", "net_owner", &["id"], "player id", "Who moves this shared object now."),
    f("Multiplayer", "net_mine", &["id"], "true or false", "This player moves the object: use it in on_update before reading the controls or moving it. Outside a room it is always true, so the same script works alone."),
    f("Multiplayer", "net_set", &["key", "value"], "", "Changes a room value (score, round, who has the flag). The server keeps it and tells everyone: on_net(\"var\", #{key, value, by})."),
    f("Multiplayer", "net_add", &["key", "n"], "", "Adds n to a room value on the server: two players adding at the same time both count, so a shared counter is the same for all."),
    f("Multiplayer", "net_get", &["key"], "value", "A room value, or () if nobody set it."),
    f("Multiplayer", "net_correct", &["id", "x", "y", "z"], "", "Host only: puts an object back where it should be (respawn, out of bounds). Its owner slides it there in 0.2 s, with no jump."),
    f("Multiplayer", "net_simulate", &["delay_ms", "loss"], "", "Bad network on purpose, for testing: milliseconds added each way and the share of position updates lost (0 to 1). Also FORJA_NET_DELAY and FORJA_NET_LOSS."),
    f("Multiplayer", "net_ping", &[], "number", "Round trip to the server in milliseconds (0 before the first measure)."),
    f("Phone", "vibrate", &["strength"], "", "Vibrates the device: \"light\", \"medium\" or \"strong\" (tap, hit, explosion). Respects set_vibration. On the computer and in run it becomes a line in the Console."),
    f("Phone", "vibrate", &["strength", "seconds"], "", "The same, with strength from 0 to 1 and duration (up to 1 second)."),
    f("Phone", "set_vibration", &["on"], "", "Turns the game's vibration on (true) or off (false), for a menu option; the choice is saved on the device."),
    f("Phone", "vibration", &[], "true or false", "Whether the game's vibration is on."),
    f("Phone", "save_image", &["file"], "request number", "Saves an image to the device's gallery: the path screenshot() returned or a project image (images/x.png). The answer arrives in on_native(request, \"save_image\", #{ok, error})."),
    f("Phone", "share", &["text"], "request number", "Opens the device's share window with the text. The answer arrives in on_native(request, \"share\", #{ok})."),
    f("Phone", "share", &["text", "file"], "request number", "The same, with an image (the path from screenshot() or images/x.png)."),
    f("Phone", "open_url", &["url"], "request number", "Opens a web page or an e-mail outside the game: \"https://example.com/privacy\", \"mailto:help@example.com\". Only http, https and mailto. The answer arrives in on_native(request, \"open_url\", #{ok, error}). In the editor and in run it only becomes a line in the Console."),
    f("Phone", "copy_text", &["text"], "request number", "Copies a text (an invite code, a player name) for the person to paste in another app. The answer arrives in on_native(request, \"copy_text\", #{ok, error}). In the editor and in run it only becomes a line in the Console."),
    f("Phone", "open_settings", &[], "request number", "Opens this game's page in the phone's settings, where the player changes a permission after a no (notifications). Returns the request number; the answer comes in on_native. In the editor and in run, a line in the Console."),
    f("Phone", "native", &["name", "data"], "request number", "Calls a native phone service by name, with a data map. The answer arrives in on_native(request, name, answer). On the computer and in run the answer is simulated (bot_native)."),
    f("Phone services", "track", &["name"], "", "Analytics event, like level_complete (snake_case, up to 40 letters). On the computer it becomes a line in the Console."),
    f("Phone services", "track", &["name", "data"], "", "The same, with a data map: track(\"purchase\", #{item: \"sword\", price: 10})."),
    f("Phone services", "crash_log", &["text"], "", "Text sent with the next crash (what the person was doing before)."),
    f("Phone services", "crash_key", &["key", "value"], "", "Value sent with the next crash, like the current level."),
    f("Phone services", "remote", &["key", "default"], "number, text or true/false", "Remote config value. Offline or before it arrives: services.remote_defaults in forja.json, or the default. It asks the server only the first time."),
    f("Phone services", "ad_ready", &["kind"], "true or false", "Whether an ad is ready: \"banner\", \"interstitial\" or \"rewarded\". The first question already starts loading."),
    f("Phone services", "show_ad", &["kind"], "", "Shows an ad. The result arrives in on_ad(kind, result). The privacy consent shows up before the game's first ad."),
    f("Phone services", "hide_banner", &[], "", "Hides the banner."),
    f("Phone services", "products", &[], "list of #{id, title, price}", "Products from services.store in forja.json, with the store's name and price (\"$0.99\") after the store answers; before that, price is empty."),
    f("Phone services", "buy", &["id"], "", "Buys a product from forja.json. The result arrives in on_purchase(id, result)."),
    f("Phone services", "restore_purchases", &[], "", "Restores permanent purchases and subscriptions (new phone). Each one arrives in on_purchase(id, \"restored\")."),
    f("Phone services", "finish_purchase", &["id"], "", "After your game's server approved the receipt from on_receipt: consumes (consumable) or confirms the purchase in the store. Google Play refunds a purchase that is not confirmed within 3 days."),
    f("Phone services", "owns", &["id"], "true or false", "Whether the permanent purchase or active subscription already belongs to the player (e.g. no ads). It is saved on the device."),
    f("Phone services", "login", &["provider"], "", "Signs in with \"google\", \"play_games\" or \"apple\". The result arrives in on_login(player), with the token for your game's server."),
    f("Phone services", "login_token", &[], "", "Asks for a fresh token of the signed-in player (tokens expire); it arrives in on_login(player)."),
    f("Phone services", "logout", &[], "", "Signs out; on_login(()) tells you."),
    f("Phone services", "player", &[], "#{id, name, provider} or ()", "Signed-in player, or () without sign-in. It never has the tokens: they only come in on_login."),
    f("Phone services", "notify", &["title", "text", "seconds"], "", "Local notification in this many seconds (up to 30 days), like \"Your lives are back\"."),
    f("Phone services", "cancel_notifications", &[], "", "Cancels the scheduled local notifications."),
    f("Phone services", "ask_push", &[], "", "Asks for notification permission, at the right moment of the game. The answer comes in on_push_permission. With an answer already given, the phone does not ask again and the same answer comes."),
    f("Phone services", "ask_review", &[], "", "Asks the player for a store review (the store decides whether to show it)."),
    f("Packs", "pack_state", &["name"], "#{state, progress, ready, bytes, total, error}", "State of an extra file pack (android.asset_packs in forja.json). state: \"checking\", \"not_installed\", \"pending\", \"downloading\", \"waiting_wifi\" (big pack without Wi-Fi: the device asks the person), \"ready\" or \"failed\"; progress from 0 to 1, for the loading bar; error tells why it failed."),
    f("Packs", "pack_load", &["name"], "", "Downloads the pack (fast_follow or on_demand) and tells you in on_pack(name, \"ready\" or \"failed\"). If it is already ready, on_pack arrives in the next step, so the script always goes on from the event. The install pack (install_time) comes ready with the app."),
    f("Packs", "pack_unload", &["name"], "", "Releases the pack: its files leave the device and free space (stops the download, if it was downloading), and its models, images and sounds that no object uses leave the game memory (an object still in the scene keeps its file until it leaves). The install pack does not leave. Use it when the player leaves a big level for good."),
    f("Bot", "bot_native", &["name", "answer"], "", "On the computer, in the editor and in run: what the native service answers from now on (#{ok: false, error: \"cancelled\"}). Applies to native, save_image and share."),
    f("Bot", "bot_app", &["state"], "", "On the computer and in run: the app leaves the screen (\"background\") or comes back (\"foreground\"), and on_app arrives."),
    f("Bot", "bot_ad", &["result"], "", "On the computer and in run: from now on, show_ad ends with \"rewarded\", \"closed\" or \"failed\"."),
    f("Bot", "bot_pack", &["name", "seconds"], "", "On the computer and in run: the next pack_load of the pack takes this many seconds, with progress going up (without bot, it is ready in the next step)."),
    f("Bot", "bot_pack", &["name", "seconds", "error"], "", "The same, ending in \"failed\" with this error, to test the failure screen: bot_pack(\"level2\", 0.3, \"no_internet\")."),
    f("Bot", "bot_purchase", &["result"], "", "On the computer and in run: from now on, buy ends with \"ok\", \"cancelled\" or \"failed\"."),
    f("Bot", "remote_set", &["key", "value"], "", "On the computer and in run: tests another remote config value."),
    f("Data", "data", &["file"], "list or map", "Contents of data/<file>.json (read once when the game opens). Table: a list of items with id, or an object where each key is an id. For a big table, keep it in a variable in on_start. The most is 1,000,000 items, counting the ones inside other items."),
    f("Data", "data", &["file", "id"], "map or ()", "One item of the table by id; () when it does not exist: if data(\"items\", id) == () { ... }."),
    f("Data", "data_ids", &["file"], "list", "Ids of the table's items, in file order."),
    f("Date and time", "now", &[], "integer", "Seconds since 1970 (UTC) on the device clock. Difference between two dates: now() - before, in seconds. In forja run, clock in the plan fixes the start."),
    f("Date and time", "today", &[], "#{year, month, day, hour, minute, second, weekday, yearday, text}", "Date and time now, in the device's time zone. weekday: 0 = Sunday to 6 = Saturday; text: \"2026-12-17\" (good to keep with save)."),
    f("Date and time", "date", &["seconds"], "#{year, month, day, hour, minute, second, weekday, yearday, text}", "The parts of an instant (from now() or time_at) in the device's time zone."),
    f("Date and time", "days_between", &["from", "to"], "integer", "Calendar days between two instants (to - from): from 23:59 to 00:01 of the next day counts 1. For daily rewards and day streaks."),
    f("Date and time", "time_at", &["year", "month", "day"], "integer", "Instant of a date at midnight, in the device's time zone: time_at(2026, 12, 25)."),
    f("Date and time", "time_at", &["year", "month", "day", "hour", "minute"], "integer", "Instant of a date and time, in the device's time zone. End of an event: time_at(2026, 12, 31, 23, 59) - now() = seconds left."),
    f("Bot", "bot_axis", &["action", "x", "y"], "", "Only in a run bot: holds the joystick in this step."),
    f("Bot", "bot_press", &["action"], "", "Only in a run bot: presses the button in this step."),
];

/// Funcoes que o motor chama no script, todas opcionais.
pub const CALLBACKS: &[Func] = &[
    f("Events", "on_start", &[], "", "Once, when the object enters the game."),
    f("Events", "on_update", &["dt"], "", "Every step (60 per second); dt in seconds."),
    f("Events", "on_collision", &["other"], "", "When it touches another object; other is its id."),
    f("Events", "on_collision", &["other", "hit"], "", "The same, with where and how hard: hit is #{x, y, z, normal, speed, impulse}. x, y, z = the point; normal = the side this object is pushed to; speed = how fast the two came together, in m/s, whatever their mass; impulse = the push that the hit gave, in N·s, which grows with the mass (0 on a sensor). An object moved with set_position has no speed for the physics."),
    f("Events", "on_animation_end", &["animation"], "", "When a play_once of this object, or of an object inside it, ends."),
    f("Events", "on_state_enter", &["state"], "", "When the object's animator enters a state, by a transition or by play_animation."),
    f("Events", "on_animation_event", &["name"], "", "When an animator event of this object fires (animator.events: a moment of an animation, like a footstep)."),
    f("Events", "on_tween_end", &["name"], "", "When an animation of this object ends: the name from the options, or the field (\"position\", \"alpha\"...), or \"sequence\"."),
    f("Events", "on_timeline_end", &[], "", "When this object's timeline reaches the end (without loop)."),
    f("Events", "on_arrive", &[], "", "When go_to, go_path, drive_to or drive_path arrives, or follow or chase catches the target."),
    f("Events", "on_no_path", &[], "", "When there is no path to the target. follow keeps trying every second."),
    f("Events", "on_tap", &[], "", "When the object is tapped (needs a collider)."),
    f("Events", "on_http", &["request", "status", "body"], "", "Answer to http_get, http_post, http_put, http_patch or http_delete. status 200 = it worked; 0 = it did not reach the server (body says why)."),
    f("Events", "on_ws", &["connection", "kind", "data"], "", "WebSocket: kind \"open\", \"message\" (data = text, map or blob), \"error\" (dropped, will try again) or \"closed\"."),
    f("Events", "on_net", &["kind", "data"], "", "Multiplayer room, in every script: \"joined\" #{me, host, peers}, \"peer_joined\" #{id, name}, \"peer_left\" id, \"host\" id, \"message\" #{from, data}, \"owner\" #{id, owner}, \"spawned\" #{id, owner}, \"despawned\" id, \"var\" #{key, value, by}, \"rooms\" list, \"error\" text (it reconnects by itself) and \"left\"."),
    f("Events", "on_native", &["request", "name", "answer"], "", "Answer to save_image, share or native: the request number, the service name and the map it returned (ok = it worked)."),
    f("Events", "on_region", &["region", "event"], "", "Scene in regions: a region (\"x_z\") came in (\"entrou\", objects created) or went out (\"saiu\", objects released). All scripts get it."),
    f("Events", "on_ad", &["kind", "result"], "", "End of a show_ad: \"rewarded\" (got the reward), \"closed\" or \"failed\". Arrives in every script with this event."),
    f("Events", "on_purchase", &["id", "result"], "", "End of buy or restore_purchases: \"ok\", \"cancelled\", \"failed\" or \"restored\". Arrives in every script with this event."),
    f("Events", "on_login", &["player"], "", "End of login, login_token or logout: #{id, name, provider} plus the token for your game's server (google: id_token; play_games: server_auth_code; apple: identity_token and authorization_code), or () when it failed or signed out. Send the token right away; don't save() it. Test mode: id_token \"test.google.<id>\" and test: true."),
    f("Events", "on_receipt", &["id", "receipt"], "", "Right before on_purchase \"ok\" or \"restored\": the store's receipt for your game's server to check. Google: #{store: \"google\", product, token, order_id, package}; Apple: #{store: \"apple\", product, signed_transaction, transaction_id, original_transaction_id}. Test mode: #{store: \"test\", token: \"test-purchase-<n>\", signed_transaction: \"test.jws.<n>\", test: true}. After the server approves, call finish_purchase(id)."),
    f("Events", "on_pack", &["name", "state"], "", "End of a pack_load: \"ready\" (files ready, you can now load the scene or the model) or \"failed\" (pack_state(name).error says why, as \"code: sentence\"; compare by the code, like error.starts_with(\"no_internet\")). Arrives in every script with this event."),
    f("Events", "on_push", &["data"], "", "The player opened the game from a notification; data is its map."),
    f("Events", "on_app", &["state"], "", "The app left the screen (\"background\": home button, another app, or an ad, a purchase or a share window on top) or came back (\"foreground\"). On \"background\" save what matters: the phone may close the game without another warning. save() and http_post called there still go out. Phones only: on a computer it never arrives by itself (bot_app). Arrives in every script with this event."),
    f("Events", "on_push_permission", &["allowed"], "", "Answer to ask_push: true = the player lets the game send notifications. After a no, only the phone's settings change it: open_settings. Arrives in every script with this event."),
    f("Events", "on_reload", &[], "", "When the script is saved while the game runs: the variables in this stay; use it to set up the new ones."),
];

/// A funcao com este nome e numero de parametros.
pub fn find(name: &str, arity: usize) -> Option<&'static Func> { FUNCS.iter().find(|f| f.name == name && f.params.len() == arity) }

/// Nomes sem repeticao, na ordem da tabela.
pub fn names() -> Vec<&'static str> { name_list().to_vec() }
/// Os mesmos nomes, montados uma vez: a conferencia de scripts pergunta a cada chamada.
pub fn name_list() -> &'static [&'static str] {
    static V: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    V.get_or_init(|| { let mut seen = std::collections::HashSet::new(); FUNCS.iter().map(|f| f.name).filter(|n| seen.insert(*n)).collect() })
}
/// Este nome e de uma funcao da tabela?
pub fn is_name(name: &str) -> bool {
    static S: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    S.get_or_init(|| FUNCS.iter().map(|f| f.name).collect()).contains(name)
}

/// Tabela em Markdown para o manual: os eventos que o motor chama e uma linha por funcao, agrupada.
pub fn markdown() -> String {
    let mut s = String::from("| Event | When |\n|---|---|\n");
    for f in CALLBACKS { s += &format!("| fn {} | {} |\n", f.signature(), f.doc); }
    s += "\n| Group | Function | Returns | What it does |\n|---|---|---|---|\n";
    for f in FUNCS {
        s += &format!("| {} | {} | {} | {} |\n", f.group, f.signature(), if f.returns.is_empty() { "-" } else { f.returns }, f.doc);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_duplicates() {
        for (i, a) in FUNCS.iter().enumerate() {
            // Mesmo numero de parametros pode existir quando o tipo muda (emit(id, n) e emit(id, estilo)).
            assert!(!FUNCS[i + 1..].iter().any(|b| a.name == b.name && a.params == b.params), "{} repetida", a.signature());
            assert!(!a.doc.is_empty(), "{} sem descricao", a.name);
        }
    }
    #[test]
    fn manual_lists_every_event_and_function() {
        let m = markdown();
        for f in CALLBACKS.iter().chain(FUNCS) { assert!(m.contains(&f.signature()), "{} fora do manual", f.signature()); }
    }
    #[test]
    fn finds_by_arity() {
        assert_eq!(find("play_sound", 2).unwrap().params, ["file", "volume"]);
        assert!(find("play_sound", 3).is_none());
        assert_eq!(find("distance", 2).unwrap().object_params().collect::<Vec<_>>(), [0, 1]);
        assert_eq!(find("has_tag", 2).unwrap().object_params().collect::<Vec<_>>(), [0]);
        assert_eq!(names().iter().filter(|n| **n == "get_var").count(), 1);
    }
    #[test]
    fn markdown_lists_everything() {
        let m = markdown();
        for f in FUNCS { assert!(m.contains(&f.signature()), "{}", f.signature()); }
    }
}
