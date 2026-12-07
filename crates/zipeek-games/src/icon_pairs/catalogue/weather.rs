use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:sun",
        icon: IconData::LUCIDE_SUN,
        words: &[
            MappedWord {
                hanzi: "太阳",
                pinyin: "tài yáng",
                gloss: "sun",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "晴天",
                pinyin: "qíng tiān",
                gloss: "sunny day",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上午",
                pinyin: "shàng wǔ",
                gloss: "morning",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一早",
                pinyin: "yī zǎo",
                gloss: "early in the morning",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "暖",
                pinyin: "nuǎn",
                gloss: "warm",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "日光",
                pinyin: "rì guāng",
                gloss: "sunlight",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "阳光",
                pinyin: "yáng guāng",
                gloss: "sunlight",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:moon",
        icon: IconData::LUCIDE_MOON,
        words: &[
            MappedWord {
                hanzi: "月亮",
                pinyin: "yuè liang",
                gloss: "moon",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "晚上",
                pinyin: "wǎn shang",
                gloss: "evening; night",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "月",
                pinyin: "yuè",
                gloss: "moon",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "月色",
                pinyin: "yuè sè",
                gloss: "moonlight",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cloud",
        icon: IconData::LUCIDE_CLOUD,
        words: &[
            MappedWord {
                hanzi: "云",
                pinyin: "yún",
                gloss: "cloud",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "天气",
                pinyin: "tiān qì",
                gloss: "weather",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "阴天",
                pinyin: "yīn tiān",
                gloss: "overcast day",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下雨",
                pinyin: "xià yǔ",
                gloss: "rain",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下雪",
                pinyin: "xià xuě",
                gloss: "snow",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上空",
                pinyin: "shàng kōng",
                gloss: "airspace; sky above",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cloud-rain",
        icon: IconData::LUCIDE_CLOUD_RAIN,
        words: &[
            MappedWord {
                hanzi: "雨",
                pinyin: "yǔ",
                gloss: "rain",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "降雨",
                pinyin: "jiàng yǔ",
                gloss: "rainfall",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "雨水",
                pinyin: "yǔ shuǐ",
                gloss: "rainwater",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "雨天",
                pinyin: "yǔ tiān",
                gloss: "rainy day",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "暴雨",
                pinyin: "bào yǔ",
                gloss: "torrential rain",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "阵雨",
                pinyin: "zhèn yǔ",
                gloss: "rain shower",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "小雨",
                pinyin: "xiǎo yǔ",
                gloss: "light rain",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "大雨",
                pinyin: "dà yǔ",
                gloss: "heavy rain",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "雨滴",
                pinyin: "yǔ dī",
                gloss: "raindrop",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "雨点",
                pinyin: "yǔ diǎn",
                gloss: "drops of rain",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "淋雨",
                pinyin: "lín yǔ",
                gloss: "get caught in the rain",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "雨势",
                pinyin: "yǔ shì",
                gloss: "intensity of rainfall",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cloud-snow",
        icon: IconData::LUCIDE_CLOUD_SNOW,
        words: &[
            MappedWord {
                hanzi: "雪",
                pinyin: "xuě",
                gloss: "snow",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "降雪",
                pinyin: "jiàng xuě",
                gloss: "snowfall",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "雪花",
                pinyin: "xuě huā",
                gloss: "snowflake",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "积雪",
                pinyin: "jī xuě",
                gloss: "accumulated snow",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "暴雪",
                pinyin: "bào xuě",
                gloss: "snowstorm",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "白雪",
                pinyin: "bái xuě",
                gloss: "white snow",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "飘雪",
                pinyin: "piāo xuě",
                gloss: "falling snow",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cloud-fog",
        icon: IconData::LUCIDE_CLOUD_FOG,
        words: &[
            MappedWord {
                hanzi: "雾",
                pinyin: "wù",
                gloss: "fog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "大雾",
                pinyin: "dà wù",
                gloss: "dense fog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "雾气",
                pinyin: "wù qì",
                gloss: "mist; fog",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "浓雾",
                pinyin: "nóng wù",
                gloss: "dense fog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "迷雾",
                pinyin: "mí wù",
                gloss: "dense mist",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cloud-hail",
        icon: IconData::LUCIDE_CLOUD_HAIL,
        words: &[
            MappedWord {
                hanzi: "冰雹",
                pinyin: "bīng báo",
                gloss: "hail",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "雹",
                pinyin: "báo",
                gloss: "hail",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cloud-lightning",
        icon: IconData::LUCIDE_CLOUD_LIGHTNING,
        words: &[
            MappedWord {
                hanzi: "雷雨",
                pinyin: "léi yǔ",
                gloss: "thunderstorm",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "雷电",
                pinyin: "léi diàn",
                gloss: "thunder and lightning",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "打雷",
                pinyin: "dǎ léi",
                gloss: "thunder",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:wind",
        icon: IconData::LUCIDE_WIND,
        words: &[
            MappedWord {
                hanzi: "风",
                pinyin: "fēng",
                gloss: "wind",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "刮风",
                pinyin: "guā fēng",
                gloss: "the wind blows",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "微风",
                pinyin: "wēi fēng",
                gloss: "breeze",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "风力",
                pinyin: "fēng lì",
                gloss: "wind force",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "强风",
                pinyin: "qiáng fēng",
                gloss: "strong wind",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "海风",
                pinyin: "hǎi fēng",
                gloss: "sea breeze",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "气流",
                pinyin: "qì liú",
                gloss: "flow of air",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "空气",
                pinyin: "kōng qì",
                gloss: "air",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "阵风",
                pinyin: "zhèn fēng",
                gloss: "gust of wind",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "劲风",
                pinyin: "jìng fēng",
                gloss: "strong wind",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:tornado",
        icon: IconData::LUCIDE_TORNADO,
        words: &[
            MappedWord {
                hanzi: "龙卷风",
                pinyin: "lóng juǎn fēng",
                gloss: "tornado",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "旋风",
                pinyin: "xuàn fēng",
                gloss: "whirlwind",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:thermometer",
        icon: IconData::LUCIDE_THERMOMETER,
        words: &[
            MappedWord {
                hanzi: "温度计",
                pinyin: "wēn dù jì",
                gloss: "thermometer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "气温",
                pinyin: "qì wēn",
                gloss: "air temperature",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "温度",
                pinyin: "wēn dù",
                gloss: "temperature",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "测温",
                pinyin: "cè wēn",
                gloss: "measure temperature",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "高温",
                pinyin: "gāo wēn",
                gloss: "high temperature",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "低温",
                pinyin: "dī wēn",
                gloss: "low temperature",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "温度表",
                pinyin: "wēn dù biǎo",
                gloss: "thermometer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "体温",
                pinyin: "tǐ wēn",
                gloss: "body temperature",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:haze",
        icon: IconData::LUCIDE_HAZE,
        words: &[
            MappedWord {
                hanzi: "霾",
                pinyin: "mái",
                gloss: "haze",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "雾霾",
                pinyin: "wù mái",
                gloss: "smog",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:snowman",
        icon: IconData::FONT_AWESOME_SOLID_SNOWMAN,
        words: &[
            MappedWord {
                hanzi: "雪人",
                pinyin: "xuě rén",
                gloss: "snowman",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "堆雪人",
                pinyin: "duī xuě rén",
                gloss: "build a snowman",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:droplet",
        icon: IconData::LUCIDE_DROPLET,
        words: &[
            MappedWord {
                hanzi: "水滴",
                pinyin: "shuǐ dī",
                gloss: "water droplet",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "滴水",
                pinyin: "dī shuǐ",
                gloss: "drip water",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "滴",
                pinyin: "dī",
                gloss: "drop; drip",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "水珠",
                pinyin: "shuǐ zhū",
                gloss: "droplet of water",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "露珠",
                pinyin: "lù zhū",
                gloss: "dewdrop",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:flame",
        icon: IconData::LUCIDE_FLAME,
        words: &[
            MappedWord {
                hanzi: "火",
                pinyin: "huǒ",
                gloss: "fire",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "火焰",
                pinyin: "huǒ yàn",
                gloss: "flame",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "燃烧",
                pinyin: "rán shāo",
                gloss: "burn",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "火苗",
                pinyin: "huǒ miáo",
                gloss: "flame; small flame",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "火灾",
                pinyin: "huǒ zāi",
                gloss: "fire disaster",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "烈火",
                pinyin: "liè huǒ",
                gloss: "blazing fire",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:sunrise",
        icon: IconData::LUCIDE_SUNRISE,
        words: &[MappedWord {
            hanzi: "日出",
            pinyin: "rì chū",
            gloss: "sunrise",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:sunset",
        icon: IconData::LUCIDE_SUNSET,
        words: &[
            MappedWord {
                hanzi: "日落",
                pinyin: "rì luò",
                gloss: "sunset",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "夕阳",
                pinyin: "xī yáng",
                gloss: "setting sun",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "落日",
                pinyin: "luò rì",
                gloss: "setting sun",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:meteor",
        icon: IconData::FONT_AWESOME_SOLID_METEOR,
        words: &[MappedWord {
            hanzi: "流星",
            pinyin: "liú xīng",
            gloss: "meteor",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:icicles",
        icon: IconData::FONT_AWESOME_SOLID_ICICLES,
        words: &[MappedWord {
            hanzi: "冰柱",
            pinyin: "bīng zhù",
            gloss: "icicles",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:smog",
        icon: IconData::FONT_AWESOME_SOLID_SMOG,
        words: &[MappedWord {
            hanzi: "烟雾",
            pinyin: "yān wù",
            gloss: "smog",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hurricane",
        icon: IconData::FONT_AWESOME_SOLID_HURRICANE,
        words: &[MappedWord {
            hanzi: "飓风",
            pinyin: "jù fēng",
            gloss: "hurricane",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cloud-bolt",
        icon: IconData::FONT_AWESOME_SOLID_CLOUD_BOLT,
        words: &[MappedWord {
            hanzi: "雷暴",
            pinyin: "léi bào",
            gloss: "thunderstorm",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:cloud-sun",
        icon: IconData::LUCIDE_CLOUD_SUN,
        words: &[MappedWord {
            hanzi: "多云",
            pinyin: "duō yún",
            gloss: "partly cloudy",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:cloud-moon",
        icon: IconData::LUCIDE_CLOUD_MOON,
        words: &[MappedWord {
            hanzi: "月夜",
            pinyin: "yuè yè",
            gloss: "moonlit night",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:cloud-drizzle",
        icon: IconData::LUCIDE_CLOUD_DRIZZLE,
        words: &[MappedWord {
            hanzi: "毛毛雨",
            pinyin: "máo mao yǔ",
            gloss: "drizzle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:cloud-rain-wind",
        icon: IconData::LUCIDE_CLOUD_RAIN_WIND,
        words: &[MappedWord {
            hanzi: "风雨",
            pinyin: "fēng yǔ",
            gloss: "wind and rain",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:cloud-sun-rain",
        icon: IconData::LUCIDE_CLOUD_SUN_RAIN,
        words: &[MappedWord {
            hanzi: "太阳雨",
            pinyin: "tài yáng yǔ",
            gloss: "sunshower",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:thermometer-sun",
        icon: IconData::LUCIDE_THERMOMETER_SUN,
        words: &[
            MappedWord {
                hanzi: "暑热",
                pinyin: "shǔ rè",
                gloss: "summer heat",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "热",
                pinyin: "rè",
                gloss: "hot",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "炎热",
                pinyin: "yán rè",
                gloss: "very hot weather",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:thermometer-snowflake",
        icon: IconData::LUCIDE_THERMOMETER_SNOWFLAKE,
        words: &[
            MappedWord {
                hanzi: "严寒",
                pinyin: "yán hán",
                gloss: "severe cold",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "冷",
                pinyin: "lěng",
                gloss: "cold",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "寒冷",
                pinyin: "hán lěng",
                gloss: "very cold",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:rainbow",
        icon: IconData::BOOTSTRAP_RAINBOW,
        words: &[MappedWord {
            hanzi: "彩虹",
            pinyin: "cǎi hóng",
            gloss: "rainbow",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cloud-sleet",
        icon: IconData::BOOTSTRAP_CLOUD_SLEET,
        words: &[MappedWord {
            hanzi: "雨夹雪",
            pinyin: "yǔ jiā xuě",
            gloss: "sleet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cloud-showers-heavy",
        icon: IconData::FONT_AWESOME_SOLID_CLOUD_SHOWERS_HEAVY,
        words: &[MappedWord {
            hanzi: "倾盆大雨",
            pinyin: "qīng pén dà yǔ",
            gloss: "torrential rain",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:clouds",
        icon: IconData::BOOTSTRAP_CLOUDS,
        words: &[MappedWord {
            hanzi: "云层",
            pinyin: "yún céng",
            gloss: "cloud layer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:moisture",
        icon: IconData::BOOTSTRAP_MOISTURE,
        words: &[MappedWord {
            hanzi: "湿气",
            pinyin: "shī qì",
            gloss: "moisture",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:tropical-storm",
        icon: IconData::BOOTSTRAP_TROPICAL_STORM,
        words: &[MappedWord {
            hanzi: "热带风暴",
            pinyin: "rè dài fēng bào",
            gloss: "tropical storm",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:thunderbolt",
        icon: IconData::BOOTSTRAP_THUNDERBOLT,
        words: &[MappedWord {
            hanzi: "雷击",
            pinyin: "léi jī",
            gloss: "lightning strike",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:cloud-lightning-rain",
        icon: IconData::BOOTSTRAP_CLOUD_LIGHTNING_RAIN,
        words: &[MappedWord {
            hanzi: "雷阵雨",
            pinyin: "léi zhèn yǔ",
            gloss: "thunder shower",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:snowflake",
        icon: IconData::LUCIDE_SNOWFLAKE,
        words: &[MappedWord {
            hanzi: "雪片",
            pinyin: "xuě piàn",
            gloss: "snowflake",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:sun-snow",
        icon: IconData::LUCIDE_SUN_SNOW,
        words: &[MappedWord {
            hanzi: "融雪",
            pinyin: "róng xuě",
            gloss: "melting snow",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cloud-showers-water",
        icon: IconData::FONT_AWESOME_SOLID_CLOUD_SHOWERS_WATER,
        words: &[MappedWord {
            hanzi: "洪涝",
            pinyin: "hóng lào",
            gloss: "flooding",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:sun-moon",
        icon: IconData::LUCIDE_SUN_MOON,
        words: &[MappedWord {
            hanzi: "昼夜",
            pinyin: "zhòu yè",
            gloss: "day and night",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cloud-rain",
        icon: IconData::FONT_AWESOME_SOLID_CLOUD_RAIN,
        words: &[MappedWord {
            hanzi: "雨",
            pinyin: "yǔ",
            gloss: "rain",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:rainbow",
        icon: IconData::FONT_AWESOME_SOLID_RAINBOW,
        words: &[MappedWord {
            hanzi: "彩虹",
            pinyin: "cǎi hóng",
            gloss: "rainbow",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:thermometer",
        icon: IconData::FONT_AWESOME_SOLID_THERMOMETER,
        words: &[MappedWord {
            hanzi: "温度计",
            pinyin: "wēn dù jì",
            gloss: "thermometer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:cloudy",
        icon: IconData::LUCIDE_CLOUDY,
        words: &[MappedWord {
            hanzi: "阴云",
            pinyin: "yīn yún",
            gloss: "overcast clouds",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:droplets",
        icon: IconData::LUCIDE_DROPLETS,
        words: &[MappedWord {
            hanzi: "水珠",
            pinyin: "shuǐ zhū",
            gloss: "water droplets",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:tornado",
        icon: IconData::BOOTSTRAP_TORNADO,
        words: &[MappedWord {
            hanzi: "龙卷风",
            pinyin: "lóng juǎn fēng",
            gloss: "tornado",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:tsunami",
        icon: IconData::BOOTSTRAP_TSUNAMI,
        words: &[MappedWord {
            hanzi: "海啸",
            pinyin: "hǎi xiào",
            gloss: "tsunami",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:hurricane",
        icon: IconData::BOOTSTRAP_HURRICANE,
        words: &[MappedWord {
            hanzi: "飓风",
            pinyin: "jù fēng",
            gloss: "hurricane",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:droplet",
        icon: IconData::FONT_AWESOME_SOLID_DROPLET,
        words: &[MappedWord {
            hanzi: "水滴",
            pinyin: "shuǐ dī",
            gloss: "water droplet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:snowflake",
        icon: IconData::FONT_AWESOME_SOLID_SNOWFLAKE,
        words: &[MappedWord {
            hanzi: "雪花",
            pinyin: "xuě huā",
            gloss: "snowflake",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:thermometer-snow",
        icon: IconData::BOOTSTRAP_THERMOMETER_SNOW,
        words: &[MappedWord {
            hanzi: "低温",
            pinyin: "dī wēn",
            gloss: "low temperature",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:thermometer-sun",
        icon: IconData::BOOTSTRAP_THERMOMETER_SUN,
        words: &[MappedWord {
            hanzi: "高温",
            pinyin: "gāo wēn",
            gloss: "high temperature",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cloud-sun-rain",
        icon: IconData::FONT_AWESOME_SOLID_CLOUD_SUN_RAIN,
        words: &[MappedWord {
            hanzi: "太阳雨",
            pinyin: "tài yáng yǔ",
            gloss: "sunshower",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-flood-water-circle-arrow-right",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_FLOOD_WATER_CIRCLE_ARROW_RIGHT,
        words: &[MappedWord {
            hanzi: "水灾",
            pinyin: "shuǐ zāi",
            gloss: "flood disaster",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tornado",
        icon: IconData::FONT_AWESOME_SOLID_TORNADO,
        words: &[MappedWord {
            hanzi: "龙卷风",
            pinyin: "lóng juǎn fēng",
            gloss: "tornado",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cloud-rain-heavy",
        icon: IconData::BOOTSTRAP_CLOUD_RAIN_HEAVY,
        words: &[MappedWord {
            hanzi: "暴雨",
            pinyin: "bào yǔ",
            gloss: "torrential rain",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cloud-drizzle",
        icon: IconData::BOOTSTRAP_CLOUD_DRIZZLE,
        words: &[MappedWord {
            hanzi: "毛毛雨",
            pinyin: "máo mao yǔ",
            gloss: "drizzle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cloud-hail",
        icon: IconData::BOOTSTRAP_CLOUD_HAIL,
        words: &[MappedWord {
            hanzi: "冰雹",
            pinyin: "bīng báo",
            gloss: "hail",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cloud-lightning-rain-fill",
        icon: IconData::BOOTSTRAP_CLOUD_LIGHTNING_RAIN_FILL,
        words: &[MappedWord {
            hanzi: "雷雨",
            pinyin: "léi yǔ",
            gloss: "thunderstorm",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cloud-sun",
        icon: IconData::FONT_AWESOME_SOLID_CLOUD_SUN,
        words: &[MappedWord {
            hanzi: "多云",
            pinyin: "duō yún",
            gloss: "cloudy",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:fire-flame-curved",
        icon: IconData::FONT_AWESOME_SOLID_FIRE_FLAME_CURVED,
        words: &[MappedWord {
            hanzi: "火焰",
            pinyin: "huǒ yàn",
            gloss: "flame",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:temperature-empty",
        icon: IconData::FONT_AWESOME_SOLID_TEMPERATURE_EMPTY,
        words: &[MappedWord {
            hanzi: "低温",
            pinyin: "dī wēn",
            gloss: "low temperature",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:temperature-full",
        icon: IconData::FONT_AWESOME_SOLID_TEMPERATURE_FULL,
        words: &[MappedWord {
            hanzi: "高温",
            pinyin: "gāo wēn",
            gloss: "high temperature",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:snow",
        icon: IconData::BOOTSTRAP_SNOW,
        words: &[MappedWord {
            hanzi: "雪花",
            pinyin: "xuě huā",
            gloss: "snowflake",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:wind",
        icon: IconData::BOOTSTRAP_WIND,
        words: &[MappedWord {
            hanzi: "风",
            pinyin: "fēng",
            gloss: "wind",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:water",
        icon: IconData::BOOTSTRAP_WATER,
        words: &[MappedWord {
            hanzi: "水波",
            pinyin: "shuǐ bō",
            gloss: "water waves",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "feather:cloud-drizzle",
        icon: IconData::FEATHER_CLOUD_DRIZZLE,
        words: &[MappedWord {
            hanzi: "毛毛雨",
            pinyin: "máo mao yǔ",
            gloss: "drizzle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "feather:cloud-lightning",
        icon: IconData::FEATHER_CLOUD_LIGHTNING,
        words: &[MappedWord {
            hanzi: "雷雨",
            pinyin: "léi yǔ",
            gloss: "thunderstorm",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:flame-24",
        icon: IconData::OCTICONS_FLAME_24,
        words: &[MappedWord {
            hanzi: "火焰",
            pinyin: "huǒ yàn",
            gloss: "flame",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:cloud-moon-rain",
        icon: IconData::LUCIDE_CLOUD_MOON_RAIN,
        words: &[MappedWord {
            hanzi: "雨夜",
            pinyin: "yǔ yè",
            gloss: "rainy night",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bolt-lightning",
        icon: IconData::FONT_AWESOME_SOLID_BOLT_LIGHTNING,
        words: &[MappedWord {
            hanzi: "闪电",
            pinyin: "shǎn diàn",
            gloss: "lightning",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:snow-3",
        icon: IconData::BOOTSTRAP_SNOW_3,
        words: &[MappedWord {
            hanzi: "雪花",
            pinyin: "xuě huā",
            gloss: "snowflake",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cloud-moon",
        icon: IconData::BOOTSTRAP_CLOUD_MOON,
        words: &[MappedWord {
            hanzi: "多云",
            pinyin: "duō yún",
            gloss: "cloudy",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:cloud-fog-2",
        icon: IconData::BOOTSTRAP_CLOUD_FOG_2,
        words: &[MappedWord {
            hanzi: "雾",
            pinyin: "wù",
            gloss: "fog",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bolt",
        icon: IconData::FONT_AWESOME_SOLID_BOLT,
        words: &[MappedWord {
            hanzi: "闪电",
            pinyin: "shǎn diàn",
            gloss: "lightning",
            kind: AssociationKind::Direct,
        }],
    },
];
