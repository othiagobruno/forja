//! What the project says about an object of the game, read like a `core::GameObject`.
//!
//! An object takes over 4 KB in the memory with its empty components, and Bevy keeps what an entity has in tables that move
//! when something is added to it and that reserve places for more rows. With the whole object in there, a map with 2,400
//! objects spent 90 MB on copies. Here the table has only a pointer: the objects of a scene point into the scene, which
//! stays in the memory anyway, and the others (copies of templates and prefabs, parts of models) have one of their own.
//! Writing works as before: the object that writes gets a copy for itself, once.
use crate::core::{GameObject, Scene};
use std::{borrow::Cow, ops::{Deref, DerefMut}, sync::Arc};

#[derive(Clone)]
pub struct Def(Of);
#[derive(Clone)]
enum Of { Scene(Arc<Scene>, usize), Own(Arc<GameObject>) }

impl Def {
    /// `o` came from the objects of `scene`, changed or not.
    #[allow(clippy::ptr_arg)] // an object of the scene is borrowed, and one that a copy changed is not
    pub fn of(scene: &Arc<Scene>, o: &Cow<'_, GameObject>) -> Self {
        match o {
            Cow::Borrowed(o) if let Some(i) = scene.objects.element_offset(*o) => Self::at(scene, i),
            o => o.clone().into_owned().into(),
        }
    }
    /// The object in this place of the scene.
    pub fn at(scene: &Arc<Scene>, i: usize) -> Self { Self(Of::Scene(scene.clone(), i)) }
    /// It is what the scene says, not something that the game changed or made.
    pub fn from_scene(&self) -> bool { matches!(self.0, Of::Scene(..)) }
}
impl From<GameObject> for Def {
    fn from(o: GameObject) -> Self { Self(Of::Own(Arc::new(o))) }
}
impl Deref for Def {
    type Target = GameObject;
    fn deref(&self) -> &GameObject { match &self.0 { Of::Scene(s, i) => &s.objects[*i], Of::Own(o) => o } }
}
impl DerefMut for Def {
    fn deref_mut(&mut self) -> &mut GameObject {
        if let Of::Scene(s, i) = &self.0 { self.0 = Of::Own(Arc::new(s.objects[*i].clone())); }
        match &mut self.0 { Of::Own(o) => Arc::make_mut(o), Of::Scene(..) => unreachable!("it has a copy of its own now") }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> Arc<Scene> {
        Arc::new(serde_json::from_value(serde_json::json!({"objects": [
            {"id": "eye", "components": {"camera": {}}}, {"id": "eye2", "components": {"camera": {}}}, {"id": "box", "components": {"mesh": {"shape": "box"}}}
        ]})).unwrap())
    }

    #[test]
    fn the_objects_of_a_scene_are_not_copied() {
        let s = scene();
        let all: Vec<Def> = crate::spawn::live_objects(&s).iter().map(|o| Def::of(&s, o)).collect();
        // The second camera does not count: that object is not the one of the scene any more.
        assert_eq!(all.iter().map(Def::from_scene).collect::<Vec<_>>(), [true, false, true]);
        assert!(std::ptr::eq(&*all[2], &s.objects[2]) && all[1].components.camera.is_none());
        assert_eq!((all[0].id.as_str(), all[1].id.as_str(), Def::at(&s, 2).id.as_str()), ("eye", "eye2", "box"));
        assert!(size_of::<Def>() <= 16 && size_of::<GameObject>() > 1000, "{} and {}", size_of::<Def>(), size_of::<GameObject>());
    }
    #[test]
    fn who_writes_gets_a_copy_of_its_own() {
        let s = scene();
        let mut a = Def::at(&s, 2);
        let b = a.clone();
        a.components.mesh = None;
        assert!(a.components.mesh.is_none() && b.components.mesh.is_some() && s.objects[2].components.mesh.is_some());
        assert!(!a.from_scene() && b.from_scene());
        // From then on it writes in the same place, unless somebody else looks at it.
        let place = &raw const *a;
        a.active = false;
        assert!(std::ptr::eq(place, &*a));
        let c = a.clone();
        a.active = true;
        assert!(!std::ptr::eq(place, &*a) && std::ptr::eq(place, &*c) && !c.active);
    }
}
