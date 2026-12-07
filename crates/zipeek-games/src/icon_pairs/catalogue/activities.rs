use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:gift",
        icon: IconData::LUCIDE_GIFT,
        words: &[
            MappedWord {
                hanzi: "礼物",
                pinyin: "lǐ wù",
                gloss: "gift; present",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "生日",
                pinyin: "shēng rì",
                gloss: "birthday",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "送礼",
                pinyin: "sòng lǐ",
                gloss: "give gifts",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "送",
                pinyin: "sòng",
                gloss: "give; deliver; see off",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "赠品",
                pinyin: "zèng pǐn",
                gloss: "gift or giveaway",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "贺礼",
                pinyin: "hè lǐ",
                gloss: "gift given to congratulate someone",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "赠送",
                pinyin: "zèng sòng",
                gloss: "give as a gift",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "赠礼",
                pinyin: "zèng lǐ",
                gloss: "gift",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:music",
        icon: IconData::LUCIDE_MUSIC,
        words: &[
            MappedWord {
                hanzi: "音乐",
                pinyin: "yīn yuè",
                gloss: "music",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "唱歌",
                pinyin: "chàng gē",
                gloss: "sing",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "歌曲",
                pinyin: "gē qǔ",
                gloss: "song",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:camera",
        icon: IconData::LUCIDE_CAMERA,
        words: &[
            MappedWord {
                hanzi: "照片",
                pinyin: "zhào piàn",
                gloss: "photograph",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "拍照",
                pinyin: "pāi zhào",
                gloss: "take a photograph",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "相机",
                pinyin: "xiàng jī",
                gloss: "camera",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "摄影",
                pinyin: "shè yǐng",
                gloss: "photography",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "摄影师",
                pinyin: "shè yǐng shī",
                gloss: "photographer",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "照相馆",
                pinyin: "zhào xiàng guǎn",
                gloss: "photo studio",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "照相机",
                pinyin: "zhào xiàng jī",
                gloss: "camera for taking pictures",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "照相",
                pinyin: "zhào xiàng",
                gloss: "take a photograph",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "快照",
                pinyin: "kuài zhào",
                gloss: "snapshot",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:gamepad",
        icon: IconData::LUCIDE_GAMEPAD,
        words: &[
            MappedWord {
                hanzi: "游戏",
                pinyin: "yóu xì",
                gloss: "game",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "玩游戏",
                pinyin: "wán yóu xì",
                gloss: "play games",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下棋",
                pinyin: "xià qí",
                gloss: "play chess or a board game",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:dice-5",
        icon: IconData::LUCIDE_DICE_5,
        words: &[
            MappedWord {
                hanzi: "骰子",
                pinyin: "tóu zi",
                gloss: "dice",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "运气",
                pinyin: "yùn qi",
                gloss: "luck",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "色子",
                pinyin: "shǎi zi",
                gloss: "die (gaming cube)",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:trophy",
        icon: IconData::LUCIDE_TROPHY,
        words: &[
            MappedWord {
                hanzi: "奖杯",
                pinyin: "jiǎng bēi",
                gloss: "trophy",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "冠军",
                pinyin: "guàn jūn",
                gloss: "champion",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "胜利",
                pinyin: "shèng lì",
                gloss: "victory",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "获胜",
                pinyin: "huò shèng",
                gloss: "win a contest",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "夺冠",
                pinyin: "duó guàn",
                gloss: "win the championship",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:target",
        icon: IconData::LUCIDE_TARGET,
        words: &[
            MappedWord {
                hanzi: "目标",
                pinyin: "mù biāo",
                gloss: "goal; target",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "靶子",
                pinyin: "bǎ zi",
                gloss: "target",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "射",
                pinyin: "shè",
                gloss: "shoot; emit",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "瞄准",
                pinyin: "miáo zhǔn",
                gloss: "aim at",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "射击",
                pinyin: "shè jī",
                gloss: "shoot at a target",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:puzzle",
        icon: IconData::LUCIDE_PUZZLE,
        words: &[
            MappedWord {
                hanzi: "拼图",
                pinyin: "pīn tú",
                gloss: "jigsaw puzzle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "谜题",
                pinyin: "mí tí",
                gloss: "riddle; puzzle",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-walking",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_WALKING,
        words: &[
            MappedWord {
                hanzi: "走路",
                pinyin: "zǒu lù",
                gloss: "walk",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "步行",
                pinyin: "bù xíng",
                gloss: "walk on foot",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "散步",
                pinyin: "sàn bù",
                gloss: "take a walk",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "徒步",
                pinyin: "tú bù",
                gloss: "walk; hike",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:clapperboard",
        icon: IconData::LUCIDE_CLAPPERBOARD,
        words: &[
            MappedWord {
                hanzi: "场记板",
                pinyin: "chǎng jì bǎn",
                gloss: "clapperboard",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "电影",
                pinyin: "diàn yǐng",
                gloss: "film",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "拍摄",
                pinyin: "pāi shè",
                gloss: "shoot a film or photograph",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "导演",
                pinyin: "dǎo yǎn",
                gloss: "director; direct",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:film",
        icon: IconData::LUCIDE_FILM,
        words: &[
            MappedWord {
                hanzi: "胶片",
                pinyin: "jiāo piàn",
                gloss: "film (photographic)",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "影片",
                pinyin: "yǐng piàn",
                gloss: "film; movie",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "胶卷",
                pinyin: "jiāo juǎn",
                gloss: "roll of photographic film",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "底片",
                pinyin: "dǐ piàn",
                gloss: "photographic negative",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:brush",
        icon: IconData::LUCIDE_BRUSH,
        words: &[
            MappedWord {
                hanzi: "画笔",
                pinyin: "huà bǐ",
                gloss: "paintbrush",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "绘画",
                pinyin: "huì huà",
                gloss: "painting; drawing",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "画画",
                pinyin: "huà huà",
                gloss: "draw; paint",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:palette",
        icon: IconData::FONT_AWESOME_SOLID_PALETTE,
        words: &[
            MappedWord {
                hanzi: "调色板",
                pinyin: "tiáo sè bǎn",
                gloss: "palette",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "颜色",
                pinyin: "yán sè",
                gloss: "colour",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "颜料",
                pinyin: "yán liào",
                gloss: "pigment; paint",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "色彩",
                pinyin: "sè cǎi",
                gloss: "colour; colouration",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "调色盘",
                pinyin: "tiáo sè pán",
                gloss: "paint palette",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:drum",
        icon: IconData::FONT_AWESOME_SOLID_DRUM,
        words: &[
            MappedWord {
                hanzi: "鼓",
                pinyin: "gǔ",
                gloss: "drum",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "打鼓",
                pinyin: "dǎ gǔ",
                gloss: "play drums",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "鼓手",
                pinyin: "gǔ shǒu",
                gloss: "drummer",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "鼓声",
                pinyin: "gǔ shēng",
                gloss: "drumbeat",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "鼓点",
                pinyin: "gǔ diǎn",
                gloss: "drum rhythm",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:disc",
        icon: IconData::LUCIDE_DISC,
        words: &[
            MappedWord {
                hanzi: "唱片",
                pinyin: "chàng piàn",
                gloss: "record",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "光盘",
                pinyin: "guāng pán",
                gloss: "optical disc",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "专辑",
                pinyin: "zhuān jí",
                gloss: "album",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:joystick",
        icon: IconData::LUCIDE_JOYSTICK,
        words: &[
            MappedWord {
                hanzi: "摇杆",
                pinyin: "yáo gǎn",
                gloss: "joystick",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "操纵杆",
                pinyin: "cāo zòng gǎn",
                gloss: "control lever",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:chess-king",
        icon: IconData::FONT_AWESOME_SOLID_CHESS_KING,
        words: &[
            MappedWord {
                hanzi: "国际象棋",
                pinyin: "guó jì xiàng qí",
                gloss: "chess",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "棋子",
                pinyin: "qí zǐ",
                gloss: "chess piece; board game piece",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "棋盘",
                pinyin: "qí pán",
                gloss: "chessboard",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:toy-brick",
        icon: IconData::LUCIDE_TOY_BRICK,
        words: &[
            MappedWord {
                hanzi: "积木",
                pinyin: "jī mù",
                gloss: "building blocks",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "拼搭",
                pinyin: "pīn dā",
                gloss: "assemble building blocks",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:passport",
        icon: IconData::FONT_AWESOME_SOLID_PASSPORT,
        words: &[
            MappedWord {
                hanzi: "护照",
                pinyin: "hù zhào",
                gloss: "passport",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "出国",
                pinyin: "chū guó",
                gloss: "go abroad",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "签证",
                pinyin: "qiān zhèng",
                gloss: "visa",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:flag",
        icon: IconData::LUCIDE_FLAG,
        words: &[
            MappedWord {
                hanzi: "旗子",
                pinyin: "qí zi",
                gloss: "flag",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "旗帜",
                pinyin: "qí zhì",
                gloss: "flag; banner",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "国旗",
                pinyin: "guó qí",
                gloss: "national flag",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "投降",
                pinyin: "tóu xiáng",
                gloss: "surrender",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:ghost",
        icon: IconData::FONT_AWESOME_SOLID_GHOST,
        words: &[
            MappedWord {
                hanzi: "鬼",
                pinyin: "guǐ",
                gloss: "ghost",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "幽灵",
                pinyin: "yōu líng",
                gloss: "spirit; ghost",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "鬼魂",
                pinyin: "guǐ hún",
                gloss: "ghost; spirit",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "幽魂",
                pinyin: "yōu hún",
                gloss: "ghost",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:crown",
        icon: IconData::LUCIDE_CROWN,
        words: &[
            MappedWord {
                hanzi: "王冠",
                pinyin: "wáng guān",
                gloss: "crown",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "皇冠",
                pinyin: "huáng guān",
                gloss: "imperial crown",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "国王",
                pinyin: "guó wáng",
                gloss: "king",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "皇帝",
                pinyin: "huáng dì",
                gloss: "emperor",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "王权",
                pinyin: "wáng quán",
                gloss: "royal authority",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:guitar",
        icon: IconData::FONT_AWESOME_SOLID_GUITAR,
        words: &[MappedWord {
            hanzi: "吉他",
            pinyin: "jí tā",
            gloss: "guitar",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:music-2",
        icon: IconData::LUCIDE_MUSIC_2,
        words: &[
            MappedWord {
                hanzi: "音符",
                pinyin: "yīn fú",
                gloss: "musical note",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "乐音",
                pinyin: "yuè yīn",
                gloss: "musical tone",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-praying",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_PRAYING,
        words: &[
            MappedWord {
                hanzi: "祈祷",
                pinyin: "qí dǎo",
                gloss: "pray",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "祷告",
                pinyin: "dǎo gào",
                gloss: "pray",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-falling",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_FALLING,
        words: &[MappedWord {
            hanzi: "跌倒",
            pinyin: "diē dǎo",
            gloss: "fall over",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-drowning",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_DROWNING,
        words: &[MappedWord {
            hanzi: "溺水",
            pinyin: "nì shuǐ",
            gloss: "drowning",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hands-clapping",
        icon: IconData::FONT_AWESOME_SOLID_HANDS_CLAPPING,
        words: &[
            MappedWord {
                hanzi: "鼓掌",
                pinyin: "gǔ zhǎng",
                gloss: "clap",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "拍手",
                pinyin: "pāi shǒu",
                gloss: "clap hands",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:masks-theater",
        icon: IconData::FONT_AWESOME_SOLID_MASKS_THEATER,
        words: &[MappedWord {
            hanzi: "戏剧",
            pinyin: "xì jù",
            gloss: "theatre",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:holly-berry",
        icon: IconData::FONT_AWESOME_SOLID_HOLLY_BERRY,
        words: &[MappedWord {
            hanzi: "冬青",
            pinyin: "dōng qīng",
            gloss: "holly",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:candy-cane",
        icon: IconData::FONT_AWESOME_SOLID_CANDY_CANE,
        words: &[MappedWord {
            hanzi: "糖果",
            pinyin: "táng guǒ",
            gloss: "candy",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hat-wizard",
        icon: IconData::FONT_AWESOME_SOLID_HAT_WIZARD,
        words: &[
            MappedWord {
                hanzi: "魔法师",
                pinyin: "mó fǎ shī",
                gloss: "wizard",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "巫师",
                pinyin: "wū shī",
                gloss: "wizard",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:wand-magic",
        icon: IconData::FONT_AWESOME_SOLID_WAND_MAGIC,
        words: &[
            MappedWord {
                hanzi: "魔杖",
                pinyin: "mó zhàng",
                gloss: "magic wand",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "魔术棒",
                pinyin: "mó shù bàng",
                gloss: "magic wand",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-cane",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_CANE,
        words: &[MappedWord {
            hanzi: "老人",
            pinyin: "lǎo rén",
            gloss: "elderly person",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-shelter",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_SHELTER,
        words: &[MappedWord {
            hanzi: "避难",
            pinyin: "bì nàn",
            gloss: "taking shelter",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-walking-with-cane",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_WALKING_WITH_CANE,
        words: &[MappedWord {
            hanzi: "盲人",
            pinyin: "máng rén",
            gloss: "blind person",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:people-carry-box",
        icon: IconData::FONT_AWESOME_SOLID_PEOPLE_CARRY_BOX,
        words: &[MappedWord {
            hanzi: "搬运",
            pinyin: "bān yùn",
            gloss: "carrying goods",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:people-roof",
        icon: IconData::FONT_AWESOME_SOLID_PEOPLE_ROOF,
        words: &[MappedWord {
            hanzi: "家庭成员",
            pinyin: "jiā tíng chéng yuán",
            gloss: "family members",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:child",
        icon: IconData::FONT_AWESOME_SOLID_CHILD,
        words: &[
            MappedWord {
                hanzi: "小孩",
                pinyin: "xiǎo hái",
                gloss: "child",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "儿童",
                pinyin: "ér tóng",
                gloss: "child",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "孩童",
                pinyin: "hái tóng",
                gloss: "young child",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "小孩子",
                pinyin: "xiǎo hái zi",
                gloss: "little child",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "小朋友",
                pinyin: "xiǎo péng yǒu",
                gloss: "child; friendly way to address a child",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:baby-carriage",
        icon: IconData::FONT_AWESOME_SOLID_BABY_CARRIAGE,
        words: &[MappedWord {
            hanzi: "婴儿车",
            pinyin: "yīng ér chē",
            gloss: "baby carriage",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-military-pointing",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_MILITARY_POINTING,
        words: &[MappedWord {
            hanzi: "指挥官",
            pinyin: "zhǐ huī guān",
            gloss: "commander",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-military-rifle",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_MILITARY_RIFLE,
        words: &[MappedWord {
            hanzi: "士兵",
            pinyin: "shì bīng",
            gloss: "soldier",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-rifle",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_RIFLE,
        words: &[MappedWord {
            hanzi: "步兵",
            pinyin: "bù bīng",
            gloss: "infantry soldier",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:user-secret",
        icon: IconData::FONT_AWESOME_SOLID_USER_SECRET,
        words: &[MappedWord {
            hanzi: "特工",
            pinyin: "tè gōng",
            gloss: "secret agent",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-chalkboard",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_CHALKBOARD,
        words: &[MappedWord {
            hanzi: "演讲",
            pinyin: "yǎn jiǎng",
            gloss: "give a presentation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:people-group",
        icon: IconData::FONT_AWESOME_SOLID_PEOPLE_GROUP,
        words: &[MappedWord {
            hanzi: "人群",
            pinyin: "rén qún",
            gloss: "crowd",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:people-line",
        icon: IconData::FONT_AWESOME_SOLID_PEOPLE_LINE,
        words: &[MappedWord {
            hanzi: "排队",
            pinyin: "pái duì",
            gloss: "queue",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-harassing",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_HARASSING,
        words: &[MappedWord {
            hanzi: "骚扰",
            pinyin: "sāo rǎo",
            gloss: "harass",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-falling-burst",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_FALLING_BURST,
        words: &[MappedWord {
            hanzi: "摔伤",
            pinyin: "shuāi shāng",
            gloss: "injure oneself in a fall",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-walking-arrow-right",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_WALKING_ARROW_RIGHT,
        words: &[MappedWord {
            hanzi: "离开",
            pinyin: "lí kāi",
            gloss: "leave",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-walking-arrow-loop-left",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_WALKING_ARROW_LOOP_LEFT,
        words: &[MappedWord {
            hanzi: "返回",
            pinyin: "fǎn huí",
            gloss: "return",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-walking-dashed-line-arrow-right",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_WALKING_DASHED_LINE_ARROW_RIGHT,
        words: &[MappedWord {
            hanzi: "跨越",
            pinyin: "kuà yuè",
            gloss: "cross over",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:easel",
        icon: IconData::BOOTSTRAP_EASEL,
        words: &[MappedWord {
            hanzi: "画架",
            pinyin: "huà jià",
            gloss: "easel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:music-note-list",
        icon: IconData::BOOTSTRAP_MUSIC_NOTE_LIST,
        words: &[MappedWord {
            hanzi: "歌单",
            pinyin: "gē dān",
            gloss: "playlist",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:vinyl",
        icon: IconData::BOOTSTRAP_VINYL,
        words: &[MappedWord {
            hanzi: "黑胶唱片",
            pinyin: "hēi jiāo chàng piàn",
            gloss: "vinyl record",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cassette",
        icon: IconData::BOOTSTRAP_CASSETTE,
        words: &[MappedWord {
            hanzi: "磁带",
            pinyin: "cí dài",
            gloss: "cassette tape",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:boombox",
        icon: IconData::BOOTSTRAP_BOOMBOX,
        words: &[MappedWord {
            hanzi: "收录机",
            pinyin: "shōu lù jī",
            gloss: "boombox",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:controller",
        icon: IconData::BOOTSTRAP_CONTROLLER,
        words: &[MappedWord {
            hanzi: "游戏手柄",
            pinyin: "yóu xì shǒu bǐng",
            gloss: "game controller",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:balloon",
        icon: IconData::BOOTSTRAP_BALLOON,
        words: &[MappedWord {
            hanzi: "气球",
            pinyin: "qì qiú",
            gloss: "balloon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:paintbrush",
        icon: IconData::LUCIDE_PAINTBRUSH,
        words: &[MappedWord {
            hanzi: "画刷",
            pinyin: "huà shuā",
            gloss: "paintbrush",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:party-popper",
        icon: IconData::LUCIDE_PARTY_POPPER,
        words: &[MappedWord {
            hanzi: "庆祝",
            pinyin: "qìng zhù",
            gloss: "celebrate",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:panorama",
        icon: IconData::FONT_AWESOME_SOLID_PANORAMA,
        words: &[MappedWord {
            hanzi: "全景",
            pinyin: "quán jǐng",
            gloss: "panoramic view",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:award",
        icon: IconData::LUCIDE_AWARD,
        words: &[MappedWord {
            hanzi: "嘉奖",
            pinyin: "jiā jiǎng",
            gloss: "commendation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-mini-solid:paper-airplane",
        icon: IconData::HEROICONS_MINI_SOLID_PAPER_AIRPLANE,
        words: &[MappedWord {
            hanzi: "纸飞机",
            pinyin: "zhǐ fēi jī",
            gloss: "paper aeroplane",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:sign-in-16",
        icon: IconData::OCTICONS_SIGN_IN_16,
        words: &[MappedWord {
            hanzi: "签到",
            pinyin: "qiān dào",
            gloss: "sign in",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chess-rook",
        icon: IconData::FONT_AWESOME_SOLID_CHESS_ROOK,
        words: &[MappedWord {
            hanzi: "城堡",
            pinyin: "chéng bǎo",
            gloss: "chess rook",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:dice-d-20",
        icon: IconData::FONT_AWESOME_SOLID_DICE_D_20,
        words: &[MappedWord {
            hanzi: "二十面体",
            pinyin: "èr shí miàn tǐ",
            gloss: "twenty-sided die",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chess-pawn",
        icon: IconData::FONT_AWESOME_SOLID_CHESS_PAWN,
        words: &[MappedWord {
            hanzi: "兵卒",
            pinyin: "bīng zú",
            gloss: "pawn",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:dices",
        icon: IconData::LUCIDE_DICES,
        words: &[MappedWord {
            hanzi: "掷骰子",
            pinyin: "zhì tóu zi",
            gloss: "roll dice",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:child-reaching",
        icon: IconData::FONT_AWESOME_SOLID_CHILD_REACHING,
        words: &[
            MappedWord {
                hanzi: "伸展",
                pinyin: "shēn zhǎn",
                gloss: "stretch out",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "伸懒腰",
                pinyin: "shēn lǎn yāo",
                gloss: "stretch the body after resting",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "伸",
                pinyin: "shēn",
                gloss: "extend or stretch",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:suit-club",
        icon: IconData::BOOTSTRAP_SUIT_CLUB,
        words: &[MappedWord {
            hanzi: "梅花",
            pinyin: "méi huā",
            gloss: "clubs suit in playing cards",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:suit-spade",
        icon: IconData::BOOTSTRAP_SUIT_SPADE,
        words: &[MappedWord {
            hanzi: "黑桃",
            pinyin: "hēi táo",
            gloss: "spades suit in playing cards",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:paint-bucket",
        icon: IconData::BOOTSTRAP_PAINT_BUCKET,
        words: &[
            MappedWord {
                hanzi: "油漆",
                pinyin: "yóu qī",
                gloss: "paint",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "涂料",
                pinyin: "tú liào",
                gloss: "paint or coating material",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "漆",
                pinyin: "qī",
                gloss: "paint or lacquer",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:id-card",
        icon: IconData::FONT_AWESOME_SOLID_ID_CARD,
        words: &[
            MappedWord {
                hanzi: "身份证",
                pinyin: "shēn fèn zhèng",
                gloss: "identity card",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "证件",
                pinyin: "zhèng jiàn",
                gloss: "identification document",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hot-tub-person",
        icon: IconData::FONT_AWESOME_SOLID_HOT_TUB_PERSON,
        words: &[MappedWord {
            hanzi: "泡温泉",
            pinyin: "pào wēn quán",
            gloss: "bathe in a hot spring",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:image-portrait",
        icon: IconData::FONT_AWESOME_SOLID_IMAGE_PORTRAIT,
        words: &[MappedWord {
            hanzi: "肖像",
            pinyin: "xiào xiàng",
            gloss: "portrait",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:brush",
        icon: IconData::FONT_AWESOME_SOLID_BRUSH,
        words: &[MappedWord {
            hanzi: "画笔",
            pinyin: "huà bǐ",
            gloss: "paintbrush",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:camera",
        icon: IconData::FONT_AWESOME_SOLID_CAMERA,
        words: &[MappedWord {
            hanzi: "相机",
            pinyin: "xiàng jī",
            gloss: "camera",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:clapperboard",
        icon: IconData::FONT_AWESOME_SOLID_CLAPPERBOARD,
        words: &[MappedWord {
            hanzi: "场记板",
            pinyin: "chǎng jì bǎn",
            gloss: "clapperboard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:crown",
        icon: IconData::FONT_AWESOME_SOLID_CROWN,
        words: &[MappedWord {
            hanzi: "王冠",
            pinyin: "wáng guān",
            gloss: "crown",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:film",
        icon: IconData::FONT_AWESOME_SOLID_FILM,
        words: &[MappedWord {
            hanzi: "胶片",
            pinyin: "jiāo piàn",
            gloss: "film (photographic)",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:gamepad",
        icon: IconData::FONT_AWESOME_SOLID_GAMEPAD,
        words: &[MappedWord {
            hanzi: "游戏",
            pinyin: "yóu xì",
            gloss: "game",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:gift",
        icon: IconData::FONT_AWESOME_SOLID_GIFT,
        words: &[MappedWord {
            hanzi: "礼物",
            pinyin: "lǐ wù",
            gloss: "gift; present",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:paintbrush",
        icon: IconData::FONT_AWESOME_SOLID_PAINTBRUSH,
        words: &[MappedWord {
            hanzi: "画刷",
            pinyin: "huà shuā",
            gloss: "paintbrush",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:trophy",
        icon: IconData::FONT_AWESOME_SOLID_TROPHY,
        words: &[MappedWord {
            hanzi: "奖杯",
            pinyin: "jiǎng bēi",
            gloss: "trophy",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:hand-metal",
        icon: IconData::LUCIDE_HAND_METAL,
        words: &[MappedWord {
            hanzi: "摇滚乐",
            pinyin: "yáo gǔn yuè",
            gloss: "rock music",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chess-board",
        icon: IconData::FONT_AWESOME_SOLID_CHESS_BOARD,
        words: &[MappedWord {
            hanzi: "棋盘",
            pinyin: "qí pán",
            gloss: "chessboard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hands-praying",
        icon: IconData::FONT_AWESOME_SOLID_HANDS_PRAYING,
        words: &[MappedWord {
            hanzi: "祈祷",
            pinyin: "qí dǎo",
            gloss: "praying",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:paper-plane",
        icon: IconData::FONT_AWESOME_SOLID_PAPER_PLANE,
        words: &[MappedWord {
            hanzi: "纸飞机",
            pinyin: "zhǐ fēi jī",
            gloss: "paper airplane",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:puzzle-piece",
        icon: IconData::FONT_AWESOME_SOLID_PUZZLE_PIECE,
        words: &[MappedWord {
            hanzi: "拼图",
            pinyin: "pīn tú",
            gloss: "jigsaw puzzle",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:brush",
        icon: IconData::BOOTSTRAP_BRUSH,
        words: &[MappedWord {
            hanzi: "画笔",
            pinyin: "huà bǐ",
            gloss: "paintbrush",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:camera",
        icon: IconData::BOOTSTRAP_CAMERA,
        words: &[MappedWord {
            hanzi: "相机",
            pinyin: "xiàng jī",
            gloss: "camera",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:film",
        icon: IconData::BOOTSTRAP_FILM,
        words: &[MappedWord {
            hanzi: "胶片",
            pinyin: "jiāo piàn",
            gloss: "film (photographic)",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:flag",
        icon: IconData::BOOTSTRAP_FLAG,
        words: &[MappedWord {
            hanzi: "旗帜",
            pinyin: "qí zhì",
            gloss: "flag; banner",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:trophy",
        icon: IconData::BOOTSTRAP_TROPHY,
        words: &[MappedWord {
            hanzi: "奖杯",
            pinyin: "jiǎng bēi",
            gloss: "trophy",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:ghost",
        icon: IconData::LUCIDE_GHOST,
        words: &[MappedWord {
            hanzi: "幽灵",
            pinyin: "yōu líng",
            gloss: "spirit; ghost",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:paint-bucket",
        icon: IconData::LUCIDE_PAINT_BUCKET,
        words: &[MappedWord {
            hanzi: "油漆",
            pinyin: "yóu qī",
            gloss: "paint",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:music",
        icon: IconData::FONT_AWESOME_SOLID_MUSIC,
        words: &[MappedWord {
            hanzi: "音乐",
            pinyin: "yīn yuè",
            gloss: "music",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-digging",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_DIGGING,
        words: &[MappedWord {
            hanzi: "挖掘",
            pinyin: "wā jué",
            gloss: "dig",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-peace",
        icon: IconData::FONT_AWESOME_SOLID_HAND_PEACE,
        words: &[MappedWord {
            hanzi: "胜利",
            pinyin: "shèng lì",
            gloss: "victory",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cake-candles",
        icon: IconData::FONT_AWESOME_SOLID_CAKE_CANDLES,
        words: &[MappedWord {
            hanzi: "生日",
            pinyin: "shēng rì",
            gloss: "birthday",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hands-holding",
        icon: IconData::FONT_AWESOME_SOLID_HANDS_HOLDING,
        words: &[MappedWord {
            hanzi: "捧",
            pinyin: "pěng",
            gloss: "hold in cupped hands",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-holding-hand",
        icon: IconData::FONT_AWESOME_SOLID_HAND_HOLDING_HAND,
        words: &[MappedWord {
            hanzi: "援助",
            pinyin: "yuán zhù",
            gloss: "assist",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:record-vinyl",
        icon: IconData::FONT_AWESOME_SOLID_RECORD_VINYL,
        words: &[MappedWord {
            hanzi: "唱片",
            pinyin: "chàng piàn",
            gloss: "record",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:music-note-beamed",
        icon: IconData::BOOTSTRAP_MUSIC_NOTE_BEAMED,
        words: &[MappedWord {
            hanzi: "音符",
            pinyin: "yīn fú",
            gloss: "musical notes",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:hand-raised",
        icon: IconData::HEROICONS_OUTLINE_HAND_RAISED,
        words: &[MappedWord {
            hanzi: "举手",
            pinyin: "jǔ shǒu",
            gloss: "raise a hand",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:puzzle-piece",
        icon: IconData::HEROICONS_OUTLINE_PUZZLE_PIECE,
        words: &[MappedWord {
            hanzi: "拼图",
            pinyin: "pīn tú",
            gloss: "jigsaw puzzle",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:handshake-simple",
        icon: IconData::FONT_AWESOME_SOLID_HANDSHAKE_SIMPLE,
        words: &[MappedWord {
            hanzi: "握手",
            pinyin: "wò shǒu",
            gloss: "handshake",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:clipboard-check",
        icon: IconData::LUCIDE_CLIPBOARD_CHECK,
        words: &[MappedWord {
            hanzi: "核对",
            pinyin: "hé duì",
            gloss: "check off",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:music-4",
        icon: IconData::LUCIDE_MUSIC_4,
        words: &[MappedWord {
            hanzi: "音符",
            pinyin: "yīn fú",
            gloss: "musical note",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-holding",
        icon: IconData::FONT_AWESOME_SOLID_HAND_HOLDING,
        words: &[MappedWord {
            hanzi: "托举",
            pinyin: "tuō jǔ",
            gloss: "hold up; support",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:dice",
        icon: IconData::FONT_AWESOME_SOLID_DICE,
        words: &[MappedWord {
            hanzi: "骰子",
            pinyin: "tóu zi",
            gloss: "dice",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:hand-raised",
        icon: IconData::HEROICONS_SOLID_HAND_RAISED,
        words: &[MappedWord {
            hanzi: "举手",
            pinyin: "jǔ shǒu",
            gloss: "raise a hand",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:musical-note",
        icon: IconData::HEROICONS_SOLID_MUSICAL_NOTE,
        words: &[MappedWord {
            hanzi: "音符",
            pinyin: "yīn fú",
            gloss: "musical note",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:musical-note",
        icon: IconData::HEROICONS_OUTLINE_MUSICAL_NOTE,
        words: &[MappedWord {
            hanzi: "音符",
            pinyin: "yīn fú",
            gloss: "musical note",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:paper-airplane",
        icon: IconData::HEROICONS_OUTLINE_PAPER_AIRPLANE,
        words: &[MappedWord {
            hanzi: "纸飞机",
            pinyin: "zhǐ fēi jī",
            gloss: "paper airplane",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-chimney-user",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_CHIMNEY_USER,
        words: &[MappedWord {
            hanzi: "居家",
            pinyin: "jū jiā",
            gloss: "stay at home",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:id-badge-16",
        icon: IconData::OCTICONS_ID_BADGE_16,
        words: &[MappedWord {
            hanzi: "证件",
            pinyin: "zhèng jiàn",
            gloss: "identity badge",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:crosshairs",
        icon: IconData::FONT_AWESOME_SOLID_CROSSHAIRS,
        words: &[MappedWord {
            hanzi: "瞄准",
            pinyin: "miáo zhǔn",
            gloss: "aim",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:paper-airplane-24",
        icon: IconData::OCTICONS_PAPER_AIRPLANE_24,
        words: &[MappedWord {
            hanzi: "纸飞机",
            pinyin: "zhǐ fēi jī",
            gloss: "paper airplane",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:crop-simple",
        icon: IconData::FONT_AWESOME_SOLID_CROP_SIMPLE,
        words: &[MappedWord {
            hanzi: "裁剪",
            pinyin: "cái jiǎn",
            gloss: "crop",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:tasklist-24",
        icon: IconData::OCTICONS_TASKLIST_24,
        words: &[MappedWord {
            hanzi: "任务",
            pinyin: "rèn wu",
            gloss: "task",
            kind: AssociationKind::Conceptual,
        }],
    },
];
