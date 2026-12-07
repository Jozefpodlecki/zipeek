use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:clock",
        icon: IconData::LUCIDE_CLOCK,
        words: &[
            MappedWord {
                hanzi: "时间",
                pinyin: "shí jiān",
                gloss: "time",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "小时",
                pinyin: "xiǎo shí",
                gloss: "hour",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "钟",
                pinyin: "zhōng",
                gloss: "clock; bell",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一时",
                pinyin: "yī shí",
                gloss: "for a moment; temporarily",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一度",
                pinyin: "yī dù",
                gloss: "once; at one time",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不久",
                pinyin: "bù jiǔ",
                gloss: "soon; not long",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上次",
                pinyin: "shàng cì",
                gloss: "last time",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下次",
                pinyin: "xià cì",
                gloss: "next time",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上周",
                pinyin: "shàng zhōu",
                gloss: "last week",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下周",
                pinyin: "xià zhōu",
                gloss: "next week",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下午",
                pinyin: "xià wǔ",
                gloss: "afternoon",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上午",
                pinyin: "shàng wǔ",
                gloss: "morning",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "钟表",
                pinyin: "zhōng biǎo",
                gloss: "clock or timepiece",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:repeat",
        icon: IconData::LUCIDE_REPEAT,
        words: &[
            MappedWord {
                hanzi: "重复",
                pinyin: "chóng fù",
                gloss: "repeat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一再",
                pinyin: "yī zài",
                gloss: "repeatedly",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一贯",
                pinyin: "yī guàn",
                gloss: "consistently",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:history",
        icon: IconData::LUCIDE_HISTORY,
        words: &[
            MappedWord {
                hanzi: "历史",
                pinyin: "lì shǐ",
                gloss: "history",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "上次",
                pinyin: "shàng cì",
                gloss: "last time",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上周",
                pinyin: "shàng zhōu",
                gloss: "last week",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一向",
                pinyin: "yī xiàng",
                gloss: "all along; always",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:alarm-clock",
        icon: IconData::LUCIDE_ALARM_CLOCK,
        words: &[
            MappedWord {
                hanzi: "闹钟",
                pinyin: "nào zhōng",
                gloss: "alarm clock",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "叫醒",
                pinyin: "jiào xǐng",
                gloss: "wake someone up",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "闹铃",
                pinyin: "nào líng",
                gloss: "alarm bell",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:calendar",
        icon: IconData::LUCIDE_CALENDAR,
        words: &[
            MappedWord {
                hanzi: "日历",
                pinyin: "rì lì",
                gloss: "calendar",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "日期",
                pinyin: "rì qī",
                gloss: "date",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "日程",
                pinyin: "rì chéng",
                gloss: "schedule",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "月份",
                pinyin: "yuè fèn",
                gloss: "month",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "日程表",
                pinyin: "rì chéng biǎo",
                gloss: "schedule",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "年历",
                pinyin: "nián lì",
                gloss: "yearly calendar",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "公历",
                pinyin: "gōng lì",
                gloss: "Gregorian calendar",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "农历",
                pinyin: "nóng lì",
                gloss: "traditional Chinese calendar",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "年月",
                pinyin: "nián yuè",
                gloss: "year and month",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:hourglass",
        icon: IconData::LUCIDE_HOURGLASS,
        words: &[
            MappedWord {
                hanzi: "沙漏",
                pinyin: "shā lòu",
                gloss: "hourglass",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "流逝",
                pinyin: "liú shì",
                gloss: "pass (of time)",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "耗时",
                pinyin: "hào shí",
                gloss: "take time",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:timer",
        icon: IconData::LUCIDE_TIMER,
        words: &[
            MappedWord {
                hanzi: "计时器",
                pinyin: "jì shí qì",
                gloss: "timer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "计时",
                pinyin: "jì shí",
                gloss: "measure time",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "倒计时",
                pinyin: "dào jì shí",
                gloss: "countdown",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:timeline",
        icon: IconData::FONT_AWESOME_SOLID_TIMELINE,
        words: &[MappedWord {
            hanzi: "时间轴",
            pinyin: "shí jiān zhóu",
            gloss: "timeline",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hourglass",
        icon: IconData::FONT_AWESOME_SOLID_HOURGLASS,
        words: &[MappedWord {
            hanzi: "沙漏",
            pinyin: "shā lòu",
            gloss: "hourglass",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:clock-1",
        icon: IconData::LUCIDE_CLOCK_1,
        words: &[MappedWord {
            hanzi: "一点",
            pinyin: "yī diǎn",
            gloss: "one o’clock",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:moon-stars",
        icon: IconData::BOOTSTRAP_MOON_STARS,
        words: &[MappedWord {
            hanzi: "夜晚",
            pinyin: "yè wǎn",
            gloss: "night",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:hourglass-24",
        icon: IconData::OCTICONS_HOURGLASS_24,
        words: &[MappedWord {
            hanzi: "沙漏",
            pinyin: "shā lòu",
            gloss: "hourglass",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:stopwatch-24",
        icon: IconData::OCTICONS_STOPWATCH_24,
        words: &[MappedWord {
            hanzi: "秒表",
            pinyin: "miǎo biǎo",
            gloss: "stopwatch",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:calendar-week",
        icon: IconData::FONT_AWESOME_SOLID_CALENDAR_WEEK,
        words: &[MappedWord {
            hanzi: "星期",
            pinyin: "xīng qī",
            gloss: "week",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:calendar-day",
        icon: IconData::FONT_AWESOME_SOLID_CALENDAR_DAY,
        words: &[MappedWord {
            hanzi: "日期",
            pinyin: "rì qī",
            gloss: "date",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:hourglass-split",
        icon: IconData::BOOTSTRAP_HOURGLASS_SPLIT,
        words: &[MappedWord {
            hanzi: "沙漏",
            pinyin: "shā lòu",
            gloss: "hourglass",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:stopwatch-16",
        icon: IconData::OCTICONS_STOPWATCH_16,
        words: &[MappedWord {
            hanzi: "秒表",
            pinyin: "miǎo biǎo",
            gloss: "stopwatch",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:calendar-days",
        icon: IconData::HEROICONS_OUTLINE_CALENDAR_DAYS,
        words: &[MappedWord {
            hanzi: "日历",
            pinyin: "rì lì",
            gloss: "calendar",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:calendar-days",
        icon: IconData::LUCIDE_CALENDAR_DAYS,
        words: &[MappedWord {
            hanzi: "日历",
            pinyin: "rì lì",
            gloss: "calendar",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:calendar-heart",
        icon: IconData::LUCIDE_CALENDAR_HEART,
        words: &[MappedWord {
            hanzi: "纪念日",
            pinyin: "jì niàn rì",
            gloss: "commemoration day",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:clock-rotate-left",
        icon: IconData::FONT_AWESOME_SOLID_CLOCK_ROTATE_LEFT,
        words: &[MappedWord {
            hanzi: "历史",
            pinyin: "lì shǐ",
            gloss: "history",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:calendar-2-month",
        icon: IconData::BOOTSTRAP_CALENDAR_2_MONTH,
        words: &[MappedWord {
            hanzi: "月份",
            pinyin: "yuè fèn",
            gloss: "month",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:calendar-month",
        icon: IconData::BOOTSTRAP_CALENDAR_MONTH,
        words: &[MappedWord {
            hanzi: "月份",
            pinyin: "yuè fèn",
            gloss: "month",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:alarm-plus",
        icon: IconData::LUCIDE_ALARM_PLUS,
        words: &[MappedWord {
            hanzi: "定时",
            pinyin: "dìng shí",
            gloss: "set a time for an alarm",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:calendar-check",
        icon: IconData::LUCIDE_CALENDAR_CHECK,
        words: &[MappedWord {
            hanzi: "预约",
            pinyin: "yù yuē",
            gloss: "appointment",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:calendar-x",
        icon: IconData::LUCIDE_CALENDAR_X,
        words: &[MappedWord {
            hanzi: "取消",
            pinyin: "qǔ xiāo",
            gloss: "cancel scheduled event",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:alarm-check",
        icon: IconData::LUCIDE_ALARM_CHECK,
        words: &[MappedWord {
            hanzi: "定时",
            pinyin: "dìng shí",
            gloss: "set a timer",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:calendar-plus",
        icon: IconData::LUCIDE_CALENDAR_PLUS,
        words: &[MappedWord {
            hanzi: "日程",
            pinyin: "rì chéng",
            gloss: "schedule",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:clock",
        icon: IconData::BOOTSTRAP_CLOCK,
        words: &[MappedWord {
            hanzi: "时钟",
            pinyin: "shí zhōng",
            gloss: "clock",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:calendar-days",
        icon: IconData::FONT_AWESOME_SOLID_CALENDAR_DAYS,
        words: &[MappedWord {
            hanzi: "日历",
            pinyin: "rì lì",
            gloss: "calendar",
            kind: AssociationKind::Direct,
        }],
    },
];
