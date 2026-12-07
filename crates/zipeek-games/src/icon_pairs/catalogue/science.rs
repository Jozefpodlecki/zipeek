use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:microscope",
        icon: IconData::LUCIDE_MICROSCOPE,
        words: &[
            MappedWord {
                hanzi: "显微镜",
                pinyin: "xiǎn wēi jìng",
                gloss: "microscope",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "微生物",
                pinyin: "wēi shēng wù",
                gloss: "microorganism",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "显微",
                pinyin: "xiǎn wēi",
                gloss: "microscopic",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "观察",
                pinyin: "guān chá",
                gloss: "observe",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:beaker",
        icon: IconData::LUCIDE_BEAKER,
        words: &[
            MappedWord {
                hanzi: "烧杯",
                pinyin: "shāo bēi",
                gloss: "beaker",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "实验",
                pinyin: "shí yàn",
                gloss: "experiment",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "实验室",
                pinyin: "shí yàn shì",
                gloss: "laboratory",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:flask-conical",
        icon: IconData::LUCIDE_FLASK_CONICAL,
        words: &[
            MappedWord {
                hanzi: "锥形瓶",
                pinyin: "zhuī xíng píng",
                gloss: "conical flask",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "化学",
                pinyin: "huà xué",
                gloss: "chemistry",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "试剂",
                pinyin: "shì jì",
                gloss: "reagent",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:pipette",
        icon: IconData::LUCIDE_PIPETTE,
        words: &[
            MappedWord {
                hanzi: "移液管",
                pinyin: "yí yè guǎn",
                gloss: "pipette",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "滴管",
                pinyin: "dī guǎn",
                gloss: "dropper",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:magnet",
        icon: IconData::LUCIDE_MAGNET,
        words: &[
            MappedWord {
                hanzi: "磁铁",
                pinyin: "cí tiě",
                gloss: "magnet",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "磁性",
                pinyin: "cí xìng",
                gloss: "magnetism; magnetic",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "磁力",
                pinyin: "cí lì",
                gloss: "magnetic force",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "磁体",
                pinyin: "cí tǐ",
                gloss: "magnet",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "磁石",
                pinyin: "cí shí",
                gloss: "magnet",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "吸铁石",
                pinyin: "xī tiě shí",
                gloss: "magnet",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:dna",
        icon: IconData::FONT_AWESOME_SOLID_DNA,
        words: &[
            MappedWord {
                hanzi: "脱氧核糖核酸",
                pinyin: "tuō yǎng hé táng hé suān",
                gloss: "DNA",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "基因",
                pinyin: "jī yīn",
                gloss: "gene",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "遗传",
                pinyin: "yí chuán",
                gloss: "heredity; inherit",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "基因组",
                pinyin: "jī yīn zǔ",
                gloss: "genome",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:solar-panel",
        icon: IconData::FONT_AWESOME_SOLID_SOLAR_PANEL,
        words: &[
            MappedWord {
                hanzi: "太阳能板",
                pinyin: "tài yáng néng bǎn",
                gloss: "solar panel",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "太阳能",
                pinyin: "tài yáng néng",
                gloss: "solar energy",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "光伏",
                pinyin: "guāng fú",
                gloss: "photovoltaics",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:battery",
        icon: IconData::LUCIDE_BATTERY,
        words: &[
            MappedWord {
                hanzi: "电池",
                pinyin: "diàn chí",
                gloss: "battery",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "电量",
                pinyin: "diàn liàng",
                gloss: "battery charge; electricity quantity",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "充电",
                pinyin: "chōng diàn",
                gloss: "charge a battery",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:triangle",
        icon: IconData::LUCIDE_TRIANGLE,
        words: &[
            MappedWord {
                hanzi: "三角形",
                pinyin: "sān jiǎo xíng",
                gloss: "triangle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "三角",
                pinyin: "sān jiǎo",
                gloss: "triangle; three-cornered",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:circle",
        icon: IconData::LUCIDE_CIRCLE,
        words: &[
            MappedWord {
                hanzi: "圆",
                pinyin: "yuán",
                gloss: "circle; round",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "圆形",
                pinyin: "yuán xíng",
                gloss: "circle; round shape",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "圆周",
                pinyin: "yuán zhōu",
                gloss: "circumference",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "圆圈",
                pinyin: "yuán quān",
                gloss: "circle",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:hexagon",
        icon: IconData::LUCIDE_HEXAGON,
        words: &[MappedWord {
            hanzi: "六边形",
            pinyin: "liù biān xíng",
            gloss: "hexagon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:diamond",
        icon: IconData::LUCIDE_DIAMOND,
        words: &[
            MappedWord {
                hanzi: "菱形",
                pinyin: "líng xíng",
                gloss: "rhombus; diamond shape",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "钻石",
                pinyin: "zuàn shí",
                gloss: "diamond",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "方块",
                pinyin: "fāng kuài",
                gloss: "diamonds suit in playing cards",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:divide",
        icon: IconData::LUCIDE_DIVIDE,
        words: &[
            MappedWord {
                hanzi: "除号",
                pinyin: "chú hào",
                gloss: "division sign",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "除法",
                pinyin: "chú fǎ",
                gloss: "division",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "除以",
                pinyin: "chú yǐ",
                gloss: "divided by",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:sigma",
        icon: IconData::LUCIDE_SIGMA,
        words: &[
            MappedWord {
                hanzi: "求和",
                pinyin: "qiú hé",
                gloss: "sum; summation",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "总和",
                pinyin: "zǒng hé",
                gloss: "total sum",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:pie-chart",
        icon: IconData::LUCIDE_PIE_CHART,
        words: &[
            MappedWord {
                hanzi: "饼图",
                pinyin: "bǐng tú",
                gloss: "pie chart",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "比例",
                pinyin: "bǐ lì",
                gloss: "proportion; ratio",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "占比",
                pinyin: "zhàn bǐ",
                gloss: "proportion of a total",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bar-chart",
        icon: IconData::LUCIDE_BAR_CHART,
        words: &[
            MappedWord {
                hanzi: "柱状图",
                pinyin: "zhù zhuàng tú",
                gloss: "bar chart",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "统计",
                pinyin: "tǒng jì",
                gloss: "statistics; tally",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "图表",
                pinyin: "tú biǎo",
                gloss: "chart; graph",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:flask-round",
        icon: IconData::LUCIDE_FLASK_ROUND,
        words: &[MappedWord {
            hanzi: "烧瓶",
            pinyin: "shāo píng",
            gloss: "round flask",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:octagon",
        icon: IconData::LUCIDE_OCTAGON,
        words: &[MappedWord {
            hanzi: "八边形",
            pinyin: "bā biān xíng",
            gloss: "octagon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:weight-scale",
        icon: IconData::FONT_AWESOME_SOLID_WEIGHT_SCALE,
        words: &[MappedWord {
            hanzi: "体重秤",
            pinyin: "tǐ zhòng chèng",
            gloss: "weighing scale",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ruler-combined",
        icon: IconData::FONT_AWESOME_SOLID_RULER_COMBINED,
        words: &[MappedWord {
            hanzi: "直角尺",
            pinyin: "zhí jiǎo chǐ",
            gloss: "set square",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:square-root-variable",
        icon: IconData::FONT_AWESOME_SOLID_SQUARE_ROOT_VARIABLE,
        words: &[MappedWord {
            hanzi: "根号",
            pinyin: "gēn hào",
            gloss: "radical sign",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:subscript",
        icon: IconData::FONT_AWESOME_SOLID_SUBSCRIPT,
        words: &[MappedWord {
            hanzi: "下标",
            pinyin: "xià biāo",
            gloss: "subscript",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:superscript",
        icon: IconData::FONT_AWESOME_SOLID_SUPERSCRIPT,
        words: &[MappedWord {
            hanzi: "上标",
            pinyin: "shàng biāo",
            gloss: "superscript",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:less-than",
        icon: IconData::FONT_AWESOME_SOLID_LESS_THAN,
        words: &[MappedWord {
            hanzi: "小于",
            pinyin: "xiǎo yú",
            gloss: "less than",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:greater-than",
        icon: IconData::FONT_AWESOME_SOLID_GREATER_THAN,
        words: &[MappedWord {
            hanzi: "大于",
            pinyin: "dà yú",
            gloss: "greater than",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:plus-minus",
        icon: IconData::FONT_AWESOME_SOLID_PLUS_MINUS,
        words: &[MappedWord {
            hanzi: "正负号",
            pinyin: "zhèng fù hào",
            gloss: "plus-minus sign",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chart-line",
        icon: IconData::FONT_AWESOME_SOLID_CHART_LINE,
        words: &[MappedWord {
            hanzi: "折线图",
            pinyin: "zhé xiàn tú",
            gloss: "line chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:radiation",
        icon: IconData::FONT_AWESOME_SOLID_RADIATION,
        words: &[
            MappedWord {
                hanzi: "放射性",
                pinyin: "fàng shè xìng",
                gloss: "radioactivity",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "辐射",
                pinyin: "fú shè",
                gloss: "radiation",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:atom",
        icon: IconData::FONT_AWESOME_SOLID_ATOM,
        words: &[MappedWord {
            hanzi: "原子",
            pinyin: "yuán zǐ",
            gloss: "atom",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cube",
        icon: IconData::FONT_AWESOME_SOLID_CUBE,
        words: &[MappedWord {
            hanzi: "立方体",
            pinyin: "lì fāng tǐ",
            gloss: "cube",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:function-square",
        icon: IconData::LUCIDE_FUNCTION_SQUARE,
        words: &[MappedWord {
            hanzi: "函数",
            pinyin: "hán shù",
            gloss: "function",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:vial",
        icon: IconData::FONT_AWESOME_SOLID_VIAL,
        words: &[MappedWord {
            hanzi: "药瓶",
            pinyin: "yào píng",
            gloss: "vial",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:temperature-arrow-up",
        icon: IconData::FONT_AWESOME_SOLID_TEMPERATURE_ARROW_UP,
        words: &[MappedWord {
            hanzi: "升温",
            pinyin: "shēng wēn",
            gloss: "temperature rise",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:temperature-arrow-down",
        icon: IconData::FONT_AWESOME_SOLID_TEMPERATURE_ARROW_DOWN,
        words: &[MappedWord {
            hanzi: "降温",
            pinyin: "jiàng wēn",
            gloss: "temperature drop",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:circle-nodes",
        icon: IconData::FONT_AWESOME_SOLID_CIRCLE_NODES,
        words: &[MappedWord {
            hanzi: "分子",
            pinyin: "fēn zǐ",
            gloss: "molecule",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:burst",
        icon: IconData::FONT_AWESOME_SOLID_BURST,
        words: &[MappedWord {
            hanzi: "爆发",
            pinyin: "bào fā",
            gloss: "burst",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:intersect",
        icon: IconData::BOOTSTRAP_INTERSECT,
        words: &[MappedWord {
            hanzi: "交集",
            pinyin: "jiāo jí",
            gloss: "intersection",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:union",
        icon: IconData::BOOTSTRAP_UNION,
        words: &[MappedWord {
            hanzi: "并集",
            pinyin: "bìng jí",
            gloss: "union",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:exclude",
        icon: IconData::BOOTSTRAP_EXCLUDE,
        words: &[MappedWord {
            hanzi: "异或",
            pinyin: "yì huò",
            gloss: "exclusive OR",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:symmetry-horizontal",
        icon: IconData::BOOTSTRAP_SYMMETRY_HORIZONTAL,
        words: &[MappedWord {
            hanzi: "对称",
            pinyin: "duì chèn",
            gloss: "symmetry",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:grid-3x3",
        icon: IconData::BOOTSTRAP_GRID_3_X_3,
        words: &[MappedWord {
            hanzi: "网格",
            pinyin: "wǎng gé",
            gloss: "grid",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:user-astronaut",
        icon: IconData::FONT_AWESOME_SOLID_USER_ASTRONAUT,
        words: &[
            MappedWord {
                hanzi: "宇航员",
                pinyin: "yǔ háng yuán",
                gloss: "astronaut",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "航天员",
                pinyin: "háng tiān yuán",
                gloss: "astronaut",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "太空人",
                pinyin: "tài kōng rén",
                gloss: "astronaut",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:cone",
        icon: IconData::BOOTSTRAP_CONE,
        words: &[
            MappedWord {
                hanzi: "圆锥体",
                pinyin: "yuán zhuī tǐ",
                gloss: "cone",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "圆锥",
                pinyin: "yuán zhuī",
                gloss: "cone shape",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:dot",
        icon: IconData::BOOTSTRAP_DOT,
        words: &[MappedWord {
            hanzi: "圆点",
            pinyin: "yuán diǎn",
            gloss: "dot",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:funnel",
        icon: IconData::BOOTSTRAP_FUNNEL,
        words: &[MappedWord {
            hanzi: "漏斗",
            pinyin: "lòu dǒu",
            gloss: "funnel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:heptagon",
        icon: IconData::BOOTSTRAP_HEPTAGON,
        words: &[MappedWord {
            hanzi: "七边形",
            pinyin: "qī biān xíng",
            gloss: "heptagon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:pentagon",
        icon: IconData::BOOTSTRAP_PENTAGON,
        words: &[MappedWord {
            hanzi: "五边形",
            pinyin: "wǔ biān xíng",
            gloss: "pentagon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:line-chart",
        icon: IconData::LUCIDE_LINE_CHART,
        words: &[MappedWord {
            hanzi: "线形图",
            pinyin: "xiàn xíng tú",
            gloss: "line chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:north-star-24",
        icon: IconData::OCTICONS_NORTH_STAR_24,
        words: &[MappedWord {
            hanzi: "北极星",
            pinyin: "Běi jí xīng",
            gloss: "North Star",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:ruby-24",
        icon: IconData::OCTICONS_RUBY_24,
        words: &[MappedWord {
            hanzi: "红宝石",
            pinyin: "hóng bǎo shí",
            gloss: "ruby",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hill-avalanche",
        icon: IconData::FONT_AWESOME_SOLID_HILL_AVALANCHE,
        words: &[MappedWord {
            hanzi: "雪崩",
            pinyin: "xuě bēng",
            gloss: "avalanche",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:equals",
        icon: IconData::FONT_AWESOME_SOLID_EQUALS,
        words: &[MappedWord {
            hanzi: "等号",
            pinyin: "děng hào",
            gloss: "equals sign",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:flask",
        icon: IconData::FONT_AWESOME_SOLID_FLASK,
        words: &[MappedWord {
            hanzi: "长颈瓶",
            pinyin: "cháng jǐng píng",
            gloss: "long-necked flask",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:radioactive",
        icon: IconData::BOOTSTRAP_RADIOACTIVE,
        words: &[MappedWord {
            hanzi: "放射",
            pinyin: "fàng shè",
            gloss: "emit radiation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:subtract",
        icon: IconData::BOOTSTRAP_SUBTRACT,
        words: &[MappedWord {
            hanzi: "减去",
            pinyin: "jiǎn qù",
            gloss: "subtract",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-mini-solid:variable",
        icon: IconData::HEROICONS_MINI_SOLID_VARIABLE,
        words: &[MappedWord {
            hanzi: "变元",
            pinyin: "biàn yuán",
            gloss: "mathematical variable",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bacterium",
        icon: IconData::FONT_AWESOME_SOLID_BACTERIUM,
        words: &[MappedWord {
            hanzi: "杆菌",
            pinyin: "gǎn jūn",
            gloss: "bacillus",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:scale-unbalanced-flip",
        icon: IconData::FONT_AWESOME_SOLID_SCALE_UNBALANCED_FLIP,
        words: &[MappedWord {
            hanzi: "失衡",
            pinyin: "shī héng",
            gloss: "imbalance",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:equal-not",
        icon: IconData::LUCIDE_EQUAL_NOT,
        words: &[MappedWord {
            hanzi: "不等号",
            pinyin: "bù děng hào",
            gloss: "inequality sign",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:axis-3-d",
        icon: IconData::LUCIDE_AXIS_3_D,
        words: &[MappedWord {
            hanzi: "坐标系",
            pinyin: "zuò biāo xì",
            gloss: "coordinate system",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:cross",
        icon: IconData::LUCIDE_CROSS,
        words: &[MappedWord {
            hanzi: "十字",
            pinyin: "shí zì",
            gloss: "cross shape",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:soundwave",
        icon: IconData::BOOTSTRAP_SOUNDWAVE,
        words: &[
            MappedWord {
                hanzi: "声波",
                pinyin: "shēng bō",
                gloss: "sound wave",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "波形",
                pinyin: "bō xíng",
                gloss: "waveform",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:greater-than-equal",
        icon: IconData::FONT_AWESOME_SOLID_GREATER_THAN_EQUAL,
        words: &[
            MappedWord {
                hanzi: "至少",
                pinyin: "zhì shǎo",
                gloss: "at least",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "以上",
                pinyin: "yǐ shàng",
                gloss: "that amount or more",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:vials",
        icon: IconData::FONT_AWESOME_SOLID_VIALS,
        words: &[MappedWord {
            hanzi: "试管",
            pinyin: "shì guǎn",
            gloss: "test tube",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:rectangle-horizontal",
        icon: IconData::LUCIDE_RECTANGLE_HORIZONTAL,
        words: &[MappedWord {
            hanzi: "长方形",
            pinyin: "cháng fāng xíng",
            gloss: "rectangle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:vial-virus",
        icon: IconData::FONT_AWESOME_SOLID_VIAL_VIRUS,
        words: &[MappedWord {
            hanzi: "病毒学",
            pinyin: "bìng dú xué",
            gloss: "virology",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:less-than-equal",
        icon: IconData::FONT_AWESOME_SOLID_LESS_THAN_EQUAL,
        words: &[MappedWord {
            hanzi: "至多",
            pinyin: "zhì duō",
            gloss: "at most",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:magnet",
        icon: IconData::FONT_AWESOME_SOLID_MAGNET,
        words: &[MappedWord {
            hanzi: "磁铁",
            pinyin: "cí tiě",
            gloss: "magnet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:microscope",
        icon: IconData::FONT_AWESOME_SOLID_MICROSCOPE,
        words: &[MappedWord {
            hanzi: "显微镜",
            pinyin: "xiǎn wēi jìng",
            gloss: "microscope",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:not-equal",
        icon: IconData::FONT_AWESOME_SOLID_NOT_EQUAL,
        words: &[MappedWord {
            hanzi: "不等号",
            pinyin: "bù děng hào",
            gloss: "not equal sign",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:scale-balanced",
        icon: IconData::FONT_AWESOME_SOLID_SCALE_BALANCED,
        words: &[MappedWord {
            hanzi: "天平",
            pinyin: "tiān píng",
            gloss: "balance scale",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:funnel",
        icon: IconData::HEROICONS_OUTLINE_FUNNEL,
        words: &[MappedWord {
            hanzi: "漏斗",
            pinyin: "lòu dǒu",
            gloss: "funnel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:eyedropper",
        icon: IconData::BOOTSTRAP_EYEDROPPER,
        words: &[MappedWord {
            hanzi: "滴管",
            pinyin: "dī guǎn",
            gloss: "dropper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:eye-dropper",
        icon: IconData::FONT_AWESOME_SOLID_EYE_DROPPER,
        words: &[MappedWord {
            hanzi: "滴管",
            pinyin: "dī guǎn",
            gloss: "dropper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:flask-vial",
        icon: IconData::FONT_AWESOME_SOLID_FLASK_VIAL,
        words: &[MappedWord {
            hanzi: "实验",
            pinyin: "shí yàn",
            gloss: "experiment",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:magnifying-glass-chart",
        icon: IconData::FONT_AWESOME_SOLID_MAGNIFYING_GLASS_CHART,
        words: &[MappedWord {
            hanzi: "分析",
            pinyin: "fēn xī",
            gloss: "analysis",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:stars",
        icon: IconData::BOOTSTRAP_STARS,
        words: &[MappedWord {
            hanzi: "闪耀",
            pinyin: "shǎn yào",
            gloss: "sparkle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:beaker",
        icon: IconData::HEROICONS_OUTLINE_BEAKER,
        words: &[MappedWord {
            hanzi: "烧瓶",
            pinyin: "shāo píng",
            gloss: "laboratory flask",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:eye-dropper",
        icon: IconData::HEROICONS_OUTLINE_EYE_DROPPER,
        words: &[MappedWord {
            hanzi: "滴管",
            pinyin: "dī guǎn",
            gloss: "dropper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:rocket-launch",
        icon: IconData::HEROICONS_OUTLINE_ROCKET_LAUNCH,
        words: &[MappedWord {
            hanzi: "发射",
            pinyin: "fā shè",
            gloss: "launch",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:telescope-24",
        icon: IconData::OCTICONS_TELESCOPE_24,
        words: &[MappedWord {
            hanzi: "望远镜",
            pinyin: "wàng yuǎn jìng",
            gloss: "telescope",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-axis-3-d",
        icon: IconData::LUCIDE_FILE_AXIS_3_D,
        words: &[MappedWord {
            hanzi: "坐标系",
            pinyin: "zuò biāo xì",
            gloss: "coordinate system",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:cube-transparent",
        icon: IconData::HEROICONS_OUTLINE_CUBE_TRANSPARENT,
        words: &[MappedWord {
            hanzi: "立方体",
            pinyin: "lì fāng tǐ",
            gloss: "cube",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:beaker-24",
        icon: IconData::OCTICONS_BEAKER_24,
        words: &[MappedWord {
            hanzi: "锥形瓶",
            pinyin: "zhuī xíng píng",
            gloss: "Erlenmeyer flask",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:shapes",
        icon: IconData::FONT_AWESOME_SOLID_SHAPES,
        words: &[MappedWord {
            hanzi: "几何图形",
            pinyin: "jǐ hé tú xíng",
            gloss: "geometric shapes",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-waveform",
        icon: IconData::FONT_AWESOME_SOLID_FILE_WAVEFORM,
        words: &[MappedWord {
            hanzi: "波形",
            pinyin: "bō xíng",
            gloss: "waveform",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:cube",
        icon: IconData::HEROICONS_OUTLINE_CUBE,
        words: &[MappedWord {
            hanzi: "立方体",
            pinyin: "lì fāng tǐ",
            gloss: "cube",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:eye-dropper",
        icon: IconData::HEROICONS_SOLID_EYE_DROPPER,
        words: &[MappedWord {
            hanzi: "滴管",
            pinyin: "dī guǎn",
            gloss: "dropper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:scale",
        icon: IconData::HEROICONS_SOLID_SCALE,
        words: &[MappedWord {
            hanzi: "天平",
            pinyin: "tiān píng",
            gloss: "balance scale",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:presentation-chart-line",
        icon: IconData::HEROICONS_SOLID_PRESENTATION_CHART_LINE,
        words: &[MappedWord {
            hanzi: "折线图",
            pinyin: "zhé xiàn tú",
            gloss: "line chart",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:chart-pie",
        icon: IconData::HEROICONS_SOLID_CHART_PIE,
        words: &[MappedWord {
            hanzi: "饼图",
            pinyin: "bǐng tú",
            gloss: "pie chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:chart-bar",
        icon: IconData::HEROICONS_OUTLINE_CHART_BAR,
        words: &[MappedWord {
            hanzi: "柱状图",
            pinyin: "zhù zhuàng tú",
            gloss: "bar chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:chart-pie",
        icon: IconData::HEROICONS_OUTLINE_CHART_PIE,
        words: &[MappedWord {
            hanzi: "饼图",
            pinyin: "bǐng tú",
            gloss: "pie chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:fire",
        icon: IconData::HEROICONS_OUTLINE_FIRE,
        words: &[MappedWord {
            hanzi: "火焰",
            pinyin: "huǒ yàn",
            gloss: "flame",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-pie-chart",
        icon: IconData::LUCIDE_FILE_PIE_CHART,
        words: &[MappedWord {
            hanzi: "饼图",
            pinyin: "bǐng tú",
            gloss: "pie chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-line-chart",
        icon: IconData::LUCIDE_FILE_LINE_CHART,
        words: &[MappedWord {
            hanzi: "折线图",
            pinyin: "zhé xiàn tú",
            gloss: "line chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:circle-radiation",
        icon: IconData::FONT_AWESOME_SOLID_CIRCLE_RADIATION,
        words: &[MappedWord {
            hanzi: "辐射",
            pinyin: "fú shè",
            gloss: "radiation symbol",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chart-bar",
        icon: IconData::FONT_AWESOME_SOLID_CHART_BAR,
        words: &[MappedWord {
            hanzi: "条形图",
            pinyin: "tiáo xíng tú",
            gloss: "bar chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:bezier-2",
        icon: IconData::BOOTSTRAP_BEZIER_2,
        words: &[MappedWord {
            hanzi: "曲线",
            pinyin: "qū xiàn",
            gloss: "curve",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:telescope-16",
        icon: IconData::OCTICONS_TELESCOPE_16,
        words: &[MappedWord {
            hanzi: "望远镜",
            pinyin: "wàng yuǎn jìng",
            gloss: "telescope",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:rotate-3-d",
        icon: IconData::LUCIDE_ROTATE_3_D,
        words: &[MappedWord {
            hanzi: "旋转",
            pinyin: "xuán zhuǎn",
            gloss: "rotate in three dimensions",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:bar-chart-horizontal",
        icon: IconData::LUCIDE_BAR_CHART_HORIZONTAL,
        words: &[MappedWord {
            hanzi: "条形图",
            pinyin: "tiáo xíng tú",
            gloss: "bar chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:fire",
        icon: IconData::BOOTSTRAP_FIRE,
        words: &[MappedWord {
            hanzi: "火焰",
            pinyin: "huǒ yàn",
            gloss: "flame",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:variable",
        icon: IconData::HEROICONS_OUTLINE_VARIABLE,
        words: &[MappedWord {
            hanzi: "变量",
            pinyin: "biàn liàng",
            gloss: "variable",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:border-all",
        icon: IconData::FONT_AWESOME_SOLID_BORDER_ALL,
        words: &[MappedWord {
            hanzi: "网格",
            pinyin: "wǎng gé",
            gloss: "grid",
            kind: AssociationKind::Direct,
        }],
    },
];
