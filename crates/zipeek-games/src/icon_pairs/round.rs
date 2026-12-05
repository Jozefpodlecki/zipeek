use std::collections::{BTreeMap, BTreeSet};
use zipeek_core::{HskLevel, Word, normalize_for_comparison};

use super::catalogue::{IconWord, all_words, associated};
use super::config::Source;

#[derive(Clone, PartialEq)]
pub struct Candidate {
    pub association: IconWord,
    pub reading: String,
    pub dictionary: Option<Word>,
}

pub fn candidates(dictionary: &[Word], source: Source) -> Vec<Candidate> {
    let mut attested = BTreeMap::<&str, Vec<&Word>>::new();
    for word in dictionary {
        let eligible = match source {
            Source::Curated => true,
            Source::Hsk(HskLevel::Hsk2(level)) => word.hsk2_level == Some(level),
            Source::Hsk(HskLevel::Hsk3(level)) => word.hsk3_level == Some(level),
        };
        if eligible && !word.pinyin.trim().is_empty() {
            attested
                .entry(word.simplified.as_str())
                .or_default()
                .push(word);
        }
    }
    all_words()
        .into_iter()
        .filter_map(|association| {
            let expected = normalize_for_comparison(association.pinyin);
            let resolved = attested.get(association.hanzi).and_then(|entries| {
                entries
                    .iter()
                    .copied()
                    .filter(|word| {
                        normalize_for_comparison(
                            word.pinyin_numeric.as_deref().unwrap_or(&word.pinyin),
                        ) == expected
                    })
                    .min_by_key(|word| word.id)
            });
            let reading = match (source, resolved) {
                (_, Some(word)) => word.pinyin.clone(),
                (Source::Curated, None) => association.pinyin.to_owned(),
                (Source::Hsk(_), None) => return None,
            };
            Some(Candidate {
                association,
                reading,
                dictionary: resolved.cloned(),
            })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub word_index: usize,
    pub icon: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Idle,
    Selected(Tile),
    Incorrect {
        first: Tile,
        second: Tile,
        revision: u64,
    },
}

#[derive(Clone, PartialEq)]
pub struct Round {
    words: Vec<Candidate>,
    tiles: Vec<Tile>,
    selection: Selection,
    matched: Vec<usize>,
    attempts: usize,
    revision: u64,
    inspected: Option<usize>,
}

fn shuffle<T>(items: &mut [T], mut seed: u64) {
    seed |= 1;
    for index in (1..items.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        items.swap(index, (seed % (index as u64 + 1)) as usize);
    }
}

fn similar_icons(a: &str, b: &str) -> bool {
    const GROUPS: &[&[&str]] = &[
        &["lucide:cog", "lucide:settings", "font-awesome-solid:gears"],
        &[
            "font-awesome-solid:door-open",
            "font-awesome-solid:door-closed",
        ],
        &["lucide:angry", "lucide:annoyed"],
        &[
            "lucide:tree-pine",
            "lucide:tree-deciduous",
            "lucide:shrub",
            "lucide:trees",
        ],
        &[
            "lucide:cloud",
            "lucide:cloud-rain",
            "lucide:cloud-snow",
            "lucide:cloud-fog",
            "lucide:cloud-hail",
            "lucide:cloud-lightning",
        ],
        &[
            "lucide:folder",
            "lucide:folder-open",
            "lucide:archive",
            "lucide:file-box",
        ],
        &[
            "lucide:arrow-left-right",
            "lucide:shuffle",
            "lucide:arrow-up-down",
        ],
        &["lucide:sun", "lucide:sunrise", "lucide:sunset"],
        &[
            "lucide:rotate-cw",
            "lucide:rotate-ccw",
            "lucide:refresh-cw",
            "lucide:undo",
        ],
        &[
            "lucide:align-left",
            "lucide:align-center",
            "lucide:align-right",
            "lucide:list",
        ],
        &[
            "lucide:rewind",
            "lucide:fast-forward",
            "lucide:skip-forward",
            "lucide:play",
        ],
        &["lucide:lock", "lucide:unlock"],
        &["font-awesome-solid:horse", "font-awesome-solid:horse-head"],
        &["font-awesome-solid:fish", "font-awesome-solid:fish-fins"],
        &["font-awesome-solid:pills", "font-awesome-solid:capsules"],
        &[
            "font-awesome-solid:truck-medical",
            "font-awesome-solid:truck-moving",
            "font-awesome-solid:truck-fast",
            "font-awesome-solid:truck-pickup",
        ],
        &[
            "lucide:train",
            "font-awesome-solid:train-tram",
            "font-awesome-solid:train-subway",
        ],
        &["lucide:plane", "font-awesome-solid:jet-fighter"],
        &[
            "lucide:home",
            "font-awesome-solid:house-medical",
            "font-awesome-solid:house-flag",
        ],
        &[
            "font-awesome-solid:chess-king",
            "font-awesome-solid:chess-queen",
            "font-awesome-solid:chess-knight",
        ],
        &[
            "font-awesome-solid:face-grin-wink",
            "font-awesome-solid:face-kiss-wink-heart",
        ],
        &[
            "lipis-flag-icons-4-x-3:nl",
            "lipis-flag-icons-4-x-3:lu",
            "lipis-flag-icons-4-x-3:ru",
        ],
        &[
            "lipis-flag-icons-4-x-3:ie",
            "lipis-flag-icons-4-x-3:it",
            "lipis-flag-icons-4-x-3:mx",
        ],
        &["lipis-flag-icons-4-x-3:pl", "lipis-flag-icons-4-x-3:id"],
        &["lipis-flag-icons-4-x-3:at", "lipis-flag-icons-4-x-3:lv"],
        &[
            "lipis-flag-icons-4-x-3:sk",
            "lipis-flag-icons-4-x-3:si",
            "lipis-flag-icons-4-x-3:rs",
        ],
        &[
            "lipis-flag-icons-4-x-3:se",
            "lipis-flag-icons-4-x-3:fi",
            "lipis-flag-icons-4-x-3:no",
            "lipis-flag-icons-4-x-3:dk",
            "lipis-flag-icons-4-x-3:is",
        ],
        &["lucide:bed", "font-awesome-solid:mattress-pillow"],
        &["lucide:music", "lucide:music-2"],
        &[
            "lucide:scale",
            "font-awesome-solid:weight-scale",
            "font-awesome-solid:weight-hanging",
        ],
        &[
            "lucide:book-open",
            "font-awesome-solid:book-atlas",
            "font-awesome-solid:book-bible",
            "font-awesome-solid:book-quran",
            "font-awesome-solid:book-open-reader",
        ],
        &["lipis-flag-icons-4-x-3:au", "lipis-flag-icons-4-x-3:nz"],
        &["lipis-flag-icons-4-x-3:sg", "lipis-flag-icons-4-x-3:id"],
        &[
            "font-awesome-solid:face-grin-stars",
            "font-awesome-solid:face-grin-wink",
            "lucide:laugh",
        ],
        &[
            "font-awesome-solid:face-sad-tear",
            "font-awesome-solid:face-tired",
            "lucide:meh",
        ],
        &[
            "font-awesome-solid:face-grimace",
            "font-awesome-solid:face-dizzy",
        ],
        &[
            "font-awesome-solid:face-flushed",
            "font-awesome-solid:face-surprise",
        ],
        &[
            "lucide:lamp-desk",
            "lucide:lamp-ceiling",
            "lucide:lamp-floor",
            "lucide:lamp-wall-up",
            "font-awesome-solid:lightbulb",
            "bootstrap:lightbulb-off",
        ],
        &[
            "lucide:shopping-bag",
            "lucide:shopping-cart",
            "bootstrap:basket",
            "bootstrap:handbag",
        ],
        &[
            "lucide:cloud",
            "lucide:cloud-rain",
            "lucide:cloud-snow",
            "lucide:cloud-fog",
            "lucide:cloud-hail",
            "lucide:cloud-lightning",
            "lucide:cloud-sun",
            "lucide:cloud-moon",
            "lucide:cloud-drizzle",
            "lucide:cloud-rain-wind",
            "lucide:cloud-sun-rain",
            "bootstrap:cloud-sleet",
            "font-awesome-solid:cloud-showers-heavy",
        ],
        &[
            "lucide:thermometer",
            "lucide:thermometer-sun",
            "lucide:thermometer-snowflake",
            "font-awesome-solid:temperature-arrow-up",
            "font-awesome-solid:temperature-arrow-down",
        ],
        &[
            "lucide:home",
            "font-awesome-solid:house-medical",
            "font-awesome-solid:house-flag",
            "font-awesome-solid:house-fire",
            "font-awesome-solid:house-flood-water",
            "font-awesome-solid:house-crack",
            "font-awesome-solid:house-lock",
            "font-awesome-solid:house-tsunami",
        ],
        &[
            "lucide:car",
            "font-awesome-solid:car-side",
            "font-awesome-solid:taxi",
        ],
        &[
            "font-awesome-solid:truck-medical",
            "font-awesome-solid:truck-moving",
            "font-awesome-solid:truck-fast",
            "font-awesome-solid:truck-pickup",
            "font-awesome-solid:truck-droplet",
            "font-awesome-solid:truck-plane",
            "font-awesome-solid:truck-front",
            "lucide:truck",
        ],
        &[
            "font-awesome-solid:road",
            "font-awesome-solid:road-bridge",
            "font-awesome-solid:road-circle-exclamation",
            "font-awesome-solid:road-circle-check",
            "font-awesome-solid:road-lock",
        ],
        &[
            "bootstrap:signpost-split",
            "bootstrap:sign-turn-right",
            "bootstrap:sign-turn-left",
            "bootstrap:sign-dead-end",
            "bootstrap:sign-intersection",
            "bootstrap:sign-intersection-y",
        ],
        &[
            "lucide:globe",
            "font-awesome-solid:earth-africa",
            "font-awesome-solid:earth-americas",
            "font-awesome-solid:earth-asia",
            "font-awesome-solid:earth-europe",
            "font-awesome-solid:earth-oceania",
        ],
        &[
            "font-awesome-solid:prescription-bottle",
            "font-awesome-solid:prescription-bottle-medical",
            "font-awesome-solid:vial",
            "font-awesome-solid:pills",
            "font-awesome-solid:capsules",
        ],
        &[
            "lucide:bed",
            "font-awesome-solid:mattress-pillow",
            "font-awesome-solid:bed-pulse",
        ],
        &[
            "lucide:shirt",
            "font-awesome-solid:vest",
            "font-awesome-solid:vest-patches",
        ],
        &["lucide:gamepad", "bootstrap:controller", "lucide:joystick"],
        &[
            "lucide:disc",
            "bootstrap:vinyl",
            "font-awesome-solid:compact-disc",
        ],
        &[
            "lucide:mail",
            "bootstrap:mailbox",
            "bootstrap:envelope-at",
            "font-awesome-solid:envelope-open-text",
        ],
        &[
            "font-awesome-solid:comment-dots",
            "font-awesome-solid:comment-medical",
            "font-awesome-solid:comment-sms",
            "font-awesome-solid:comments",
            "bootstrap:chat-left-quote",
        ],
        &[
            "bootstrap:intersect",
            "bootstrap:union",
            "bootstrap:exclude",
        ],
        &[
            "bootstrap:type-h1",
            "bootstrap:type-h2",
            "font-awesome-solid:text-height",
        ],
        &[
            "font-awesome-solid:building-user",
            "font-awesome-solid:building-ngo",
            "font-awesome-solid:building-wheat",
            "lucide:building-2",
        ],
        &[
            "font-awesome-solid:people-group",
            "font-awesome-solid:people-line",
            "lucide:users",
        ],
        &[
            "font-awesome-solid:user-doctor",
            "font-awesome-solid:user-nurse",
            "font-awesome-solid:user-astronaut",
            "font-awesome-solid:user-secret",
        ],
        &[
            "font-awesome-solid:face-frown-open",
            "font-awesome-solid:face-frown",
            "font-awesome-solid:face-sad-tear",
            "font-awesome-solid:face-sad-cry",
        ],
        &[
            "font-awesome-solid:face-smile",
            "lucide:laugh",
            "bootstrap:emoji-wink",
            "font-awesome-solid:face-grin-wink",
        ],
        &[
            "font-awesome-solid:faucet",
            "font-awesome-solid:faucet-drip",
        ],
        &["lucide:plug", "bootstrap:outlet", "lucide:zap"],
        &[
            "font-awesome-solid:seedling",
            "lucide:sprout",
            "font-awesome-solid:sun-plant-wilt",
        ],
        &[
            "lucide:file-text",
            "bootstrap:file-earmark-diff",
            "bootstrap:file-earmark-break",
            "font-awesome-solid:file-excel",
            "font-awesome-solid:file-powerpoint",
            "font-awesome-solid:file-zipper",
        ],
        &[
            "lucide:hard-drive",
            "bootstrap:device-ssd",
            "bootstrap:usb-drive",
        ],
        &[
            "bootstrap:pc-display",
            "bootstrap:pc",
            "lucide:monitor",
            "lucide:laptop",
        ],
        &[
            "lucide:brush",
            "lucide:paintbrush-2",
            "font-awesome-solid:marker",
            "lucide:highlighter",
        ],
        &["lucide:egg", "lucide:egg-fried"],
        &[
            "font-awesome-solid:person-walking-arrow-right",
            "font-awesome-solid:person-walking-arrow-loop-left",
            "font-awesome-solid:person-walking-dashed-line-arrow-right",
            "font-awesome-solid:person-walking",
        ],
        &[
            "lucide:cloud",
            "bootstrap:clouds",
            "lucide:cloud-rain",
            "lucide:cloud-snow",
            "bootstrap:cloud-lightning-rain",
        ],
        &["bootstrap:pentagon", "bootstrap:heptagon", "lucide:hexagon"],
        &[
            "lucide:book-open",
            "bootstrap:bookshelf",
            "heroicons-outline:archive-box",
        ],
        &["lucide:calendar", "font-awesome-solid:timeline"],
        &["lucide:camera", "heroicons-outline:video-camera"],
        &[
            "lucide:mail",
            "bootstrap:postcard",
            "bootstrap:envelope-heart",
            "bootstrap:envelope-paper",
        ],
        &[
            "lucide:car",
            "font-awesome-solid:car-crash",
            "font-awesome-solid:car-side",
        ],
        &["lucide:box", "heroicons-outline:archive-box"],
        &["lucide:cloud-lightning", "bootstrap:thunderbolt"],
        &["lucide:paintbrush-2", "lucide:paintbrush"],
        &[
            "lucide:lamp-desk",
            "lucide:lamp-floor",
            "lucide:lamp-wall-up",
        ],
        &["lucide:clipboard-list", "bootstrap:clipboard"],
        &["lucide:award", "lucide:medal", "lucide:trophy"],
        &["lucide:book", "lucide:book-open"],
        &[
            "lucide:building",
            "lucide:building-2",
            "font-awesome-solid:city",
        ],
        &["lucide:expand", "lucide:maximize"],
        &["lucide:shield", "lucide:shield-check"],
        &["lucide:sword", "lucide:swords"],
        &["lucide:smartphone", "lucide:phone"],
        &["lucide:snowflake", "lucide:cloud-snow"],
        &[
            "font-awesome-solid:flask",
            "lucide:flask-round",
            "lucide:flask-conical",
        ],
        &["font-awesome-solid:message", "lucide:message-circle"],
        &["bootstrap:houses", "lucide:home"],
        &["octicons:pulse-16", "lucide:heart-pulse"],
        &["octicons:law-16", "lucide:scale"],
        &["heroicons-mini-solid:paper-airplane", "lucide:send"],
        &["octicons:note-16", "lucide:sticky-note"],
        &["lucide:phone-outgoing", "lucide:phone", "lucide:smartphone"],
        &["lucide:voicemail", "lucide:phone-outgoing"],
        &["font-awesome-solid:fan", "lucide:fan"],
        &["font-awesome-solid:plane-arrival", "lucide:plane"],
        &["bootstrap:train-freight-front", "lucide:train"],
        &["bootstrap:minecart", "bootstrap:train-freight-front"],
        &["font-awesome-solid:face-angry", "lucide:frown"],
        &["font-awesome-solid:house-chimney-crack", "lucide:home"],
        &["font-awesome-solid:user-graduate", "lucide:graduation-cap"],
        &["font-awesome-solid:whiskey-glass", "lucide:wine"],
        &["bootstrap:person-vcard", "lucide:contact"],
        &[
            "font-awesome-solid:chess-rook",
            "font-awesome-solid:chess-king",
        ],
        &[
            "font-awesome-solid:chess-pawn",
            "font-awesome-solid:chess-rook",
            "font-awesome-solid:chess-king",
        ],
        &["lucide:folder-lock", "lucide:file-key", "lucide:lock"],
        &["lucide:cloud-off", "lucide:cloud"],
        &["lucide:bell-ring", "lucide:bell"],
        &["lucide:calendar-clock", "lucide:calendar", "lucide:clock"],
        &[
            "lucide:layout-dashboard",
            "lucide:layout-template",
            "lucide:sidebar",
        ],
        &["lucide:unlink", "lucide:link"],
        &["lucide:archive-restore", "lucide:archive"],
        &["lucide:timer-reset", "lucide:timer"],
        &["font-awesome-solid:scale-unbalanced-flip", "lucide:scale"],
        &["lucide:cast", "lucide:monitor"],
        &[
            "font-awesome-solid:sack-xmark",
            "font-awesome-solid:sack-dollar",
        ],
        &["lucide:file-terminal", "lucide:terminal"],
        &["lucide:list-music", "lucide:music"],
        &["lucide:sun-snow", "lucide:snowflake", "lucide:cloud-snow"],
        &[
            "lucide:dices",
            "lucide:dice-5",
            "font-awesome-solid:dice-d-20",
        ],
        &["lucide:server-off", "lucide:server"],
        &["lucide:equal-not", "lucide:equal"],
        &["lucide:sun-moon", "lucide:sun", "lucide:moon"],
        &["font-awesome-solid:arrow-trend-up", "lucide:trending-up"],
        &["octicons:organization-16", "lucide:users"],
        &[
            "font-awesome-solid:handshake-simple-slash",
            "font-awesome-solid:handshake",
        ],
        &[
            "lucide:bed",
            "lucide:bed-single",
            "lucide:bed-double",
            "font-awesome-solid:mattress-pillow",
            "font-awesome-solid:bed-pulse",
        ],
        &["lucide:cross", "lucide:plus", "font-awesome-solid:cross"],
        &["font-awesome-solid:0", "lucide:circle"],
        &["font-awesome-solid:1", "font-awesome-solid:7"],
        &["font-awesome-solid:6", "font-awesome-solid:9"],
        &[
            "font-awesome-solid:bars",
            "lucide:list",
            "lucide:align-left",
            "lucide:align-center",
            "lucide:align-right",
        ],
        &[
            "font-awesome-solid:box-tissue",
            "lucide:box",
            "lucide:package",
        ],
        &[
            "font-awesome-solid:book-medical",
            "lucide:book",
            "lucide:book-open",
            "font-awesome-solid:book-bible",
            "font-awesome-solid:book-quran",
            "font-awesome-solid:book-atlas",
        ],
        &[
            "font-awesome-solid:child-reaching",
            "font-awesome-solid:child",
            "font-awesome-solid:children",
            "font-awesome-solid:person",
            "font-awesome-solid:person-arrow-up-from-line",
        ],
        &[
            "font-awesome-solid:business-time",
            "lucide:briefcase",
            "lucide:clock",
        ],
        &[
            "font-awesome-solid:arrow-up-from-water-pump",
            "font-awesome-solid:faucet",
            "font-awesome-solid:faucet-drip",
        ],
        &[
            "font-awesome-solid:check-to-slot",
            "font-awesome-solid:person-booth",
            "lucide:box",
            "font-awesome-solid:box-open",
        ],
        &[
            "lucide:baseline",
            "font-awesome-solid:underline",
            "font-awesome-solid:bold",
        ],
        &[
            "octicons:apps-16",
            "lucide:grid",
            "bootstrap:grid-3x3",
            "lucide:layout-dashboard",
        ],
        &["lipis-flag-icons-4-x-3:ad", "lipis-flag-icons-4-x-3:ro"],
        &[
            "lipis-flag-icons-4-x-3:ae",
            "lipis-flag-icons-4-x-3:jo",
            "lipis-flag-icons-4-x-3:sd",
        ],
        &["lipis-flag-icons-4-x-3:bh", "lipis-flag-icons-4-x-3:qa"],
        &["lipis-flag-icons-4-x-3:bf", "lipis-flag-icons-4-x-3:gh"],
        &["lipis-flag-icons-4-x-3:az", "lipis-flag-icons-4-x-3:uz"],
        &["bootstrap:bricks", "font-awesome-solid:trowel-bricks"],
        &[
            "bootstrap:ev-front",
            "lucide:car",
            "font-awesome-solid:taxi",
            "font-awesome-solid:car-side",
            "font-awesome-solid:charging-station",
        ],
        &["bootstrap:ev-front", "font-awesome-solid:train-tram"],
        &[
            "bootstrap:earbuds",
            "lucide:headphones",
            "font-awesome-solid:headset",
            "lucide:ear",
        ],
        &["bootstrap:nut", "lucide:hexagon", "lucide:settings"],
        &[
            "bootstrap:cone-striped",
            "bootstrap:cone",
            "font-awesome-solid:road-barrier",
        ],
        &[
            "bootstrap:gender-female",
            "bootstrap:gender-male",
            "font-awesome-solid:transgender",
            "font-awesome-solid:person-half-dress",
            "lucide:circle",
        ],
        &[
            "bootstrap:soundwave",
            "lucide:activity",
            "lucide:heart-pulse",
            "octicons:pulse-16",
        ],
        &["bootstrap:suit-club", "lucide:clover", "lucide:flower"],
        &["bootstrap:suit-spade", "lucide:heart"],
        &["lucide:diamond", "lucide:square", "lucide:box"],
        &["bootstrap:router", "bootstrap:modem", "lucide:wifi"],
        &[
            "bootstrap:music-player",
            "lucide:radio",
            "bootstrap:boombox",
            "lucide:smartphone",
            "lucide:play",
        ],
        &["bootstrap:wrench-adjustable", "lucide:wrench"],
        &[
            "bootstrap:paint-bucket",
            "lucide:brush",
            "lucide:paintbrush",
            "lucide:paintbrush-2",
            "font-awesome-solid:paint-roller",
            "font-awesome-solid:bucket",
        ],
        &[
            "bootstrap:easel-3",
            "font-awesome-solid:chalkboard",
            "lucide:monitor",
            "bootstrap:projector",
            "bootstrap:easel",
        ],
        &[
            "bootstrap:truck-flatbed",
            "lucide:truck",
            "font-awesome-solid:truck-pickup",
            "font-awesome-solid:cart-flatbed",
        ],
        &["font-awesome-solid:cookie-bite", "lucide:cookie"],
        &[
            "font-awesome-solid:democrat",
            "font-awesome-solid:horse",
            "font-awesome-solid:cow",
            "lucide:piggy-bank",
            "font-awesome-solid:hippo",
        ],
        &[
            "font-awesome-solid:gopuram",
            "font-awesome-solid:vihara",
            "font-awesome-solid:tower-observation",
            "font-awesome-solid:tower-cell",
        ],
        &[
            "font-awesome-solid:greater-than-equal",
            "font-awesome-solid:greater-than",
            "lucide:equal",
        ],
        &[
            "font-awesome-solid:face-smile",
            "lucide:music",
            "lucide:music-2",
            "bootstrap:music-player",
        ],
        &["lucide:thermometer-sun", "lucide:flame", "lucide:sun"],
        &[
            "font-awesome-solid:handshake-angle",
            "lucide:heart-handshake",
            "font-awesome-solid:handshake",
            "font-awesome-solid:hands-holding-circle",
        ],
        &["bootstrap:tools", "lucide:hammer"],
        &["bootstrap:tools", "lucide:wrench"],
        &["bootstrap:tools", "lucide:axe"],
        &["bootstrap:tools", "lucide:scissors"],
        &["bootstrap:tools", "lucide:shovel"],
        &["bootstrap:tools", "font-awesome-solid:paint-roller"],
        &["bootstrap:tools", "font-awesome-solid:paperclip"],
        &["bootstrap:tools", "lucide:pin"],
        &["bootstrap:tools", "font-awesome-solid:fire-extinguisher"],
        &["bootstrap:tools", "font-awesome-solid:spray-can"],
        &["bootstrap:tools", "font-awesome-solid:gears"],
        &["bootstrap:tools", "font-awesome-solid:compass-drafting"],
        &["bootstrap:tools", "lucide:cog"],
        &["bootstrap:tools", "font-awesome-solid:screwdriver"],
        &["bootstrap:tools", "font-awesome-solid:toolbox"],
        &["bootstrap:tools", "font-awesome-solid:life-ring"],
        &["bootstrap:tools", "font-awesome-solid:mortar-pestle"],
        &["bootstrap:tools", "font-awesome-solid:weight-hanging"],
        &["bootstrap:tools", "font-awesome-solid:oil-well"],
        &["bootstrap:tools", "font-awesome-solid:trowel"],
        &["bootstrap:tools", "font-awesome-solid:trowel-bricks"],
        &["bootstrap:tools", "font-awesome-solid:pen-nib"],
        &["bootstrap:tools", "lucide:paintbrush-2"],
        &["bootstrap:tools", "font-awesome-solid:screwdriver-wrench"],
        &["bootstrap:tools", "font-awesome-solid:tape"],
        &["bootstrap:tools", "font-awesome-solid:bore-hole"],
        &["bootstrap:tools", "font-awesome-solid:cubes-stacked"],
        &["bootstrap:tools", "bootstrap:binoculars"],
        &["bootstrap:tools", "lucide:lasso"],
        &["bootstrap:tools", "lucide:gauge"],
        &[
            "bootstrap:tools",
            "font-awesome-solid:arrow-up-from-water-pump",
        ],
        &["bootstrap:tools", "bootstrap:nut"],
        &["bootstrap:tools", "bootstrap:wrench-adjustable"],
        &["bootstrap:tools", "bootstrap:paint-bucket"],
        &["lucide:heart", "lucide:target"],
        &["font-awesome-solid:cookie-bite", "lucide:utensils"],
        &["font-awesome-solid:cookie-bite", "lucide:apple"],
        &["font-awesome-solid:cookie-bite", "lucide:banana"],
        &["font-awesome-solid:cookie-bite", "lucide:cherry"],
        &["font-awesome-solid:cookie-bite", "lucide:grape"],
        &["font-awesome-solid:cookie-bite", "lucide:citrus"],
        &["font-awesome-solid:cookie-bite", "lucide:carrot"],
        &["font-awesome-solid:cookie-bite", "lucide:egg"],
        &["font-awesome-solid:cookie-bite", "lucide:drumstick"],
        &["font-awesome-solid:cookie-bite", "lucide:croissant"],
        &["font-awesome-solid:cookie-bite", "lucide:cake"],
        &["font-awesome-solid:cookie-bite", "lucide:ice-cream"],
        &["font-awesome-solid:cookie-bite", "lucide:pizza"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:cheese",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:hotdog",
        ],
        &["font-awesome-solid:cookie-bite", "lucide:chef-hat"],
        &["font-awesome-solid:cookie-bite", "font-awesome-solid:spoon"],
        &["font-awesome-solid:cookie-bite", "lucide:microwave"],
        &["font-awesome-solid:cookie-bite", "lucide:refrigerator"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:fire-burner",
        ],
        &["font-awesome-solid:cookie-bite", "font-awesome-solid:sink"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:bread-slice",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:pepper-hot",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:bowl-rice",
        ],
        &["font-awesome-solid:cookie-bite", "font-awesome-solid:jar"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:blender",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:kitchen-set",
        ],
        &["font-awesome-solid:cookie-bite", "font-awesome-solid:bacon"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:burger",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:bottle-water",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:plate-wheat",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:jar-wheat",
        ],
        &["font-awesome-solid:cookie-bite", "lucide:egg-fried"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:bowl-food",
        ],
        &["font-awesome-solid:cookie-bite", "lucide:bone"],
        &["font-awesome-solid:cookie-bite", "lucide:cog"],
    ];
    GROUPS
        .iter()
        .any(|group| group.contains(&a) && group.contains(&b))
}

fn compatible(a: &Candidate, b: &Candidate) -> bool {
    let a = a.association;
    let b = b.association;
    a.icon_key != b.icon_key
        && a.icon != b.icon
        && a.hanzi != b.hanzi
        && !similar_icons(a.icon_key, b.icon_key)
        && !associated(a.icon_key, b.hanzi)
        && !associated(b.icon_key, a.hanzi)
}

fn choose_words(pool: &[Candidate], count: usize, seed: u64) -> Option<Vec<Candidate>> {
    if count == 0
        || pool
            .iter()
            .map(|word| word.association.icon_key)
            .collect::<BTreeSet<_>>()
            .len()
            < count
        || pool
            .iter()
            .map(|word| word.association.hanzi)
            .collect::<BTreeSet<_>>()
            .len()
            < count
    {
        return None;
    }
    for attempt in 0..32_u64 {
        let mut order: Vec<_> = pool.iter().collect();
        shuffle(
            &mut order,
            seed.wrapping_add(attempt.wrapping_mul(0x9e37_79b9_7f4a_7c15)),
        );
        let mut selected = Vec::<Candidate>::new();
        for candidate in order {
            if selected.iter().all(|other| compatible(other, candidate)) {
                selected.push((*candidate).clone());
                if selected.len() == count {
                    return Some(selected);
                }
            }
        }
    }
    None
}

pub fn supports(pool: &[Candidate], count: usize) -> bool {
    choose_words(pool, count, 17).is_some()
}

impl Round {
    pub fn new(pool: &[Candidate], count: usize, seed: u64) -> Option<Self> {
        if count == 0 {
            return None;
        }
        let words = choose_words(pool, count, seed).or_else(|| choose_words(pool, count, 17))?;
        let mut tiles: Vec<_> = (0..words.len())
            .flat_map(|word_index| {
                [
                    Tile {
                        word_index,
                        icon: true,
                    },
                    Tile {
                        word_index,
                        icon: false,
                    },
                ]
            })
            .collect();
        shuffle(&mut tiles, seed.wrapping_add(0x9e37_79b9_7f4a_7c15));
        Some(Self {
            words,
            tiles,
            selection: Selection::Idle,
            matched: Vec::new(),
            attempts: 0,
            revision: 0,
            inspected: None,
        })
    }

    pub fn words(&self) -> &[Candidate] {
        &self.words
    }
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }
    pub fn selection(&self) -> Selection {
        self.selection
    }
    pub fn matched(&self, index: usize) -> bool {
        self.matched.contains(&index)
    }
    pub fn matched_count(&self) -> usize {
        self.matched.len()
    }
    pub fn attempts(&self) -> usize {
        self.attempts
    }
    pub fn inspected(&self) -> Option<&Candidate> {
        self.inspected.and_then(|index| self.words.get(index))
    }
    pub fn complete(&self) -> bool {
        self.matched.len() == self.words.len()
    }

    pub fn choose(&mut self, tile: Tile) {
        if tile.word_index >= self.words.len() {
            return;
        }
        if self.matched(tile.word_index) {
            self.inspected = Some(tile.word_index);
            return;
        }
        self.revision = self.revision.wrapping_add(1);
        self.selection = match self.selection {
            Selection::Selected(first) if first == tile => Selection::Idle,
            Selection::Selected(first) if first.icon != tile.icon => {
                self.attempts += 1;
                if first.word_index == tile.word_index {
                    self.matched.push(tile.word_index);
                    self.inspected = Some(tile.word_index);
                    Selection::Idle
                } else {
                    Selection::Incorrect {
                        first,
                        second: tile,
                        revision: self.revision,
                    }
                }
            }
            _ => Selection::Selected(tile),
        };
    }

    pub fn clear_incorrect(&mut self, revision: u64) {
        if matches!(self.selection, Selection::Incorrect { revision: current, .. } if current == revision)
        {
            self.selection = Selection::Idle;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pool() -> Vec<Candidate> {
        all_words()
            .into_iter()
            .map(|association| Candidate {
                association,
                reading: String::new(),
                dictionary: None,
            })
            .collect()
    }

    #[test]
    fn boards_have_no_catalogued_cross_matches() {
        for seed in 1..20 {
            let board = Round::new(&pool(), 12, seed).unwrap();
            for (index, word) in board.words().iter().enumerate() {
                assert!(
                    board
                        .words()
                        .iter()
                        .enumerate()
                        .all(|(other, candidate)| index == other || compatible(word, candidate))
                );
            }
        }
    }

    #[test]
    fn inspection_requires_a_match_and_does_not_change_score() {
        let mut board = Round::new(&pool(), 4, 17).unwrap();
        let icon = Tile {
            word_index: 0,
            icon: true,
        };
        let hanzi = Tile {
            word_index: 0,
            icon: false,
        };
        board.choose(icon);
        assert!(board.inspected().is_none());
        board.choose(hanzi);
        assert_eq!(
            board.inspected().unwrap().association.hanzi,
            board.words()[0].association.hanzi
        );
        board.choose(Tile {
            word_index: 1,
            icon: true,
        });
        let selection = board.selection();
        board.choose(hanzi);
        assert_eq!(board.selection(), selection);
        assert_eq!(board.attempts(), 1);
        assert_eq!(board.matched_count(), 1);
    }

    #[test]
    fn same_kind_reselects_and_stale_feedback_cannot_clear_new_feedback() {
        let mut board = Round::new(&pool(), 6, 17).unwrap();
        let first = Tile {
            word_index: 0,
            icon: true,
        };
        let second = Tile {
            word_index: 1,
            icon: true,
        };
        let wrong = Tile {
            word_index: 0,
            icon: false,
        };
        board.choose(first);
        board.choose(second);
        assert_eq!(board.selection(), Selection::Selected(second));
        assert_eq!(board.attempts(), 0);
        board.choose(wrong);
        let Selection::Incorrect { revision, .. } = board.selection() else {
            panic!("expected mismatch")
        };
        board.choose(second);
        board.choose(wrong);
        board.clear_incorrect(revision);
        assert!(matches!(board.selection(), Selection::Incorrect { .. }));
        assert_eq!(board.attempts(), 2);
    }
    #[test]
    fn expanded_catalogue_excludes_known_visual_ambiguity() {
        assert!(similar_icons("lucide:sunrise", "lucide:sunset"));
        assert!(similar_icons(
            "font-awesome-solid:faucet",
            "font-awesome-solid:faucet-drip"
        ));
        assert!(similar_icons("bootstrap:intersect", "bootstrap:union"));
        assert!(similar_icons(
            "font-awesome-solid:earth-africa",
            "font-awesome-solid:earth-oceania"
        ));
        assert!(!similar_icons(
            "bootstrap:ladder",
            "font-awesome-solid:user-doctor"
        ));
        assert!(similar_icons(
            "lipis-flag-icons-4-x-3:au",
            "lipis-flag-icons-4-x-3:nz"
        ));
        assert!(similar_icons("lucide:lock", "lucide:unlock"));
        assert!(!similar_icons("lucide:swords", "font-awesome-solid:tooth"));
    }

    #[test]
    fn reviewed_pictograms_cannot_share_a_board_with_visual_alternatives() {
        let pool = pool();
        for (left, right) in [
            ("octicons:apps-16", "lucide:grid"),
            ("octicons:apps-16", "bootstrap:grid-3x3"),
            ("lucide:baseline", "font-awesome-solid:underline"),
            ("lipis-flag-icons-4-x-3:ad", "lipis-flag-icons-4-x-3:ro"),
            ("lipis-flag-icons-4-x-3:ae", "lipis-flag-icons-4-x-3:jo"),
            ("lipis-flag-icons-4-x-3:bh", "lipis-flag-icons-4-x-3:qa"),
            ("lipis-flag-icons-4-x-3:bf", "lipis-flag-icons-4-x-3:gh"),
            ("lipis-flag-icons-4-x-3:az", "lipis-flag-icons-4-x-3:uz"),
            ("lucide:bed-single", "lucide:bed-double"),
            ("lucide:bed-single", "lucide:bed"),
            ("lucide:cross", "lucide:plus"),
            ("font-awesome-solid:0", "lucide:circle"),
            ("font-awesome-solid:6", "font-awesome-solid:9"),
            ("font-awesome-solid:bars", "lucide:list"),
            ("font-awesome-solid:box-tissue", "lucide:box"),
            ("font-awesome-solid:book-medical", "lucide:book-open"),
            (
                "font-awesome-solid:child-reaching",
                "font-awesome-solid:child",
            ),
            ("font-awesome-solid:business-time", "lucide:briefcase"),
            (
                "font-awesome-solid:arrow-up-from-water-pump",
                "font-awesome-solid:faucet",
            ),
            (
                "font-awesome-solid:check-to-slot",
                "font-awesome-solid:person-booth",
            ),
        ] {
            let left = pool
                .iter()
                .find(|word| word.association.icon_key == left)
                .unwrap()
                .clone();
            let right = pool
                .iter()
                .find(|word| word.association.icon_key == right)
                .unwrap()
                .clone();
            assert!(!compatible(&left, &right));
            assert!(!compatible(&right, &left));
            assert!(Round::new(&[left, right], 2, 17).is_none());
        }
    }

    #[test]
    fn new_objects_and_polysemous_words_cannot_cross_match() {
        let candidates = pool();
        for (left, right) in [
            ("lucide:heart", "lucide:target"),
            ("font-awesome-solid:cookie-bite", "lucide:utensils"),
            ("font-awesome-solid:cookie-bite", "lucide:apple"),
            ("font-awesome-solid:cookie-bite", "lucide:banana"),
            ("font-awesome-solid:cookie-bite", "lucide:cherry"),
            ("font-awesome-solid:cookie-bite", "lucide:grape"),
            ("font-awesome-solid:cookie-bite", "lucide:citrus"),
            ("font-awesome-solid:cookie-bite", "lucide:carrot"),
            ("font-awesome-solid:cookie-bite", "lucide:egg"),
            ("font-awesome-solid:cookie-bite", "lucide:drumstick"),
            ("font-awesome-solid:cookie-bite", "lucide:croissant"),
            ("font-awesome-solid:cookie-bite", "lucide:cake"),
            ("font-awesome-solid:cookie-bite", "lucide:ice-cream"),
            ("font-awesome-solid:cookie-bite", "lucide:pizza"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:cheese",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:hotdog",
            ),
            ("font-awesome-solid:cookie-bite", "lucide:chef-hat"),
            ("font-awesome-solid:cookie-bite", "font-awesome-solid:spoon"),
            ("font-awesome-solid:cookie-bite", "lucide:microwave"),
            ("font-awesome-solid:cookie-bite", "lucide:refrigerator"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:fire-burner",
            ),
            ("font-awesome-solid:cookie-bite", "font-awesome-solid:sink"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:bread-slice",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:pepper-hot",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:bowl-rice",
            ),
            ("font-awesome-solid:cookie-bite", "font-awesome-solid:jar"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:blender",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:kitchen-set",
            ),
            ("font-awesome-solid:cookie-bite", "font-awesome-solid:bacon"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:burger",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:bottle-water",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:plate-wheat",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:jar-wheat",
            ),
            ("font-awesome-solid:cookie-bite", "lucide:egg-fried"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:bowl-food",
            ),
            ("font-awesome-solid:cookie-bite", "lucide:bone"),
            ("font-awesome-solid:cookie-bite", "lucide:cog"),
            ("bootstrap:bricks", "font-awesome-solid:trowel-bricks"),
            ("bootstrap:ev-front", "lucide:car"),
            ("bootstrap:ev-front", "font-awesome-solid:train-tram"),
            ("bootstrap:earbuds", "lucide:headphones"),
            ("bootstrap:nut", "lucide:hexagon"),
            ("bootstrap:cone-striped", "bootstrap:cone"),
            ("bootstrap:gender-female", "bootstrap:gender-male"),
            ("bootstrap:soundwave", "lucide:activity"),
            ("bootstrap:suit-club", "lucide:clover"),
            ("bootstrap:suit-spade", "lucide:heart"),
            ("lucide:diamond", "lucide:square"),
            ("bootstrap:router", "bootstrap:modem"),
            ("bootstrap:music-player", "lucide:radio"),
            ("bootstrap:wrench-adjustable", "lucide:wrench"),
            ("bootstrap:paint-bucket", "lucide:brush"),
            ("bootstrap:easel-3", "font-awesome-solid:chalkboard"),
            ("bootstrap:truck-flatbed", "lucide:truck"),
            ("font-awesome-solid:cookie-bite", "lucide:cookie"),
            ("font-awesome-solid:democrat", "font-awesome-solid:horse"),
            ("font-awesome-solid:gopuram", "font-awesome-solid:vihara"),
            (
                "font-awesome-solid:greater-than-equal",
                "font-awesome-solid:greater-than",
            ),
            ("font-awesome-solid:face-smile", "lucide:music"),
            ("lucide:thermometer-sun", "lucide:flame"),
            (
                "font-awesome-solid:handshake-angle",
                "lucide:heart-handshake",
            ),
            ("bootstrap:tools", "lucide:hammer"),
            ("bootstrap:tools", "lucide:wrench"),
            ("bootstrap:tools", "lucide:axe"),
            ("bootstrap:tools", "lucide:scissors"),
            ("bootstrap:tools", "lucide:shovel"),
            ("bootstrap:tools", "font-awesome-solid:paint-roller"),
            ("bootstrap:tools", "font-awesome-solid:paperclip"),
            ("bootstrap:tools", "lucide:pin"),
            ("bootstrap:tools", "font-awesome-solid:fire-extinguisher"),
            ("bootstrap:tools", "font-awesome-solid:spray-can"),
            ("bootstrap:tools", "font-awesome-solid:gears"),
            ("bootstrap:tools", "font-awesome-solid:compass-drafting"),
            ("bootstrap:tools", "lucide:cog"),
            ("bootstrap:tools", "font-awesome-solid:screwdriver"),
            ("bootstrap:tools", "font-awesome-solid:toolbox"),
            ("bootstrap:tools", "font-awesome-solid:life-ring"),
            ("bootstrap:tools", "font-awesome-solid:mortar-pestle"),
            ("bootstrap:tools", "font-awesome-solid:weight-hanging"),
            ("bootstrap:tools", "font-awesome-solid:oil-well"),
            ("bootstrap:tools", "font-awesome-solid:trowel"),
            ("bootstrap:tools", "font-awesome-solid:trowel-bricks"),
            ("bootstrap:tools", "font-awesome-solid:pen-nib"),
            ("bootstrap:tools", "lucide:paintbrush-2"),
            ("bootstrap:tools", "font-awesome-solid:screwdriver-wrench"),
            ("bootstrap:tools", "font-awesome-solid:tape"),
            ("bootstrap:tools", "font-awesome-solid:bore-hole"),
            ("bootstrap:tools", "font-awesome-solid:cubes-stacked"),
            ("bootstrap:tools", "bootstrap:binoculars"),
            ("bootstrap:tools", "lucide:lasso"),
            ("bootstrap:tools", "lucide:gauge"),
            (
                "bootstrap:tools",
                "font-awesome-solid:arrow-up-from-water-pump",
            ),
            ("bootstrap:tools", "bootstrap:nut"),
            ("bootstrap:tools", "bootstrap:wrench-adjustable"),
            ("bootstrap:tools", "bootstrap:paint-bucket"),
            ("bootstrap:truck-flatbed", "font-awesome-solid:cart-flatbed"),
        ] {
            let left = candidates
                .iter()
                .find(|word| word.association.icon_key == left)
                .unwrap()
                .clone();
            let right = candidates
                .iter()
                .find(|word| word.association.icon_key == right)
                .unwrap()
                .clone();
            assert!(!compatible(&left, &right));
            assert!(!compatible(&right, &left));
            assert!(Round::new(&[left, right], 2, 17).is_none());
        }
        let wrench = candidates
            .iter()
            .find(|word| word.association.icon_key == "lucide:wrench")
            .unwrap()
            .clone();
        let hammer = candidates
            .iter()
            .find(|word| word.association.icon_key == "lucide:hammer")
            .unwrap()
            .clone();
        assert!(compatible(&wrench, &hammer));
        assert!(Round::new(&[wrench, hammer], 2, 17).is_some());
    }
}
