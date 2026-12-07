use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:bone",
        icon: IconData::LUCIDE_BONE,
        words: &[
            MappedWord {
                hanzi: "骨头",
                pinyin: "gǔ tou",
                gloss: "bone",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "骨骼",
                pinyin: "gǔ gé",
                gloss: "skeleton",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "骨折",
                pinyin: "gǔ zhé",
                gloss: "bone fracture",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "骨",
                pinyin: "gǔ",
                gloss: "bone",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:hand",
        icon: IconData::LUCIDE_HAND,
        words: &[
            MappedWord {
                hanzi: "手",
                pinyin: "shǒu",
                gloss: "hand",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "手掌",
                pinyin: "shǒu zhǎng",
                gloss: "palm",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "举手",
                pinyin: "jǔ shǒu",
                gloss: "raise a hand",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "手指",
                pinyin: "shǒu zhǐ",
                gloss: "finger",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "指头",
                pinyin: "zhǐ tou",
                gloss: "finger",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:heart-pulse",
        icon: IconData::LUCIDE_HEART_PULSE,
        words: &[
            MappedWord {
                hanzi: "心跳",
                pinyin: "xīn tiào",
                gloss: "heartbeat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "脉搏",
                pinyin: "mài bó",
                gloss: "pulse",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "心率",
                pinyin: "xīn lǜ",
                gloss: "heart rate",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "心脏",
                pinyin: "xīn zàng",
                gloss: "heart (organ)",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:skull",
        icon: IconData::LUCIDE_SKULL,
        words: &[
            MappedWord {
                hanzi: "头骨",
                pinyin: "tóu gǔ",
                gloss: "skull",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "骷髅",
                pinyin: "kū lóu",
                gloss: "skeleton; skull",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "颅骨",
                pinyin: "lú gǔ",
                gloss: "cranium",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:crutch",
        icon: IconData::FONT_AWESOME_SOLID_CRUTCH,
        words: &[
            MappedWord {
                hanzi: "拐杖",
                pinyin: "guǎi zhàng",
                gloss: "crutch; walking stick",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "拄拐",
                pinyin: "zhǔ guǎi",
                gloss: "walk with a crutch",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:baby",
        icon: IconData::LUCIDE_BABY,
        words: &[
            MappedWord {
                hanzi: "婴儿",
                pinyin: "yīng ér",
                gloss: "infant",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "宝宝",
                pinyin: "bǎo bao",
                gloss: "baby",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "新生儿",
                pinyin: "xīn shēng ér",
                gloss: "newborn",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "婴孩",
                pinyin: "yīng hái",
                gloss: "infant",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "娃娃",
                pinyin: "wá wa",
                gloss: "baby or small child",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:tooth",
        icon: IconData::FONT_AWESOME_SOLID_TOOTH,
        words: &[
            MappedWord {
                hanzi: "牙齿",
                pinyin: "yá chǐ",
                gloss: "tooth",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "牙",
                pinyin: "yá",
                gloss: "tooth",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:lungs",
        icon: IconData::FONT_AWESOME_SOLID_LUNGS,
        words: &[
            MappedWord {
                hanzi: "肺",
                pinyin: "fèi",
                gloss: "lungs",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "肺脏",
                pinyin: "fèi zàng",
                gloss: "lungs",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:brain",
        icon: IconData::FONT_AWESOME_SOLID_BRAIN,
        words: &[
            MappedWord {
                hanzi: "大脑",
                pinyin: "dà nǎo",
                gloss: "brain",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "脑",
                pinyin: "nǎo",
                gloss: "brain",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "脑子",
                pinyin: "nǎo zi",
                gloss: "brain; mind",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-fist",
        icon: IconData::FONT_AWESOME_SOLID_HAND_FIST,
        words: &[
            MappedWord {
                hanzi: "拳头",
                pinyin: "quán tou",
                gloss: "fist",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "拳",
                pinyin: "quán",
                gloss: "fist",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-point-up",
        icon: IconData::FONT_AWESOME_SOLID_HAND_POINT_UP,
        words: &[MappedWord {
            hanzi: "食指",
            pinyin: "shí zhǐ",
            gloss: "index finger",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-breastfeeding",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_BREASTFEEDING,
        words: &[
            MappedWord {
                hanzi: "哺乳",
                pinyin: "bǔ rǔ",
                gloss: "breastfeed",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "喂奶",
                pinyin: "wèi nǎi",
                gloss: "breastfeed",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-pregnant",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_PREGNANT,
        words: &[
            MappedWord {
                hanzi: "怀孕",
                pinyin: "huái yùn",
                gloss: "pregnancy",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "孕妇",
                pinyin: "yùn fù",
                gloss: "pregnant woman",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "妊娠",
                pinyin: "rèn shēn",
                gloss: "pregnancy",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-middle-finger",
        icon: IconData::FONT_AWESOME_SOLID_HAND_MIDDLE_FINGER,
        words: &[MappedWord {
            hanzi: "中指",
            pinyin: "zhōng zhǐ",
            gloss: "middle finger",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:ear-off",
        icon: IconData::LUCIDE_EAR_OFF,
        words: &[MappedWord {
            hanzi: "失聪",
            pinyin: "shī cōng",
            gloss: "deafness",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hands",
        icon: IconData::FONT_AWESOME_SOLID_HANDS,
        words: &[MappedWord {
            hanzi: "双手",
            pinyin: "shuāng shǒu",
            gloss: "both hands",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-scissors",
        icon: IconData::FONT_AWESOME_SOLID_HAND_SCISSORS,
        words: &[MappedWord {
            hanzi: "剪刀手",
            pinyin: "jiǎn dāo shǒu",
            gloss: "scissors gesture",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person",
        icon: IconData::FONT_AWESOME_SOLID_PERSON,
        words: &[MappedWord {
            hanzi: "人体",
            pinyin: "rén tǐ",
            gloss: "human body",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-half-dress",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_HALF_DRESS,
        words: &[MappedWord {
            hanzi: "性别",
            pinyin: "xìng bié",
            gloss: "gender",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:children",
        icon: IconData::FONT_AWESOME_SOLID_CHILDREN,
        words: &[MappedWord {
            hanzi: "孩子们",
            pinyin: "hái zi men",
            gloss: "children",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-arrow-up-from-line",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_ARROW_UP_FROM_LINE,
        words: &[MappedWord {
            hanzi: "起立",
            pinyin: "qǐ lì",
            gloss: "stand up",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-arrow-down-to-line",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_ARROW_DOWN_TO_LINE,
        words: &[MappedWord {
            hanzi: "蹲下",
            pinyin: "dūn xià",
            gloss: "squat",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-dots",
        icon: IconData::FONT_AWESOME_SOLID_HAND_DOTS,
        words: &[MappedWord {
            hanzi: "皮疹",
            pinyin: "pí zhěn",
            gloss: "rash",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:teeth-open",
        icon: IconData::FONT_AWESOME_SOLID_TEETH_OPEN,
        words: &[MappedWord {
            hanzi: "张嘴",
            pinyin: "zhāng zuǐ",
            gloss: "open the mouth",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-back-fist",
        icon: IconData::FONT_AWESOME_SOLID_HAND_BACK_FIST,
        words: &[MappedWord {
            hanzi: "握拳",
            pinyin: "wò quán",
            gloss: "clench fist",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:gender-female",
        icon: IconData::BOOTSTRAP_GENDER_FEMALE,
        words: &[
            MappedWord {
                hanzi: "女",
                pinyin: "nǚ",
                gloss: "female",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "女性",
                pinyin: "nǚ xìng",
                gloss: "female sex; woman",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "女人",
                pinyin: "nǚ rén",
                gloss: "woman",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:gender-male",
        icon: IconData::BOOTSTRAP_GENDER_MALE,
        words: &[
            MappedWord {
                hanzi: "男",
                pinyin: "nán",
                gloss: "male",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "男性",
                pinyin: "nán xìng",
                gloss: "male sex; man",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "男人",
                pinyin: "nán rén",
                gloss: "man",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-pointer",
        icon: IconData::FONT_AWESOME_SOLID_HAND_POINTER,
        words: &[MappedWord {
            hanzi: "指向",
            pinyin: "zhǐ xiàng",
            gloss: "point towards",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:baby",
        icon: IconData::FONT_AWESOME_SOLID_BABY,
        words: &[MappedWord {
            hanzi: "婴儿",
            pinyin: "yīng ér",
            gloss: "infant",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bone",
        icon: IconData::FONT_AWESOME_SOLID_BONE,
        words: &[MappedWord {
            hanzi: "骨头",
            pinyin: "gǔ tou",
            gloss: "bone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:heart-pulse",
        icon: IconData::FONT_AWESOME_SOLID_HEART_PULSE,
        words: &[MappedWord {
            hanzi: "心跳",
            pinyin: "xīn tiào",
            gloss: "heartbeat",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:skull",
        icon: IconData::FONT_AWESOME_SOLID_SKULL,
        words: &[MappedWord {
            hanzi: "头骨",
            pinyin: "tóu gǔ",
            gloss: "skull",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:eye-closed-16",
        icon: IconData::OCTICONS_EYE_CLOSED_16,
        words: &[MappedWord {
            hanzi: "闭眼",
            pinyin: "bì yǎn",
            gloss: "close one's eyes",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:grab",
        icon: IconData::LUCIDE_GRAB,
        words: &[MappedWord {
            hanzi: "握拳",
            pinyin: "wò quán",
            gloss: "clench one's fist",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:person-standing",
        icon: IconData::LUCIDE_PERSON_STANDING,
        words: &[MappedWord {
            hanzi: "站立",
            pinyin: "zhàn lì",
            gloss: "stand upright",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mars",
        icon: IconData::FONT_AWESOME_SOLID_MARS,
        words: &[MappedWord {
            hanzi: "男性",
            pinyin: "nán xìng",
            gloss: "male",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:venus",
        icon: IconData::FONT_AWESOME_SOLID_VENUS,
        words: &[MappedWord {
            hanzi: "女性",
            pinyin: "nǚ xìng",
            gloss: "female",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:teeth",
        icon: IconData::FONT_AWESOME_SOLID_TEETH,
        words: &[MappedWord {
            hanzi: "牙齿",
            pinyin: "yá chǐ",
            gloss: "teeth",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:heart-pulse",
        icon: IconData::BOOTSTRAP_HEART_PULSE,
        words: &[MappedWord {
            hanzi: "心跳",
            pinyin: "xīn tiào",
            gloss: "heartbeat",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:lungs",
        icon: IconData::BOOTSTRAP_LUNGS,
        words: &[MappedWord {
            hanzi: "肺",
            pinyin: "fèi",
            gloss: "lungs",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:venus-mars",
        icon: IconData::FONT_AWESOME_SOLID_VENUS_MARS,
        words: &[MappedWord {
            hanzi: "两性",
            pinyin: "liǎng xìng",
            gloss: "male and female",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand",
        icon: IconData::FONT_AWESOME_SOLID_HAND,
        words: &[MappedWord {
            hanzi: "手掌",
            pinyin: "shǒu zhǎng",
            gloss: "palm of hand",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-spock",
        icon: IconData::FONT_AWESOME_SOLID_HAND_SPOCK,
        words: &[MappedWord {
            hanzi: "手势",
            pinyin: "shǒu shì",
            gloss: "hand gesture",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mars-and-venus",
        icon: IconData::FONT_AWESOME_SOLID_MARS_AND_VENUS,
        words: &[MappedWord {
            hanzi: "性别",
            pinyin: "xìng bié",
            gloss: "sex or gender",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:child-dress",
        icon: IconData::FONT_AWESOME_SOLID_CHILD_DRESS,
        words: &[MappedWord {
            hanzi: "女童",
            pinyin: "nǚ tóng",
            gloss: "young girl",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:hand-index",
        icon: IconData::BOOTSTRAP_HAND_INDEX,
        words: &[MappedWord {
            hanzi: "食指",
            pinyin: "shí zhǐ",
            gloss: "index finger",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:user-circle",
        icon: IconData::HEROICONS_OUTLINE_USER_CIRCLE,
        words: &[MappedWord {
            hanzi: "头像",
            pinyin: "tóu xiàng",
            gloss: "avatar",
            kind: AssociationKind::Direct,
        }],
    },
];
