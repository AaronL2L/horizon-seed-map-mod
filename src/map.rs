//! Tuiles de biomes calculees par passes (grossier puis fin) et structures par zone, un peu a chaque image.
use crate::engine::{Engine, BIOMES, UNKNOWN, ZONE};
use crate::text::family;
use std::collections::HashMap;

/// Cellules par cote d'une tuile.
const T: i32 = 64;
/// Pas de chaque passe : la premiere couvre l'ecran tout de suite.
const PASSES: [i32; 4] = [8, 4, 2, 1];
const LIMIT: i64 = 30_000_000;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct Plane {
    pub dim: usize,
    pub layer: usize,
    pub lod: u32,
}

impl Plane {
    /// Blocs par cellule.
    pub fn cell(self) -> i64 {
        4 << self.lod
    }
}

/// Rectangle de cellules affiche.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Window {
    pub plane: Plane,
    pub x: i64,
    pub z: i64,
    pub w: i32,
    pub h: i32,
}

struct Tile {
    ids: Vec<u8>,
    pass: usize,
    cursor: i32,
}

pub struct Marker {
    pub family: usize,
    pub x: i32,
    pub z: i32,
}

#[derive(Default)]
pub struct Map {
    tiles: HashMap<(Plane, i64, i64), Tile>,
    zones: HashMap<(usize, i32, i32), Vec<Marker>>,
    /// Des cellules ont change depuis la derniere image.
    pub dirty: bool,
    /// Il reste du calcul dans la fenetre.
    pub busy: bool,
}

impl Map {
    /// Avance le calcul des tuiles visibles d'au plus `budget` cellules, les moins avancees et les plus centrales d'abord.
    pub fn work(&mut self, e: &Engine, v: Window, mut budget: i32) {
        let t = T as i64;
        let (x0, x1) = (v.x.div_euclid(t), (v.x + v.w as i64 - 1).div_euclid(t));
        let (z0, z1) = (v.z.div_euclid(t), (v.z + v.h as i64 - 1).div_euclid(t));
        let (mx, mz) = (x0 + x1, z0 + z1);
        let mut todo: Vec<(usize, i64, i64, i64)> = Vec::new();
        for tz in z0..=z1 {
            for tx in x0..=x1 {
                let pass = self.tiles.get(&(v.plane, tx, tz)).map_or(0, |t| t.pass);
                if pass < PASSES.len() {
                    todo.push((pass, (2 * tx - mx).pow(2) + (2 * tz - mz).pow(2), tx, tz));
                }
            }
        }
        self.busy = !todo.is_empty();
        todo.sort_unstable();
        if self.tiles.len() > 900 {
            self.tiles.retain(|k, _| k.0 == v.plane && k.1 >= x0 - 2 && k.1 <= x1 + 2 && k.2 >= z0 - 2 && k.2 <= z1 + 2);
        }
        let c = v.plane.cell();
        for (_, _, tx, tz) in todo {
            let tile = self.tiles.entry((v.plane, tx, tz)).or_insert_with(|| Tile { ids: vec![UNKNOWN; (T * T) as usize], pass: 0, cursor: 0 });
            let s = PASSES[tile.pass];
            let n = T / s;
            while tile.cursor < n * n {
                if budget <= 0 {
                    return;
                }
                let (i, j) = (tile.cursor % n * s, tile.cursor / n * s);
                tile.cursor += 1;
                let at = (j * T + i) as usize;
                if tile.ids[at] != UNKNOWN {
                    continue;
                }
                let x = ((tx * t + i as i64) * c + c / 2).clamp(-LIMIT, LIMIT) as i32;
                let z = ((tz * t + j as i64) * c + c / 2).clamp(-LIMIT, LIMIT) as i32;
                tile.ids[at] = e.biome(v.plane.dim, v.plane.layer, x, z);
                budget -= 1;
                self.dirty = true;
            }
            tile.pass += 1;
            tile.cursor = 0;
        }
    }

    /// Biome d'une cellule, au detail deja connu.
    fn cell(tile: &Tile, i: i32, j: i32) -> u8 {
        for m in [0, 1, 3, 7] {
            let id = tile.ids[((j & !m) * T + (i & !m)) as usize];
            if id != UNKNOWN {
                return id;
            }
        }
        UNKNOWN
    }

    /// Image RGBA de la fenetre ; les frontieres entre biomes sont assombries.
    pub fn image(&self, v: Window) -> Vec<u8> {
        let (w, h) = (v.w as usize, v.h as usize);
        let mut ids = vec![UNKNOWN; w * h];
        let t = T as i64;
        for tz in v.z.div_euclid(t)..=(v.z + h as i64 - 1).div_euclid(t) {
            for tx in v.x.div_euclid(t)..=(v.x + w as i64 - 1).div_euclid(t) {
                let Some(tile) = self.tiles.get(&(v.plane, tx, tz)) else { continue };
                for j in 0..T {
                    let y = tz * t + j as i64 - v.z;
                    if y < 0 || y >= h as i64 {
                        continue;
                    }
                    for i in 0..T {
                        let x = tx * t + i as i64 - v.x;
                        if x >= 0 && x < w as i64 {
                            ids[y as usize * w + x as usize] = Self::cell(tile, i, j);
                        }
                    }
                }
            }
        }
        let mut out = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let id = ids[y * w + x];
                let Some(b) = BIOMES.get(id as usize) else {
                    out.extend_from_slice(&[0, 0, 0, 0]);
                    continue;
                };
                let other = |o: u8| o != id && o != UNKNOWN;
                let edge = (x > 0 && other(ids[y * w + x - 1])) || (y > 0 && other(ids[(y - 1) * w + x]));
                let k = if edge { 200 } else { 256 };
                let ch = |s: u32| (((b.1 >> s) & 255) * k / 256) as u8;
                out.extend_from_slice(&[ch(16), ch(8), ch(0), 255]);
            }
        }
        out
    }

    /// Calcule au plus une zone de structures manquante dans le rectangle de blocs. Vrai si une zone a ete calculee.
    pub fn work_zones(&mut self, e: &Engine, dim: usize, r: [i64; 4]) -> bool {
        let z = ZONE as i64;
        let (cx, cz) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
        let mut best: Option<(i64, i32, i32)> = None;
        for zz in r[1].div_euclid(z)..=r[3].div_euclid(z) {
            for zx in r[0].div_euclid(z)..=r[2].div_euclid(z) {
                if !self.zones.contains_key(&(dim, zx as i32, zz as i32)) {
                    let d = (zx * z + z / 2 - cx).pow(2) + (zz * z + z / 2 - cz).pow(2);
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, zx as i32, zz as i32));
                    }
                }
            }
        }
        let Some((_, zx, zz)) = best else { return false };
        if self.zones.len() > 3000 {
            self.zones.clear();
        }
        let list = e.structs(dim, zx, zz).into_iter().filter_map(|(id, x, z)| family(dim, &id).map(|family| Marker { family, x, z })).collect();
        self.zones.insert((dim, zx, zz), list);
        true
    }

    /// Structures connues dans le rectangle de blocs.
    pub fn markers(&self, dim: usize, r: [i64; 4]) -> impl Iterator<Item = &Marker> {
        let z = ZONE as i64;
        (r[1].div_euclid(z)..=r[3].div_euclid(z))
            .flat_map(move |zz| (r[0].div_euclid(z)..=r[2].div_euclid(z)).map(move |zx| (dim, zx as i32, zz as i32)))
            .filter_map(|k| self.zones.get(&k))
            .flatten()
    }
}
