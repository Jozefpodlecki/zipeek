use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:star",
        icon: IconData::LUCIDE_STAR,
        words: &[
            MappedWord {
                hanzi: "星星",
                pinyin: "xīng xing",
                gloss: "star",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "夜空",
                pinyin: "yè kōng",
                gloss: "night sky",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:map",
        icon: IconData::LUCIDE_MAP,
        words: &[
            MappedWord {
                hanzi: "地图",
                pinyin: "dì tú",
                gloss: "map",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "旅行",
                pinyin: "lǚ xíng",
                gloss: "travel",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一带",
                pinyin: "yī dài",
                gloss: "vicinity; area",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "岸",
                pinyin: "àn",
                gloss: "shore; bank",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "岛",
                pinyin: "dǎo",
                gloss: "island",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:mountain",
        icon: IconData::LUCIDE_MOUNTAIN,
        words: &[
            MappedWord {
                hanzi: "山",
                pinyin: "shān",
                gloss: "mountain",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "爬山",
                pinyin: "pá shān",
                gloss: "climb a mountain; hike",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "山峰",
                pinyin: "shān fēng",
                gloss: "mountain peak",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "下山",
                pinyin: "xià shān",
                gloss: "descend a mountain",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "山脉",
                pinyin: "shān mài",
                gloss: "mountain range",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "山顶",
                pinyin: "shān dǐng",
                gloss: "mountain summit",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "山坡",
                pinyin: "shān pō",
                gloss: "mountain slope",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "登山",
                pinyin: "dēng shān",
                gloss: "mountaineering",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "峰",
                pinyin: "fēng",
                gloss: "mountain peak",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:compass",
        icon: IconData::LUCIDE_COMPASS,
        words: &[
            MappedWord {
                hanzi: "方向",
                pinyin: "fāng xiàng",
                gloss: "direction",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "指南针",
                pinyin: "zhǐ nán zhēn",
                gloss: "compass",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:globe",
        icon: IconData::LUCIDE_GLOBE,
        words: &[
            MappedWord {
                hanzi: "地球",
                pinyin: "dì qiú",
                gloss: "Earth",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "世界",
                pinyin: "shì jiè",
                gloss: "world",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "全球",
                pinyin: "quán qiú",
                gloss: "the whole globe; global",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "环球",
                pinyin: "huán qiú",
                gloss: "around the world",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "全世界",
                pinyin: "quán shì jiè",
                gloss: "the whole world",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:waves",
        icon: IconData::LUCIDE_WAVES,
        words: &[
            MappedWord {
                hanzi: "波浪",
                pinyin: "bō làng",
                gloss: "waves",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "海浪",
                pinyin: "hǎi làng",
                gloss: "sea waves",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "潮汐",
                pinyin: "cháo xī",
                gloss: "tides",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "浪花",
                pinyin: "làng huā",
                gloss: "spray; breaking wave",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "海潮",
                pinyin: "hǎi cháo",
                gloss: "ocean tide",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:mountain-snow",
        icon: IconData::LUCIDE_MOUNTAIN_SNOW,
        words: &[
            MappedWord {
                hanzi: "雪山",
                pinyin: "xuě shān",
                gloss: "snow-covered mountain",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "冰川",
                pinyin: "bīng chuān",
                gloss: "glacier",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "雪峰",
                pinyin: "xuě fēng",
                gloss: "snowy peak",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "高山",
                pinyin: "gāo shān",
                gloss: "high mountain",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:navigation",
        icon: IconData::LUCIDE_NAVIGATION,
        words: &[
            MappedWord {
                hanzi: "导航",
                pinyin: "dǎo háng",
                gloss: "navigation",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "定位",
                pinyin: "dìng wèi",
                gloss: "determine location",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "航向",
                pinyin: "háng xiàng",
                gloss: "heading; direction of travel",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:rocket",
        icon: IconData::LUCIDE_ROCKET,
        words: &[
            MappedWord {
                hanzi: "火箭",
                pinyin: "huǒ jiàn",
                gloss: "rocket",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "发射",
                pinyin: "fā shè",
                gloss: "launch; emit",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "航天",
                pinyin: "háng tiān",
                gloss: "spaceflight",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "升空",
                pinyin: "shēng kōng",
                gloss: "lift off",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:volcano",
        icon: IconData::FONT_AWESOME_SOLID_VOLCANO,
        words: &[MappedWord {
            hanzi: "火山",
            pinyin: "huǒ shān",
            gloss: "volcano",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:umbrella-beach",
        icon: IconData::FONT_AWESOME_SOLID_UMBRELLA_BEACH,
        words: &[
            MappedWord {
                hanzi: "海滩",
                pinyin: "hǎi tān",
                gloss: "beach",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "旅游业",
                pinyin: "lǚ yóu yè",
                gloss: "tourism industry",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "度假",
                pinyin: "dù jià",
                gloss: "spend a holiday",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:trees",
        icon: IconData::LUCIDE_TREES,
        words: &[MappedWord {
            hanzi: "树林",
            pinyin: "shù lín",
            gloss: "grove",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mound",
        icon: IconData::FONT_AWESOME_SOLID_MOUND,
        words: &[MappedWord {
            hanzi: "土堆",
            pinyin: "tǔ duī",
            gloss: "mound",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-tsunami",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_TSUNAMI,
        words: &[MappedWord {
            hanzi: "海啸",
            pinyin: "hǎi xiào",
            gloss: "tsunami",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mountain-city",
        icon: IconData::FONT_AWESOME_SOLID_MOUNTAIN_CITY,
        words: &[MappedWord {
            hanzi: "山城",
            pinyin: "shān chéng",
            gloss: "mountain city",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:water",
        icon: IconData::FONT_AWESOME_SOLID_WATER,
        words: &[
            MappedWord {
                hanzi: "水域",
                pinyin: "shuǐ yù",
                gloss: "body of water",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "水",
                pinyin: "shuǐ",
                gloss: "water",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:earth-africa",
        icon: IconData::FONT_AWESOME_SOLID_EARTH_AFRICA,
        words: &[MappedWord {
            hanzi: "非洲",
            pinyin: "Fēi zhōu",
            gloss: "Africa",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:earth-americas",
        icon: IconData::FONT_AWESOME_SOLID_EARTH_AMERICAS,
        words: &[MappedWord {
            hanzi: "美洲",
            pinyin: "Měi zhōu",
            gloss: "the Americas",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:earth-asia",
        icon: IconData::FONT_AWESOME_SOLID_EARTH_ASIA,
        words: &[MappedWord {
            hanzi: "亚洲",
            pinyin: "Yà zhōu",
            gloss: "Asia",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:earth-europe",
        icon: IconData::FONT_AWESOME_SOLID_EARTH_EUROPE,
        words: &[MappedWord {
            hanzi: "欧洲",
            pinyin: "Ōu zhōu",
            gloss: "Europe",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:location-crosshairs",
        icon: IconData::FONT_AWESOME_SOLID_LOCATION_CROSSHAIRS,
        words: &[MappedWord {
            hanzi: "坐标",
            pinyin: "zuò biāo",
            gloss: "coordinates",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:route",
        icon: IconData::FONT_AWESOME_SOLID_ROUTE,
        words: &[MappedWord {
            hanzi: "路线图",
            pinyin: "lù xiàn tú",
            gloss: "route map",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:earth-oceania",
        icon: IconData::FONT_AWESOME_SOLID_EARTH_OCEANIA,
        words: &[MappedWord {
            hanzi: "大洋洲",
            pinyin: "Dà yáng zhōu",
            gloss: "Oceania",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:milestone",
        icon: IconData::LUCIDE_MILESTONE,
        words: &[MappedWord {
            hanzi: "里程碑",
            pinyin: "lǐ chéng bēi",
            gloss: "milestone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hill-rockslide",
        icon: IconData::FONT_AWESOME_SOLID_HILL_ROCKSLIDE,
        words: &[MappedWord {
            hanzi: "滑坡",
            pinyin: "huá pō",
            gloss: "landslide",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:compass",
        icon: IconData::FONT_AWESOME_SOLID_COMPASS,
        words: &[MappedWord {
            hanzi: "指南针",
            pinyin: "zhǐ nán zhēn",
            gloss: "compass",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:globe",
        icon: IconData::FONT_AWESOME_SOLID_GLOBE,
        words: &[MappedWord {
            hanzi: "地球",
            pinyin: "dì qiú",
            gloss: "Earth",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:map",
        icon: IconData::FONT_AWESOME_SOLID_MAP,
        words: &[MappedWord {
            hanzi: "地图",
            pinyin: "dì tú",
            gloss: "map",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mountain",
        icon: IconData::FONT_AWESOME_SOLID_MOUNTAIN,
        words: &[MappedWord {
            hanzi: "山",
            pinyin: "shān",
            gloss: "mountain",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:rocket",
        icon: IconData::FONT_AWESOME_SOLID_ROCKET,
        words: &[MappedWord {
            hanzi: "火箭",
            pinyin: "huǒ jiàn",
            gloss: "rocket",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:compass",
        icon: IconData::BOOTSTRAP_COMPASS,
        words: &[MappedWord {
            hanzi: "指南针",
            pinyin: "zhǐ nán zhēn",
            gloss: "compass",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:map",
        icon: IconData::BOOTSTRAP_MAP,
        words: &[MappedWord {
            hanzi: "地图",
            pinyin: "dì tú",
            gloss: "map",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:rocket",
        icon: IconData::BOOTSTRAP_ROCKET,
        words: &[MappedWord {
            hanzi: "火箭",
            pinyin: "huǒ jiàn",
            gloss: "rocket",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tree-city",
        icon: IconData::FONT_AWESOME_SOLID_TREE_CITY,
        words: &[MappedWord {
            hanzi: "绿化",
            pinyin: "lǜ huà",
            gloss: "urban greening",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:globe-americas",
        icon: IconData::BOOTSTRAP_GLOBE_AMERICAS,
        words: &[MappedWord {
            hanzi: "美洲",
            pinyin: "měi zhōu",
            gloss: "the Americas",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:campground",
        icon: IconData::FONT_AWESOME_SOLID_CAMPGROUND,
        words: &[MappedWord {
            hanzi: "营地",
            pinyin: "yíng dì",
            gloss: "campsite",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:map-location-dot",
        icon: IconData::FONT_AWESOME_SOLID_MAP_LOCATION_DOT,
        words: &[MappedWord {
            hanzi: "地图",
            pinyin: "dì tú",
            gloss: "map",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:globe-europe-africa",
        icon: IconData::BOOTSTRAP_GLOBE_EUROPE_AFRICA,
        words: &[MappedWord {
            hanzi: "地球",
            pinyin: "dì qiú",
            gloss: "Earth",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:map",
        icon: IconData::HEROICONS_OUTLINE_MAP,
        words: &[MappedWord {
            hanzi: "地图",
            pinyin: "dì tú",
            gloss: "map",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:locate-fixed",
        icon: IconData::LUCIDE_LOCATE_FIXED,
        words: &[MappedWord {
            hanzi: "定位",
            pinyin: "dìng wèi",
            gloss: "positioning",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-right-to-city",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_RIGHT_TO_CITY,
        words: &[MappedWord {
            hanzi: "进城",
            pinyin: "jìn chéng",
            gloss: "enter a city",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:magnifying-glass-location",
        icon: IconData::FONT_AWESOME_SOLID_MAGNIFYING_GLASS_LOCATION,
        words: &[MappedWord {
            hanzi: "查找",
            pinyin: "chá zhǎo",
            gloss: "locate on a map",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:globe-alt",
        icon: IconData::HEROICONS_OUTLINE_GLOBE_ALT,
        words: &[MappedWord {
            hanzi: "地球",
            pinyin: "dì qiú",
            gloss: "Earth",
            kind: AssociationKind::Direct,
        }],
    },
];
