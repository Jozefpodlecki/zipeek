use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:shirt",
        icon: IconData::LUCIDE_SHIRT,
        words: &[
            MappedWord {
                hanzi: "衣服",
                pinyin: "yī fu",
                gloss: "clothes",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "上衣",
                pinyin: "shàng yī",
                gloss: "upper garment",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "衬衫",
                pinyin: "chèn shān",
                gloss: "shirt",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "短袖",
                pinyin: "duǎn xiù",
                gloss: "short-sleeved garment",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "穿衣",
                pinyin: "chuān yī",
                gloss: "get dressed",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "服装",
                pinyin: "fú zhuāng",
                gloss: "clothing",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "长袖",
                pinyin: "cháng xiù",
                gloss: "long sleeves",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "外套",
                pinyin: "wài tào",
                gloss: "outerwear; jacket",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "制服",
                pinyin: "zhì fú",
                gloss: "uniform",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "衬衣",
                pinyin: "chèn yī",
                gloss: "shirt",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:socks",
        icon: IconData::FONT_AWESOME_SOLID_SOCKS,
        words: &[
            MappedWord {
                hanzi: "袜子",
                pinyin: "wà zi",
                gloss: "socks",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "短袜",
                pinyin: "duǎn wà",
                gloss: "ankle socks; short socks",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "袜",
                pinyin: "wà",
                gloss: "sock; stocking",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:glasses",
        icon: IconData::LUCIDE_GLASSES,
        words: &[
            MappedWord {
                hanzi: "眼镜",
                pinyin: "yǎn jìng",
                gloss: "glasses",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "近视镜",
                pinyin: "jìn shì jìng",
                gloss: "glasses for nearsightedness",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "镜片",
                pinyin: "jìng piàn",
                gloss: "lens",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "老花镜",
                pinyin: "lǎo huā jìng",
                gloss: "reading glasses",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "墨镜",
                pinyin: "mò jìng",
                gloss: "dark glasses",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:watch",
        icon: IconData::LUCIDE_WATCH,
        words: &[
            MappedWord {
                hanzi: "手表",
                pinyin: "shǒu biǎo",
                gloss: "wristwatch",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "腕表",
                pinyin: "wàn biǎo",
                gloss: "wristwatch",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "表带",
                pinyin: "biǎo dài",
                gloss: "watch strap",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:hard-hat",
        icon: IconData::LUCIDE_HARD_HAT,
        words: &[
            MappedWord {
                hanzi: "安全帽",
                pinyin: "ān quán mào",
                gloss: "hard hat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "头盔",
                pinyin: "tóu kuī",
                gloss: "helmet",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "防护",
                pinyin: "fáng hù",
                gloss: "protection; protective measures",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:backpack",
        icon: IconData::LUCIDE_BACKPACK,
        words: &[
            MappedWord {
                hanzi: "背包",
                pinyin: "bēi bāo",
                gloss: "backpack",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "书包",
                pinyin: "shū bāo",
                gloss: "schoolbag",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "双肩包",
                pinyin: "shuāng jiān bāo",
                gloss: "backpack",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "背囊",
                pinyin: "bèi náng",
                gloss: "backpack",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:shoe-prints",
        icon: IconData::FONT_AWESOME_SOLID_SHOE_PRINTS,
        words: &[
            MappedWord {
                hanzi: "脚印",
                pinyin: "jiǎo yìn",
                gloss: "footprint",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "足迹",
                pinyin: "zú jì",
                gloss: "footprint; trace",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "鞋底",
                pinyin: "xié dǐ",
                gloss: "shoe sole",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:venetian-mask",
        icon: IconData::LUCIDE_VENETIAN_MASK,
        words: &[
            MappedWord {
                hanzi: "面具",
                pinyin: "miàn jù",
                gloss: "mask",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "化装",
                pinyin: "huà zhuāng",
                gloss: "dress up; disguise oneself",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:mitten",
        icon: IconData::FONT_AWESOME_SOLID_MITTEN,
        words: &[MappedWord {
            hanzi: "连指手套",
            pinyin: "lián zhǐ shǒu tào",
            gloss: "mitten",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:user-tie",
        icon: IconData::FONT_AWESOME_SOLID_USER_TIE,
        words: &[MappedWord {
            hanzi: "领带",
            pinyin: "lǐng dài",
            gloss: "necktie",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:vest",
        icon: IconData::FONT_AWESOME_SOLID_VEST,
        words: &[MappedWord {
            hanzi: "背心",
            pinyin: "bèi xīn",
            gloss: "vest",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ring",
        icon: IconData::FONT_AWESOME_SOLID_RING,
        words: &[
            MappedWord {
                hanzi: "戒指",
                pinyin: "jiè zhi",
                gloss: "ring",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "指环",
                pinyin: "zhǐ huán",
                gloss: "finger ring",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:gem",
        icon: IconData::FONT_AWESOME_SOLID_GEM,
        words: &[MappedWord {
            hanzi: "宝石",
            pinyin: "bǎo shí",
            gloss: "gemstone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:vest-patches",
        icon: IconData::FONT_AWESOME_SOLID_VEST_PATCHES,
        words: &[MappedWord {
            hanzi: "马甲",
            pinyin: "mǎ jiǎ",
            gloss: "vest",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mask",
        icon: IconData::FONT_AWESOME_SOLID_MASK,
        words: &[MappedWord {
            hanzi: "面罩",
            pinyin: "miàn zhào",
            gloss: "face covering",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:suitcase",
        icon: IconData::FONT_AWESOME_SOLID_SUITCASE,
        words: &[MappedWord {
            hanzi: "手提箱",
            pinyin: "shǒu tí xiāng",
            gloss: "suitcase",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:handbag",
        icon: IconData::BOOTSTRAP_HANDBAG,
        words: &[MappedWord {
            hanzi: "手提包",
            pinyin: "shǒu tí bāo",
            gloss: "handbag",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sunglasses",
        icon: IconData::BOOTSTRAP_SUNGLASSES,
        words: &[MappedWord {
            hanzi: "太阳镜",
            pinyin: "tài yáng jìng",
            gloss: "sunglasses",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ribbon",
        icon: IconData::FONT_AWESOME_SOLID_RIBBON,
        words: &[MappedWord {
            hanzi: "丝带",
            pinyin: "sī dài",
            gloss: "ribbon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-dress",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_DRESS,
        words: &[MappedWord {
            hanzi: "裙子",
            pinyin: "qún zi",
            gloss: "skirt or dress",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:pocket",
        icon: IconData::LUCIDE_POCKET,
        words: &[MappedWord {
            hanzi: "衣兜",
            pinyin: "yī dōu",
            gloss: "clothing pocket",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:glasses",
        icon: IconData::FONT_AWESOME_SOLID_GLASSES,
        words: &[MappedWord {
            hanzi: "眼镜",
            pinyin: "yǎn jìng",
            gloss: "glasses",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:shirt",
        icon: IconData::FONT_AWESOME_SOLID_SHIRT,
        words: &[MappedWord {
            hanzi: "短袖",
            pinyin: "duǎn xiù",
            gloss: "short-sleeved garment",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:helmet-safety",
        icon: IconData::FONT_AWESOME_SOLID_HELMET_SAFETY,
        words: &[MappedWord {
            hanzi: "安全帽",
            pinyin: "ān quán mào",
            gloss: "hard hat",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:watch",
        icon: IconData::BOOTSTRAP_WATCH,
        words: &[MappedWord {
            hanzi: "手表",
            pinyin: "shǒu biǎo",
            gloss: "wristwatch",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hat-cowboy-side",
        icon: IconData::FONT_AWESOME_SOLID_HAT_COWBOY_SIDE,
        words: &[MappedWord {
            hanzi: "牛仔",
            pinyin: "niú zǎi",
            gloss: "cowboy",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:eyeglasses",
        icon: IconData::BOOTSTRAP_EYEGLASSES,
        words: &[MappedWord {
            hanzi: "眼镜",
            pinyin: "yǎn jìng",
            gloss: "glasses",
            kind: AssociationKind::Direct,
        }],
    },
];
