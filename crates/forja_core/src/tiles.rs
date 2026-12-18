//! Mapa de blocos: cada letra do texto e um bloco, e cada linha do texto e uma linha do mapa.
use crate::Tilemap;

/// Letras dos blocos 0 a 61. Do 62 em diante, seguem as letras a partir de U+0100.
const LETTERS: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
pub const EMPTY: char = '.';
/// Teto de blocos de um mapa, contando os vazios.
pub const MAX: usize = 1_000_000;

/// A letra que representa o bloco na cena.
pub fn letter(tile: u32) -> char {
    LETTERS.chars().nth(tile as usize).or_else(|| char::from_u32(0x100 + tile - 62)).unwrap_or('?')
}
/// O bloco que a letra representa. Vazio = None; letra que nao existe = Err.
pub fn tile(c: char) -> Result<Option<u32>, char> {
    match c {
        '.' | ' ' => Ok(None),
        '0'..='9' => Ok(Some(c as u32 - '0' as u32)),
        'a'..='z' => Ok(Some(c as u32 - 'a' as u32 + 10)),
        'A'..='Z' => Ok(Some(c as u32 - 'A' as u32 + 36)),
        '\u{100}'..='\u{4ff}' => Ok(Some(c as u32 - 0x100 + 62)),
        _ => Err(c),
    }
}

/// Mapa aberto para ler e pintar. A linha 0 e a de cima, a coluna 0 e a da esquerda.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid { pub rows: Vec<Vec<Option<u32>>> }
impl Grid {
    pub fn new(map: &[String]) -> Self { Self { rows: map.iter().map(|r| r.chars().map(|c| tile(c).unwrap_or(None)).collect()).collect() } }
    /// De volta ao texto da cena, com as linhas do mesmo tamanho.
    pub fn text(&self) -> Vec<String> {
        let w = self.width();
        self.rows.iter().map(|r| (0..w).map(|x| r.get(x).copied().flatten().map_or(EMPTY, letter)).collect()).collect()
    }
    pub fn width(&self) -> usize { self.rows.iter().map(Vec::len).max().unwrap_or(0) }
    pub fn height(&self) -> usize { self.rows.len() }
    pub fn get(&self, column: i64, row: i64) -> Option<u32> {
        let (x, y) = (usize::try_from(column).ok()?, usize::try_from(row).ok()?);
        self.rows.get(y)?.get(x).copied().flatten()
    }
    /// Troca um bloco. O mapa cresce para a direita e para baixo quando precisa; fora disso, devolve false.
    pub fn set(&mut self, column: i64, row: i64, tile: Option<u32>) -> bool {
        let (Ok(x), Ok(y)) = (usize::try_from(column), usize::try_from(row)) else { return false };
        if self.get(column, row) == tile { return true; }
        if (x + 1).max(self.width()).saturating_mul((y + 1).max(self.height())) > MAX { return false; }
        if self.rows.len() <= y { self.rows.resize(y + 1, vec![]); }
        let r = &mut self.rows[y];
        if r.len() <= x { r.resize(x + 1, None); }
        r[x] = tile;
        true
    }
    /// Balde: troca toda a area ligada do mesmo bloco, sem sair do tamanho atual do mapa.
    pub fn fill(&mut self, column: i64, row: i64, tile: Option<u32>) {
        let (w, h) = (self.width() as i64, self.height() as i64);
        let from = self.get(column, row);
        if from == tile { return; }
        let mut todo = vec![(column, row)];
        while let Some((x, y)) = todo.pop() {
            if x < 0 || y < 0 || x >= w || y >= h || self.get(x, y) != from { continue; }
            self.set(x, y, tile);
            todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
    }
    /// Enche um retangulo. Cresce o mapa como o `set`; fora dele ou acima do teto, devolve false sem mexer.
    pub fn rect(&mut self, column: i64, row: i64, width: i64, height: i64, tile: Option<u32>) -> bool {
        let (Ok(x), Ok(y), Ok(w), Ok(h)) = (usize::try_from(column), usize::try_from(row), usize::try_from(width), usize::try_from(height)) else { return false };
        let (Some(x2), Some(y2)) = (x.checked_add(w), y.checked_add(h)) else { return false };
        if w == 0 || h == 0 || x2.max(self.width()).saturating_mul(y2.max(self.height())) > MAX { return false; }
        for r in y..y2 { for c in x..x2 { self.set(c as i64, r as i64, tile); } }
        true
    }
    /// Blocos cheios: coluna, linha e numero do bloco.
    pub fn filled(&self) -> impl Iterator<Item = (usize, usize, u32)> + '_ {
        self.rows.iter().enumerate().flat_map(|(y, r)| r.iter().enumerate().filter_map(move |(x, t)| Some((x, y, (*t)?))))
    }
}

/// One paint step on a `tilemap`, by the AI (`paint` list of scene_edit). Each step uses `cells`, `rect` or `fill`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Paint {
    /// id of the object with the tilemap
    pub id: String,
    /// Image tile, from 0; -1 erases
    pub tile: i64,
    /// Cells [column, row] that get the tile. Column 0 is the leftmost; row 0, the top one. The map grows right and down
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<[i64; 2]>,
    /// Rectangle [column, row, width, height] filled with the tile
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rect: Option<[i64; 4]>,
    /// Bucket from cell [column, row]: replaces the whole connected area of the same tile, inside the map
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<[i64; 2]>,
}

/// Aplica a pintura na cena, tudo ou nada: cada mapa e aberto uma vez e volta ao texto no fim. Devolve os ids que mudaram.
pub fn paint(scene: &mut crate::Scene, steps: &[Paint]) -> Result<Vec<String>, String> {
    let mut open: Vec<(usize, Grid)> = vec![];
    for (i, p) in steps.iter().enumerate() {
        let n = scene.objects.iter().position(|o| o.id == p.id).ok_or_else(|| format!("paint {i}: object '{}' doesn't exist", p.id))?;
        let m = scene.objects[n].components.tilemap.as_ref().ok_or_else(|| format!("paint {i}: '{}' has no tilemap", p.id))?;
        let tile = match p.tile {
            -1 => None,
            t if (0..m.tiles() as i64).contains(&t) => Some(t as u32),
            t => return Err(format!("paint {i}: tile {t} doesn't exist; the image has {} tiles: use 0 to {}, or -1 to erase", m.tiles(), m.tiles() - 1)),
        };
        if p.cells.is_empty() && p.rect.is_none() && p.fill.is_none() { return Err(format!("paint {i}: give cells, rect or fill")); }
        let k = match open.iter().position(|(o, _)| *o == n) { Some(k) => k, None => { open.push((n, m.grid())); open.len() - 1 } };
        let g = &mut open[k].1;
        for &[c, r] in &p.cells {
            if !g.set(c, r, tile) { return Err(format!("paint {i}: cell [{c}, {r}] is outside the map; column and row start at 0 and the map goes up to {MAX} cells")); }
        }
        if let Some([c, r, w, h]) = p.rect && !g.rect(c, r, w, h, tile) {
            return Err(format!("paint {i}: rect [{c}, {r}, {w}, {h}] is outside the map; column and row start at 0, width and height from 1, up to {MAX} cells"));
        }
        if let Some([c, r]) = p.fill {
            if c < 0 || r < 0 || c >= g.width() as i64 || r >= g.height() as i64 { return Err(format!("paint {i}: fill [{c}, {r}] is outside the {} x {} map", g.width(), g.height())); }
            g.fill(c, r, tile);
        }
    }
    let mut changed = vec![];
    for (n, g) in open {
        let text = g.text();
        let m = scene.objects[n].components.tilemap.as_mut().expect("aberto acima");
        if m.map != text { m.map = text; changed.push(scene.objects[n].id.clone()); }
    }
    Ok(changed)
}

impl Tilemap {
    pub fn grid(&self) -> Grid { Grid::new(&self.map) }
    /// Quantos blocos diferentes a imagem tem.
    pub fn tiles(&self) -> u32 { self.columns.max(1) * self.rows.max(1) }
    pub fn solid(&self, tile: u32) -> bool { self.solid_tiles.as_ref().is_none_or(|s| s.contains(letter(tile))) }
    /// O bloco embaixo de um ponto, em metros a partir da posicao do objeto: (coluna, linha).
    pub fn cell(&self, x: f32, y: f32) -> (i64, i64) { ((x / self.tile_size).floor() as i64, (-y / self.tile_size).floor() as i64) }
    /// Centro do bloco, em metros a partir da posicao do objeto.
    pub fn center(&self, column: i64, row: i64) -> (f32, f32) { ((column as f32 + 0.5) * self.tile_size, -(row as f32 + 0.5) * self.tile_size) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letras_vao_e_voltam() {
        for n in 0..1000 { assert_eq!(tile(letter(n)), Ok(Some(n)), "{n}"); }
        assert_eq!((letter(0), letter(10), letter(36), letter(61)), ('0', 'a', 'A', 'Z'));
        assert_eq!((tile('.'), tile(' '), tile('#')), (Ok(None), Ok(None), Err('#')));
    }
    #[test]
    fn pintar_cresce_e_o_balde_para_na_borda() {
        let mut g = Grid::new(&["11".into(), "1".into()]);
        assert!(g.set(3, 2, Some(5)) && !g.set(-1, 0, Some(1)) && !g.set(i64::MAX, 0, Some(1)));
        assert_eq!(g.text(), ["11..", "1...", "...5"]);
        g.fill(2, 0, Some(2));
        assert_eq!(g.text(), ["1122", "1222", "2225"]);
        g.fill(0, 0, None);
        assert_eq!(g.text(), ["..22", ".222", "2225"]);
        assert!(g.rect(1, 1, 2, 3, Some(7)) && !g.rect(-1, 0, 2, 2, Some(1)) && !g.rect(0, 0, 0, 2, Some(1)) && !g.rect(0, 0, i64::MAX, 1, Some(1)));
        assert_eq!(g.text(), ["..22", ".772", "2775", ".77."]);
    }
    #[test]
    fn pintura_da_ia_e_tudo_ou_nada() {
        let mut s: crate::Scene = serde_json::from_value(serde_json::json!({"objects": [
            {"id": "mapa", "components": {"tilemap": {"image": "b.png", "columns": 4, "rows": 2, "map": ["....", "1111"]}}},
            {"id": "caixa"}]})).unwrap();
        let p = |v: serde_json::Value| -> Vec<Paint> { serde_json::from_value(v).unwrap() };
        let ok = p(serde_json::json!([
            {"id": "mapa", "tile": 2, "cells": [[0, 0], [5, 0]]},
            {"id": "mapa", "tile": 3, "rect": [1, 2, 2, 1]},
            {"id": "mapa", "tile": -1, "fill": [0, 1]}]));
        assert_eq!(paint(&mut s, &ok).unwrap(), ["mapa"]);
        assert_eq!(s.objects[0].components.tilemap.as_ref().unwrap().map, ["2....2", "......", ".33..."]);
        let before = s.clone();
        for (bad, why) in [
            (serde_json::json!([{"id": "mapa", "tile": 0, "cells": [[1, 0]]}, {"id": "mapa", "tile": 8, "cells": [[0, 0]]}]), "tile 8 doesn't exist"),
            (serde_json::json!([{"id": "caixa", "tile": 0, "cells": [[0, 0]]}]), "has no tilemap"),
            (serde_json::json!([{"id": "nada", "tile": 0, "cells": [[0, 0]]}]), "doesn't exist"),
            (serde_json::json!([{"id": "mapa", "tile": 0}]), "cells, rect or fill"),
            (serde_json::json!([{"id": "mapa", "tile": 0, "cells": [[-1, 0]]}]), "outside the map"),
            (serde_json::json!([{"id": "mapa", "tile": 0, "fill": [9, 0]}]), "is outside the 6 x 3 map"),
        ] {
            let e = paint(&mut s, &p(bad)).unwrap_err();
            assert!(e.contains(why), "{e}");
            assert_eq!(s, before, "erro nao muda nada");
        }
        assert_eq!(paint(&mut s, &p(serde_json::json!([{"id": "mapa", "tile": 2, "cells": [[0, 0]]}]))).unwrap(), Vec::<String>::new(), "igual nao conta");
    }
}
