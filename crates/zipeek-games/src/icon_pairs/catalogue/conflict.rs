use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:swords",
        icon: IconData::LUCIDE_SWORDS,
        words: &[
            MappedWord {
                hanzi: "进攻",
                pinyin: "jìn gōng",
                gloss: "launch an attack",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "攻击",
                pinyin: "gōng jī",
                gloss: "attack; assault",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:gun",
        icon: IconData::FONT_AWESOME_SOLID_GUN,
        words: &[MappedWord {
            hanzi: "手枪",
            pinyin: "shǒu qiāng",
            gloss: "pistol",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bomb",
        icon: IconData::FONT_AWESOME_SOLID_BOMB,
        words: &[
            MappedWord {
                hanzi: "炸弹",
                pinyin: "zhà dàn",
                gloss: "bomb",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "轰炸",
                pinyin: "hōng zhà",
                gloss: "bombardment",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:helmet-un",
        icon: IconData::FONT_AWESOME_SOLID_HELMET_UN,
        words: &[MappedWord {
            hanzi: "钢盔",
            pinyin: "gāng kuī",
            gloss: "steel helmet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:explosion",
        icon: IconData::FONT_AWESOME_SOLID_EXPLOSION,
        words: &[MappedWord {
            hanzi: "爆炸",
            pinyin: "bào zhà",
            gloss: "explosion",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:land-mine-on",
        icon: IconData::FONT_AWESOME_SOLID_LAND_MINE_ON,
        words: &[MappedWord {
            hanzi: "地雷",
            pinyin: "dì léi",
            gloss: "landmine",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:handcuffs",
        icon: IconData::FONT_AWESOME_SOLID_HANDCUFFS,
        words: &[MappedWord {
            hanzi: "手铐",
            pinyin: "shǒu kào",
            gloss: "handcuffs",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:shield",
        icon: IconData::LUCIDE_SHIELD,
        words: &[MappedWord {
            hanzi: "盾牌",
            pinyin: "dùn pái",
            gloss: "shield",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:sword",
        icon: IconData::LUCIDE_SWORD,
        words: &[MappedWord {
            hanzi: "佩剑",
            pinyin: "pèi jiàn",
            gloss: "sword worn at the waist",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:user-ninja",
        icon: IconData::FONT_AWESOME_SOLID_USER_NINJA,
        words: &[MappedWord {
            hanzi: "忍者",
            pinyin: "rěn zhě",
            gloss: "ninja",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:people-pulling",
        icon: IconData::FONT_AWESOME_SOLID_PEOPLE_PULLING,
        words: &[MappedWord {
            hanzi: "拔河",
            pinyin: "bá hé",
            gloss: "tug of war",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:handshake-angle",
        icon: IconData::FONT_AWESOME_SOLID_HANDSHAKE_ANGLE,
        words: &[
            MappedWord {
                hanzi: "援助",
                pinyin: "yuán zhù",
                gloss: "assistance",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "帮助",
                pinyin: "bāng zhù",
                gloss: "help or assistance",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "帮忙",
                pinyin: "bāng máng",
                gloss: "lend a hand",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "援手",
                pinyin: "yuán shǒu",
                gloss: "a helping hand",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:skull-crossbones",
        icon: IconData::FONT_AWESOME_SOLID_SKULL_CROSSBONES,
        words: &[MappedWord {
            hanzi: "剧毒",
            pinyin: "jù dú",
            gloss: "highly toxic",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:shield",
        icon: IconData::FONT_AWESOME_SOLID_SHIELD,
        words: &[MappedWord {
            hanzi: "盾牌",
            pinyin: "dùn pái",
            gloss: "shield",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:bomb",
        icon: IconData::LUCIDE_BOMB,
        words: &[MappedWord {
            hanzi: "炸弹",
            pinyin: "zhà dàn",
            gloss: "bomb",
            kind: AssociationKind::Direct,
        }],
    },
];
