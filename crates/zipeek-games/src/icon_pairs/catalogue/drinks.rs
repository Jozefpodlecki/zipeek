use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:coffee",
        icon: IconData::LUCIDE_COFFEE,
        words: &[
            MappedWord {
                hanzi: "咖啡",
                pinyin: "kā fēi",
                gloss: "coffee",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "喝茶",
                pinyin: "hē chá",
                gloss: "drink tea",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "茶",
                pinyin: "chá",
                gloss: "tea",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "咖啡豆",
                pinyin: "kā fēi dòu",
                gloss: "coffee bean",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "咖啡馆",
                pinyin: "kā fēi guǎn",
                gloss: "coffee shop",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "咖啡厅",
                pinyin: "kā fēi tīng",
                gloss: "coffee shop",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:glass-water",
        icon: IconData::LUCIDE_GLASS_WATER,
        words: &[
            MappedWord {
                hanzi: "水杯",
                pinyin: "shuǐ bēi",
                gloss: "drinking glass",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "杯子",
                pinyin: "bēi zi",
                gloss: "cup; glass",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "喝水",
                pinyin: "hē shuǐ",
                gloss: "drink water",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "饮水",
                pinyin: "yǐn shuǐ",
                gloss: "drink water",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "饮用水",
                pinyin: "yǐn yòng shuǐ",
                gloss: "drinking water",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "玻璃杯",
                pinyin: "bō li bēi",
                gloss: "drinking glass",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cup-soda",
        icon: IconData::LUCIDE_CUP_SODA,
        words: &[
            MappedWord {
                hanzi: "汽水",
                pinyin: "qì shuǐ",
                gloss: "soft drink",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "饮料",
                pinyin: "yǐn liào",
                gloss: "beverage",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "吸管",
                pinyin: "xī guǎn",
                gloss: "drinking straw",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "冷饮",
                pinyin: "lěng yǐn",
                gloss: "cold drink",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "饮品",
                pinyin: "yǐn pǐn",
                gloss: "beverage",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "软饮料",
                pinyin: "ruǎn yǐn liào",
                gloss: "soft drink",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:beer",
        icon: IconData::LUCIDE_BEER,
        words: &[
            MappedWord {
                hanzi: "啤酒",
                pinyin: "pí jiǔ",
                gloss: "beer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "啤酒杯",
                pinyin: "pí jiǔ bēi",
                gloss: "beer mug",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:wine",
        icon: IconData::LUCIDE_WINE,
        words: &[
            MappedWord {
                hanzi: "葡萄酒",
                pinyin: "pú tao jiǔ",
                gloss: "wine",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "红酒",
                pinyin: "hóng jiǔ",
                gloss: "red wine",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "酒杯",
                pinyin: "jiǔ bēi",
                gloss: "wine glass",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:wine-bottle",
        icon: IconData::FONT_AWESOME_SOLID_WINE_BOTTLE,
        words: &[
            MappedWord {
                hanzi: "酒瓶",
                pinyin: "jiǔ píng",
                gloss: "wine bottle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "装瓶",
                pinyin: "zhuāng píng",
                gloss: "bottle; put into bottles",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:martini",
        icon: IconData::LUCIDE_MARTINI,
        words: &[MappedWord {
            hanzi: "鸡尾酒",
            pinyin: "jī wěi jiǔ",
            gloss: "cocktail",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:champagne-glasses",
        icon: IconData::FONT_AWESOME_SOLID_CHAMPAGNE_GLASSES,
        words: &[MappedWord {
            hanzi: "香槟",
            pinyin: "xiāng bīn",
            gloss: "champagne",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mug-hot",
        icon: IconData::FONT_AWESOME_SOLID_MUG_HOT,
        words: &[
            MappedWord {
                hanzi: "热饮",
                pinyin: "rè yǐn",
                gloss: "hot drink",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "马克杯",
                pinyin: "mǎ kè bēi",
                gloss: "mug",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:whiskey-glass",
        icon: IconData::FONT_AWESOME_SOLID_WHISKEY_GLASS,
        words: &[MappedWord {
            hanzi: "威士忌",
            pinyin: "wēi shì jì",
            gloss: "whisky",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:martini-glass-citrus",
        icon: IconData::FONT_AWESOME_SOLID_MARTINI_GLASS_CITRUS,
        words: &[MappedWord {
            hanzi: "鸡尾酒",
            pinyin: "jī wěi jiǔ",
            gloss: "cocktail",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:wine-glass",
        icon: IconData::FONT_AWESOME_SOLID_WINE_GLASS,
        words: &[MappedWord {
            hanzi: "酒杯",
            pinyin: "jiǔ bēi",
            gloss: "wine glass",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mug-saucer",
        icon: IconData::FONT_AWESOME_SOLID_MUG_SAUCER,
        words: &[MappedWord {
            hanzi: "咖啡",
            pinyin: "kā fēi",
            gloss: "coffee",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cup-hot",
        icon: IconData::BOOTSTRAP_CUP_HOT,
        words: &[MappedWord {
            hanzi: "热饮",
            pinyin: "rè yǐn",
            gloss: "hot drink",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:cup-straw",
        icon: IconData::BOOTSTRAP_CUP_STRAW,
        words: &[MappedWord {
            hanzi: "吸管",
            pinyin: "xī guǎn",
            gloss: "drinking straw",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:beer-mug-empty",
        icon: IconData::FONT_AWESOME_SOLID_BEER_MUG_EMPTY,
        words: &[MappedWord {
            hanzi: "啤酒",
            pinyin: "pí jiǔ",
            gloss: "beer",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:glass-water-droplet",
        icon: IconData::FONT_AWESOME_SOLID_GLASS_WATER_DROPLET,
        words: &[MappedWord {
            hanzi: "饮用水",
            pinyin: "yǐn yòng shuǐ",
            gloss: "drinking water",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:martini-glass-empty",
        icon: IconData::FONT_AWESOME_SOLID_MARTINI_GLASS_EMPTY,
        words: &[MappedWord {
            hanzi: "酒杯",
            pinyin: "jiǔ bēi",
            gloss: "wine glass",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cup-hot-fill",
        icon: IconData::BOOTSTRAP_CUP_HOT_FILL,
        words: &[MappedWord {
            hanzi: "热饮",
            pinyin: "rè yǐn",
            gloss: "hot drink",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:martini-glass",
        icon: IconData::FONT_AWESOME_SOLID_MARTINI_GLASS,
        words: &[MappedWord {
            hanzi: "鸡尾酒",
            pinyin: "jī wěi jiǔ",
            gloss: "cocktail",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:wine-glass-empty",
        icon: IconData::FONT_AWESOME_SOLID_WINE_GLASS_EMPTY,
        words: &[MappedWord {
            hanzi: "酒杯",
            pinyin: "jiǔ bēi",
            gloss: "wine glass",
            kind: AssociationKind::Direct,
        }],
    },
];
