//! Moteur de carte pour une seed : biome d'un point et structures d'une zone, dans les trois dimensions.
use crate::end::End;
use crate::structures::{Seek, Structures};
use crate::worldgen::Climate;
use serde_json::Value;

include!("gen/biomes.rs");
/// Cote d'une zone de structures, en blocs.
pub const ZONE: i32 = 2048;
/// Pas encore calcule.
pub const UNKNOWN: u8 = 255;

pub struct Engine {
    pub seed: i64,
    ow: Climate,
    nether: Climate,
    end: End,
    st: Structures,
    pub strongholds: Vec<Seek>,
}

pub fn biome_id(name: &str) -> u8 {
    BIOMES.binary_search_by(|b| b.0.cmp(name)).map(|i| i as u8).unwrap_or(UNKNOWN)
}

impl Engine {
    pub fn new(seed: i64) -> Option<Self> {
        let g: Value = serde_json::from_str(include_str!("gen/gen.json")).ok()?;
        let st = Structures::new(&g, seed);
        Some(Engine {
            seed,
            ow: Climate::new(&g, include_bytes!("gen/overworld.bin"), seed, "overworld"),
            nether: Climate::new(&g, include_bytes!("gen/nether.bin"), seed, "nether"),
            end: End::new(seed),
            strongholds: st.strongholds(),
            st,
        })
    }

    /// Overworld : couche 0 = surface, 1 = grottes (Y -16).
    pub fn biome(&self, dim: usize, layer: usize, x: i32, z: i32) -> u8 {
        match dim {
            0 if layer == 0 => self.ow.biome_surface(x, z),
            0 => self.ow.biome_at(x, -16, z),
            1 => self.nether.biome_at(x, 64, z),
            _ => biome_id(self.end.biome(x, z)),
        }
    }

    /// Avance de `rows` lignes la recherche de la forteresse la plus proche de (x, z) parmi celles
    /// que `seen` retient. Vrai s'il y avait du travail.
    pub fn work_strongholds(&mut self, x: i64, z: i64, rows: usize, seen: &dyn Fn((i32, i32)) -> bool) -> bool {
        let (ow, st) = (&self.ow, &self.st);
        let far = |s: &Seek| (s.pos().0 as i64 - x).pow(2) + (s.pos().1 as i64 - z).pow(2);
        let Some(s) = self.strongholds.iter_mut().filter(|s| !s.done() && seen(s.pos())).min_by_key(|s| far(s)) else { return false };
        for _ in 0..rows {
            if !s.done() {
                s.step(&|x, z| st.stronghold_biome(BIOMES[ow.biome_at(x, 0, z) as usize].0));
            }
        }
        true
    }

    /// Structures de la zone (zx, zz) : (identifiant, x, z).
    pub fn structs(&self, dim: usize, zx: i32, zz: i32) -> Vec<(String, i32, i32)> {
        let (x0, z0) = (zx * ZONE, zz * ZONE);
        let biome = |x: i32, y: i32, z: i32| -> &'static str {
            let id = match dim {
                0 if y >= 64 => self.ow.biome_surface(x, z),
                0 => self.ow.biome_at(x, y, z),
                1 => self.nether.biome_at(x, y, z),
                // cites de l'End : seulement sur les hautes terres (le jeu exige un sol assez haut)
                _ => {
                    return match self.end.biome(x, z) {
                        "end_midlands" => "end_barrens",
                        b => b,
                    };
                }
            };
            BIOMES.get(id as usize).map(|b| b.0).unwrap_or("")
        };
        self.st.find(&biome, x0, z0, x0 + ZONE - 1, z0 + ZONE - 1, true)
    }
}
