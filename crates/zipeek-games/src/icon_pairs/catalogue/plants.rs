use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:tree-pine",
        icon: IconData::LUCIDE_TREE_PINE,
        words: &[
            MappedWord {
                hanzi: "树",
                pinyin: "shù",
                gloss: "tree",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "森林",
                pinyin: "sēn lín",
                gloss: "forest",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "松树",
                pinyin: "sōng shù",
                gloss: "pine tree",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "根",
                pinyin: "gēn",
                gloss: "root; base",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "松",
                pinyin: "sōng",
                gloss: "pine tree",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:flower",
        icon: IconData::LUCIDE_FLOWER,
        words: &[
            MappedWord {
                hanzi: "花",
                pinyin: "huā",
                gloss: "flower",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "花朵",
                pinyin: "huā duǒ",
                gloss: "flower; blossom",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "开花",
                pinyin: "kāi huā",
                gloss: "bloom",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "鲜花",
                pinyin: "xiān huā",
                gloss: "fresh flowers",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "花卉",
                pinyin: "huā huì",
                gloss: "flowers and ornamental plants",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "花瓣",
                pinyin: "huā bàn",
                gloss: "flower petal",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "花蕾",
                pinyin: "huā lěi",
                gloss: "flower bud",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:shrub",
        icon: IconData::LUCIDE_SHRUB,
        words: &[
            MappedWord {
                hanzi: "灌木",
                pinyin: "guàn mù",
                gloss: "shrub",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "灌木丛",
                pinyin: "guàn mù cóng",
                gloss: "thicket",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "绿化",
                pinyin: "lǜ huà",
                gloss: "greening; planting vegetation",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "树丛",
                pinyin: "shù cóng",
                gloss: "thicket",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:tree-deciduous",
        icon: IconData::LUCIDE_TREE_DECIDUOUS,
        words: &[
            MappedWord {
                hanzi: "落叶树",
                pinyin: "luò yè shù",
                gloss: "deciduous tree",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "树叶",
                pinyin: "shù yè",
                gloss: "tree leaves",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "落叶",
                pinyin: "luò yè",
                gloss: "fallen leaves",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "树枝",
                pinyin: "shù zhī",
                gloss: "tree branch",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "树干",
                pinyin: "shù gàn",
                gloss: "tree trunk",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "树木",
                pinyin: "shù mù",
                gloss: "trees",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:clover",
        icon: IconData::LUCIDE_CLOVER,
        words: &[
            MappedWord {
                hanzi: "三叶草",
                pinyin: "sān yè cǎo",
                gloss: "clover",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "四叶草",
                pinyin: "sì yè cǎo",
                gloss: "four-leaf clover",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:leaf",
        icon: IconData::LUCIDE_LEAF,
        words: &[
            MappedWord {
                hanzi: "叶子",
                pinyin: "yè zi",
                gloss: "leaf",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "叶片",
                pinyin: "yè piàn",
                gloss: "leaf blade",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "叶",
                pinyin: "yè",
                gloss: "leaf",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:sprout",
        icon: IconData::LUCIDE_SPROUT,
        words: &[
            MappedWord {
                hanzi: "幼苗",
                pinyin: "yòu miáo",
                gloss: "seedling",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "嫩芽",
                pinyin: "nèn yá",
                gloss: "young shoot",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "萌芽",
                pinyin: "méng yá",
                gloss: "sprout; germinate",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:wheat-awn",
        icon: IconData::FONT_AWESOME_SOLID_WHEAT_AWN,
        words: &[
            MappedWord {
                hanzi: "麦穗",
                pinyin: "mài suì",
                gloss: "ear of wheat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "小麦",
                pinyin: "xiǎo mài",
                gloss: "wheat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "麦子",
                pinyin: "mài zi",
                gloss: "wheat",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:cannabis",
        icon: IconData::FONT_AWESOME_SOLID_CANNABIS,
        words: &[MappedWord {
            hanzi: "大麻",
            pinyin: "dà má",
            gloss: "hemp",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:palmtree",
        icon: IconData::LUCIDE_PALMTREE,
        words: &[MappedWord {
            hanzi: "棕榈树",
            pinyin: "zōng lǘ shù",
            gloss: "palm tree",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:seedling",
        icon: IconData::FONT_AWESOME_SOLID_SEEDLING,
        words: &[MappedWord {
            hanzi: "发芽",
            pinyin: "fā yá",
            gloss: "sprout",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:sun-plant-wilt",
        icon: IconData::FONT_AWESOME_SOLID_SUN_PLANT_WILT,
        words: &[
            MappedWord {
                hanzi: "枯萎",
                pinyin: "kū wěi",
                gloss: "wither",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "凋谢",
                pinyin: "diāo xiè",
                gloss: "wither",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:leaf",
        icon: IconData::FONT_AWESOME_SOLID_LEAF,
        words: &[MappedWord {
            hanzi: "叶子",
            pinyin: "yè zi",
            gloss: "leaf",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:plant-wilt",
        icon: IconData::FONT_AWESOME_SOLID_PLANT_WILT,
        words: &[MappedWord {
            hanzi: "枯萎",
            pinyin: "kū wěi",
            gloss: "wilt",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:clover",
        icon: IconData::FONT_AWESOME_SOLID_CLOVER,
        words: &[MappedWord {
            hanzi: "四叶草",
            pinyin: "sì yè cǎo",
            gloss: "four-leaf clover",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:flower-2",
        icon: IconData::LUCIDE_FLOWER_2,
        words: &[MappedWord {
            hanzi: "花朵",
            pinyin: "huā duǒ",
            gloss: "flower",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:flower-3",
        icon: IconData::BOOTSTRAP_FLOWER_3,
        words: &[MappedWord {
            hanzi: "花朵",
            pinyin: "huā duǒ",
            gloss: "flower",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tree",
        icon: IconData::FONT_AWESOME_SOLID_TREE,
        words: &[MappedWord {
            hanzi: "树",
            pinyin: "shù",
            gloss: "tree (conifer silhouette)",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:flower-1",
        icon: IconData::BOOTSTRAP_FLOWER_1,
        words: &[MappedWord {
            hanzi: "花朵",
            pinyin: "huā duǒ",
            gloss: "flower",
            kind: AssociationKind::Direct,
        }],
    },
];
