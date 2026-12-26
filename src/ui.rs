//! Ecran de la carte : vue, barre du haut, liste des structures, saisie de la seed.
use crate::engine::{Engine, BIOMES};
use crate::map::{Map, Plane, Window};
use crate::text::{Strings, EN, FAMILIES, FR, STRONGHOLD};
use crate::MOD_ID;
use mod_api::client::hud_layout::{Blend, PoseOp};
use mod_api::text::{TextContent, TextObject, TextProfile};
use mod_api::{self, ClientHost, ConfigPath, DrawContext, GuiDraw, Identifier, ItemKey, PayloadBytes, PayloadId, Text};

const IMAGE: &str = "horizon/modimage";
const FILE: &str = "seed_map.txt";
/// Pixels d'interface par cellule.
const PX: f64 = 2.0;
const MAX_LOD: u32 = 8;
/// Au-dela, il y aurait trop de structures a l'ecran.
const STRUCT_LOD: u32 = 3;
/// Cellules d'avance autour de l'ecran, pour que le bord reste plein pendant un glissement.
const MARGIN: i32 = 10;
const BAR: f32 = 20.0;
const PANEL: f32 = 130.0;
const ROW: f32 = 12.0;

const C_BG: u32 = 0xFF15171A;
const C_GOAL: u32 = 0xFFFFD24A;
const C_DONE: u32 = 0xFF5CE06A;
const DIMS: [&str; 3] = ["Overworld", "Nether", "End"];
const C_PANEL: u32 = 0xE61B1D21;
const C_ON: u32 = 0xFF3A3F47;
const C_HOVER: u32 = 0xFF2A2E34;
const C_TEXT: u32 = 0xFFECECEC;
const C_DIM: u32 = 0xFF8A8D92;

#[derive(Clone, Copy, PartialEq)]
enum Act {
    Dim(usize),
    Layer(usize),
    Me,
    Zoom(i32),
    Seed,
    Family(usize),
}

struct Button {
    rect: [f32; 4],
    act: Act,
    label: String,
    on: bool,
}

/// Une structure de la carte : dimension, famille, position.
#[derive(Clone, Copy, PartialEq)]
struct Spot {
    dim: usize,
    family: usize,
    x: i32,
    z: i32,
}

impl Spot {
    /// Une ligne du fichier de reglages : `goal` ou `done`, puis le monde.
    fn line(&self, kind: &str, place: &str) -> String {
        format!("{kind}|{},{},{},{}|{place}\n", self.dim, FAMILIES[self.family].keys[0], self.x, self.z)
    }

    fn parse(v: &str) -> Option<Spot> {
        let mut f = v.split(',');
        let (dim, key) = (f.next()?.parse().ok()?, f.next()?);
        let family = FAMILIES.iter().position(|f| f.dim == dim && f.keys[0] == key)?;
        Some(Spot { dim, family, x: f.next()?.parse().ok()?, z: f.next()?.parse().ok()? })
    }

    /// Position vue depuis la dimension `dim` ; rien si on n'y passe pas de l'une a l'autre.
    fn seen_from(&self, dim: usize) -> Option<[f64; 2]> {
        let k = match (self.dim, dim) {
            (a, b) if a == b => 1.0,
            (0, 1) => 0.125,
            (1, 0) => 8.0,
            _ => return None,
        };
        Some([self.x as f64 * k, self.z as f64 * k])
    }
}

pub struct Ui {
    pub host_seed: Option<i64>,
    typed_seed: Option<i64>,
    engine: Option<Engine>,
    map: Map,
    open: bool,
    want_close: bool,
    grace: u32,
    ticks: u32,
    loaded: bool,
    /// Monde ou serveur en cours : cle de la seed tapee.
    place: String,
    local: bool,
    seeds: Vec<(String, i64)>,
    shown: [bool; FAMILIES.len()],
    items: Vec<Option<ItemKey>>,
    french: bool,
    plane: Plane,
    center: [f64; 2],
    size: [f32; 2],
    sent: Option<Window>,
    pos: Option<[f64; 3]>,
    yaw: f32,
    /// Profil du joueur : le jeu en tire la tete de son skin.
    face: Option<TextProfile>,
    /// Structures ou aller et structures deja faites, par monde.
    goals: Vec<(String, Spot)>,
    done: Vec<(String, Spot)>,
    /// Icones dessinees a la derniere image, avec leur demi-taille, pour les clics ; puis celle ou le bouton gauche s'est enfonce.
    icons: Vec<([f32; 2], f32, Spot)>,
    panel: [f32; 4],
    picked: Option<Spot>,
    moved: f32,
    dim: usize,
    grab: bool,
    /// Derniere touche enfoncee en jeu : a l'ouverture, c'est celle choisie dans les options.
    opener: String,
    input: Option<String>,
    /// Boutons dessines a la derniere image, pour les clics.
    rects: Vec<([f32; 4], Act)>,
}

impl Default for Ui {
    fn default() -> Self {
        Ui {
            host_seed: None,
            typed_seed: None,
            engine: None,
            map: Map::default(),
            open: false,
            want_close: false,
            grace: 0,
            ticks: 0,
            loaded: false,
            place: String::new(),
            local: false,
            seeds: Vec::new(),
            shown: std::array::from_fn(|i| FAMILIES[i].shown),
            items: Vec::new(),
            french: false,
            plane: Plane { dim: 0, layer: 0, lod: 2 },
            center: [0.0; 2],
            size: [0.0; 2],
            sent: None,
            pos: None,
            yaw: 0.0,
            face: None,
            goals: Vec::new(),
            done: Vec::new(),
            icons: Vec::new(),
            panel: [0.0; 4],
            picked: None,
            moved: 0.0,
            dim: 0,
            grab: false,
            opener: String::new(),
            input: None,
            rects: Vec::new(),
        }
    }
}

/// Coche verte a contour sombre, son creux en `p`.
fn check(d: &mut dyn DrawContext, p: [f32; 2], k: f32) {
    let k = k.max(0.8);
    for (w, color) in [(2.2, 0xFF101214), (1.1, C_DONE)] {
        let e = if w > 2.0 { 1.0 } else { 0.0 };
        let mut stroke = |a: [f32; 2], b: [f32; 2]| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy);
            let (u, v) = (dx / l, dy / l);
            let q = |c: [f32; 2], f: f32, s: f32| [p[0] + (c[0] + u * f - v * s) * k, p[1] + (c[1] + v * f + u * s) * k];
            d.quad([q(a, -e, -w), q(b, e, -w), q(b, e, w), q(a, -e, w)], color);
        };
        stroke([-3.5, -0.5], [-0.4, 2.6]);
        stroke([-0.9, 2.6], [5.0, -4.0]);
    }
}

fn dim_index(id: &str) -> Option<usize> {
    match id {
        "minecraft:overworld" => Some(0),
        "minecraft:the_nether" => Some(1),
        "minecraft:the_end" => Some(2),
        _ => None,
    }
}

fn inside(r: [f32; 4], m: [f32; 2]) -> bool {
    m[0] >= r[0] && m[0] < r[0] + r[2] && m[1] >= r[1] && m[1] < r[1] + r[3]
}

/// Une seed tapee comme dans le jeu : un nombre, sinon le hashCode Java du texte.
fn parse_seed(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    Some(s.parse().unwrap_or_else(|_| s.encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32)) as i64))
}

impl Ui {
    fn t(&self) -> &'static Strings {
        if self.french { &FR } else { &EN }
    }

    fn load(&mut self, host: &dyn ClientHost) {
        self.loaded = true;
        let Ok(p) = ConfigPath::new(FILE) else { return };
        let Ok(bytes) = host.data_files().read(&p) else { return };
        for line in String::from_utf8_lossy(&bytes).lines() {
            let mut f = line.splitn(3, '|');
            match (f.next(), f.next(), f.next()) {
                (Some("seed"), Some(v), Some(place)) => {
                    if let Ok(v) = v.parse() {
                        self.seeds.push((place.to_string(), v));
                    }
                }
                (Some("goal"), Some(v), Some(place)) => self.goals.extend(Spot::parse(v).map(|s| (place.to_string(), s))),
                (Some("done"), Some(v), Some(place)) => self.done.extend(Spot::parse(v).map(|s| (place.to_string(), s))),
                (Some("show"), Some(v), Some(name)) => {
                    if let Some(i) = FAMILIES.iter().position(|f| name == format!("{}{}", f.dim, f.keys[0])) {
                        self.shown[i] = v == "1";
                    }
                }
                _ => {}
            }
        }
    }

    fn save(&self, host: &dyn ClientHost) {
        let mut out = String::new();
        for (place, v) in &self.seeds {
            out.push_str(&format!("seed|{v}|{place}\n"));
        }
        for (f, on) in FAMILIES.iter().zip(self.shown) {
            out.push_str(&format!("show|{}|{}{}\n", on as u8, f.dim, f.keys[0]));
        }
        for (kind, list) in [("goal", &self.goals), ("done", &self.done)] {
            for (place, s) in list {
                out.push_str(&s.line(kind, place));
            }
        }
        if let Ok(p) = ConfigPath::new(FILE) {
            let _ = host.data_files().write(&p, out.as_bytes());
        }
    }

    /// Fin de partie : la seed ne doit pas servir au monde suivant.
    pub fn leave(&mut self) {
        self.host_seed = None;
        self.typed_seed = None;
        self.engine = None;
        self.map = Map::default();
        self.sent = None;
        self.open = false;
        self.input = None;
        self.place.clear();
        self.icons.clear();
        self.picked = None;
        self.face = None;
    }

    pub fn tick(&mut self, host: &mut dyn ClientHost, channel: &PayloadId) {
        if !self.loaded {
            self.load(&*host);
        }
        self.ticks = self.ticks.wrapping_add(1);
        let pressed = host.consume_click(MOD_ID, "open");
        if self.want_close {
            self.want_close = false;
            self.open = false;
            host.mod_screen_close(MOD_ID);
        }
        if self.grace > 0 {
            self.grace -= 1;
        } else if self.open && host.mod_screen() != Some(MOD_ID) {
            self.open = false;
            self.input = None;
        }
        let Some(player) = host.local_player() else { return };
        let e = player.entity();
        if pressed || self.ticks % 20 == 0 || self.place.is_empty() {
            self.session(&*host);
        }
        if pressed || self.face.is_none() {
            let mut f = TextProfile::default();
            let id = player.uuid();
            f.id = Some([(id >> 64) as u64, id as u64]);
            f.name = player.name(&*host);
            self.face = Some(f);
        }
        self.pos = e.position(&*host);
        if let Some(r) = e.rotation(&*host) {
            self.yaw = r[0];
        }
        let dim = e.level(&*host).and_then(|l| dim_index(&l.dimension_id().to_string()));
        if let Some(d) = dim {
            self.dim = d;
        }
        if pressed && !self.open && host.mod_screen_open(MOD_ID) {
            self.open = true;
            self.grace = 3;
            self.sent = None;
            self.begin();
        }
        if !self.open {
            return;
        }
        if self.grace == 0 {
            self.walk(&*host);
        }
        if self.host_seed.is_none() && (self.grace == 3 || self.ticks % 20 == 0) {
            let _ = host.send_payload_to_server(channel, PayloadBytes(vec![1].into()));
        }
        let Some(seed) = self.host_seed.or(self.typed_seed) else { return };
        if self.engine.as_ref().is_none_or(|e| e.seed != seed) {
            self.engine = Engine::new(seed);
            self.map = Map::default();
            self.sent = None;
            self.input = None;
        }
        // l'image part au plus dix fois par seconde pendant le calcul, tout de suite si la vue a bouge
        let v = self.window();
        if v.w > 0 && (self.sent != Some(v) || (self.map.dirty && self.ticks % 2 == 0)) {
            self.map.dirty = false;
            if host.mod_image(v.w as u32, v.h as u32, &self.map.image(v)) {
                self.sent = Some(v);
            }
        }
    }

    /// Ouverture : seed deja tapee pour ce serveur, vue centree sur le joueur.
    fn begin(&mut self) {
        self.typed_seed = self.seeds.iter().find(|s| !self.local && s.0 == self.place).map(|s| s.1);
        self.input = None;
        self.go_home();
    }

    /// Langue, monde en cours et icones : lus des l'entree en jeu, le guidage en a besoin carte fermee.
    fn session(&mut self, host: &dyn ClientHost) {
        let s = host.client_session();
        self.french = s.client_language().is_some_and(|l| l.starts_with("fr"));
        if let Some(c) = s.client_server() {
            self.local = c.integrated_local;
            self.place = c.save_folder.or(c.address).or(c.name).unwrap_or_default().replace(['|', '\n'], " ");
        }
        if self.items.is_empty() {
            self.items = FAMILIES.iter().map(|f| Identifier::parse(f.item).ok().and_then(|i| host.item_key(&i))).collect();
        }
    }

    fn go_home(&mut self) {
        self.set_dim(self.dim);
        if let Some(p) = self.pos {
            self.center = [p[0], p[2]];
        }
    }

    fn set_dim(&mut self, dim: usize) {
        let old = self.plane.dim;
        // un bloc du Nether vaut huit blocs de l'Overworld
        let k = match (old, dim) {
            (0, 1) => 0.125,
            (1, 0) => 8.0,
            _ => 1.0,
        };
        self.center = self.center.map(|c| c * k);
        if (old == 2) != (dim == 2) {
            self.center = match self.pos {
                Some(p) if dim == self.dim => [p[0], p[2]],
                _ => [0.0; 2],
            };
        }
        self.plane.dim = dim;
        if dim != 0 {
            self.plane.layer = 0;
        }
    }

    /// Blocs par pixel d'interface.
    fn scale(&self) -> f64 {
        self.plane.cell() as f64 / PX
    }

    fn to_world(&self, m: [f32; 2]) -> [f64; 2] {
        std::array::from_fn(|i| self.center[i] + (m[i] - self.size[i] / 2.0) as f64 * self.scale())
    }

    fn to_screen(&self, x: f64, z: f64) -> [f32; 2] {
        let p = [x, z];
        std::array::from_fn(|i| ((p[i] - self.center[i]) / self.scale()) as f32 + self.size[i] / 2.0)
    }

    fn window(&self) -> Window {
        let c = self.plane.cell() as f64;
        let n = |i: usize| ((self.size[i] as f64 / PX).ceil() as i32 + 1 + 2 * MARGIN).min(1024);
        let at = |i: usize| (self.center[i] / c - self.size[i] as f64 / PX / 2.0).floor() as i64 - MARGIN as i64;
        if self.size[0] <= 0.0 {
            return Window::default();
        }
        Window { plane: self.plane, x: at(0), z: at(1), w: n(0), h: n(1) }
    }

    fn buttons(&self, d: &dyn DrawContext) -> Vec<Button> {
        let t = self.t();
        let mut out = Vec::new();
        let mut x = 4.0;
        let mut add = |x: &mut f32, act: Act, label: &str, on: bool| {
            let w = d.text_width(label) + 10.0;
            out.push(Button { rect: [*x, 3.0, w, 14.0], act, label: label.to_string(), on });
            *x += w + 2.0;
        };
        for (i, n) in DIMS.into_iter().enumerate() {
            add(&mut x, Act::Dim(i), n, self.plane.dim == i);
        }
        if self.plane.dim == 0 {
            x += 8.0;
            add(&mut x, Act::Layer(0), t.surface, self.plane.layer == 0);
            add(&mut x, Act::Layer(1), t.caves, self.plane.layer == 1);
        }
        x += 8.0;
        add(&mut x, Act::Me, t.me, false);
        add(&mut x, Act::Zoom(1), "-", false);
        add(&mut x, Act::Zoom(-1), "+", false);
        if !self.local {
            add(&mut x, Act::Seed, t.seed, false);
        }
        let px = self.size[0] - PANEL;
        for (row, (i, f)) in FAMILIES.iter().enumerate().filter(|(_, f)| f.dim == self.plane.dim).enumerate() {
            let rect = [px, BAR + 16.0 + row as f32 * ROW, PANEL, ROW];
            out.push(Button { rect, act: Act::Family(i), label: (if self.french { f.fr } else { f.en }).to_string(), on: self.shown[i] });
        }
        out
    }

    pub fn render(&mut self, host: &dyn ClientHost, d: &mut dyn DrawContext, mouse: [f32; 2]) {
        self.size = d.size();
        let [w, h] = self.size;
        d.fill([0.0, 0.0, w, h], C_BG);
        let v = self.window();
        let near = self.plane.lod <= STRUCT_LOD;
        let (a, b) = (self.to_world([0.0, 0.0]), self.to_world([w, h]));
        let area = [a[0] as i64, a[1] as i64, b[0] as i64, b[1] as i64];
        let rows = FAMILIES.iter().filter(|f| f.dim == self.plane.dim).count() as f32;
        let panel = [w - PANEL, BAR, PANEL, 18.0 + rows * ROW];
        let (cx, cz) = (self.center[0] as i64, self.center[1] as i64);
        if let Some(e) = &mut self.engine {
            // une tranche de calcul par image du jeu : Horizon arrete un mod apres 100 ms
            let seen = |p: (i32, i32)| (area[0] - 200..area[2] + 200).contains(&(p.0 as i64)) && (area[1] - 200..area[3] + 200).contains(&(p.1 as i64));
            let zone = (near && self.map.work_zones(e, self.plane.dim, area))
                || (near && self.plane.dim == 0 && e.work_strongholds(cx, cz, 4, &seen));
            let budget = match (self.plane.dim, self.plane.layer) {
                (0, 0) => 700,
                (1, _) => 3000,
                _ => 220,
            };
            self.map.work(e, v, if zone { budget / 4 } else { budget });
        }
        // l'image envoyee garde sa place dans le monde : elle suit le glissement et le zoom
        if let Some(s) = self.sent.filter(|s| s.plane.dim == self.plane.dim && s.plane.layer == self.plane.layer) {
            let c = s.plane.cell() as f64;
            let p = self.to_screen(s.x as f64 * c, s.z as f64 * c);
            let k = (c / self.scale()) as f32;
            d.sprite(IMAGE, [0.0, 0.0, s.w as f32, s.h as f32], [p[0], p[1], s.w as f32 * k, s.h as f32 * k], None);
        }

        self.panel = panel;
        self.icons.clear();
        if self.engine.is_some() {
            let icon = [12.0, 12.0, 11.0, 8.0][self.plane.lod.min(STRUCT_LOD) as usize];
            let mut marks: Vec<(usize, i32, i32)> = Vec::new();
            if near {
                marks.extend(self.map.markers(self.plane.dim, area).filter(|m| self.shown[m.family]).map(|m| (m.family, m.x, m.z)));
            }
            if let (0, true, Some(e)) = (self.plane.dim, self.shown[STRONGHOLD], &self.engine) {
                marks.extend(e.strongholds.iter().map(|s| (STRONGHOLD, s.pos().0, s.pos().1)));
            }
            for (f, x, z) in marks {
                let p = self.to_screen(x as f64, z as f64);
                if p[0] < -8.0 || p[1] < BAR - 8.0 || p[0] > w + 8.0 || p[1] > h + 8.0 {
                    continue;
                }
                let r = icon / 2.0;
                d.fill([p[0] - r - 1.0, p[1] - r - 1.0, icon + 2.0, icon + 2.0], 0xC0101214);
                if let Some(Some(k)) = self.items.get(f) {
                    d.item(*k, [p[0] - r, p[1] - r], icon);
                }
                let spot = Spot { dim: self.plane.dim, family: f, x, z };
                if self.is_done(&spot) {
                    d.fill([p[0] - r - 1.0, p[1] - r - 1.0, icon + 2.0, icon + 2.0], 0x90101214);
                    check(d, [p[0] + r - 2.0, p[1] + r - 3.0], icon / 12.0);
                }
                self.icons.push((p, r + 1.0, spot));
            }
        }
        if let Some(g) = self.goal().filter(|g| g.dim == self.plane.dim) {
            let p = self.to_screen(g.x as f64, g.z as f64);
            let r = 9.0;
            for e in [[-r, -r, 2.0 * r, 1.5], [-r, r - 1.5, 2.0 * r, 1.5], [-r, -r, 1.5, 2.0 * r], [r - 1.5, -r, 1.5, 2.0 * r]] {
                d.fill([p[0] + e[0], p[1] + e[1], e[2], e[3]], C_GOAL);
            }
        }
        self.draw_player(d);

        // barre, liste des structures
        let t = self.t();
        d.fill([0.0, 0.0, w, BAR], C_PANEL);
        d.fill(panel, C_PANEL);
        d.text(if near { t.structures } else { t.zoom_in }, [w - PANEL + 6.0, BAR + 5.0], if near { C_TEXT } else { C_DIM }, false);
        let buttons = self.buttons(&*d);
        self.rects = buttons.iter().map(|b| (b.rect, b.act)).collect();
        for b in buttons {
            let hot = inside(b.rect, mouse);
            let [x, y, bw, bh] = b.rect;
            if let Act::Family(i) = b.act {
                if hot {
                    d.fill(b.rect, C_HOVER);
                }
                if let Some(Some(k)) = self.items.get(i) {
                    d.item(*k, [x + 5.0, y + 1.0], 10.0);
                }
                if !b.on {
                    d.fill([x + 5.0, y + 1.0, 10.0, 10.0], 0xB01B1D21);
                }
                d.text(&b.label, [x + 19.0, y + 2.0], if b.on { C_TEXT } else { C_DIM }, false);
            } else {
                d.fill([x, y, bw, bh], if b.on { C_ON } else if hot { C_HOVER } else { 0 });
                d.text(&b.label, [x + 5.0, y + 3.0], if b.on || hot { C_TEXT } else { C_DIM }, false);
            }
        }

        // sous la souris : coordonnees et biome
        if self.engine.is_some() {
            let lw = d.text_width(t.help);
            d.fill([w - lw - 12.0, h - 14.0, lw + 12.0, 14.0], C_PANEL);
            d.text(t.help, [w - lw - 6.0, h - 11.0], C_DIM, false);
            let m = self.to_world(mouse);
            let (x, z) = (m[0].floor() as i32, m[1].floor() as i32);
            if !self.over_ui(mouse) {
                let line = format!("X {x}  Z {z}   {}", self.biome_name(host, x, z));
                let lw = d.text_width(&line);
                d.fill([0.0, h - 14.0, lw + 12.0, 14.0], C_PANEL);
                d.text(&line, [6.0, h - 11.0], C_TEXT, false);
            }
            if self.map.busy {
                let lw = d.text_width(t.computing);
                d.text(t.computing, [w - PANEL - lw - 6.0, 6.0], C_DIM, false);
            }
        }
        if let Some(Spot { family: f, x, z, .. }) = self.icon_at(mouse) {
            let mut name = (if self.french { FAMILIES[f].fr } else { FAMILIES[f].en }).to_string();
            if self.plane.dim == 2 {
                name.push_str(t.unsure);
            }
            let name = name.as_str();
            let mut l2 = format!("X {x}  Z {z}");
            if let Some(p) = self.pos.filter(|_| self.dim == self.plane.dim) {
                let dist = ((x as f64 - p[0]).powi(2) + (z as f64 - p[2]).powi(2)).sqrt() as i64;
                l2.push_str(&format!("   {dist} {}", t.blocks));
            }
            let spot = Spot { dim: self.plane.dim, family: f, x, z };
            let left = if self.goal() == Some(spot) { t.stop } else { t.go };
            let right = if self.is_done(&spot) { t.undo } else { t.tick };
            let lines = [(name, C_TEXT), (l2.as_str(), C_DIM), (left, C_GOAL), (right, C_DONE)];
            let bw = lines.iter().map(|l| d.text_width(l.0)).fold(0.0, f32::max) + 10.0;
            let x0 = (mouse[0] + 8.0).min(w - bw - 2.0);
            let y0 = (mouse[1] + 8.0).min(h - 48.0);
            d.fill([x0, y0, bw, 46.0], 0xF0101214);
            for (i, (text, color)) in lines.into_iter().enumerate() {
                d.text(text, [x0 + 5.0, y0 + 3.0 + i as f32 * 10.0 + if i > 1 { 2.0 } else { 0.0 }], color, false);
            }
        }
        self.draw_input(d);
    }

    fn over_ui(&self, m: [f32; 2]) -> bool {
        m[1] < BAR || inside(self.panel, m)
    }

    /// Icone sous la souris, celle du dessus d'abord.
    fn icon_at(&self, m: [f32; 2]) -> Option<Spot> {
        let hit = |i: &&([f32; 2], f32, Spot)| (m[0] - i.0[0]).abs() <= i.1 && (m[1] - i.0[1]).abs() <= i.1;
        self.icons.iter().rev().filter(|_| !self.over_ui(m)).find(hit).map(|i| i.2)
    }

    fn goal(&self) -> Option<Spot> {
        self.goals.iter().find(|g| g.0 == self.place).map(|g| g.1)
    }

    fn is_done(&self, s: &Spot) -> bool {
        self.done.iter().any(|d| d.1 == *s && d.0 == self.place)
    }

    /// Hors de la carte : structure choisie, coordonnees, distance et boussole du jeu tournee vers elle.
    pub fn draw_guide(&self, host: &dyn ClientHost, d: &mut dyn DrawContext) {
        let Some(g) = self.goal() else { return };
        let Some(e) = host.local_player().map(|p| p.entity()) else { return };
        let (Some(p), Some(rot)) = (e.position(host), e.rotation(host)) else { return };
        let t = self.t();
        let f = &FAMILIES[g.family];
        let name = if self.french { f.fr } else { f.en };
        let mut line = format!("X {}  Z {}", g.x, g.z);
        let mut needle = None;
        let mut color = C_DIM;
        if let Some(at) = g.seen_from(self.dim) {
            let (dx, dz) = (at[0] - p[0], at[1] - p[2]);
            let dist = dx.hypot(dz);
            if g.dim != self.dim {
                // par le portail : on vise l'endroit correspondant dans cette dimension
                line = format!("{} X {}  Z {}", DIMS[self.dim], at[0].round(), at[1].round());
            }
            if dist < 24.0 {
                line = t.here.to_string();
                color = C_DONE;
            } else {
                line.push_str(&format!("   {} {}", dist as i64, t.blocks));
                needle = Some((-dx).atan2(dz) as f32 - rot[0].to_radians());
            }
        } else {
            line = format!("{}  {line}", DIMS[g.dim]);
        }
        let tw = d.text_width(name).max(d.text_width(&line));
        let w = 24.0 + tw + if needle.is_some() { 30.0 } else { 6.0 };
        // sous la barre de boss, entre les deux colonnes de F3
        let w = w.round();
        let (x, y) = (((d.size()[0] - w) / 2.0).round(), 22.0);
        d.fill([x, y, w, 24.0], 0xB0101214);
        if let Some(Some(k)) = self.items.get(g.family) {
            d.item(*k, [x + 4.0, y + 4.0], 16.0);
        }
        d.text(name, [x + 24.0, y + 3.0], C_TEXT, false);
        d.text(&line, [x + 24.0, y + 13.0], color, false);
        if let Some(a) = needle {
            // la boussole du jeu : 32 dessins, le 16 pointe droit devant
            let turn = a / std::f32::consts::TAU;
            let i = (16 + (turn * 32.0).round() as i32).rem_euclid(32);
            let o = [x + w - 21.0, y + 4.0];
            // `tex` egal a `src` : le dessin entier, quelle que soit sa taille dans le pack de textures
            let _ = d.gui_paint(&[GuiDraw::Blit {
                texture: format!("item/compass_{i:02}").into(),
                blend: Blend::Textured,
                x: o[0] as i32,
                y: o[1] as i32,
                w: 16,
                h: 16,
                uv: [0.0; 2],
                src: [16, 16],
                tex: [16, 16],
                color: 0xFFFFFFFF,
            }]);
        }
    }

    fn biome_name(&self, host: &dyn ClientHost, x: i32, z: i32) -> String {
        let id = self.engine.as_ref().map_or(255, |e| e.biome(self.plane.dim, self.plane.layer, x, z));
        BIOMES.get(id as usize).map(|b| host.translate(&format!("biome.minecraft.{}", b.0)).unwrap_or_else(|| b.0.replace('_', " "))).unwrap_or_default()
    }

    /// Tete du joueur a sa place, avec son champ de vision ; entre Nether et Overworld, sa position convertie.
    fn draw_player(&self, d: &mut dyn DrawContext) {
        let Some(p) = self.pos else { return };
        let k = match (self.dim, self.plane.dim) {
            (a, b) if a == b => 1.0,
            (0, 1) => 0.125,
            (1, 0) => 8.0,
            _ => return,
        };
        let c = self.to_screen(p[0] * k, p[2] * k).map(f32::round);
        if (0..2).any(|i| c[i] < -20.0 || c[i] > self.size[i] + 20.0) {
            return;
        }
        let here = if self.dim == self.plane.dim { 0xFFFFFFFF } else { 0xFFB0B4BA };
        // champ de vision : un eventail clair qui s'efface en s'eloignant
        let at = |r: f32, deg: f32| {
            let (s, co) = (self.yaw + deg).to_radians().sin_cos();
            [c[0] - s * r, c[1] + co * r]
        };
        for ring in 0..8 {
            let (r0, r1) = (6.0 + ring as f32 * 3.0, 9.0 + ring as f32 * 3.0);
            let color = (0x90 - ring * 0x11) << 24 | (here & 0xFFFFFF);
            for k in -3..3 {
                let (a0, a1) = (k as f32 * 10.0, (k + 1) as f32 * 10.0);
                d.quad([at(r0, a0), at(r1, a0), at(r1, a1), at(r0, a1)], color);
            }
        }
        d.fill([c[0] - 8.0, c[1] - 8.0, 16.0, 16.0], 0xFF101214);
        d.fill([c[0] - 7.0, c[1] - 7.0, 14.0, 14.0], here);
        let Some(profile) = self.face.clone() else { return };
        let head = Text::new(TextContent::Object(TextObject::Player { profile, hat: true, fallback: None }));
        let _ = d.gui_paint(&[
            GuiDraw::Push(vec![PoseOp::Translate(c[0] - 6.0, c[1] - 5.0), PoseOp::Scale(1.5, 1.5)]),
            GuiDraw::Text { text: head, x: 0, y: 0, color: 0xFFFFFFFF, shadow: false },
            GuiDraw::Pop,
        ]);
    }

    /// Fenetre de saisie : demandee, ou affichee quand le serveur ne donne pas sa seed.
    fn draw_input(&self, d: &mut dyn DrawContext) {
        let missing = self.engine.is_none() && self.host_seed.is_none();
        if self.input.is_none() && (!missing || self.local) {
            return;
        }
        let t = self.t();
        let help = if missing { t.waiting } else { t.ask_help };
        let w = (d.text_width(help) + 20.0).max(220.0);
        let (x, y) = ((self.size[0] - w) / 2.0, self.size[1] / 2.0 - 30.0);
        d.fill([x, y, w, 60.0], 0xF01B1D21);
        d.text(t.ask, [x + 10.0, y + 8.0], C_TEXT, false);
        d.fill([x + 10.0, y + 21.0, w - 20.0, 14.0], 0xFF0C0D0F);
        let caret = if self.ticks / 10 % 2 == 0 { "_" } else { "" };
        d.text(&format!("{}{caret}", self.input.as_deref().unwrap_or("")), [x + 14.0, y + 24.0], C_TEXT, false);
        d.text(help, [x + 10.0, y + 43.0], C_DIM, false);
    }

    fn typing(&self) -> bool {
        self.input.is_some() || (!self.local && self.engine.is_none())
    }

    pub fn click(&mut self, host: &dyn ClientHost, m: [f32; 2], button: i32) {
        self.grab = false;
        self.picked = None;
        self.moved = 0.0;
        let spot = self.icon_at(m).filter(|s| self.settled(s));
        if let (1, Some(s)) = (button, spot) {
            if self.is_done(&s) {
                self.done.retain(|d| d.1 != s || d.0 != self.place);
            } else {
                self.done.push((self.place.clone(), s));
                self.goals.retain(|g| g.1 != s || g.0 != self.place);
            }
            self.save(host);
        }
        if button != 0 {
            return;
        }
        let Some(act) = self.hit(m) else {
            self.grab = m[1] >= BAR;
            self.picked = spot;
            return;
        };
        match act {
            Act::Dim(i) => self.set_dim(i),
            Act::Layer(l) => self.plane.layer = l,
            Act::Me => self.go_home(),
            Act::Zoom(by) => self.zoom(self.size.map(|s| s / 2.0), by),
            Act::Seed => self.input = Some(String::new()),
            Act::Family(i) => {
                self.shown[i] = !self.shown[i];
                self.save(host);
            }
        }
    }

    fn hit(&self, m: [f32; 2]) -> Option<Act> {
        self.rects.iter().find(|b| inside(b.0, m)).map(|b| b.1)
    }

    /// Une forteresse n'a sa place definitive qu'une fois son biome trouve.
    fn settled(&self, s: &Spot) -> bool {
        s.family != STRONGHOLD || self.engine.as_ref().is_some_and(|e| e.strongholds.iter().any(|k| k.done() && k.pos() == (s.x, s.z)))
    }

    /// Un clic sans glisser sur une structure : y aller, ou ne plus y aller.
    pub fn release(&mut self, host: &dyn ClientHost, button: i32) {
        let Some(s) = self.picked.take().filter(|_| button == 0 && self.moved < 4.0) else { return };
        let same = self.goal() == Some(s);
        self.goals.retain(|g| g.0 != self.place);
        if !same {
            self.goals.push((self.place.clone(), s));
        }
        self.save(host);
    }

    pub fn drag(&mut self, delta: [f32; 2]) {
        self.moved += delta[0].abs() + delta[1].abs();
        if self.grab {
            let k = self.scale();
            self.center = std::array::from_fn(|i| (self.center[i] - delta[i] as f64 * k).clamp(-3e7, 3e7));
        }
    }

    pub fn wheel(&mut self, m: [f32; 2], by: f64) {
        if by != 0.0 {
            self.zoom(m, if by > 0.0 { -1 } else { 1 });
        }
    }

    /// Change d'echelle en gardant le point `m` sous la souris.
    fn zoom(&mut self, m: [f32; 2], by: i32) {
        let before = self.to_world(m);
        self.plane.lod = self.plane.lod.saturating_add_signed(by).min(MAX_LOD);
        let after = self.to_world(m);
        self.center = std::array::from_fn(|i| (self.center[i] + before[i] - after[i]).clamp(-3e7, 3e7));
    }

    pub fn pressed(&mut self, key: &str) {
        if !self.open {
            self.opener = key.to_string();
        }
    }

    /// Fleches, ou touches a la place de WASD : la vue avance tant qu'elles sont tenues.
    fn walk(&mut self, host: &dyn ClientHost) {
        if self.typing() {
            return;
        }
        let held = |a: &str, b: &str| (host.is_key_down(a) || host.is_key_down(b)) as i32 as f64;
        let by = [
            held("key.keyboard.right", "key.keyboard.d") - held("key.keyboard.left", "key.keyboard.a"),
            held("key.keyboard.down", "key.keyboard.s") - held("key.keyboard.up", "key.keyboard.w"),
        ];
        let k = self.scale() * 12.0;
        self.center = std::array::from_fn(|i| (self.center[i] + by[i] * k).clamp(-3e7, 3e7));
    }

    pub fn typed(&mut self, c: char) {
        if self.grace == 0 && self.typing() && !c.is_control() {
            let s = self.input.get_or_insert_default();
            if s.chars().count() < 32 {
                s.push(c);
            }
        }
    }

    /// Vrai si la touche a servi ici ; sinon le jeu la traite (Echap ferme l'ecran).
    pub fn key(&mut self, host: &dyn ClientHost, key: &str, repeat: bool) -> bool {
        if self.typing() {
            if key.ends_with("escape") {
                return self.engine.is_some() && self.input.take().is_some();
            }
            if key.ends_with("backspace") {
                self.input.get_or_insert_default().pop();
            } else if key.ends_with("enter") {
                if let Some(seed) = self.input.as_deref().and_then(parse_seed) {
                    self.input = None;
                    self.typed_seed = Some(seed);
                    self.host_seed = None;
                    self.seeds.retain(|s| s.0 != self.place);
                    self.seeds.push((self.place.clone(), seed));
                    self.save(host);
                }
            }
            return true;
        }
        if key == self.opener && !repeat && self.grace == 0 {
            self.want_close = true;
            return true;
        }
        false
    }
}
