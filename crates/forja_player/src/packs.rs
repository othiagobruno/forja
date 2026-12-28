//! The files of the game on the phone. The ones of a pack that was downloaded (fast_follow, on_demand) are outside the app, in the folder
//! that the phone chose (forja_runtime::packs::find); the others come from the app, by `app`. Without a downloaded pack, one atomic more.
use bevy::asset::{AssetApp, io::{AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader, VecReader}};
use std::path::{Path, PathBuf};

pub struct PackReader<R>(R);
/// `app`: who reads the files that came inside the app.
pub fn register_source<R: AssetReader>(to: &mut bevy::prelude::App, app: impl Fn() -> R + Send + Sync + 'static) {
    to.register_asset_source(AssetSourceId::Default, AssetSourceBuilder::new(move || Box::new(PackReader(app()))));
}
/// The bytes of the file, if it is of a downloaded pack.
fn from_pack(path: &Path) -> Option<Result<Vec<u8>, AssetReaderError>> {
    let file = forja_runtime::packs::find(&path.to_str()?.replace('\\', "/"))?;
    Some(std::fs::read(&file).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { AssetReaderError::NotFound(path.to_path_buf()) } else { AssetReaderError::Io(e.into()) }))
}
fn meta_of(path: &Path) -> PathBuf { let mut m = path.as_os_str().to_owned(); m.push(".meta"); m.into() }
impl<R: AssetReader> AssetReader for PackReader<R> {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<Box<dyn Reader + 'a>, AssetReaderError> {
        if let Some(b) = from_pack(path) { return Ok(Box::new(VecReader::new(b?))); }
        Ok(Box::new(self.0.read(path).await?))
    }
    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<Box<dyn Reader + 'a>, AssetReaderError> {
        if let Some(b) = from_pack(&meta_of(path)) { return Ok(Box::new(VecReader::new(b?))); }
        Ok(Box::new(self.0.read_meta(path).await?))
    }
    async fn read_directory<'a>(&'a self, path: &'a Path) -> Result<Box<PathStream>, AssetReaderError> { self.0.read_directory(path).await }
    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> { self.0.is_directory(path).await }
}
