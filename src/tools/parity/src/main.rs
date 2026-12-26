//! Compare le moteur du mod a celui de l'appli Horizon Seed Map : biomes et structures doivent etre identiques.
#[path = "../../../end.rs"]
mod end;
#[path = "../../../engine.rs"]
mod engine;
#[path = "../../../structures.rs"]
mod structures;
#[path = "../../../worldgen.rs"]
mod worldgen;
use std::time::Instant;
fn main() {
    let wg = horizon_seed_map::scan::wg_dir().unwrap();
    let mut bad = 0;
    for seed in [0i64, 42, -7379792620528906219, 123456789012345] {
        let app = horizon_seed_map::engine::Engine::new(&wg, seed, None, 0, &|_, _| {});
        let t = Instant::now();
        let m = engine::Engine::new(seed).unwrap();
        println!("seed {seed} : init {:?}", t.elapsed());
        for (d, l) in [(0, 0), (0, 1), (1, 0), (2, 0)] {
            for step in [4, 61, 977] {
                let pts: Vec<(i32, i32)> = (0..3000).map(|i| ((i % 60 - 30) * step - 5000, (i / 60 - 25) * step + 3000)).collect();
                let t = Instant::now();
                let a: Vec<u8> = pts.iter().map(|&(x, z)| m.biome(d, l, x, z)).collect();
                let e = t.elapsed();
                let n = pts.iter().zip(&a).filter(|(p, b)| app.biome(d, l, p.0, p.1).rsplit(':').next().unwrap() != engine::BIOMES[**b as usize].0).count();
                bad += n;
                println!("  dim {d} couche {l} pas {step} : {n} differences, {:.1} us/point", e.as_secs_f64() * 1e6 / 3000.0);
            }
        }
        for d in 0..3 {
            let (mut n, mut tot, mut e) = (0, 0, 0.0);
            for zx in -3..3 {
                for zz in -3..3 {
                    let t = Instant::now();
                    let a = m.structs(d, zx, zz);
                    e += t.elapsed().as_secs_f64();
                    let a = a.iter().map(|s| format!("[\"{}\",{},{}]", s.0.rsplit(':').next().unwrap(), s.1, s.2)).collect::<Vec<_>>().join(",");
                    n += (format!("[{a}]") != app.structs(d, zx, zz)) as i32;
                    tot += a.matches('[').count();
                }
            }
            bad += n as usize;
            println!("  structures dim {d} : {n} zones differentes, {tot} structures, {:.2} ms/zone", e * 1e3 / 36.0);
        }
    }
    // positions donnees par /locate dans le jeu, seed 42 (coin du chunk)
    let mut m = engine::Engine::new(42).unwrap();
    while m.work_strongholds(0, 0, 57, &|p| p.0.abs() < 6000 && p.1.abs() < 6000) {}
    for g in [(1712, 768), (-4608, -80), (-400, -2256), (2720, 4992), (-2720, 4624), (5184, 208), (-2272, -4176)] {
        let ok = m.strongholds.iter().any(|s| s.pos() == (g.0 + 8, g.1 + 8));
        println!("forteresse {g:?} : {ok}");
        bad += !ok as usize;
    }
    println!("TOTAL differences : {bad}");
}
