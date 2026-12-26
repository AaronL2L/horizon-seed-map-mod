//! Familles de structures et textes de l'interface, en francais et en anglais.

/// Une famille de structures : debuts d'identifiant, dimension, noms, objet du jeu servant d'icone, visible par defaut.
pub struct Family {
    pub keys: &'static [&'static str],
    pub dim: usize,
    pub fr: &'static str,
    pub en: &'static str,
    pub item: &'static str,
    pub shown: bool,
}

const fn f(keys: &'static [&'static str], dim: usize, fr: &'static str, en: &'static str, item: &'static str, shown: bool) -> Family {
    Family { keys, dim, fr, en, item, shown }
}

pub const STRONGHOLD: usize = 1;
pub const FAMILIES: [Family; 21] = [
    f(&["village"], 0, "Village", "Village", "minecraft:bell", true),
    f(&["stronghold"], 0, "Forteresse", "Stronghold", "minecraft:ender_eye", true),
    f(&["ancient_city"], 0, "Cité antique", "Ancient city", "minecraft:echo_shard", true),
    f(&["trial_chambers"], 0, "Salle des épreuves", "Trial chambers", "minecraft:trial_key", true),
    f(&["mansion"], 0, "Manoir", "Woodland mansion", "minecraft:totem_of_undying", true),
    f(&["monument"], 0, "Monument océanique", "Ocean monument", "minecraft:prismarine_shard", true),
    f(&["pillager_outpost"], 0, "Avant-poste", "Pillager outpost", "minecraft:crossbow", true),
    f(&["desert_pyramid"], 0, "Pyramide du désert", "Desert pyramid", "minecraft:tnt", true),
    f(&["jungle_pyramid", "jungle_temple"], 0, "Temple de la jungle", "Jungle temple", "minecraft:mossy_cobblestone", true),
    f(&["igloo"], 0, "Igloo", "Igloo", "minecraft:snow_block", true),
    f(&["swamp_hut"], 0, "Cabane de sorcière", "Swamp hut", "minecraft:cauldron", true),
    f(&["trail_ruins"], 0, "Ruines de sentier", "Trail ruins", "minecraft:brush", false),
    f(&["ruined_portal"], 0, "Portail en ruine", "Ruined portal", "minecraft:crying_obsidian", false),
    f(&["shipwreck"], 0, "Épave", "Shipwreck", "minecraft:oak_boat", false),
    f(&["ocean_ruin"], 0, "Ruines sous-marines", "Ocean ruins", "minecraft:trident", false),
    f(&["buried_treasure"], 0, "Trésor enterré", "Buried treasure", "minecraft:heart_of_the_sea", false),
    f(&["abandoned_camp"], 0, "Camp abandonné", "Abandoned camp", "minecraft:campfire", false),
    f(&["fortress", "nether_fortress"], 1, "Forteresse", "Nether fortress", "minecraft:blaze_rod", true),
    f(&["bastion"], 1, "Vestige de bastion", "Bastion remnant", "minecraft:gilded_blackstone", true),
    f(&["ruined_portal"], 1, "Portail en ruine", "Ruined portal", "minecraft:crying_obsidian", false),
    f(&["end_city"], 2, "Cité de l'End", "End city", "minecraft:shulker_shell", true),
];

pub fn family(dim: usize, id: &str) -> Option<usize> {
    let id = id.rsplit(':').next().unwrap_or(id);
    FAMILIES.iter().position(|f| f.dim == dim && f.keys.iter().any(|k| id.starts_with(k)))
}

pub struct Strings {
    pub surface: &'static str,
    pub caves: &'static str,
    pub me: &'static str,
    pub seed: &'static str,
    pub structures: &'static str,
    pub zoom_in: &'static str,
    pub computing: &'static str,
    pub blocks: &'static str,
    pub ask: &'static str,
    pub ask_help: &'static str,
    pub waiting: &'static str,
    /// Cites de l'End : le relief exact n'est pas calcule, environ une sur deux existe.
    pub unsure: &'static str,
    pub help: &'static str,
    pub go: &'static str,
    pub stop: &'static str,
    pub tick: &'static str,
    pub undo: &'static str,
    pub here: &'static str,
}

pub const FR: Strings = Strings {
    surface: "Surface",
    caves: "Grottes",
    me: "Ma position",
    seed: "Seed",
    structures: "Structures",
    zoom_in: "Zoome pour les voir",
    computing: "Calcul en cours",
    blocks: "blocs",
    ask: "Seed du monde",
    ask_help: "Un nombre ou un texte, puis Entrée",
    waiting: "Le serveur ne donne pas sa seed. Tape-la si tu la connais.",
    unsure: " (une sur deux existe)",
    help: "Glisser ou flèches : bouger   Molette : zoom   Échap : fermer",
    go: "Clic gauche : y aller",
    stop: "Clic gauche : ne plus y aller",
    tick: "Clic droit : marquer comme fait",
    undo: "Clic droit : enlever la coche",
    here: "Tu y es",
};

pub const EN: Strings = Strings {
    surface: "Surface",
    caves: "Caves",
    me: "My position",
    seed: "Seed",
    structures: "Structures",
    zoom_in: "Zoom in to see them",
    computing: "Computing",
    blocks: "blocks",
    ask: "World seed",
    ask_help: "A number or text, then Enter",
    waiting: "The server does not share its seed. Type it if you know it.",
    unsure: " (about half exist)",
    help: "Drag or arrows: move   Wheel: zoom   Esc: close",
    go: "Left click: go there",
    stop: "Left click: stop guiding",
    tick: "Right click: mark as done",
    undo: "Right click: remove the tick",
    here: "You are here",
};
