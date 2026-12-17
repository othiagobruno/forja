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
    /// Blocos cheios: coluna, linha e numero do bloco.
    pub fn filled(&self) -> impl Iterator<Item = (usize, usize, u32)> + '_ {
        self.rows.iter().enumerate().flat_map(|(y, r)| r.iter().enumerate().filter_map(move |(x, t)| Some((x, y, (*t)?))))
    }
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
    }
}
