use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "font-awesome-solid:dog",
        icon: IconData::FONT_AWESOME_SOLID_DOG,
        words: &[
            MappedWord {
                hanzi: "狗",
                pinyin: "gǒu",
                gloss: "dog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "小狗",
                pinyin: "xiǎo gǒu",
                gloss: "puppy; small dog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "遛狗",
                pinyin: "liù gǒu",
                gloss: "walk a dog",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "犬类",
                pinyin: "quǎn lèi",
                gloss: "canines",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "猎犬",
                pinyin: "liè quǎn",
                gloss: "hunting dog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "牧羊犬",
                pinyin: "mù yáng quǎn",
                gloss: "sheepdog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "犬",
                pinyin: "quǎn",
                gloss: "dog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "犬只",
                pinyin: "quǎn zhī",
                gloss: "dog",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:cat",
        icon: IconData::FONT_AWESOME_SOLID_CAT,
        words: &[
            MappedWord {
                hanzi: "猫",
                pinyin: "māo",
                gloss: "cat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "小猫",
                pinyin: "xiǎo māo",
                gloss: "kitten",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "猫科",
                pinyin: "māo kē",
                gloss: "feline family",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "喵",
                pinyin: "miāo",
                gloss: "meow",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "家猫",
                pinyin: "jiā māo",
                gloss: "domestic cat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "猫咪",
                pinyin: "māo mī",
                gloss: "kitty",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:horse",
        icon: IconData::FONT_AWESOME_SOLID_HORSE,
        words: &[
            MappedWord {
                hanzi: "马",
                pinyin: "mǎ",
                gloss: "horse",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "骑马",
                pinyin: "qí mǎ",
                gloss: "ride a horse",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "马术",
                pinyin: "mǎ shù",
                gloss: "equestrianism",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "马匹",
                pinyin: "mǎ pǐ",
                gloss: "horses",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "赛马",
                pinyin: "sài mǎ",
                gloss: "horse racing",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "骏马",
                pinyin: "jùn mǎ",
                gloss: "fine horse",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:cow",
        icon: IconData::FONT_AWESOME_SOLID_COW,
        words: &[
            MappedWord {
                hanzi: "牛",
                pinyin: "niú",
                gloss: "cattle; cow",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "奶牛",
                pinyin: "nǎi niú",
                gloss: "dairy cow",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "牧牛",
                pinyin: "mù niú",
                gloss: "herd cattle",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "牛群",
                pinyin: "niú qún",
                gloss: "herd of cattle",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "公牛",
                pinyin: "gōng niú",
                gloss: "bull",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "小牛",
                pinyin: "xiǎo niú",
                gloss: "calf",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:fish",
        icon: IconData::FONT_AWESOME_SOLID_FISH,
        words: &[
            MappedWord {
                hanzi: "鱼",
                pinyin: "yú",
                gloss: "fish",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "鱼类",
                pinyin: "yú lèi",
                gloss: "fish (category)",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "钓鱼",
                pinyin: "diào yú",
                gloss: "fish with a rod",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "捕鱼",
                pinyin: "bǔ yú",
                gloss: "catch fish",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "金鱼",
                pinyin: "jīn yú",
                gloss: "goldfish",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "鲤鱼",
                pinyin: "lǐ yú",
                gloss: "carp",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:frog",
        icon: IconData::FONT_AWESOME_SOLID_FROG,
        words: &[
            MappedWord {
                hanzi: "青蛙",
                pinyin: "qīng wā",
                gloss: "frog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蛙",
                pinyin: "wā",
                gloss: "frog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蛙类",
                pinyin: "wā lèi",
                gloss: "frogs and related amphibians",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hippo",
        icon: IconData::FONT_AWESOME_SOLID_HIPPO,
        words: &[MappedWord {
            hanzi: "河马",
            pinyin: "hé mǎ",
            gloss: "hippopotamus",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:otter",
        icon: IconData::FONT_AWESOME_SOLID_OTTER,
        words: &[
            MappedWord {
                hanzi: "水獭",
                pinyin: "shuǐ tǎ",
                gloss: "otter",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "獭",
                pinyin: "tǎ",
                gloss: "otter",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:crow",
        icon: IconData::FONT_AWESOME_SOLID_CROW,
        words: &[
            MappedWord {
                hanzi: "乌鸦",
                pinyin: "wū yā",
                gloss: "crow",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "鸦",
                pinyin: "yā",
                gloss: "crow",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:dove",
        icon: IconData::FONT_AWESOME_SOLID_DOVE,
        words: &[
            MappedWord {
                hanzi: "鸽子",
                pinyin: "gē zi",
                gloss: "pigeon; dove",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "鸽",
                pinyin: "gē",
                gloss: "pigeon; dove",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "和平鸽",
                pinyin: "hé píng gē",
                gloss: "peace dove",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:spider",
        icon: IconData::FONT_AWESOME_SOLID_SPIDER,
        words: &[
            MappedWord {
                hanzi: "蜘蛛",
                pinyin: "zhī zhū",
                gloss: "spider",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蛛网",
                pinyin: "zhū wǎng",
                gloss: "spider web",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "蜘蛛网",
                pinyin: "zhī zhū wǎng",
                gloss: "spider web",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "蛛",
                pinyin: "zhū",
                gloss: "spider",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:shrimp",
        icon: IconData::FONT_AWESOME_SOLID_SHRIMP,
        words: &[
            MappedWord {
                hanzi: "虾",
                pinyin: "xiā",
                gloss: "shrimp",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "小虾",
                pinyin: "xiǎo xiā",
                gloss: "small shrimp",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "虾仁",
                pinyin: "xiā rén",
                gloss: "shelled shrimp",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "大虾",
                pinyin: "dà xiā",
                gloss: "prawn",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:worm",
        icon: IconData::FONT_AWESOME_SOLID_WORM,
        words: &[
            MappedWord {
                hanzi: "虫子",
                pinyin: "chóng zi",
                gloss: "worm; small insect",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蠕虫",
                pinyin: "rú chóng",
                gloss: "worm",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蠕动",
                pinyin: "rú dòng",
                gloss: "wriggle; creep",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:dragon",
        icon: IconData::FONT_AWESOME_SOLID_DRAGON,
        words: &[
            MappedWord {
                hanzi: "龙",
                pinyin: "lóng",
                gloss: "dragon",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "龙年",
                pinyin: "lóng nián",
                gloss: "Year of the Dragon",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "龙纹",
                pinyin: "lóng wén",
                gloss: "dragon motif",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bug",
        icon: IconData::LUCIDE_BUG,
        words: &[
            MappedWord {
                hanzi: "昆虫",
                pinyin: "kūn chóng",
                gloss: "insect",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "虫",
                pinyin: "chóng",
                gloss: "insect; worm",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "害虫",
                pinyin: "hài chóng",
                gloss: "pest",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "甲虫",
                pinyin: "jiǎ chóng",
                gloss: "beetle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "瓢虫",
                pinyin: "piáo chóng",
                gloss: "ladybird",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:locust",
        icon: IconData::FONT_AWESOME_SOLID_LOCUST,
        words: &[
            MappedWord {
                hanzi: "蝗虫",
                pinyin: "huáng chóng",
                gloss: "locust",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蝗",
                pinyin: "huáng",
                gloss: "locust",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:mosquito",
        icon: IconData::FONT_AWESOME_SOLID_MOSQUITO,
        words: &[
            MappedWord {
                hanzi: "蚊子",
                pinyin: "wén zi",
                gloss: "mosquito",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蚊",
                pinyin: "wén",
                gloss: "mosquito",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蚊虫",
                pinyin: "wén chóng",
                gloss: "mosquito",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:paw",
        icon: IconData::FONT_AWESOME_SOLID_PAW,
        words: &[MappedWord {
            hanzi: "爪印",
            pinyin: "zhǎo yìn",
            gloss: "paw print",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:kiwi-bird",
        icon: IconData::FONT_AWESOME_SOLID_KIWI_BIRD,
        words: &[MappedWord {
            hanzi: "几维鸟",
            pinyin: "jī wéi niǎo",
            gloss: "kiwi bird",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:feather",
        icon: IconData::FONT_AWESOME_SOLID_FEATHER,
        words: &[
            MappedWord {
                hanzi: "羽毛",
                pinyin: "yǔ máo",
                gloss: "feather",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "翎毛",
                pinyin: "líng máo",
                gloss: "feather",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:horse-head",
        icon: IconData::FONT_AWESOME_SOLID_HORSE_HEAD,
        words: &[MappedWord {
            hanzi: "马头",
            pinyin: "mǎ tou",
            gloss: "horse head",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:fish-fins",
        icon: IconData::FONT_AWESOME_SOLID_FISH_FINS,
        words: &[
            MappedWord {
                hanzi: "鱼鳍",
                pinyin: "yú qí",
                gloss: "fish fin",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "鳍",
                pinyin: "qí",
                gloss: "fin",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "octicons:squirrel-24",
        icon: IconData::OCTICONS_SQUIRREL_24,
        words: &[MappedWord {
            hanzi: "松鼠",
            pinyin: "sōng shǔ",
            gloss: "squirrel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:democrat",
        icon: IconData::FONT_AWESOME_SOLID_DEMOCRAT,
        words: &[
            MappedWord {
                hanzi: "驴",
                pinyin: "lǘ",
                gloss: "donkey",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "毛驴",
                pinyin: "máo lǘ",
                gloss: "donkey",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:bug",
        icon: IconData::FONT_AWESOME_SOLID_BUG,
        words: &[MappedWord {
            hanzi: "昆虫",
            pinyin: "kūn chóng",
            gloss: "insect",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:bug",
        icon: IconData::BOOTSTRAP_BUG,
        words: &[MappedWord {
            hanzi: "昆虫",
            pinyin: "kūn chóng",
            gloss: "insect",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:feather",
        icon: IconData::LUCIDE_FEATHER,
        words: &[MappedWord {
            hanzi: "羽毛",
            pinyin: "yǔ máo",
            gloss: "feather",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bugs",
        icon: IconData::FONT_AWESOME_SOLID_BUGS,
        words: &[MappedWord {
            hanzi: "害虫",
            pinyin: "hài chóng",
            gloss: "insect pests",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:squirrel-16",
        icon: IconData::OCTICONS_SQUIRREL_16,
        words: &[MappedWord {
            hanzi: "松鼠",
            pinyin: "sōng shǔ",
            gloss: "squirrel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:bug-ant",
        icon: IconData::HEROICONS_OUTLINE_BUG_ANT,
        words: &[MappedWord {
            hanzi: "蚂蚁",
            pinyin: "mǎ yǐ",
            gloss: "ant",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:feather-pointed",
        icon: IconData::FONT_AWESOME_SOLID_FEATHER_POINTED,
        words: &[MappedWord {
            hanzi: "羽毛",
            pinyin: "yǔ máo",
            gloss: "feather",
            kind: AssociationKind::Direct,
        }],
    },
];
