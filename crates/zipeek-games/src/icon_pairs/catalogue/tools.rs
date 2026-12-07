use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:hammer",
        icon: IconData::LUCIDE_HAMMER,
        words: &[
            MappedWord {
                hanzi: "锤子",
                pinyin: "chuí zi",
                gloss: "hammer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "敲打",
                pinyin: "qiāo dǎ",
                gloss: "knock; hammer",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "锤",
                pinyin: "chuí",
                gloss: "hammer",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "榔头",
                pinyin: "láng tou",
                gloss: "hammer",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:wrench",
        icon: IconData::LUCIDE_WRENCH,
        words: &[
            MappedWord {
                hanzi: "扳手",
                pinyin: "bān shǒu",
                gloss: "wrench; spanner",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "维修",
                pinyin: "wéi xiū",
                gloss: "repair; maintenance",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "修理",
                pinyin: "xiū lǐ",
                gloss: "repair",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "扳子",
                pinyin: "bān zi",
                gloss: "spanner",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "检修",
                pinyin: "jiǎn xiū",
                gloss: "inspect and repair",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "扳钳",
                pinyin: "bān qián",
                gloss: "wrench",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:axe",
        icon: IconData::LUCIDE_AXE,
        words: &[
            MappedWord {
                hanzi: "斧头",
                pinyin: "fǔ tóu",
                gloss: "axe",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "劈柴",
                pinyin: "pī chái",
                gloss: "chop firewood",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "斧",
                pinyin: "fǔ",
                gloss: "axe",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "斧子",
                pinyin: "fǔ zi",
                gloss: "axe",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:scissors",
        icon: IconData::LUCIDE_SCISSORS,
        words: &[
            MappedWord {
                hanzi: "剪刀",
                pinyin: "jiǎn dāo",
                gloss: "scissors",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "剪",
                pinyin: "jiǎn",
                gloss: "cut with scissors",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "剪纸",
                pinyin: "jiǎn zhǐ",
                gloss: "paper cutting",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "裁缝",
                pinyin: "cái feng",
                gloss: "tailor",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "剪子",
                pinyin: "jiǎn zi",
                gloss: "scissors",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:shovel",
        icon: IconData::LUCIDE_SHOVEL,
        words: &[
            MappedWord {
                hanzi: "铲子",
                pinyin: "chǎn zi",
                gloss: "shovel; spade",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "铁锹",
                pinyin: "tiě qiāo",
                gloss: "shovel",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "挖",
                pinyin: "wā",
                gloss: "dig",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "挖掘",
                pinyin: "wā jué",
                gloss: "excavate; dig",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "铲",
                pinyin: "chǎn",
                gloss: "shovel",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:paint-roller",
        icon: IconData::FONT_AWESOME_SOLID_PAINT_ROLLER,
        words: &[
            MappedWord {
                hanzi: "滚筒刷",
                pinyin: "gǔn tǒng shuā",
                gloss: "paint roller",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "刷墙",
                pinyin: "shuā qiáng",
                gloss: "paint a wall",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:paperclip",
        icon: IconData::FONT_AWESOME_SOLID_PAPERCLIP,
        words: &[
            MappedWord {
                hanzi: "回形针",
                pinyin: "huí xíng zhēn",
                gloss: "paperclip",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "曲别针",
                pinyin: "qū bié zhēn",
                gloss: "paperclip",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "夹纸",
                pinyin: "jiā zhǐ",
                gloss: "clip papers",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:pin",
        icon: IconData::LUCIDE_PIN,
        words: &[
            MappedWord {
                hanzi: "图钉",
                pinyin: "tú dīng",
                gloss: "drawing pin",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "固定",
                pinyin: "gù dìng",
                gloss: "fix; secure",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:fire-extinguisher",
        icon: IconData::FONT_AWESOME_SOLID_FIRE_EXTINGUISHER,
        words: &[
            MappedWord {
                hanzi: "灭火器",
                pinyin: "miè huǒ qì",
                gloss: "fire extinguisher",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "灭火",
                pinyin: "miè huǒ",
                gloss: "extinguish a fire",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "消防",
                pinyin: "xiāo fáng",
                gloss: "firefighting; fire protection",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:spray-can",
        icon: IconData::FONT_AWESOME_SOLID_SPRAY_CAN,
        words: &[
            MappedWord {
                hanzi: "喷雾罐",
                pinyin: "pēn wù guàn",
                gloss: "spray can",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "喷洒",
                pinyin: "pēn sǎ",
                gloss: "spray; sprinkle",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:gears",
        icon: IconData::FONT_AWESOME_SOLID_GEARS,
        words: &[
            MappedWord {
                hanzi: "齿轮",
                pinyin: "chǐ lún",
                gloss: "gearwheel",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "机械",
                pinyin: "jī xiè",
                gloss: "machinery; mechanical",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "传动",
                pinyin: "chuán dòng",
                gloss: "transmit motion; drive",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:compass-drafting",
        icon: IconData::FONT_AWESOME_SOLID_COMPASS_DRAFTING,
        words: &[
            MappedWord {
                hanzi: "圆规",
                pinyin: "yuán guī",
                gloss: "drawing compass",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "制图",
                pinyin: "zhì tú",
                gloss: "technical drawing; draft",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "绘图",
                pinyin: "huì tú",
                gloss: "draft a drawing",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cog",
        icon: IconData::LUCIDE_COG,
        words: &[
            MappedWord {
                hanzi: "齿",
                pinyin: "chǐ",
                gloss: "tooth; gear tooth",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "咬合",
                pinyin: "yǎo hé",
                gloss: "mesh; interlock",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:screwdriver",
        icon: IconData::FONT_AWESOME_SOLID_SCREWDRIVER,
        words: &[
            MappedWord {
                hanzi: "螺丝刀",
                pinyin: "luó sī dāo",
                gloss: "screwdriver",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "改锥",
                pinyin: "gǎi zhuī",
                gloss: "screwdriver",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "螺丝起子",
                pinyin: "luó sī qǐ zi",
                gloss: "screwdriver",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:toolbox",
        icon: IconData::FONT_AWESOME_SOLID_TOOLBOX,
        words: &[MappedWord {
            hanzi: "工具箱",
            pinyin: "gōng jù xiāng",
            gloss: "toolbox",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:life-ring",
        icon: IconData::FONT_AWESOME_SOLID_LIFE_RING,
        words: &[MappedWord {
            hanzi: "救生圈",
            pinyin: "jiù shēng quān",
            gloss: "life ring",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mortar-pestle",
        icon: IconData::FONT_AWESOME_SOLID_MORTAR_PESTLE,
        words: &[
            MappedWord {
                hanzi: "研钵",
                pinyin: "yán bō",
                gloss: "mortar and pestle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "研磨",
                pinyin: "yán mó",
                gloss: "grind",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:weight-hanging",
        icon: IconData::FONT_AWESOME_SOLID_WEIGHT_HANGING,
        words: &[MappedWord {
            hanzi: "砝码",
            pinyin: "fǎ mǎ",
            gloss: "weight",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:oil-well",
        icon: IconData::FONT_AWESOME_SOLID_OIL_WELL,
        words: &[MappedWord {
            hanzi: "油井",
            pinyin: "yóu jǐng",
            gloss: "oil well",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:trowel",
        icon: IconData::FONT_AWESOME_SOLID_TROWEL,
        words: &[MappedWord {
            hanzi: "泥铲",
            pinyin: "ní chǎn",
            gloss: "trowel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:trowel-bricks",
        icon: IconData::FONT_AWESOME_SOLID_TROWEL_BRICKS,
        words: &[MappedWord {
            hanzi: "砌砖",
            pinyin: "qì zhuān",
            gloss: "bricklaying",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pen-nib",
        icon: IconData::FONT_AWESOME_SOLID_PEN_NIB,
        words: &[MappedWord {
            hanzi: "笔尖",
            pinyin: "bǐ jiān",
            gloss: "pen nib",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:paintbrush-2",
        icon: IconData::LUCIDE_PAINTBRUSH_2,
        words: &[MappedWord {
            hanzi: "毛刷",
            pinyin: "máo shuā",
            gloss: "brush",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:screwdriver-wrench",
        icon: IconData::FONT_AWESOME_SOLID_SCREWDRIVER_WRENCH,
        words: &[MappedWord {
            hanzi: "修缮",
            pinyin: "xiū shàn",
            gloss: "repair work",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tape",
        icon: IconData::FONT_AWESOME_SOLID_TAPE,
        words: &[MappedWord {
            hanzi: "胶带",
            pinyin: "jiāo dài",
            gloss: "adhesive tape",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bore-hole",
        icon: IconData::FONT_AWESOME_SOLID_BORE_HOLE,
        words: &[MappedWord {
            hanzi: "钻孔",
            pinyin: "zuān kǒng",
            gloss: "bore a hole",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cubes-stacked",
        icon: IconData::FONT_AWESOME_SOLID_CUBES_STACKED,
        words: &[MappedWord {
            hanzi: "堆积",
            pinyin: "duī jī",
            gloss: "pile up",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:binoculars",
        icon: IconData::BOOTSTRAP_BINOCULARS,
        words: &[
            MappedWord {
                hanzi: "双筒望远镜",
                pinyin: "shuāng tǒng wàng yuǎn jìng",
                gloss: "binoculars",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "望远镜",
                pinyin: "wàng yuǎn jìng",
                gloss: "instrument for viewing distant objects",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:lasso",
        icon: IconData::LUCIDE_LASSO,
        words: &[MappedWord {
            hanzi: "套索",
            pinyin: "tào suǒ",
            gloss: "lasso",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:gauge",
        icon: IconData::LUCIDE_GAUGE,
        words: &[MappedWord {
            hanzi: "量表",
            pinyin: "liáng biǎo",
            gloss: "measuring gauge",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-up-from-water-pump",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_UP_FROM_WATER_PUMP,
        words: &[MappedWord {
            hanzi: "水泵",
            pinyin: "shuǐ bèng",
            gloss: "pump for moving water",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:nut",
        icon: IconData::BOOTSTRAP_NUT,
        words: &[
            MappedWord {
                hanzi: "螺母",
                pinyin: "luó mǔ",
                gloss: "nut that screws onto a bolt",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "螺帽",
                pinyin: "luó mào",
                gloss: "threaded fastening nut",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:wrench-adjustable",
        icon: IconData::BOOTSTRAP_WRENCH_ADJUSTABLE,
        words: &[MappedWord {
            hanzi: "活动扳手",
            pinyin: "huó dòng bān shǒu",
            gloss: "spanner with an adjustable jaw",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:tools",
        icon: IconData::BOOTSTRAP_TOOLS,
        words: &[MappedWord {
            hanzi: "工具",
            pinyin: "gōng jù",
            gloss: "tools",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:binoculars",
        icon: IconData::FONT_AWESOME_SOLID_BINOCULARS,
        words: &[MappedWord {
            hanzi: "双筒望远镜",
            pinyin: "shuāng tǒng wàng yuǎn jìng",
            gloss: "binoculars",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hammer",
        icon: IconData::FONT_AWESOME_SOLID_HAMMER,
        words: &[MappedWord {
            hanzi: "锤子",
            pinyin: "chuí zi",
            gloss: "hammer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:scissors",
        icon: IconData::FONT_AWESOME_SOLID_SCISSORS,
        words: &[MappedWord {
            hanzi: "剪刀",
            pinyin: "jiǎn dāo",
            gloss: "scissors",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:wrench",
        icon: IconData::FONT_AWESOME_SOLID_WRENCH,
        words: &[MappedWord {
            hanzi: "扳手",
            pinyin: "bān shǒu",
            gloss: "wrench; spanner",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:paperclip",
        icon: IconData::LUCIDE_PAPERCLIP,
        words: &[MappedWord {
            hanzi: "回形针",
            pinyin: "huí xíng zhēn",
            gloss: "paperclip",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:palette",
        icon: IconData::LUCIDE_PALETTE,
        words: &[MappedWord {
            hanzi: "调色板",
            pinyin: "tiáo sè bǎn",
            gloss: "palette",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pen-clip",
        icon: IconData::FONT_AWESOME_SOLID_PEN_CLIP,
        words: &[MappedWord {
            hanzi: "圆珠笔",
            pinyin: "yuán zhū bǐ",
            gloss: "ballpoint pen",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:hammer",
        icon: IconData::BOOTSTRAP_HAMMER,
        words: &[MappedWord {
            hanzi: "锤子",
            pinyin: "chuí zi",
            gloss: "hammer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:palette",
        icon: IconData::BOOTSTRAP_PALETTE,
        words: &[MappedWord {
            hanzi: "调色板",
            pinyin: "tiáo sè bǎn",
            gloss: "palette",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:pin",
        icon: IconData::BOOTSTRAP_PIN,
        words: &[MappedWord {
            hanzi: "图钉",
            pinyin: "tú dīng",
            gloss: "drawing pin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:scissors",
        icon: IconData::BOOTSTRAP_SCISSORS,
        words: &[MappedWord {
            hanzi: "剪刀",
            pinyin: "jiǎn dāo",
            gloss: "scissors",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:screwdriver",
        icon: IconData::BOOTSTRAP_SCREWDRIVER,
        words: &[MappedWord {
            hanzi: "螺丝刀",
            pinyin: "luó sī dāo",
            gloss: "screwdriver",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:wrench",
        icon: IconData::HEROICONS_OUTLINE_WRENCH,
        words: &[MappedWord {
            hanzi: "扳手",
            pinyin: "bān shǒu",
            gloss: "wrench; spanner",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:gear",
        icon: IconData::FONT_AWESOME_SOLID_GEAR,
        words: &[MappedWord {
            hanzi: "齿轮",
            pinyin: "chǐ lún",
            gloss: "gearwheel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:pin-angle",
        icon: IconData::BOOTSTRAP_PIN_ANGLE,
        words: &[MappedWord {
            hanzi: "图钉",
            pinyin: "tú dīng",
            gloss: "drawing pin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:dolly",
        icon: IconData::FONT_AWESOME_SOLID_DOLLY,
        words: &[MappedWord {
            hanzi: "手推车",
            pinyin: "shǒu tuī chē",
            gloss: "hand truck",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:easel-2",
        icon: IconData::BOOTSTRAP_EASEL_2,
        words: &[MappedWord {
            hanzi: "画架",
            pinyin: "huà jià",
            gloss: "easel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:lifebuoy",
        icon: IconData::HEROICONS_OUTLINE_LIFEBUOY,
        words: &[MappedWord {
            hanzi: "救生圈",
            pinyin: "jiù shēng quān",
            gloss: "lifebuoy",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:paint-brush",
        icon: IconData::HEROICONS_OUTLINE_PAINT_BRUSH,
        words: &[MappedWord {
            hanzi: "画笔",
            pinyin: "huà bǐ",
            gloss: "paintbrush",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:paper-clip",
        icon: IconData::HEROICONS_OUTLINE_PAPER_CLIP,
        words: &[MappedWord {
            hanzi: "回形针",
            pinyin: "huí xíng zhēn",
            gloss: "paper clip",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:wrench-screwdriver",
        icon: IconData::HEROICONS_OUTLINE_WRENCH_SCREWDRIVER,
        words: &[MappedWord {
            hanzi: "维修",
            pinyin: "wéi xiū",
            gloss: "repair",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:law-24",
        icon: IconData::OCTICONS_LAW_24,
        words: &[MappedWord {
            hanzi: "天平",
            pinyin: "tiān píng",
            gloss: "balance scales",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ruler-horizontal",
        icon: IconData::FONT_AWESOME_SOLID_RULER_HORIZONTAL,
        words: &[MappedWord {
            hanzi: "直尺",
            pinyin: "zhí chǐ",
            gloss: "straight ruler",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:pen-tool",
        icon: IconData::LUCIDE_PEN_TOOL,
        words: &[MappedWord {
            hanzi: "钢笔",
            pinyin: "gāng bǐ",
            gloss: "fountain pen",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:paintbrush-16",
        icon: IconData::OCTICONS_PAINTBRUSH_16,
        words: &[MappedWord {
            hanzi: "画笔",
            pinyin: "huà bǐ",
            gloss: "paintbrush",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ruler-vertical",
        icon: IconData::FONT_AWESOME_SOLID_RULER_VERTICAL,
        words: &[MappedWord {
            hanzi: "直尺",
            pinyin: "zhí chǐ",
            gloss: "ruler",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:funnel",
        icon: IconData::HEROICONS_SOLID_FUNNEL,
        words: &[MappedWord {
            hanzi: "漏斗",
            pinyin: "lòu dǒu",
            gloss: "funnel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:lifebuoy",
        icon: IconData::HEROICONS_SOLID_LIFEBUOY,
        words: &[MappedWord {
            hanzi: "救生圈",
            pinyin: "jiù shēng quān",
            gloss: "life buoy",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:paint-brush",
        icon: IconData::HEROICONS_SOLID_PAINT_BRUSH,
        words: &[MappedWord {
            hanzi: "画笔",
            pinyin: "huà bǐ",
            gloss: "paintbrush",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:wrench-screwdriver",
        icon: IconData::HEROICONS_SOLID_WRENCH_SCREWDRIVER,
        words: &[MappedWord {
            hanzi: "工具",
            pinyin: "gōng jù",
            gloss: "tools",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:scissors",
        icon: IconData::HEROICONS_OUTLINE_SCISSORS,
        words: &[MappedWord {
            hanzi: "剪刀",
            pinyin: "jiǎn dāo",
            gloss: "scissors",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:rulers",
        icon: IconData::BOOTSTRAP_RULERS,
        words: &[MappedWord {
            hanzi: "尺子",
            pinyin: "chǐ zi",
            gloss: "ruler",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:telescope-fill-24",
        icon: IconData::OCTICONS_TELESCOPE_FILL_24,
        words: &[MappedWord {
            hanzi: "望远镜",
            pinyin: "wàng yuǎn jìng",
            gloss: "telescope",
            kind: AssociationKind::Direct,
        }],
    },
];
