use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:infinity",
        icon: IconData::LUCIDE_INFINITY,
        words: &[
            MappedWord {
                hanzi: "无限",
                pinyin: "wú xiàn",
                gloss: "infinite; unlimited",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "无穷",
                pinyin: "wú qióng",
                gloss: "endless; inexhaustible",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "不停",
                pinyin: "bù tíng",
                gloss: "without stopping",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不断",
                pinyin: "bù duàn",
                gloss: "continuously; unceasingly",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不止",
                pinyin: "bù zhǐ",
                gloss: "not stop; more than",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不已",
                pinyin: "bù yǐ",
                gloss: "without cease",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "无穷大",
                pinyin: "wú qióng dà",
                gloss: "mathematical infinity",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:equal",
        icon: IconData::LUCIDE_EQUAL,
        words: &[
            MappedWord {
                hanzi: "相等",
                pinyin: "xiāng děng",
                gloss: "equal",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "等于",
                pinyin: "děng yú",
                gloss: "equal to",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一样",
                pinyin: "yī yàng",
                gloss: "the same; alike",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一致",
                pinyin: "yī zhì",
                gloss: "consistent; in agreement",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一律",
                pinyin: "yī lǜ",
                gloss: "uniformly; without exception",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一般",
                pinyin: "yī bān",
                gloss: "ordinary; generally; same kind",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:plus",
        icon: IconData::LUCIDE_PLUS,
        words: &[
            MappedWord {
                hanzi: "加",
                pinyin: "jiā",
                gloss: "add; increase",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "增加",
                pinyin: "zēng jiā",
                gloss: "increase; add",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一共",
                pinyin: "yī gòng",
                gloss: "altogether; in total",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:minus",
        icon: IconData::LUCIDE_MINUS,
        words: &[
            MappedWord {
                hanzi: "减",
                pinyin: "jiǎn",
                gloss: "subtract; reduce",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "减少",
                pinyin: "jiǎn shǎo",
                gloss: "decrease; reduce",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "减号",
                pinyin: "jiǎn hào",
                gloss: "minus sign",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:hash",
        icon: IconData::LUCIDE_HASH,
        words: &[
            MappedWord {
                hanzi: "号码",
                pinyin: "hào mǎ",
                gloss: "number; identifier",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "数字",
                pinyin: "shù zì",
                gloss: "number; numeral",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "井号",
                pinyin: "jǐng hào",
                gloss: "hash sign",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:zap",
        icon: IconData::LUCIDE_ZAP,
        words: &[
            MappedWord {
                hanzi: "电",
                pinyin: "diàn",
                gloss: "electricity",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "闪电",
                pinyin: "shǎn diàn",
                gloss: "lightning",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:arrow-left",
        icon: IconData::LUCIDE_ARROW_LEFT,
        words: &[
            MappedWord {
                hanzi: "左",
                pinyin: "zuǒ",
                gloss: "left",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "左边",
                pinyin: "zuǒ bian",
                gloss: "left side",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一旁",
                pinyin: "yī páng",
                gloss: "aside; to one side",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:arrow-right",
        icon: IconData::LUCIDE_ARROW_RIGHT,
        words: &[
            MappedWord {
                hanzi: "右",
                pinyin: "yòu",
                gloss: "right",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "右边",
                pinyin: "yòu bian",
                gloss: "right side",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:arrow-up",
        icon: IconData::LUCIDE_ARROW_UP,
        words: &[
            MappedWord {
                hanzi: "上",
                pinyin: "shàng",
                gloss: "above; go up",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "向上",
                pinyin: "xiàng shàng",
                gloss: "upwards",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "上来",
                pinyin: "shàng lái",
                gloss: "come up",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上去",
                pinyin: "shàng qù",
                gloss: "go up",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上升",
                pinyin: "shàng shēng",
                gloss: "rise; ascend",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "上涨",
                pinyin: "shàng zhǎng",
                gloss: "rise (prices or levels)",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上方",
                pinyin: "shàng fāng",
                gloss: "the space above; upper part",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上面",
                pinyin: "shàng miàn",
                gloss: "on top; above",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上边",
                pinyin: "shàng bian",
                gloss: "above; upper side",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上调",
                pinyin: "shàng tiáo",
                gloss: "adjust upwards; raise",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:arrow-down",
        icon: IconData::LUCIDE_ARROW_DOWN,
        words: &[
            MappedWord {
                hanzi: "下",
                pinyin: "xià",
                gloss: "down; below",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "向下",
                pinyin: "xiàng xià",
                gloss: "downwards",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "下来",
                pinyin: "xià lai",
                gloss: "come down",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下去",
                pinyin: "xià qù",
                gloss: "go down",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下降",
                pinyin: "xià jiàng",
                gloss: "descend; decrease",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "下跌",
                pinyin: "xià diē",
                gloss: "fall (prices or levels)",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下边",
                pinyin: "xià bian",
                gloss: "lower side; below",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下面",
                pinyin: "xià miàn",
                gloss: "underneath; below",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下坠",
                pinyin: "xià zhuì",
                gloss: "fall down; drop",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:play",
        icon: IconData::LUCIDE_PLAY,
        words: &[MappedWord {
            hanzi: "播放",
            pinyin: "bō fàng",
            gloss: "play; broadcast",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:pause",
        icon: IconData::LUCIDE_PAUSE,
        words: &[MappedWord {
            hanzi: "暂停",
            pinyin: "zàn tíng",
            gloss: "pause; suspend temporarily",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:check",
        icon: IconData::LUCIDE_CHECK,
        words: &[
            MappedWord {
                hanzi: "正确",
                pinyin: "zhèng què",
                gloss: "correct; accurate",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一定",
                pinyin: "yī dìng",
                gloss: "certainly; definite",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "确认",
                pinyin: "què rèn",
                gloss: "confirm something is correct",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "肯定",
                pinyin: "kěn dìng",
                gloss: "affirmative; certain",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "是",
                pinyin: "shì",
                gloss: "correct; affirmative",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "打钩",
                pinyin: "dǎ gōu",
                gloss: "mark with a tick",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:x",
        icon: IconData::LUCIDE_X,
        words: &[
            MappedWord {
                hanzi: "错误",
                pinyin: "cuò wù",
                gloss: "error; mistake",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "取消",
                pinyin: "qǔ xiāo",
                gloss: "cancel",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "关闭",
                pinyin: "guān bì",
                gloss: "close; shut down",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "不",
                pinyin: "bù",
                gloss: "not",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不对",
                pinyin: "bù duì",
                gloss: "incorrect; not right",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不行",
                pinyin: "bù xíng",
                gloss: "not possible; unacceptable",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不准",
                pinyin: "bù zhǔn",
                gloss: "not permitted",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不许",
                pinyin: "bù xǔ",
                gloss: "not allow",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不用",
                pinyin: "bù yòng",
                gloss: "need not; do not use",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不必",
                pinyin: "bù bì",
                gloss: "need not",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不要",
                pinyin: "bù yào",
                gloss: "do not; not want",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:shuffle",
        icon: IconData::LUCIDE_SHUFFLE,
        words: &[
            MappedWord {
                hanzi: "不同",
                pinyin: "bù tóng",
                gloss: "different",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "随机",
                pinyin: "suí jī",
                gloss: "random",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:layers",
        icon: IconData::LUCIDE_LAYERS,
        words: &[
            MappedWord {
                hanzi: "层",
                pinyin: "céng",
                gloss: "layer; floor",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "层次",
                pinyin: "céng cì",
                gloss: "level; hierarchy",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一体",
                pinyin: "yī tǐ",
                gloss: "integral whole",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "三维",
                pinyin: "sān wéi",
                gloss: "three-dimensional; 3D",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:arrow-up-down",
        icon: IconData::LUCIDE_ARROW_UP_DOWN,
        words: &[MappedWord {
            hanzi: "上下",
            pinyin: "shàng xià",
            gloss: "up and down; above and below",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:list",
        icon: IconData::LUCIDE_LIST,
        words: &[
            MappedWord {
                hanzi: "列表",
                pinyin: "liè biǎo",
                gloss: "list",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一一",
                pinyin: "yī yī",
                gloss: "one by one",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:refresh-cw",
        icon: IconData::LUCIDE_REFRESH_CW,
        words: &[
            MappedWord {
                hanzi: "刷新",
                pinyin: "shuā xīn",
                gloss: "refresh; update",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一再",
                pinyin: "yī zài",
                gloss: "repeatedly",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:log-out",
        icon: IconData::LUCIDE_LOG_OUT,
        words: &[
            MappedWord {
                hanzi: "出口",
                pinyin: "chū kǒu",
                gloss: "exit; export",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "退出",
                pinyin: "tuì chū",
                gloss: "leave or quit",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:arrow-left-right",
        icon: IconData::LUCIDE_ARROW_LEFT_RIGHT,
        words: &[
            MappedWord {
                hanzi: "交叉",
                pinyin: "jiāo chā",
                gloss: "cross; intersect",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "双向",
                pinyin: "shuāng xiàng",
                gloss: "two-way",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:maximize",
        icon: IconData::LUCIDE_MAXIMIZE,
        words: &[MappedWord {
            hanzi: "最大化",
            pinyin: "zuì dà huà",
            gloss: "maximize",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:move",
        icon: IconData::LUCIDE_MOVE,
        words: &[MappedWord {
            hanzi: "移动",
            pinyin: "yí dòng",
            gloss: "move",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:rotate-cw",
        icon: IconData::LUCIDE_ROTATE_CW,
        words: &[MappedWord {
            hanzi: "顺时针",
            pinyin: "shùn shí zhēn",
            gloss: "clockwise",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:rotate-ccw",
        icon: IconData::LUCIDE_ROTATE_CCW,
        words: &[MappedWord {
            hanzi: "逆时针",
            pinyin: "nì shí zhēn",
            gloss: "counterclockwise",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:align-left",
        icon: IconData::LUCIDE_ALIGN_LEFT,
        words: &[MappedWord {
            hanzi: "左对齐",
            pinyin: "zuǒ duì qí",
            gloss: "left align",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:align-center",
        icon: IconData::LUCIDE_ALIGN_CENTER,
        words: &[
            MappedWord {
                hanzi: "居中",
                pinyin: "jū zhōng",
                gloss: "centre",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "对齐",
                pinyin: "duì qí",
                gloss: "align text",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:align-right",
        icon: IconData::LUCIDE_ALIGN_RIGHT,
        words: &[MappedWord {
            hanzi: "右对齐",
            pinyin: "yòu duì qí",
            gloss: "right align",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:skip-forward",
        icon: IconData::LUCIDE_SKIP_FORWARD,
        words: &[MappedWord {
            hanzi: "跳过",
            pinyin: "tiào guò",
            gloss: "skip",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:rewind",
        icon: IconData::LUCIDE_REWIND,
        words: &[MappedWord {
            hanzi: "倒带",
            pinyin: "dào dài",
            gloss: "rewind",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:fast-forward",
        icon: IconData::LUCIDE_FAST_FORWARD,
        words: &[MappedWord {
            hanzi: "快进",
            pinyin: "kuài jìn",
            gloss: "fast forward",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:diagram-project",
        icon: IconData::FONT_AWESOME_SOLID_DIAGRAM_PROJECT,
        words: &[MappedWord {
            hanzi: "流程图",
            pinyin: "liú chéng tú",
            gloss: "flowchart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bezier-curve",
        icon: IconData::FONT_AWESOME_SOLID_BEZIER_CURVE,
        words: &[MappedWord {
            hanzi: "曲线",
            pinyin: "qū xiàn",
            gloss: "curve",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:draw-polygon",
        icon: IconData::FONT_AWESOME_SOLID_DRAW_POLYGON,
        words: &[MappedWord {
            hanzi: "多边形",
            pinyin: "duō biān xíng",
            gloss: "polygon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-right-to-bracket",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_RIGHT_TO_BRACKET,
        words: &[MappedWord {
            hanzi: "登录",
            pinyin: "dēng lù",
            gloss: "sign in",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:circle-half-stroke",
        icon: IconData::FONT_AWESOME_SOLID_CIRCLE_HALF_STROKE,
        words: &[MappedWord {
            hanzi: "半圆",
            pinyin: "bàn yuán",
            gloss: "semicircle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:circle-exclamation",
        icon: IconData::FONT_AWESOME_SOLID_CIRCLE_EXCLAMATION,
        words: &[MappedWord {
            hanzi: "感叹号",
            pinyin: "gǎn tàn hào",
            gloss: "exclamation mark",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:at",
        icon: IconData::FONT_AWESOME_SOLID_AT,
        words: &[MappedWord {
            hanzi: "艾特",
            pinyin: "ài tè",
            gloss: "at sign",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:copyright",
        icon: IconData::FONT_AWESOME_SOLID_COPYRIGHT,
        words: &[
            MappedWord {
                hanzi: "版权",
                pinyin: "bǎn quán",
                gloss: "copyright",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "著作权",
                pinyin: "zhù zuò quán",
                gloss: "rights over an authored work",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:registered",
        icon: IconData::FONT_AWESOME_SOLID_REGISTERED,
        words: &[MappedWord {
            hanzi: "注册商标",
            pinyin: "zhù cè shāng biāo",
            gloss: "registered trademark",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:trademark",
        icon: IconData::FONT_AWESOME_SOLID_TRADEMARK,
        words: &[MappedWord {
            hanzi: "商标",
            pinyin: "shāng biāo",
            gloss: "trademark",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:peace",
        icon: IconData::FONT_AWESOME_SOLID_PEACE,
        words: &[MappedWord {
            hanzi: "和平",
            pinyin: "hé píng",
            gloss: "peace",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:yin-yang",
        icon: IconData::FONT_AWESOME_SOLID_YIN_YANG,
        words: &[
            MappedWord {
                hanzi: "阴阳",
                pinyin: "yīn yáng",
                gloss: "yin and yang",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "太极图",
                pinyin: "tài jí tú",
                gloss: "yin-yang symbol",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:star-of-david",
        icon: IconData::FONT_AWESOME_SOLID_STAR_OF_DAVID,
        words: &[MappedWord {
            hanzi: "六芒星",
            pinyin: "liù máng xīng",
            gloss: "Star of David",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:star-and-crescent",
        icon: IconData::FONT_AWESOME_SOLID_STAR_AND_CRESCENT,
        words: &[MappedWord {
            hanzi: "星月",
            pinyin: "xīng yuè",
            gloss: "star and crescent",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cross",
        icon: IconData::FONT_AWESOME_SOLID_CROSS,
        words: &[MappedWord {
            hanzi: "十字架",
            pinyin: "shí zì jià",
            gloss: "cross",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:om",
        icon: IconData::FONT_AWESOME_SOLID_OM,
        words: &[MappedWord {
            hanzi: "唵",
            pinyin: "ǎn",
            gloss: "Om",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:khanda",
        icon: IconData::FONT_AWESOME_SOLID_KHANDA,
        words: &[MappedWord {
            hanzi: "锡克教",
            pinyin: "Xī kè jiào",
            gloss: "Sikhism",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:menorah",
        icon: IconData::FONT_AWESOME_SOLID_MENORAH,
        words: &[MappedWord {
            hanzi: "烛台",
            pinyin: "zhú tái",
            gloss: "menorah",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrows-split-up-and-left",
        icon: IconData::FONT_AWESOME_SOLID_ARROWS_SPLIT_UP_AND_LEFT,
        words: &[MappedWord {
            hanzi: "分流",
            pinyin: "fēn liú",
            gloss: "divert",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrows-left-right-to-line",
        icon: IconData::FONT_AWESOME_SOLID_ARROWS_LEFT_RIGHT_TO_LINE,
        words: &[MappedWord {
            hanzi: "宽度",
            pinyin: "kuān dù",
            gloss: "width",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:circle-info",
        icon: IconData::FONT_AWESOME_SOLID_CIRCLE_INFO,
        words: &[MappedWord {
            hanzi: "信息",
            pinyin: "xìn xī",
            gloss: "information",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:circle-stop",
        icon: IconData::FONT_AWESOME_SOLID_CIRCLE_STOP,
        words: &[MappedWord {
            hanzi: "停止",
            pinyin: "tíng zhǐ",
            gloss: "stop",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:asterisk",
        icon: IconData::FONT_AWESOME_SOLID_ASTERISK,
        words: &[MappedWord {
            hanzi: "星号",
            pinyin: "xīng hào",
            gloss: "asterisk",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ellipsis",
        icon: IconData::FONT_AWESOME_SOLID_ELLIPSIS,
        words: &[MappedWord {
            hanzi: "省略",
            pinyin: "shěng lüè",
            gloss: "omit",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ban",
        icon: IconData::FONT_AWESOME_SOLID_BAN,
        words: &[MappedWord {
            hanzi: "禁止",
            pinyin: "jìn zhǐ",
            gloss: "prohibit",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ban-smoking",
        icon: IconData::FONT_AWESOME_SOLID_BAN_SMOKING,
        words: &[MappedWord {
            hanzi: "禁烟",
            pinyin: "jìn yān",
            gloss: "no smoking",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:vector-pen",
        icon: IconData::BOOTSTRAP_VECTOR_PEN,
        words: &[MappedWord {
            hanzi: "矢量",
            pinyin: "shǐ liàng",
            gloss: "vector",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:arrows-angle-contract",
        icon: IconData::BOOTSTRAP_ARROWS_ANGLE_CONTRACT,
        words: &[MappedWord {
            hanzi: "收缩",
            pinyin: "shōu suō",
            gloss: "contract",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:arrows-angle-expand",
        icon: IconData::BOOTSTRAP_ARROWS_ANGLE_EXPAND,
        words: &[MappedWord {
            hanzi: "扩张",
            pinyin: "kuò zhāng",
            gloss: "expand",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:arrow-return-right",
        icon: IconData::BOOTSTRAP_ARROW_RETURN_RIGHT,
        words: &[MappedWord {
            hanzi: "回车",
            pinyin: "huí chē",
            gloss: "return key",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:arrow-through-heart",
        icon: IconData::BOOTSTRAP_ARROW_THROUGH_HEART,
        words: &[MappedWord {
            hanzi: "一见钟情",
            pinyin: "yī jiàn zhōng qíng",
            gloss: "love at first sight",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:dharmachakra",
        icon: IconData::FONT_AWESOME_SOLID_DHARMACHAKRA,
        words: &[MappedWord {
            hanzi: "法轮",
            pinyin: "fǎ lún",
            gloss: "Dharma wheel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:kaaba",
        icon: IconData::FONT_AWESOME_SOLID_KAABA,
        words: &[MappedWord {
            hanzi: "克尔白",
            pinyin: "Kè ěr bái",
            gloss: "Kaaba",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:people-robbery",
        icon: IconData::FONT_AWESOME_SOLID_PEOPLE_ROBBERY,
        words: &[MappedWord {
            hanzi: "抢劫",
            pinyin: "qiǎng jié",
            gloss: "robbery",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:transgender",
        icon: IconData::FONT_AWESOME_SOLID_TRANSGENDER,
        words: &[MappedWord {
            hanzi: "跨性别",
            pinyin: "kuà xìng bié",
            gloss: "transgender",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:verified-16",
        icon: IconData::OCTICONS_VERIFIED_16,
        words: &[MappedWord {
            hanzi: "属实",
            pinyin: "shǔ shí",
            gloss: "verified as true",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:organization-16",
        icon: IconData::OCTICONS_ORGANIZATION_16,
        words: &[MappedWord {
            hanzi: "团体",
            pinyin: "tuán tǐ",
            gloss: "organization",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:handshake-simple-slash",
        icon: IconData::FONT_AWESOME_SOLID_HANDSHAKE_SIMPLE_SLASH,
        words: &[MappedWord {
            hanzi: "决裂",
            pinyin: "jué liè",
            gloss: "break off relations",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:check-to-slot",
        icon: IconData::FONT_AWESOME_SOLID_CHECK_TO_SLOT,
        words: &[
            MappedWord {
                hanzi: "投票",
                pinyin: "tóu piào",
                gloss: "cast a vote",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "表决",
                pinyin: "biǎo jué",
                gloss: "reach a decision by voting",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "选举",
                pinyin: "xuǎn jǔ",
                gloss: "choose representatives by voting",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:arrow-up-left",
        icon: IconData::LUCIDE_ARROW_UP_LEFT,
        words: &[MappedWord {
            hanzi: "左上",
            pinyin: "zuǒ shàng",
            gloss: "upper left",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:arrow-down-right",
        icon: IconData::LUCIDE_ARROW_DOWN_RIGHT,
        words: &[MappedWord {
            hanzi: "右下",
            pinyin: "yòu xià",
            gloss: "lower right",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:arrow-up-right",
        icon: IconData::LUCIDE_ARROW_UP_RIGHT,
        words: &[MappedWord {
            hanzi: "右上",
            pinyin: "yòu shàng",
            gloss: "upper right",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:arrow-down-left",
        icon: IconData::BOOTSTRAP_ARROW_DOWN_LEFT,
        words: &[MappedWord {
            hanzi: "左下",
            pinyin: "zuǒ xià",
            gloss: "lower left",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:yin-yang",
        icon: IconData::BOOTSTRAP_YIN_YANG,
        words: &[MappedWord {
            hanzi: "阴阳",
            pinyin: "yīn yáng",
            gloss: "yin and yang",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:wand-2",
        icon: IconData::LUCIDE_WAND_2,
        words: &[MappedWord {
            hanzi: "魔杖",
            pinyin: "mó zhàng",
            gloss: "magic wand",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-point-down",
        icon: IconData::FONT_AWESOME_SOLID_HAND_POINT_DOWN,
        words: &[MappedWord {
            hanzi: "向下",
            pinyin: "xiàng xià",
            gloss: "point down",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:hand-thumb-down",
        icon: IconData::HEROICONS_OUTLINE_HAND_THUMB_DOWN,
        words: &[MappedWord {
            hanzi: "反对",
            pinyin: "fǎn duì",
            gloss: "oppose",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:hand-thumb-up",
        icon: IconData::HEROICONS_OUTLINE_HAND_THUMB_UP,
        words: &[MappedWord {
            hanzi: "赞成",
            pinyin: "zàn chéng",
            gloss: "approve",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:asterisk",
        icon: IconData::LUCIDE_ASTERISK,
        words: &[MappedWord {
            hanzi: "星号",
            pinyin: "xīng hào",
            gloss: "asterisk",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:wand-magic-sparkles",
        icon: IconData::FONT_AWESOME_SOLID_WAND_MAGIC_SPARKLES,
        words: &[MappedWord {
            hanzi: "魔法",
            pinyin: "mó fǎ",
            gloss: "magic",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-point-left",
        icon: IconData::FONT_AWESOME_SOLID_HAND_POINT_LEFT,
        words: &[MappedWord {
            hanzi: "左边",
            pinyin: "zuǒ bian",
            gloss: "left side",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-point-right",
        icon: IconData::FONT_AWESOME_SOLID_HAND_POINT_RIGHT,
        words: &[MappedWord {
            hanzi: "右边",
            pinyin: "yòu bian",
            gloss: "right side",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:arrows-pointing-in",
        icon: IconData::HEROICONS_OUTLINE_ARROWS_POINTING_IN,
        words: &[MappedWord {
            hanzi: "缩小",
            pinyin: "suō xiǎo",
            gloss: "shrink",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:arrows-pointing-out",
        icon: IconData::HEROICONS_OUTLINE_ARROWS_POINTING_OUT,
        words: &[MappedWord {
            hanzi: "扩大",
            pinyin: "kuò dà",
            gloss: "enlarge",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:shield-check",
        icon: IconData::HEROICONS_OUTLINE_SHIELD_CHECK,
        words: &[MappedWord {
            hanzi: "安全",
            pinyin: "ān quán",
            gloss: "security",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:shield-exclamation",
        icon: IconData::HEROICONS_OUTLINE_SHIELD_EXCLAMATION,
        words: &[MappedWord {
            hanzi: "警戒",
            pinyin: "jǐng jiè",
            gloss: "alert",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:people-arrows-left-right",
        icon: IconData::FONT_AWESOME_SOLID_PEOPLE_ARROWS_LEFT_RIGHT,
        words: &[MappedWord {
            hanzi: "距离",
            pinyin: "jù lí",
            gloss: "distance between people",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-lock-2",
        icon: IconData::LUCIDE_FILE_LOCK_2,
        words: &[MappedWord {
            hanzi: "机密",
            pinyin: "jī mì",
            gloss: "confidential information",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-trend-down",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_TREND_DOWN,
        words: &[MappedWord {
            hanzi: "下降",
            pinyin: "xià jiàng",
            gloss: "decline",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:users-gear",
        icon: IconData::FONT_AWESOME_SOLID_USERS_GEAR,
        words: &[MappedWord {
            hanzi: "管理",
            pinyin: "guǎn lǐ",
            gloss: "management",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:shrink",
        icon: IconData::LUCIDE_SHRINK,
        words: &[MappedWord {
            hanzi: "收缩",
            pinyin: "shōu suō",
            gloss: "contract",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:peace",
        icon: IconData::BOOTSTRAP_PEACE,
        words: &[MappedWord {
            hanzi: "和平",
            pinyin: "hé píng",
            gloss: "peace",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-right-arrow-left",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_RIGHT_ARROW_LEFT,
        words: &[MappedWord {
            hanzi: "互换",
            pinyin: "hù huàn",
            gloss: "exchange",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:alert-octagon",
        icon: IconData::LUCIDE_ALERT_OCTAGON,
        words: &[MappedWord {
            hanzi: "警告",
            pinyin: "jǐng gào",
            gloss: "warning",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:circle-slashed",
        icon: IconData::LUCIDE_CIRCLE_SLASHED,
        words: &[MappedWord {
            hanzi: "禁止",
            pinyin: "jìn zhǐ",
            gloss: "prohibition",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:move-horizontal",
        icon: IconData::LUCIDE_MOVE_HORIZONTAL,
        words: &[MappedWord {
            hanzi: "水平",
            pinyin: "shuǐ píng",
            gloss: "horizontal",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:move-vertical",
        icon: IconData::LUCIDE_MOVE_VERTICAL,
        words: &[MappedWord {
            hanzi: "垂直",
            pinyin: "chuí zhí",
            gloss: "vertical",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrows-down-to-people",
        icon: IconData::FONT_AWESOME_SOLID_ARROWS_DOWN_TO_PEOPLE,
        words: &[MappedWord {
            hanzi: "集合",
            pinyin: "jí hé",
            gloss: "assemble",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrows-to-dot",
        icon: IconData::FONT_AWESOME_SOLID_ARROWS_TO_DOT,
        words: &[MappedWord {
            hanzi: "集中",
            pinyin: "jí zhōng",
            gloss: "converge",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:boxes",
        icon: IconData::LUCIDE_BOXES,
        words: &[MappedWord {
            hanzi: "方块",
            pinyin: "fāng kuài",
            gloss: "blocks",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:move-diagonal",
        icon: IconData::LUCIDE_MOVE_DIAGONAL,
        words: &[MappedWord {
            hanzi: "对角线",
            pinyin: "duì jiǎo xiàn",
            gloss: "diagonal",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrows-to-circle",
        icon: IconData::FONT_AWESOME_SOLID_ARROWS_TO_CIRCLE,
        words: &[MappedWord {
            hanzi: "汇聚",
            pinyin: "huì jù",
            gloss: "converge",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:square-poll-horizontal",
        icon: IconData::FONT_AWESOME_SOLID_SQUARE_POLL_HORIZONTAL,
        words: &[MappedWord {
            hanzi: "民意调查",
            pinyin: "mín yì diào chá",
            gloss: "opinion poll",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:recycle",
        icon: IconData::BOOTSTRAP_RECYCLE,
        words: &[MappedWord {
            hanzi: "回收",
            pinyin: "huí shōu",
            gloss: "recycle",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:square-poll-vertical",
        icon: IconData::FONT_AWESOME_SOLID_SQUARE_POLL_VERTICAL,
        words: &[MappedWord {
            hanzi: "民调",
            pinyin: "mín diào",
            gloss: "opinion poll",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:wand-sparkles",
        icon: IconData::FONT_AWESOME_SOLID_WAND_SPARKLES,
        words: &[MappedWord {
            hanzi: "魔杖",
            pinyin: "mó zhàng",
            gloss: "magic wand",
            kind: AssociationKind::Direct,
        }],
    },
];
