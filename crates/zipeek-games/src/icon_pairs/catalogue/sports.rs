use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "font-awesome-solid:basketball",
        icon: IconData::FONT_AWESOME_SOLID_BASKETBALL,
        words: &[
            MappedWord {
                hanzi: "篮球",
                pinyin: "lán qiú",
                gloss: "basketball",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "投篮",
                pinyin: "tóu lán",
                gloss: "shoot a basketball",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "扣篮",
                pinyin: "kòu lán",
                gloss: "slam dunk",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "篮板",
                pinyin: "lán bǎn",
                gloss: "backboard; rebound",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:futbol",
        icon: IconData::FONT_AWESOME_SOLID_FUTBOL,
        words: &[
            MappedWord {
                hanzi: "足球",
                pinyin: "zú qiú",
                gloss: "football; soccer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "踢球",
                pinyin: "tī qiú",
                gloss: "kick a ball; play football",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "进球",
                pinyin: "jìn qiú",
                gloss: "score a goal",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "射门",
                pinyin: "shè mén",
                gloss: "shoot at goal",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:football",
        icon: IconData::FONT_AWESOME_SOLID_FOOTBALL,
        words: &[
            MappedWord {
                hanzi: "橄榄球",
                pinyin: "gǎn lǎn qiú",
                gloss: "rugby or American football",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "美式足球",
                pinyin: "měi shì zú qiú",
                gloss: "American football",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-swimming",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_SWIMMING,
        words: &[
            MappedWord {
                hanzi: "游泳",
                pinyin: "yóu yǒng",
                gloss: "swim",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "泳池",
                pinyin: "yǒng chí",
                gloss: "swimming pool",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "潜水",
                pinyin: "qián shuǐ",
                gloss: "dive underwater",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "泳衣",
                pinyin: "yǒng yī",
                gloss: "swimsuit",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-running",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_RUNNING,
        words: &[
            MappedWord {
                hanzi: "跑步",
                pinyin: "pǎo bù",
                gloss: "run; jog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "赛跑",
                pinyin: "sài pǎo",
                gloss: "running race",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "慢跑",
                pinyin: "màn pǎo",
                gloss: "jog",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "短跑",
                pinyin: "duǎn pǎo",
                gloss: "sprint",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "马拉松",
                pinyin: "mǎ lā sōng",
                gloss: "marathon",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-skating",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_SKATING,
        words: &[
            MappedWord {
                hanzi: "滑冰",
                pinyin: "huá bīng",
                gloss: "ice skate",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "溜冰",
                pinyin: "liū bīng",
                gloss: "ice skating",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "冰鞋",
                pinyin: "bīng xié",
                gloss: "ice skates",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-skiing",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_SKIING,
        words: &[
            MappedWord {
                hanzi: "滑雪",
                pinyin: "huá xuě",
                gloss: "ski",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "雪杖",
                pinyin: "xuě zhàng",
                gloss: "ski pole",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "滑雪板",
                pinyin: "huá xuě bǎn",
                gloss: "ski; skis",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-snowboarding",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_SNOWBOARDING,
        words: &[
            MappedWord {
                hanzi: "单板滑雪",
                pinyin: "dān bǎn huá xuě",
                gloss: "snowboarding",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "单板",
                pinyin: "dān bǎn",
                gloss: "snowboard; single board",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:dumbbell",
        icon: IconData::FONT_AWESOME_SOLID_DUMBBELL,
        words: &[
            MappedWord {
                hanzi: "哑铃",
                pinyin: "yǎ líng",
                gloss: "dumbbell",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "健身",
                pinyin: "jiàn shēn",
                gloss: "work out; fitness",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "举重",
                pinyin: "jǔ zhòng",
                gloss: "weightlifting",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "力量训练",
                pinyin: "lì liàng xùn liàn",
                gloss: "strength training",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hockey-puck",
        icon: IconData::FONT_AWESOME_SOLID_HOCKEY_PUCK,
        words: &[MappedWord {
            hanzi: "冰球",
            pinyin: "bīng qiú",
            gloss: "ice hockey; puck",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:medal",
        icon: IconData::LUCIDE_MEDAL,
        words: &[
            MappedWord {
                hanzi: "奖牌",
                pinyin: "jiǎng pái",
                gloss: "medal",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "勋章",
                pinyin: "xūn zhāng",
                gloss: "decoration; medal",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "金牌",
                pinyin: "jīn pái",
                gloss: "gold medal",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "银牌",
                pinyin: "yín pái",
                gloss: "silver medal",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "铜牌",
                pinyin: "tóng pái",
                gloss: "bronze medal",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:water-ladder",
        icon: IconData::FONT_AWESOME_SOLID_WATER_LADDER,
        words: &[MappedWord {
            hanzi: "游泳池",
            pinyin: "yóu yǒng chí",
            gloss: "swimming pool",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:baseball",
        icon: IconData::FONT_AWESOME_SOLID_BASEBALL,
        words: &[MappedWord {
            hanzi: "棒球",
            pinyin: "bàng qiú",
            gloss: "baseball",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:table-tennis-paddle-ball",
        icon: IconData::FONT_AWESOME_SOLID_TABLE_TENNIS_PADDLE_BALL,
        words: &[
            MappedWord {
                hanzi: "乒乓球",
                pinyin: "pīng pāng qiú",
                gloss: "table tennis",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "球拍",
                pinyin: "qiú pāi",
                gloss: "racket; paddle",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:volleyball",
        icon: IconData::FONT_AWESOME_SOLID_VOLLEYBALL,
        words: &[MappedWord {
            hanzi: "排球",
            pinyin: "pái qiú",
            gloss: "volleyball",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bowling-ball",
        icon: IconData::FONT_AWESOME_SOLID_BOWLING_BALL,
        words: &[MappedWord {
            hanzi: "保龄球",
            pinyin: "bǎo líng qiú",
            gloss: "bowling ball",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:golf-ball-tee",
        icon: IconData::FONT_AWESOME_SOLID_GOLF_BALL_TEE,
        words: &[MappedWord {
            hanzi: "高尔夫球",
            pinyin: "gāo ěr fū qiú",
            gloss: "golf ball",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-hiking",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_HIKING,
        words: &[MappedWord {
            hanzi: "徒步旅行",
            pinyin: "tú bù lǚ xíng",
            gloss: "hiking",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:stopwatch",
        icon: IconData::FONT_AWESOME_SOLID_STOPWATCH,
        words: &[MappedWord {
            hanzi: "秒表",
            pinyin: "miǎo biǎo",
            gloss: "stopwatch",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:flag-checkered",
        icon: IconData::FONT_AWESOME_SOLID_FLAG_CHECKERED,
        words: &[MappedWord {
            hanzi: "终点",
            pinyin: "zhōng diǎn",
            gloss: "finish line",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chess-queen",
        icon: IconData::FONT_AWESOME_SOLID_CHESS_QUEEN,
        words: &[MappedWord {
            hanzi: "王后",
            pinyin: "wáng hòu",
            gloss: "chess queen",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chess-knight",
        icon: IconData::FONT_AWESOME_SOLID_CHESS_KNIGHT,
        words: &[MappedWord {
            hanzi: "骑士",
            pinyin: "qí shì",
            gloss: "chess knight",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ranking-star",
        icon: IconData::FONT_AWESOME_SOLID_RANKING_STAR,
        words: &[MappedWord {
            hanzi: "排名",
            pinyin: "pái míng",
            gloss: "ranking",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chess",
        icon: IconData::FONT_AWESOME_SOLID_CHESS,
        words: &[MappedWord {
            hanzi: "西洋棋",
            pinyin: "xī yáng qí",
            gloss: "chess",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:medal",
        icon: IconData::FONT_AWESOME_SOLID_MEDAL,
        words: &[MappedWord {
            hanzi: "奖牌",
            pinyin: "jiǎng pái",
            gloss: "medal",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:stopwatch",
        icon: IconData::BOOTSTRAP_STOPWATCH,
        words: &[MappedWord {
            hanzi: "秒表",
            pinyin: "miǎo biǎo",
            gloss: "stopwatch",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:baseball-bat-ball",
        icon: IconData::FONT_AWESOME_SOLID_BASEBALL_BAT_BALL,
        words: &[MappedWord {
            hanzi: "棒球",
            pinyin: "bàng qiú",
            gloss: "baseball",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-biking",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_BIKING,
        words: &[MappedWord {
            hanzi: "骑车",
            pinyin: "qí chē",
            gloss: "cycling",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-skiing-nordic",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_SKIING_NORDIC,
        words: &[MappedWord {
            hanzi: "滑雪",
            pinyin: "huá xuě",
            gloss: "skiing",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:trophy",
        icon: IconData::HEROICONS_OUTLINE_TROPHY,
        words: &[MappedWord {
            hanzi: "奖杯",
            pinyin: "jiǎng bēi",
            gloss: "trophy",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bullseye",
        icon: IconData::FONT_AWESOME_SOLID_BULLSEYE,
        words: &[MappedWord {
            hanzi: "靶心",
            pinyin: "bǎ xīn",
            gloss: "center of a target",
            kind: AssociationKind::Direct,
        }],
    },
];
