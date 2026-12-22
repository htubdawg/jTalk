//! Wildlife calls for jSword: mammals, birds, insects, frogs and reptiles,
//! rendered from seeded procedural models. See `docs/animal-voices-plan.md`.
//!
//! The engine is separate from the speech renderer, so speech and singing
//! output cannot change when it does.

mod birds;
mod dsp;
mod insects;
mod kit;
mod mammals;
mod reptiles;
mod source;
mod wild_birds;
mod wild_mammals;
mod wild_small;

use crate::{Audio, Result, invalid};
use dsp::{Rng, Svf};

/// Per-call controls. `None` takes the sound's own default.
#[derive(Clone, Copy, Debug, Default)]
pub struct CallOptions {
    pub seed: u64,
    /// Body size, 0 (small) to 1 (large).
    pub size: Option<f64>,
    /// Calm (0) to frantic (1).
    pub arousal: Option<f64>,
}

/// Resolved controls passed to a sound's renderer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Params {
    pub size: f64,
    pub arousal: f64,
    /// For loops: seconds to render (loop length plus crossfade).
    pub length: f64,
}

type Renderer = fn(&Params, f64, &mut Rng) -> Vec<f64>;

/// One sound in the catalogue.
pub struct Sound {
    /// jSword animal kind.
    pub kind: &'static str,
    /// jSword clip the sound is for: `call`, `threat`, `hurt`, `ambience`...
    pub clip: &'static str,
    pub sound: &'static str,
    /// Seamless ambience loop rather than a one-shot.
    pub looped: bool,
    /// How the model was set: measured against references, or not yet.
    pub basis: &'static str,
    size: f64,
    arousal: f64,
    render: Renderer,
}

const MEASURED: &str = "tuned to measured references";
const UNMEASURED: &str = "from published values; not yet measured against recordings";
const PROXY_WOLF: &str = "gray wolf proxy (extinct kind); from published values";
const PROXY_OTTER: &str = "Eurasian otter proxy (extinct kind); from published values";
const PROXY_SEA_LION: &str = "California sea lion proxy (extinct kind); from published values";

macro_rules! sound {
    ($kind:literal, $clip:literal, $sound:literal, $size:expr, $arousal:expr, $basis:expr, $render:path) => {
        Sound {
            kind: $kind,
            clip: $clip,
            sound: $sound,
            looped: false,
            basis: $basis,
            size: $size,
            arousal: $arousal,
            render: $render,
        }
    };
    (loop $kind:literal, $sound:literal, $basis:expr, $render:path) => {
        Sound {
            kind: $kind,
            clip: "ambience",
            sound: $sound,
            looped: true,
            basis: $basis,
            size: 0.5,
            arousal: 0.5,
            render: $render,
        }
    };
}

/// Every sound jTalk can render, in catalogue order.
pub static SOUNDS: &[Sound] = &[
    sound!(
        "shiba_inu",
        "call",
        "bark",
        0.2,
        0.55,
        MEASURED,
        mammals::dog_bark
    ),
    sound!(
        "shiba_inu",
        "call",
        "bark_bout",
        0.2,
        0.6,
        MEASURED,
        mammals::dog_bark_bout
    ),
    sound!(
        "shiba_inu",
        "threat",
        "growl",
        0.2,
        0.6,
        UNMEASURED,
        mammals::dog_growl
    ),
    sound!(
        "shiba_inu",
        "call",
        "whine",
        0.2,
        0.4,
        UNMEASURED,
        mammals::dog_whine
    ),
    sound!(
        "shiba_inu",
        "hurt",
        "yelp",
        0.2,
        0.9,
        UNMEASURED,
        mammals::dog_yelp_hurt
    ),
    sound!(
        "akita_inu",
        "call",
        "bark",
        0.85,
        0.5,
        MEASURED,
        mammals::dog_bark
    ),
    sound!(
        "akita_inu",
        "call",
        "bark_bout",
        0.85,
        0.55,
        MEASURED,
        mammals::dog_bark_bout
    ),
    sound!(
        "akita_inu",
        "threat",
        "growl",
        0.85,
        0.6,
        UNMEASURED,
        mammals::dog_growl
    ),
    sound!(
        "akita_inu",
        "call",
        "whine",
        0.85,
        0.4,
        UNMEASURED,
        mammals::dog_whine
    ),
    sound!(
        "akita_inu",
        "hurt",
        "yelp",
        0.85,
        0.9,
        UNMEASURED,
        mammals::dog_yelp_hurt
    ),
    sound!(
        "japanese_wolf",
        "call",
        "howl",
        0.6,
        0.5,
        PROXY_WOLF,
        mammals::wolf_howl
    ),
    sound!(
        "japanese_wolf",
        "call",
        "chorus",
        0.6,
        0.6,
        PROXY_WOLF,
        mammals::wolf_chorus
    ),
    sound!(
        "japanese_wolf",
        "threat",
        "growl",
        0.6,
        0.7,
        PROXY_WOLF,
        mammals::wolf_growl
    ),
    sound!(
        "japanese_wolf",
        "hurt",
        "yelp",
        0.6,
        0.9,
        PROXY_WOLF,
        mammals::wolf_yelp
    ),
    sound!(
        "japanese_bobtail_cat",
        "call",
        "meow",
        0.5,
        0.5,
        UNMEASURED,
        mammals::cat_meow
    ),
    sound!(
        "japanese_bobtail_cat",
        "call",
        "purr",
        0.5,
        0.2,
        UNMEASURED,
        mammals::cat_purr
    ),
    sound!(
        "japanese_bobtail_cat",
        "threat",
        "hiss",
        0.5,
        0.7,
        UNMEASURED,
        mammals::cat_hiss
    ),
    sound!(
        "japanese_bobtail_cat",
        "threat",
        "growl",
        0.5,
        0.6,
        UNMEASURED,
        mammals::cat_growl
    ),
    sound!(
        "japanese_bobtail_cat",
        "call",
        "yowl",
        0.5,
        0.7,
        UNMEASURED,
        mammals::cat_yowl
    ),
    sound!(
        "japanese_bobtail_cat",
        "hurt",
        "screech",
        0.5,
        1.0,
        UNMEASURED,
        mammals::cat_screech
    ),
    sound!(
        "cattle",
        "call",
        "moo",
        0.8,
        0.3,
        UNMEASURED,
        mammals::cattle_moo
    ),
    sound!(
        "cattle",
        "hurt",
        "bellow",
        0.8,
        0.9,
        UNMEASURED,
        mammals::cattle_bellow
    ),
    sound!(
        "wild_boar",
        "call",
        "grunt",
        0.8,
        0.4,
        UNMEASURED,
        mammals::boar_grunt
    ),
    sound!(
        "wild_boar",
        "threat",
        "snort",
        0.8,
        0.8,
        UNMEASURED,
        mammals::boar_snort
    ),
    sound!(
        "wild_boar",
        "hurt",
        "squeal",
        0.8,
        1.0,
        UNMEASURED,
        mammals::boar_squeal
    ),
    sound!(
        "wild_boar_piglet",
        "hurt",
        "squeal",
        0.1,
        1.0,
        UNMEASURED,
        mammals::boar_squeal
    ),
    sound!(
        "japanese_macaque",
        "call",
        "coo",
        0.5,
        0.4,
        MEASURED,
        mammals::macaque_coo
    ),
    sound!(
        "japanese_macaque",
        "hurt",
        "scream",
        0.5,
        1.0,
        UNMEASURED,
        mammals::macaque_scream
    ),
    sound!(
        "large_billed_crow",
        "call",
        "caw",
        0.5,
        0.5,
        MEASURED,
        birds::large_billed_crow_caw
    ),
    sound!(
        "large_billed_crow",
        "threat",
        "alarm",
        0.5,
        1.0,
        MEASURED,
        birds::large_billed_crow_alarm
    ),
    sound!(
        "carrion_crow",
        "call",
        "caw",
        0.5,
        0.5,
        MEASURED,
        birds::carrion_crow_caw
    ),
    sound!(
        "carrion_crow",
        "threat",
        "alarm",
        0.5,
        1.0,
        MEASURED,
        birds::carrion_crow_alarm
    ),
    sound!(
        "ural_owl",
        "call",
        "hoot",
        0.5,
        0.3,
        UNMEASURED,
        birds::ural_owl_hoot
    ),
    sound!(
        "ural_owl",
        "call",
        "bark",
        0.5,
        0.6,
        UNMEASURED,
        birds::ural_owl_call
    ),
    sound!(
        "rock_pigeon",
        "call",
        "coo",
        0.5,
        0.3,
        UNMEASURED,
        birds::rock_pigeon_coo
    ),
    sound!(
        "minmin_zemi",
        "call",
        "song",
        0.5,
        0.5,
        UNMEASURED,
        insects::minmin_call
    ),
    sound!(loop "minmin_zemi", "chorus", UNMEASURED, insects::minmin_chorus),
    sound!(
        "cricket",
        "call",
        "chirp",
        0.5,
        0.5,
        MEASURED,
        insects::cricket_call
    ),
    sound!(loop "cricket", "chorus", MEASURED, insects::cricket_chorus),
    sound!(
        "tree_frog",
        "call",
        "croak",
        0.5,
        0.5,
        UNMEASURED,
        insects::tree_frog_call
    ),
    sound!(loop "tree_frog", "chorus", UNMEASURED, insects::tree_frog_chorus),
    sound!(
        "mamushi",
        "threat",
        "hiss",
        0.4,
        0.8,
        UNMEASURED,
        insects::snake_hiss
    ),
    sound!(
        "rat_snake",
        "threat",
        "hiss",
        0.8,
        0.8,
        UNMEASURED,
        insects::snake_hiss
    ),
    sound!(
        "sika_deer",
        "call",
        "alarm",
        0.5,
        0.8,
        UNMEASURED,
        wild_mammals::sika_alarm
    ),
    sound!(
        "sika_deer",
        "call",
        "rut",
        0.9,
        0.6,
        UNMEASURED,
        wild_mammals::sika_rut
    ),
    sound!(
        "sika_deer",
        "hurt",
        "bleat",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::sika_bleat
    ),
    sound!(
        "japanese_serow",
        "threat",
        "snort",
        0.5,
        0.7,
        UNMEASURED,
        wild_mammals::serow_snort
    ),
    sound!(
        "asiatic_black_bear",
        "threat",
        "huff",
        0.7,
        0.7,
        UNMEASURED,
        wild_mammals::bear_huff
    ),
    sound!(
        "asiatic_black_bear",
        "threat",
        "growl",
        0.7,
        0.7,
        UNMEASURED,
        wild_mammals::bear_growl
    ),
    sound!(
        "asiatic_black_bear",
        "hurt",
        "bawl",
        0.7,
        1.0,
        UNMEASURED,
        wild_mammals::bear_bawl
    ),
    sound!(
        "snow_leopard",
        "threat",
        "snarl",
        0.5,
        0.8,
        UNMEASURED,
        wild_mammals::leopard_snarl
    ),
    sound!(
        "snow_leopard",
        "threat",
        "hiss",
        0.5,
        0.7,
        UNMEASURED,
        wild_mammals::leopard_hiss
    ),
    sound!(
        "snow_leopard",
        "threat",
        "growl",
        0.5,
        0.6,
        UNMEASURED,
        wild_mammals::leopard_growl
    ),
    sound!(
        "snow_leopard",
        "call",
        "yowl",
        0.5,
        0.5,
        UNMEASURED,
        wild_mammals::leopard_yowl
    ),
    sound!(
        "snow_leopard",
        "hurt",
        "snarl_cry",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::leopard_hurt
    ),
    sound!(
        "red_fox",
        "call",
        "bark",
        0.5,
        0.5,
        UNMEASURED,
        wild_mammals::fox_bark
    ),
    sound!(
        "red_fox",
        "call",
        "scream",
        0.5,
        0.8,
        UNMEASURED,
        wild_mammals::fox_scream
    ),
    sound!(
        "red_fox",
        "hurt",
        "yelp",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::fox_yelp
    ),
    sound!(
        "tanuki",
        "call",
        "whine",
        0.5,
        0.4,
        UNMEASURED,
        wild_mammals::tanuki_whine
    ),
    sound!(
        "tanuki",
        "threat",
        "growl",
        0.5,
        0.6,
        UNMEASURED,
        wild_mammals::tanuki_growl
    ),
    sound!(
        "japanese_macaque",
        "call",
        "alarm",
        0.5,
        0.9,
        UNMEASURED,
        wild_mammals::macaque_alarm
    ),
    sound!(
        "japanese_macaque",
        "threat",
        "grunt",
        0.5,
        0.8,
        UNMEASURED,
        wild_mammals::macaque_threat
    ),
    sound!(
        "japanese_macaque",
        "call",
        "food",
        0.5,
        0.5,
        UNMEASURED,
        wild_mammals::macaque_food
    ),
    sound!(
        "japanese_marten",
        "threat",
        "chatter",
        0.5,
        0.7,
        UNMEASURED,
        wild_mammals::marten_chatter
    ),
    sound!(
        "japanese_marten",
        "hurt",
        "squeal",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::marten_hurt
    ),
    sound!(
        "japanese_weasel",
        "threat",
        "chitter",
        0.5,
        0.7,
        UNMEASURED,
        wild_mammals::weasel_chitter
    ),
    sound!(
        "japanese_weasel",
        "hurt",
        "squeal",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::weasel_hurt
    ),
    sound!(
        "badger",
        "threat",
        "snorts",
        0.5,
        0.7,
        UNMEASURED,
        wild_mammals::badger_snorts
    ),
    sound!(
        "badger",
        "threat",
        "growl",
        0.5,
        0.7,
        UNMEASURED,
        wild_mammals::badger_growl
    ),
    sound!(
        "badger",
        "threat",
        "kecker",
        0.5,
        0.7,
        UNMEASURED,
        wild_mammals::badger_kecker
    ),
    sound!(
        "badger",
        "hurt",
        "squeal",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::badger_hurt
    ),
    sound!(
        "river_otter",
        "call",
        "whistle",
        0.5,
        0.5,
        PROXY_OTTER,
        wild_mammals::otter_whistle
    ),
    sound!(
        "river_otter",
        "threat",
        "chitter",
        0.5,
        0.8,
        PROXY_OTTER,
        wild_mammals::otter_threat
    ),
    sound!(
        "river_otter",
        "hurt",
        "squeal",
        0.5,
        1.0,
        PROXY_OTTER,
        wild_mammals::otter_hurt
    ),
    sound!(
        "hare",
        "hurt",
        "scream",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::hare_scream
    ),
    sound!(
        "japanese_squirrel",
        "call",
        "chatter",
        0.5,
        0.7,
        UNMEASURED,
        wild_mammals::squirrel_chatter
    ),
    sound!(
        "japanese_squirrel",
        "hurt",
        "squeal",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::squirrel_hurt
    ),
    sound!(
        "giant_flying_squirrel",
        "call",
        "churr",
        0.5,
        0.5,
        UNMEASURED,
        wild_mammals::flying_squirrel_churr
    ),
    sound!(
        "giant_flying_squirrel",
        "hurt",
        "squeal",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::flying_squirrel_hurt
    ),
    sound!(
        "field_mouse",
        "hurt",
        "squeak",
        0.3,
        1.0,
        UNMEASURED,
        wild_mammals::mouse_squeak
    ),
    sound!(
        "forest_mouse",
        "hurt",
        "squeak",
        0.6,
        1.0,
        UNMEASURED,
        wild_mammals::mouse_squeak
    ),
    sound!(
        "japanese_sea_lion",
        "call",
        "bark",
        0.7,
        0.6,
        PROXY_SEA_LION,
        wild_mammals::sea_lion_bark
    ),
    sound!(
        "japanese_sea_lion",
        "threat",
        "roar",
        0.9,
        0.9,
        PROXY_SEA_LION,
        wild_mammals::sea_lion_roar
    ),
    sound!(
        "japanese_sea_lion",
        "hurt",
        "cry",
        0.7,
        1.0,
        PROXY_SEA_LION,
        wild_mammals::sea_lion_hurt
    ),
    sound!(
        "horse",
        "call",
        "whinny",
        0.5,
        0.6,
        UNMEASURED,
        wild_mammals::horse_whinny
    ),
    sound!(
        "horse",
        "call",
        "nicker",
        0.5,
        0.3,
        UNMEASURED,
        wild_mammals::horse_nicker
    ),
    sound!(
        "horse",
        "threat",
        "snort",
        0.5,
        0.7,
        UNMEASURED,
        wild_mammals::horse_snort
    ),
    sound!(
        "horse",
        "hurt",
        "squeal",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::horse_squeal
    ),
    sound!(
        "wild_boar_piglet",
        "call",
        "grunt",
        0.1,
        0.4,
        UNMEASURED,
        mammals::boar_grunt
    ),
    sound!(
        "black_kite",
        "call",
        "whistle",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::black_kite_call
    ),
    sound!(
        "golden_eagle",
        "call",
        "yelp",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::golden_eagle_call
    ),
    sound!(
        "black_tailed_gull",
        "call",
        "mew",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::gull_mew
    ),
    sound!(
        "black_tailed_gull",
        "threat",
        "alarm",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::gull_alarm
    ),
    sound!(
        "grey_heron",
        "call",
        "croak",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::heron_croak
    ),
    sound!(
        "red_crowned_crane",
        "call",
        "trumpet",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::crane_call
    ),
    sound!(
        "red_crowned_crane",
        "call",
        "unison",
        0.5,
        0.7,
        UNMEASURED,
        wild_birds::crane_unison
    ),
    sound!(
        "mandarin_duck",
        "call",
        "whistle",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::mandarin_whistle
    ),
    sound!(
        "mandarin_duck",
        "call",
        "cluck",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::mandarin_cluck
    ),
    sound!(
        "cormorant",
        "call",
        "croak",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::cormorant_croak
    ),
    sound!(
        "green_pheasant",
        "call",
        "crow",
        0.5,
        0.6,
        UNMEASURED,
        wild_birds::green_pheasant_crow
    ),
    sound!(
        "copper_pheasant",
        "call",
        "call",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::copper_pheasant_call
    ),
    sound!(
        "rock_ptarmigan",
        "call",
        "rattle",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::ptarmigan_call
    ),
    sound!(
        "woodpecker",
        "call",
        "call",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::woodpecker_call
    ),
    sound!(
        "woodpecker",
        "call",
        "rattle",
        0.5,
        0.6,
        UNMEASURED,
        wild_birds::woodpecker_rattle
    ),
    sound!(
        "woodpecker",
        "graze",
        "drum",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::woodpecker_drum
    ),
    sound!(
        "japanese_white_eye",
        "call",
        "contact",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::white_eye_call
    ),
    sound!(
        "japanese_white_eye",
        "call",
        "song",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::white_eye_song
    ),
    sound!(
        "tree_sparrow",
        "call",
        "chirp",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::sparrow_chirp_call
    ),
    sound!(
        "tree_sparrow",
        "call",
        "chatter",
        0.5,
        0.6,
        UNMEASURED,
        wild_birds::sparrow_chatter
    ),
    sound!(
        "barn_swallow",
        "call",
        "twitter",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::swallow_twitter
    ),
    sound!(
        "barn_swallow",
        "call",
        "alarm",
        0.5,
        0.9,
        UNMEASURED,
        wild_birds::swallow_alarm
    ),
    sound!(
        "common_kingfisher",
        "call",
        "whistle",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::kingfisher_call
    ),
    sound!(
        "common_sandpiper",
        "call",
        "piping",
        0.5,
        0.5,
        UNMEASURED,
        wild_birds::sandpiper_call
    ),
    sound!(
        "niinii_zemi",
        "call",
        "song",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::niinii_call
    ),
    sound!(
        "abura_zemi",
        "call",
        "song",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::abura_call
    ),
    sound!(
        "kuma_zemi",
        "call",
        "song",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::kuma_call
    ),
    sound!(
        "higurashi",
        "call",
        "song",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::higurashi_call
    ),
    sound!(
        "tsukutsuku_boshi",
        "call",
        "song",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::tsukutsuku_call
    ),
    sound!(
        "grasshopper",
        "call",
        "rasp",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::grasshopper_call
    ),
    sound!(
        "brown_frog",
        "call",
        "croak",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::brown_frog_call
    ),
    sound!(
        "japanese_toad",
        "call",
        "croak",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::toad_call
    ),
    sound!(
        "japanese_striped_snake",
        "threat",
        "hiss",
        0.3,
        0.8,
        UNMEASURED,
        insects::snake_hiss
    ),
    sound!(loop "niinii_zemi", "chorus", UNMEASURED, wild_small::niinii_chorus),
    sound!(loop "abura_zemi", "chorus", UNMEASURED, wild_small::abura_chorus),
    sound!(loop "kuma_zemi", "chorus", UNMEASURED, wild_small::kuma_chorus),
    sound!(loop "higurashi", "chorus", UNMEASURED, wild_small::higurashi_chorus),
    sound!(loop "tsukutsuku_boshi", "chorus", UNMEASURED, wild_small::tsukutsuku_chorus),
    sound!(loop "brown_frog", "chorus", UNMEASURED, wild_small::brown_frog_chorus),
    sound!(loop "japanese_toad", "chorus", UNMEASURED, wild_small::toad_chorus),
    sound!(
        "japanese_serow",
        "hurt",
        "bleat",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::serow_hurt
    ),
    sound!(
        "tanuki",
        "hurt",
        "squeal",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::tanuki_hurt
    ),
    sound!(
        "bat",
        "hurt",
        "squeak",
        0.5,
        1.0,
        UNMEASURED,
        wild_mammals::bat_squeak
    ),
    sound!(
        "bat",
        "perch",
        "chatter",
        0.5,
        0.5,
        UNMEASURED,
        wild_mammals::bat_chatter
    ),
    sound!(
        "sika_deer",
        "call",
        "young_bleat",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::sika_fawn_bleat
    ),
    sound!(
        "japanese_serow",
        "call",
        "young_bleat",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::serow_kid_bleat
    ),
    sound!(
        "asiatic_black_bear",
        "call",
        "young_bawl",
        0.1,
        0.6,
        UNMEASURED,
        wild_mammals::bear_cub_bawl
    ),
    sound!(
        "snow_leopard",
        "call",
        "young_mew",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::leopard_cub_mew
    ),
    sound!(
        "red_fox",
        "call",
        "young_whimper",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::fox_kit_whimper
    ),
    sound!(
        "tanuki",
        "call",
        "young_whine",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::tanuki_pup_whine
    ),
    sound!(
        "japanese_macaque",
        "call",
        "young_coo",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::macaque_infant_coo
    ),
    sound!(
        "river_otter",
        "call",
        "young_whistle",
        0.1,
        0.5,
        PROXY_OTTER,
        wild_mammals::otter_pup_whistle
    ),
    sound!(
        "shiba_inu",
        "call",
        "young_whimper",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::puppy_whimper
    ),
    sound!(
        "akita_inu",
        "call",
        "young_whimper",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::puppy_whimper
    ),
    sound!(
        "japanese_bobtail_cat",
        "call",
        "young_mew",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::kitten_mew
    ),
    sound!(
        "cattle",
        "call",
        "young_moo",
        0.1,
        0.5,
        UNMEASURED,
        wild_mammals::calf_moo
    ),
    sound!(
        "horse",
        "call",
        "young_whinny",
        0.1,
        0.6,
        UNMEASURED,
        wild_mammals::foal_whinny
    ),
    sound!(
        "large_billed_crow",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::crow_hurt
    ),
    sound!(
        "carrion_crow",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::crow_hurt
    ),
    sound!(
        "black_kite",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::black_kite_hurt
    ),
    sound!(
        "golden_eagle",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::golden_eagle_hurt
    ),
    sound!(
        "ural_owl",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::ural_owl_hurt
    ),
    sound!(
        "grey_heron",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::heron_hurt
    ),
    sound!(
        "red_crowned_crane",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::crane_hurt
    ),
    sound!(
        "green_pheasant",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::pheasant_hurt
    ),
    sound!(
        "copper_pheasant",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::pheasant_hurt
    ),
    sound!(
        "rock_ptarmigan",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::ptarmigan_hurt
    ),
    sound!(
        "rock_pigeon",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::pigeon_hurt
    ),
    sound!(
        "tree_sparrow",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::sparrow_hurt
    ),
    sound!(
        "japanese_white_eye",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_birds::white_eye_hurt
    ),
    sound!(
        "brown_frog",
        "hurt",
        "scream",
        0.5,
        1.0,
        UNMEASURED,
        wild_small::brown_frog_hurt
    ),
    sound!(
        "tree_frog",
        "hurt",
        "scream",
        0.5,
        1.0,
        UNMEASURED,
        wild_small::tree_frog_hurt
    ),
    sound!(
        "japanese_toad",
        "hurt",
        "release",
        0.5,
        1.0,
        UNMEASURED,
        wild_small::toad_release
    ),
    sound!(
        "japanese_pond_turtle",
        "alert",
        "hiss",
        0.5,
        0.7,
        UNMEASURED,
        wild_small::pond_turtle_hiss
    ),
    sound!(
        "loggerhead_sea_turtle",
        "swim",
        "breath",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::loggerhead_breath
    ),
    sound!(
        "koi",
        "gulp",
        "gulp",
        0.5,
        0.5,
        UNMEASURED,
        wild_small::koi_gulp
    ),
    sound!(
        "cicada",
        "hurt",
        "squawk",
        0.5,
        1.0,
        UNMEASURED,
        wild_small::cicada_squawk
    ),
    sound!(
        "rhinoceros_beetle",
        "threat",
        "squeak",
        0.5,
        0.8,
        UNMEASURED,
        wild_small::rhinoceros_beetle_squeak
    ),
    sound!(
        "stag_beetle",
        "threat",
        "squeak",
        0.5,
        0.8,
        UNMEASURED,
        wild_small::stag_beetle_squeak
    ),
    sound!(
        "spiny_lobster",
        "hurt",
        "rasp",
        0.5,
        1.0,
        UNMEASURED,
        wild_small::spiny_lobster_rasp
    ),
    sound!(
        "sika_deer",
        "threat",
        "stamp",
        0.5,
        0.8,
        UNMEASURED,
        wild_mammals::sika_stamp
    ),
    sound!(
        "mamushi",
        "hurt",
        "pain_hiss",
        0.4,
        1.0,
        UNMEASURED,
        wild_small::snake_hurt_hiss
    ),
    sound!(
        "rat_snake",
        "hurt",
        "pain_hiss",
        0.8,
        1.0,
        UNMEASURED,
        wild_small::snake_hurt_hiss
    ),
    sound!(
        "japanese_striped_snake",
        "hurt",
        "pain_hiss",
        0.3,
        1.0,
        UNMEASURED,
        wild_small::snake_hurt_hiss
    ),
    sound!(
        "japanese_pond_turtle",
        "hurt",
        "pain_hiss",
        0.2,
        1.0,
        UNMEASURED,
        wild_small::turtle_hurt
    ),
    sound!(
        "loggerhead_sea_turtle",
        "hurt",
        "exhale",
        0.9,
        1.0,
        UNMEASURED,
        wild_small::turtle_hurt
    ),
    sound!(
        "rhinoceros_beetle",
        "hurt",
        "struggle",
        0.5,
        1.0,
        UNMEASURED,
        wild_small::rhinoceros_beetle_squeak
    ),
    sound!(
        "stag_beetle",
        "hurt",
        "struggle",
        0.5,
        1.0,
        UNMEASURED,
        wild_small::stag_beetle_squeak
    ),
    sound!(
        "crocodile",
        "threat",
        "hiss",
        0.8,
        0.7,
        UNMEASURED,
        reptiles::crocodile_hiss
    ),
    sound!(
        "crocodile",
        "threat",
        "growl",
        0.8,
        0.7,
        UNMEASURED,
        reptiles::crocodile_growl
    ),
    sound!(
        "crocodile",
        "attack",
        "snap",
        0.8,
        0.9,
        UNMEASURED,
        reptiles::crocodile_snap
    ),
    sound!(
        "crocodile",
        "attack",
        "lunge",
        0.8,
        0.9,
        UNMEASURED,
        reptiles::crocodile_lunge
    ),
    sound!(
        "crocodile",
        "hurt",
        "bellow",
        0.8,
        1.0,
        UNMEASURED,
        reptiles::crocodile_hurt
    ),
    sound!(
        "crocodile",
        "call",
        "bellow",
        0.8,
        0.5,
        UNMEASURED,
        reptiles::crocodile_bellow
    ),
    sound!(
        "crocodile",
        "swim",
        "breath",
        0.8,
        0.2,
        UNMEASURED,
        reptiles::crocodile_breath
    ),
    sound!(
        "crocodile",
        "alert",
        "huff",
        0.8,
        0.5,
        UNMEASURED,
        reptiles::crocodile_huff
    ),
    sound!(
        "crocodile",
        "dead",
        "sigh",
        0.8,
        0.2,
        UNMEASURED,
        reptiles::crocodile_sigh
    ),
];

/// jTalk kind → the jSword kind it belongs to, as jSword's
/// `art/models/animals/catalog.json` names it. Several jTalk kinds can
/// belong to one jSword kind (the cicada species, the two crows, the piglet).
static JSWORD_KINDS: &[(&str, &str)] = &[
    ("shiba_inu", "Shiba Inu"),
    ("akita_inu", "Akita Inu"),
    ("japanese_wolf", "Japanese wolf"),
    ("japanese_bobtail_cat", "Japanese bobtail cat"),
    ("cattle", "Cattle"),
    ("wild_boar", "Wild boar"),
    ("wild_boar_piglet", "Wild boar"),
    ("japanese_macaque", "Japanese macaque"),
    ("large_billed_crow", "Crow"),
    ("carrion_crow", "Crow"),
    ("ural_owl", "Ural owl"),
    ("rock_pigeon", "Rock pigeon"),
    ("minmin_zemi", "Cicada"),
    ("niinii_zemi", "Cicada"),
    ("abura_zemi", "Cicada"),
    ("kuma_zemi", "Cicada"),
    ("higurashi", "Cicada"),
    ("tsukutsuku_boshi", "Cicada"),
    ("cicada", "Cicada"),
    ("cricket", "Cricket"),
    ("tree_frog", "Tree frog"),
    ("brown_frog", "Brown frog"),
    ("japanese_toad", "Japanese toad"),
    ("mamushi", "Mamushi viper"),
    ("rat_snake", "Japanese rat snake"),
    ("japanese_striped_snake", "Japanese striped snake"),
    ("japanese_pond_turtle", "Japanese pond turtle"),
    ("loggerhead_sea_turtle", "Loggerhead sea turtle"),
    ("sika_deer", "Sika deer"),
    ("japanese_serow", "Japanese serow"),
    ("asiatic_black_bear", "Asiatic black bear"),
    ("snow_leopard", "Snow leopard"),
    ("red_fox", "Red fox"),
    ("tanuki", "Tanuki"),
    ("japanese_marten", "Japanese marten"),
    ("japanese_weasel", "Japanese weasel"),
    ("badger", "Badger"),
    ("river_otter", "River otter"),
    ("hare", "Hare"),
    ("japanese_squirrel", "Japanese squirrel"),
    ("giant_flying_squirrel", "Giant flying squirrel"),
    ("field_mouse", "Field mouse"),
    ("forest_mouse", "Forest mouse"),
    ("bat", "Bat"),
    ("japanese_sea_lion", "Japanese sea lion"),
    ("horse", "Horse"),
    ("black_kite", "Black kite"),
    ("golden_eagle", "Golden eagle"),
    ("black_tailed_gull", "Black-tailed gull"),
    ("grey_heron", "Grey heron"),
    ("red_crowned_crane", "Red-crowned crane"),
    ("mandarin_duck", "Mandarin duck"),
    ("cormorant", "Cormorant"),
    ("green_pheasant", "Green pheasant"),
    ("copper_pheasant", "Copper pheasant"),
    ("rock_ptarmigan", "Rock ptarmigan"),
    ("woodpecker", "Woodpecker"),
    ("japanese_white_eye", "Japanese white-eye"),
    ("tree_sparrow", "Tree sparrow"),
    ("barn_swallow", "Barn swallow"),
    ("common_kingfisher", "Common kingfisher"),
    ("common_sandpiper", "Common sandpiper"),
    ("grasshopper", "Grasshopper"),
    ("rhinoceros_beetle", "Rhinoceros beetle"),
    ("stag_beetle", "Stag beetle"),
    ("koi", "Koi"),
    ("spiny_lobster", "Spiny lobster"),
    ("crocodile", "Crocodile"),
];

/// The jSword kind a jTalk kind belongs to.
pub fn jsword_kind(kind: &str) -> Option<&'static str> {
    JSWORD_KINDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map(|(_, name)| *name)
}

/// Seconds of a delivered ambience loop.
pub const LOOP_SECONDS: f64 = 32.0;
const CROSSFADE_SECONDS: f64 = 3.0;
const LEAD_SILENCE: f64 = 0.01;

/// A rendered call with the times jSword needs to sync its `call` clip.
#[derive(Clone, Debug)]
pub struct Call {
    pub audio: Audio,
    /// Seconds to the first sound above −30 dB of the peak level.
    pub onset: f64,
    /// Seconds to the loudest moment.
    pub peak: f64,
    pub looped: bool,
}

/// Find a sound by its name (`bark`) or with its clip (`call_bark`). A name
/// that a kind uses for two clips (the crocodile's `bellow`) needs the clip.
pub fn find_sound(kind: &str, sound: &str) -> Option<&'static Sound> {
    let of_kind = || SOUNDS.iter().filter(|s| s.kind == kind);
    let full = |s: &&Sound| {
        sound
            .strip_prefix(s.clip)
            .and_then(|rest| rest.strip_prefix('_'))
            == Some(s.sound)
    };
    if let Some(entry) = of_kind().find(full) {
        return Some(entry);
    }
    let mut named = of_kind().filter(|s| s.sound == sound);
    named.next().filter(|_| named.next().is_none())
}

/// Render one call. The same seed always gives the same samples.
pub fn render_call(
    kind: &str,
    sound: &str,
    options: CallOptions,
    sample_rate: u32,
) -> Result<Call> {
    let entry = find_sound(kind, sound).ok_or_else(|| {
        invalid(format!(
            "no single wildlife sound '{kind} {sound}'; see `jtalk call --list` \
             (add the clip if two share a name, as in `hurt_bellow`)"
        ))
    })?;
    if !(8_000..=192_000).contains(&sample_rate) {
        return Err(invalid("sample rate must be 8000 to 192000 Hz"));
    }
    let check = |value: Option<f64>, default: f64, name: &str| -> Result<f64> {
        let value = value.unwrap_or(default);
        if (0.0..=1.0).contains(&value) {
            Ok(value)
        } else {
            Err(invalid(format!("{name} must be between 0 and 1")))
        }
    };
    let params = Params {
        size: check(options.size, entry.size, "size")?,
        arousal: check(options.arousal, entry.arousal, "arousal")?,
        length: LOOP_SECONDS + CROSSFADE_SECONDS,
    };
    let rate = f64::from(sample_rate);
    // Mix the sound's identity into the seed, so seed 3 of the bark and seed
    // 3 of the growl are unrelated.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in kind.bytes().chain(*b"/").chain(entry.sound.bytes()) {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    let mut rng = Rng::new(options.seed ^ hash);
    let raw = (entry.render)(&params, rate, &mut rng);
    let samples = if entry.looped {
        finish_loop(raw, rate)
    } else {
        finish_one_shot(raw, rate)
    };
    let (onset, peak) = timing(&samples, rate);
    Ok(Call {
        audio: Audio {
            sample_rate,
            samples,
            cues: Vec::new(),
        },
        onset,
        peak,
        looped: entry.looped,
    })
}

fn remove_rumble(samples: &mut [f64], rate: f64) {
    let mut filter = Svf::default();
    for sample in samples.iter_mut() {
        *sample = filter.high(*sample, 30.0, rate);
    }
}

/// One-shots: lead silence, rumble removed, faded edges, peak at −1 dBFS.
fn finish_one_shot(raw: Vec<f64>, rate: f64) -> Vec<f32> {
    let lead = (LEAD_SILENCE * rate) as usize;
    let tail = (0.05 * rate) as usize;
    let mut samples = vec![0.0; lead];
    samples.extend(raw);
    samples.extend(std::iter::repeat_n(0.0, tail));
    remove_rumble(&mut samples, rate);
    source::fade_edges(&mut samples, 0.002, 0.02, rate);
    normalize(&samples, 0.89, None)
}

/// Loops: the rendered tail is crossfaded (equal power) into the head, so
/// the last sample leads straight into the first. Level is set by RMS.
fn finish_loop(mut raw: Vec<f64>, rate: f64) -> Vec<f32> {
    let length = (LOOP_SECONDS * rate) as usize;
    let fade = (CROSSFADE_SECONDS * rate) as usize;
    raw.resize(length + fade, 0.0);
    remove_rumble(&mut raw, rate);
    let mut out = raw[..length].to_vec();
    for index in 0..fade {
        let x = index as f64 / fade as f64;
        let rise = (x * std::f64::consts::FRAC_PI_2).sin();
        let fall = (x * std::f64::consts::FRAC_PI_2).cos();
        out[index] = raw[index] * rise + raw[length + index] * fall;
    }
    normalize(&out, 0.89, Some(0.1))
}

fn normalize(samples: &[f64], peak_target: f64, rms_target: Option<f64>) -> Vec<f32> {
    let peak = samples.iter().fold(0.0_f64, |m, s| m.max(s.abs()));
    if peak <= 0.0 || !peak.is_finite() {
        return vec![0.0; samples.len()];
    }
    let mut scale = peak_target / peak;
    if let Some(target) = rms_target {
        let rms = (samples.iter().map(|s| s * s).sum::<f64>() / samples.len() as f64).sqrt();
        if rms > 0.0 {
            scale = scale.min(target / rms);
        }
    }
    samples.iter().map(|s| (s * scale) as f32).collect()
}

/// Onset and peak from a 10 ms RMS envelope.
fn timing(samples: &[f32], rate: f64) -> (f64, f64) {
    let window = ((0.01 * rate) as usize).max(1);
    let envelope: Vec<f64> = samples
        .chunks(window)
        .map(|chunk| {
            (chunk.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / chunk.len() as f64).sqrt()
        })
        .collect();
    let (peak_index, peak) =
        envelope.iter().enumerate().fold(
            (0, 0.0),
            |best, (i, v)| if *v > best.1 { (i, *v) } else { best },
        );
    let threshold = peak * dsp::db(-30.0);
    let onset_index = envelope.iter().position(|v| *v >= threshold).unwrap_or(0);
    let seconds = |index: usize| (index * window) as f64 / rate;
    (
        seconds(onset_index),
        seconds(peak_index) + 0.5 * window as f64 / rate,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(kind: &str, sound: &str, seed: u64) -> Call {
        render_call(
            kind,
            sound,
            CallOptions {
                seed,
                ..Default::default()
            },
            48_000,
        )
        .unwrap()
    }

    fn render_entry(entry: &Sound, seed: u64) -> Call {
        render(entry.kind, &format!("{}_{}", entry.clip, entry.sound), seed)
    }

    #[test]
    fn every_sound_renders_finite_audible_audio() {
        for entry in SOUNDS {
            let call = render_entry(entry, 1);
            let samples = &call.audio.samples;
            assert!(
                samples.iter().all(|s| s.is_finite()),
                "{} {}",
                entry.kind,
                entry.sound
            );
            let peak = samples.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
            assert!(
                peak > 0.1 && peak <= 0.9,
                "{} {} peak {peak}",
                entry.kind,
                entry.sound
            );
            assert!(call.onset <= call.peak, "{} {}", entry.kind, entry.sound);
        }
    }

    #[test]
    fn same_seed_same_audio_different_seed_different_audio() {
        let a = render("shiba_inu", "bark", 3);
        let b = render("shiba_inu", "bark", 3);
        let c = render("shiba_inu", "bark", 4);
        assert_eq!(a.audio.samples, b.audio.samples);
        assert_ne!(a.audio.samples, c.audio.samples);
    }

    #[test]
    fn loops_join_without_a_click() {
        for entry in SOUNDS.iter().filter(|s| s.looped) {
            let call = render_entry(entry, 2);
            let s = &call.audio.samples;
            assert_eq!(s.len(), (LOOP_SECONDS * 48_000.0) as usize);
            // The step across the join is no bigger than typical steps inside.
            let join = (s[0] - s[s.len() - 1]).abs();
            let typical = s
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0_f32, f32::max);
            assert!(
                join <= typical,
                "{} {}: join {join} max step {typical}",
                entry.kind,
                entry.sound
            );
        }
    }

    #[test]
    fn one_shots_start_and_end_silent() {
        for entry in SOUNDS.iter().filter(|s| !s.looped) {
            let call = render_entry(entry, 5);
            let s = &call.audio.samples;
            assert_eq!(s[0], 0.0);
            assert!(s[s.len() - 1].abs() < 1e-3);
        }
    }

    #[test]
    fn source_harmonics_stay_below_nyquist() {
        // A fast sweep to the top of the band must leave nothing aliased
        // into the low band: check the energy below 1 kHz of a whistle-free
        // vocal call swept from 2 to 4 kHz.
        use dsp::Curve;
        use source::{VocalCall, render_vocal};
        let rate = 16_000.0;
        let mut call = VocalCall::new(
            1.0,
            Curve(vec![(0.0, 2000.0), (1.0, 4000.0)]),
            Curve::flat(1.0),
        );
        call.direct = 1.0;
        call.rough.noise = 0.0;
        call.rough.jitter = 0.0;
        call.rough.shimmer = 0.0;
        call.wander_cents = 0.0;
        let samples = render_vocal(&call, &mut Rng::new(1), rate);
        // Eighth-order low-pass at 600 Hz: the 2 kHz fundamental itself is
        // over 80 dB down, so what passes is aliasing.
        let mut low = [Svf::default(); 4];
        let low_energy: f64 = samples
            .iter()
            .skip(800)
            .map(|s| {
                low.iter_mut()
                    .fold(*s, |x, f| f.low(x, 600.0, rate))
                    .powi(2)
            })
            .sum();
        let total: f64 = samples.iter().map(|s| s * s).sum();
        assert!(
            low_energy / total < 1e-3,
            "aliased energy ratio {}",
            low_energy / total
        );
    }

    #[test]
    fn every_sound_names_its_jsword_kind() {
        for entry in SOUNDS {
            assert!(
                jsword_kind(entry.kind).is_some(),
                "{} has no jSword kind",
                entry.kind
            );
        }
    }

    #[test]
    fn each_kind_names_its_sounds_once() {
        let mut seen = std::collections::HashSet::new();
        for entry in SOUNDS {
            assert!(
                seen.insert((entry.kind, entry.clip, entry.sound)),
                "{} {} twice",
                entry.kind,
                entry.sound
            );
        }
    }

    #[test]
    fn a_name_two_clips_share_needs_the_clip() {
        assert!(find_sound("crocodile", "bellow").is_none());
        assert_eq!(find_sound("crocodile", "hurt_bellow").unwrap().clip, "hurt");
        assert_eq!(find_sound("crocodile", "call_bellow").unwrap().clip, "call");
        assert_eq!(find_sound("shiba_inu", "bark").unwrap().clip, "call");
    }

    #[test]
    fn crocodile_sounds_keep_to_their_lengths() {
        for (sound, low, high) in [
            ("threat_hiss", 1.5, 2.5),
            ("threat_growl", 1.5, 2.5),
            ("attack_snap", 0.2, 0.4),
            ("attack_lunge", 0.4, 0.7),
            ("hurt_bellow", 0.5, 1.0),
            ("call_bellow", 3.0, 5.0),
            ("swim_breath", 0.8, 1.5),
            ("alert_huff", 0.3, 0.5),
            ("dead_sigh", 1.5, 2.5),
        ] {
            for seed in 1..=8 {
                let samples = render("crocodile", sound, seed).audio.samples.len();
                let seconds = samples as f64 / 48_000.0;
                assert!((low..=high).contains(&seconds), "{sound} {seed}: {seconds}");
            }
        }
    }

    #[test]
    fn unknown_sound_and_bad_controls_are_rejected() {
        assert!(render_call("unicorn", "neigh", CallOptions::default(), 48_000).is_err());
        let bad = CallOptions {
            size: Some(2.0),
            ..Default::default()
        };
        assert!(render_call("shiba_inu", "bark", bad, 48_000).is_err());
    }
}
