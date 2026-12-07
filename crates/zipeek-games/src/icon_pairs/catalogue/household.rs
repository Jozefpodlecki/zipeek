use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:key",
        icon: IconData::LUCIDE_KEY,
        words: &[
            MappedWord {
                hanzi: "钥匙",
                pinyin: "yào shi",
                gloss: "key",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "开门",
                pinyin: "kāi mén",
                gloss: "open a door",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上门",
                pinyin: "shàng mén",
                gloss: "call at someone's home",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:trash-2",
        icon: IconData::LUCIDE_TRASH_2,
        words: &[
            MappedWord {
                hanzi: "垃圾",
                pinyin: "lā jī",
                gloss: "rubbish; garbage",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "垃圾桶",
                pinyin: "lā jī tǒng",
                gloss: "rubbish bin",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:table",
        icon: IconData::LUCIDE_TABLE,
        words: &[MappedWord {
            hanzi: "表格",
            pinyin: "biǎo gé",
            gloss: "table; form",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:square",
        icon: IconData::LUCIDE_SQUARE,
        words: &[
            MappedWord {
                hanzi: "正方形",
                pinyin: "zhèng fāng xíng",
                gloss: "square",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "方形",
                pinyin: "fāng xíng",
                gloss: "square shape",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:fan",
        icon: IconData::LUCIDE_FAN,
        words: &[MappedWord {
            hanzi: "风扇",
            pinyin: "fēng shàn",
            gloss: "fan",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:bed",
        icon: IconData::LUCIDE_BED,
        words: &[
            MappedWord {
                hanzi: "床",
                pinyin: "chuáng",
                gloss: "bed",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "睡觉",
                pinyin: "shuì jiào",
                gloss: "sleep",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "起床",
                pinyin: "qǐ chuáng",
                gloss: "get up from bed",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "卧室",
                pinyin: "wò shì",
                gloss: "bedroom",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "就寝",
                pinyin: "jiù qǐn",
                gloss: "go to bed",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "床单",
                pinyin: "chuáng dān",
                gloss: "bed sheet",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "枕头",
                pinyin: "zhěn tou",
                gloss: "pillow",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "被子",
                pinyin: "bèi zi",
                gloss: "quilt",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "卧床",
                pinyin: "wò chuáng",
                gloss: "stay in bed",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "睡眠",
                pinyin: "shuì mián",
                gloss: "sleep",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "床铺",
                pinyin: "chuáng pù",
                gloss: "bed or bunk",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "入睡",
                pinyin: "rù shuì",
                gloss: "fall asleep",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "寝室",
                pinyin: "qǐn shì",
                gloss: "bedroom",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:armchair",
        icon: IconData::LUCIDE_ARMCHAIR,
        words: &[
            MappedWord {
                hanzi: "扶手椅",
                pinyin: "fú shǒu yǐ",
                gloss: "armchair",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "椅子",
                pinyin: "yǐ zi",
                gloss: "chair",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "坐下",
                pinyin: "zuò xià",
                gloss: "sit down",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "椅",
                pinyin: "yǐ",
                gloss: "chair",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "座椅",
                pinyin: "zuò yǐ",
                gloss: "seat",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:couch",
        icon: IconData::FONT_AWESOME_SOLID_COUCH,
        words: &[
            MappedWord {
                hanzi: "沙发",
                pinyin: "shā fā",
                gloss: "sofa",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "客厅",
                pinyin: "kè tīng",
                gloss: "living room",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "靠垫",
                pinyin: "kào diàn",
                gloss: "cushion",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:rocking-chair",
        icon: IconData::LUCIDE_ROCKING_CHAIR,
        words: &[
            MappedWord {
                hanzi: "摇椅",
                pinyin: "yáo yǐ",
                gloss: "rocking chair",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "摇晃",
                pinyin: "yáo huàng",
                gloss: "rock; sway",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bath",
        icon: IconData::LUCIDE_BATH,
        words: &[
            MappedWord {
                hanzi: "浴缸",
                pinyin: "yù gāng",
                gloss: "bathtub",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "洗澡",
                pinyin: "xǐ zǎo",
                gloss: "bathe",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "泡澡",
                pinyin: "pào zǎo",
                gloss: "soak in a bath",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "浴室",
                pinyin: "yù shì",
                gloss: "bathroom",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "洗浴",
                pinyin: "xǐ yù",
                gloss: "bathing",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "浴盆",
                pinyin: "yù pén",
                gloss: "bathtub",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "沐浴",
                pinyin: "mù yù",
                gloss: "bathe",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:shower-head",
        icon: IconData::LUCIDE_SHOWER_HEAD,
        words: &[
            MappedWord {
                hanzi: "淋浴",
                pinyin: "lín yù",
                gloss: "shower",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "花洒",
                pinyin: "huā sǎ",
                gloss: "showerhead",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "冲澡",
                pinyin: "chōng zǎo",
                gloss: "take a shower",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:soap",
        icon: IconData::FONT_AWESOME_SOLID_SOAP,
        words: &[
            MappedWord {
                hanzi: "肥皂",
                pinyin: "féi zào",
                gloss: "soap",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "香皂",
                pinyin: "xiāng zào",
                gloss: "scented soap",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "洗手",
                pinyin: "xǐ shǒu",
                gloss: "wash hands",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "清洁",
                pinyin: "qīng jié",
                gloss: "clean; cleanliness",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:lamp-desk",
        icon: IconData::LUCIDE_LAMP_DESK,
        words: &[
            MappedWord {
                hanzi: "台灯",
                pinyin: "tái dēng",
                gloss: "desk lamp",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "灯光",
                pinyin: "dēng guāng",
                gloss: "lamplight",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "照明",
                pinyin: "zhào míng",
                gloss: "illumination; light up",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "灯",
                pinyin: "dēng",
                gloss: "lamp",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:lamp-ceiling",
        icon: IconData::LUCIDE_LAMP_CEILING,
        words: &[
            MappedWord {
                hanzi: "吊灯",
                pinyin: "diào dēng",
                gloss: "hanging ceiling lamp",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "天花板",
                pinyin: "tiān huā bǎn",
                gloss: "ceiling",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "顶灯",
                pinyin: "dǐng dēng",
                gloss: "ceiling light",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:door-open",
        icon: IconData::FONT_AWESOME_SOLID_DOOR_OPEN,
        words: &[
            MappedWord {
                hanzi: "门",
                pinyin: "mén",
                gloss: "door",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "房门",
                pinyin: "fáng mén",
                gloss: "room door",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "门口",
                pinyin: "mén kǒu",
                gloss: "doorway; entrance",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "出入",
                pinyin: "chū rù",
                gloss: "enter and exit",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:unlock",
        icon: IconData::LUCIDE_UNLOCK,
        words: &[
            MappedWord {
                hanzi: "解锁",
                pinyin: "jiě suǒ",
                gloss: "unlock",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "开锁",
                pinyin: "kāi suǒ",
                gloss: "unlock a lock",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "锁",
                pinyin: "suǒ",
                gloss: "lock",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:umbrella",
        icon: IconData::LUCIDE_UMBRELLA,
        words: &[
            MappedWord {
                hanzi: "雨伞",
                pinyin: "yǔ sǎn",
                gloss: "umbrella",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "伞",
                pinyin: "sǎn",
                gloss: "umbrella",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "撑伞",
                pinyin: "chēng sǎn",
                gloss: "hold an umbrella",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "遮雨",
                pinyin: "zhē yǔ",
                gloss: "shelter from rain",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "打伞",
                pinyin: "dǎ sǎn",
                gloss: "use an umbrella",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bell",
        icon: IconData::LUCIDE_BELL,
        words: &[
            MappedWord {
                hanzi: "铃",
                pinyin: "líng",
                gloss: "bell",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "铃铛",
                pinyin: "líng dang",
                gloss: "bell",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "铃声",
                pinyin: "líng shēng",
                gloss: "ringing sound",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "门铃",
                pinyin: "mén líng",
                gloss: "doorbell",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:flashlight",
        icon: IconData::LUCIDE_FLASHLIGHT,
        words: &[
            MappedWord {
                hanzi: "手电筒",
                pinyin: "shǒu diàn tǒng",
                gloss: "flashlight",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "手电",
                pinyin: "shǒu diàn",
                gloss: "flashlight",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "电筒",
                pinyin: "diàn tǒng",
                gloss: "flashlight",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:box",
        icon: IconData::LUCIDE_BOX,
        words: &[
            MappedWord {
                hanzi: "盒子",
                pinyin: "hé zi",
                gloss: "box",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "箱子",
                pinyin: "xiāng zi",
                gloss: "box; chest",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "收纳",
                pinyin: "shōu nà",
                gloss: "store neatly; organize",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "纸箱",
                pinyin: "zhǐ xiāng",
                gloss: "cardboard box",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "箱",
                pinyin: "xiāng",
                gloss: "box",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "匣子",
                pinyin: "xiá zi",
                gloss: "box",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "纸盒",
                pinyin: "zhǐ hé",
                gloss: "cardboard box",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:door-closed",
        icon: IconData::FONT_AWESOME_SOLID_DOOR_CLOSED,
        words: &[
            MappedWord {
                hanzi: "关门",
                pinyin: "guān mén",
                gloss: "close the door",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "门板",
                pinyin: "mén bǎn",
                gloss: "door panel",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cigarette",
        icon: IconData::LUCIDE_CIGARETTE,
        words: &[MappedWord {
            hanzi: "香烟",
            pinyin: "xiāng yān",
            gloss: "cigarette",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:air-vent",
        icon: IconData::LUCIDE_AIR_VENT,
        words: &[MappedWord {
            hanzi: "通风口",
            pinyin: "tōng fēng kǒu",
            gloss: "vent",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:toilet",
        icon: IconData::FONT_AWESOME_SOLID_TOILET,
        words: &[
            MappedWord {
                hanzi: "马桶",
                pinyin: "mǎ tǒng",
                gloss: "toilet",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "坐便器",
                pinyin: "zuò biàn qì",
                gloss: "seated toilet",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "厕所",
                pinyin: "cè suǒ",
                gloss: "lavatory",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:toilet-paper",
        icon: IconData::FONT_AWESOME_SOLID_TOILET_PAPER,
        words: &[
            MappedWord {
                hanzi: "卫生纸",
                pinyin: "wèi shēng zhǐ",
                gloss: "toilet paper",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "手纸",
                pinyin: "shǒu zhǐ",
                gloss: "toilet paper",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:broom",
        icon: IconData::FONT_AWESOME_SOLID_BROOM,
        words: &[
            MappedWord {
                hanzi: "扫帚",
                pinyin: "sào zhou",
                gloss: "broom",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "扫地",
                pinyin: "sǎo dì",
                gloss: "sweep the floor",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "清扫",
                pinyin: "qīng sǎo",
                gloss: "sweep clean",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:bucket",
        icon: IconData::FONT_AWESOME_SOLID_BUCKET,
        words: &[
            MappedWord {
                hanzi: "水桶",
                pinyin: "shuǐ tǒng",
                gloss: "bucket",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "桶",
                pinyin: "tǒng",
                gloss: "bucket",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:rug",
        icon: IconData::FONT_AWESOME_SOLID_RUG,
        words: &[MappedWord {
            hanzi: "地毯",
            pinyin: "dì tǎn",
            gloss: "rug",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pump-soap",
        icon: IconData::FONT_AWESOME_SOLID_PUMP_SOAP,
        words: &[MappedWord {
            hanzi: "洗手液",
            pinyin: "xǐ shǒu yè",
            gloss: "hand soap",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:lightbulb",
        icon: IconData::FONT_AWESOME_SOLID_LIGHTBULB,
        words: &[
            MappedWord {
                hanzi: "电灯泡",
                pinyin: "diàn dēng pào",
                gloss: "light bulb",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "灯泡",
                pinyin: "dēng pào",
                gloss: "light bulb",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:jug-detergent",
        icon: IconData::FONT_AWESOME_SOLID_JUG_DETERGENT,
        words: &[MappedWord {
            hanzi: "洗衣液",
            pinyin: "xǐ yī yè",
            gloss: "laundry detergent",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mattress-pillow",
        icon: IconData::FONT_AWESOME_SOLID_MATTRESS_PILLOW,
        words: &[
            MappedWord {
                hanzi: "床垫",
                pinyin: "chuáng diàn",
                gloss: "mattress",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "褥子",
                pinyin: "rù zi",
                gloss: "padded mattress",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:spray-can-sparkles",
        icon: IconData::FONT_AWESOME_SOLID_SPRAY_CAN_SPARKLES,
        words: &[MappedWord {
            hanzi: "清洁剂",
            pinyin: "qīng jié jì",
            gloss: "cleaning spray",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:lamp-floor",
        icon: IconData::LUCIDE_LAMP_FLOOR,
        words: &[MappedWord {
            hanzi: "落地灯",
            pinyin: "luò dì dēng",
            gloss: "floor lamp",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:lamp-wall-up",
        icon: IconData::LUCIDE_LAMP_WALL_UP,
        words: &[MappedWord {
            hanzi: "壁灯",
            pinyin: "bì dēng",
            gloss: "wall lamp",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:safe",
        icon: IconData::BOOTSTRAP_SAFE,
        words: &[MappedWord {
            hanzi: "保险箱",
            pinyin: "bǎo xiǎn xiāng",
            gloss: "safe",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:basket",
        icon: IconData::BOOTSTRAP_BASKET,
        words: &[
            MappedWord {
                hanzi: "篮筐",
                pinyin: "lán kuāng",
                gloss: "basket",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "篮子",
                pinyin: "lán zi",
                gloss: "basket",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:house-fire",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_FIRE,
        words: &[MappedWord {
            hanzi: "失火",
            pinyin: "shī huǒ",
            gloss: "catch fire",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-flood-water",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_FLOOD_WATER,
        words: &[MappedWord {
            hanzi: "水灾",
            pinyin: "shuǐ zāi",
            gloss: "flood disaster",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-crack",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_CRACK,
        words: &[MappedWord {
            hanzi: "裂缝",
            pinyin: "liè fèng",
            gloss: "crack in a building",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-lock",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_LOCK,
        words: &[MappedWord {
            hanzi: "门锁",
            pinyin: "mén suǒ",
            gloss: "door lock",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tarp",
        icon: IconData::FONT_AWESOME_SOLID_TARP,
        words: &[MappedWord {
            hanzi: "篷布",
            pinyin: "péng bù",
            gloss: "tarpaulin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:mailbox",
        icon: IconData::BOOTSTRAP_MAILBOX,
        words: &[MappedWord {
            hanzi: "邮箱",
            pinyin: "yóu xiāng",
            gloss: "mailbox",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:lightbulb-off",
        icon: IconData::BOOTSTRAP_LIGHTBULB_OFF,
        words: &[MappedWord {
            hanzi: "熄灯",
            pinyin: "xī dēng",
            gloss: "turn off lights",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:faucet",
        icon: IconData::FONT_AWESOME_SOLID_FAUCET,
        words: &[
            MappedWord {
                hanzi: "水龙头",
                pinyin: "shuǐ lóng tóu",
                gloss: "faucet",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "龙头",
                pinyin: "lóng tóu",
                gloss: "faucet; tap",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:faucet-drip",
        icon: IconData::FONT_AWESOME_SOLID_FAUCET_DRIP,
        words: &[MappedWord {
            hanzi: "漏水",
            pinyin: "lòu shuǐ",
            gloss: "water leak",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-holding-droplet",
        icon: IconData::FONT_AWESOME_SOLID_HAND_HOLDING_DROPLET,
        words: &[MappedWord {
            hanzi: "供水",
            pinyin: "gōng shuǐ",
            gloss: "water supply",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:ladder",
        icon: IconData::BOOTSTRAP_LADDER,
        words: &[
            MappedWord {
                hanzi: "梯子",
                pinyin: "tī zi",
                gloss: "ladder",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "梯",
                pinyin: "tī",
                gloss: "ladder",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:outlet",
        icon: IconData::BOOTSTRAP_OUTLET,
        words: &[MappedWord {
            hanzi: "电源插座",
            pinyin: "diàn yuán chā zuò",
            gloss: "power socket",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:bookshelf",
        icon: IconData::BOOTSTRAP_BOOKSHELF,
        words: &[MappedWord {
            hanzi: "书架",
            pinyin: "shū jià",
            gloss: "bookshelf",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mosquito-net",
        icon: IconData::FONT_AWESOME_SOLID_MOSQUITO_NET,
        words: &[
            MappedWord {
                hanzi: "蚊帐",
                pinyin: "wén zhàng",
                gloss: "mosquito net",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "帐子",
                pinyin: "zhàng zi",
                gloss: "mosquito net",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:window",
        icon: IconData::BOOTSTRAP_WINDOW,
        words: &[MappedWord {
            hanzi: "窗户",
            pinyin: "chuāng hu",
            gloss: "window",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:bandaid",
        icon: IconData::BOOTSTRAP_BANDAID,
        words: &[MappedWord {
            hanzi: "创可贴",
            pinyin: "chuāng kě tiē",
            gloss: "adhesive bandage",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:trash-can",
        icon: IconData::FONT_AWESOME_SOLID_TRASH_CAN,
        words: &[MappedWord {
            hanzi: "垃圾箱",
            pinyin: "lā jī xiāng",
            gloss: "rubbish bin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bottle-droplet",
        icon: IconData::FONT_AWESOME_SOLID_BOTTLE_DROPLET,
        words: &[MappedWord {
            hanzi: "滴瓶",
            pinyin: "dī píng",
            gloss: "dropper bottle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:fan",
        icon: IconData::FONT_AWESOME_SOLID_FAN,
        words: &[MappedWord {
            hanzi: "电扇",
            pinyin: "diàn shàn",
            gloss: "electric fan",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:bed-double",
        icon: IconData::LUCIDE_BED_DOUBLE,
        words: &[
            MappedWord {
                hanzi: "双人床",
                pinyin: "shuāng rén chuáng",
                gloss: "bed for two people",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "双人",
                pinyin: "shuāng rén",
                gloss: "for two people",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bed-single",
        icon: IconData::LUCIDE_BED_SINGLE,
        words: &[
            MappedWord {
                hanzi: "单人床",
                pinyin: "dān rén chuáng",
                gloss: "bed for one person",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "单人",
                pinyin: "dān rén",
                gloss: "for one person",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:box-tissue",
        icon: IconData::FONT_AWESOME_SOLID_BOX_TISSUE,
        words: &[
            MappedWord {
                hanzi: "纸巾",
                pinyin: "zhǐ jīn",
                gloss: "paper tissue",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "抽纸",
                pinyin: "chōu zhǐ",
                gloss: "tissues pulled from a box",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:bong",
        icon: IconData::FONT_AWESOME_SOLID_BONG,
        words: &[MappedWord {
            hanzi: "水烟壶",
            pinyin: "shuǐ yān hú",
            gloss: "water pipe",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bath",
        icon: IconData::FONT_AWESOME_SOLID_BATH,
        words: &[MappedWord {
            hanzi: "浴缸",
            pinyin: "yù gāng",
            gloss: "bathtub",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bed",
        icon: IconData::FONT_AWESOME_SOLID_BED,
        words: &[MappedWord {
            hanzi: "床",
            pinyin: "chuáng",
            gloss: "bed",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bell",
        icon: IconData::FONT_AWESOME_SOLID_BELL,
        words: &[MappedWord {
            hanzi: "铃铛",
            pinyin: "líng dang",
            gloss: "bell",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:box",
        icon: IconData::FONT_AWESOME_SOLID_BOX,
        words: &[MappedWord {
            hanzi: "纸箱",
            pinyin: "zhǐ xiāng",
            gloss: "cardboard box",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:key",
        icon: IconData::FONT_AWESOME_SOLID_KEY,
        words: &[MappedWord {
            hanzi: "钥匙",
            pinyin: "yào shi",
            gloss: "key",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:umbrella",
        icon: IconData::FONT_AWESOME_SOLID_UMBRELLA,
        words: &[MappedWord {
            hanzi: "雨伞",
            pinyin: "yǔ sǎn",
            gloss: "umbrella",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:lamp-wall-down",
        icon: IconData::LUCIDE_LAMP_WALL_DOWN,
        words: &[MappedWord {
            hanzi: "壁灯",
            pinyin: "bì dēng",
            gloss: "wall lamp",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:lamp",
        icon: IconData::LUCIDE_LAMP,
        words: &[MappedWord {
            hanzi: "灯罩",
            pinyin: "dēng zhào",
            gloss: "lampshade",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:sofa",
        icon: IconData::LUCIDE_SOFA,
        words: &[MappedWord {
            hanzi: "沙发",
            pinyin: "shā fā",
            gloss: "sofa",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:utensils-crossed",
        icon: IconData::LUCIDE_UTENSILS_CROSSED,
        words: &[MappedWord {
            hanzi: "刀叉",
            pinyin: "dāo chā",
            gloss: "knife and fork",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:shower",
        icon: IconData::FONT_AWESOME_SOLID_SHOWER,
        words: &[MappedWord {
            hanzi: "淋浴",
            pinyin: "lín yù",
            gloss: "shower",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:bucket",
        icon: IconData::BOOTSTRAP_BUCKET,
        words: &[MappedWord {
            hanzi: "水桶",
            pinyin: "shuǐ tǒng",
            gloss: "bucket",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:door-open",
        icon: IconData::BOOTSTRAP_DOOR_OPEN,
        words: &[MappedWord {
            hanzi: "房门",
            pinyin: "fáng mén",
            gloss: "room door",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:fan",
        icon: IconData::BOOTSTRAP_FAN,
        words: &[MappedWord {
            hanzi: "风扇",
            pinyin: "fēng shàn",
            gloss: "fan",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:key",
        icon: IconData::BOOTSTRAP_KEY,
        words: &[MappedWord {
            hanzi: "钥匙",
            pinyin: "yào shi",
            gloss: "key",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:lightbulb",
        icon: IconData::BOOTSTRAP_LIGHTBULB,
        words: &[MappedWord {
            hanzi: "灯泡",
            pinyin: "dēng pào",
            gloss: "light bulb",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:lightbulb",
        icon: IconData::LUCIDE_LIGHTBULB,
        words: &[MappedWord {
            hanzi: "灯泡",
            pinyin: "dēng pào",
            gloss: "light bulb",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chair",
        icon: IconData::FONT_AWESOME_SOLID_CHAIR,
        words: &[MappedWord {
            hanzi: "椅子",
            pinyin: "yǐ zi",
            gloss: "chair",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:utensils",
        icon: IconData::FONT_AWESOME_SOLID_UTENSILS,
        words: &[MappedWord {
            hanzi: "刀叉",
            pinyin: "dāo chā",
            gloss: "knife and fork",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:basket-shopping",
        icon: IconData::FONT_AWESOME_SOLID_BASKET_SHOPPING,
        words: &[MappedWord {
            hanzi: "篮子",
            pinyin: "lán zi",
            gloss: "basket",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:trash",
        icon: IconData::FONT_AWESOME_SOLID_TRASH,
        words: &[MappedWord {
            hanzi: "垃圾桶",
            pinyin: "lā jī tǒng",
            gloss: "rubbish bin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:lightbulb-off",
        icon: IconData::LUCIDE_LIGHTBULB_OFF,
        words: &[MappedWord {
            hanzi: "熄灯",
            pinyin: "xī dēng",
            gloss: "turn off the light",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:dumpster",
        icon: IconData::FONT_AWESOME_SOLID_DUMPSTER,
        words: &[MappedWord {
            hanzi: "垃圾箱",
            pinyin: "lā jī xiāng",
            gloss: "rubbish container",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:house-lock",
        icon: IconData::BOOTSTRAP_HOUSE_LOCK,
        words: &[MappedWord {
            hanzi: "锁门",
            pinyin: "suǒ mén",
            gloss: "lock the door",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:house-heart",
        icon: IconData::BOOTSTRAP_HOUSE_HEART,
        words: &[MappedWord {
            hanzi: "家庭",
            pinyin: "jiā tíng",
            gloss: "family",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-user",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_USER,
        words: &[MappedWord {
            hanzi: "居家",
            pinyin: "jū jiā",
            gloss: "at home",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cubes",
        icon: IconData::FONT_AWESOME_SOLID_CUBES,
        words: &[MappedWord {
            hanzi: "积木",
            pinyin: "jī mù",
            gloss: "building blocks",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:briefcase",
        icon: IconData::HEROICONS_OUTLINE_BRIEFCASE,
        words: &[MappedWord {
            hanzi: "公文包",
            pinyin: "gōng wén bāo",
            gloss: "briefcase",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:safe-2-fill",
        icon: IconData::BOOTSTRAP_SAFE_2_FILL,
        words: &[MappedWord {
            hanzi: "保险柜",
            pinyin: "bǎo xiǎn guì",
            gloss: "safe",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:balloon-heart",
        icon: IconData::BOOTSTRAP_BALLOON_HEART,
        words: &[MappedWord {
            hanzi: "气球",
            pinyin: "qì qiú",
            gloss: "balloon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:box-seam",
        icon: IconData::BOOTSTRAP_BOX_SEAM,
        words: &[MappedWord {
            hanzi: "纸箱",
            pinyin: "zhǐ xiāng",
            gloss: "cardboard box",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tents",
        icon: IconData::FONT_AWESOME_SOLID_TENTS,
        words: &[MappedWord {
            hanzi: "帐篷",
            pinyin: "zhàng peng",
            gloss: "tents",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:box-archive",
        icon: IconData::FONT_AWESOME_SOLID_BOX_ARCHIVE,
        words: &[MappedWord {
            hanzi: "档案盒",
            pinyin: "dàng àn hé",
            gloss: "archive box",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tarp-droplet",
        icon: IconData::FONT_AWESOME_SOLID_TARP_DROPLET,
        words: &[MappedWord {
            hanzi: "防水",
            pinyin: "fáng shuǐ",
            gloss: "waterproof",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:journal-album",
        icon: IconData::BOOTSTRAP_JOURNAL_ALBUM,
        words: &[MappedWord {
            hanzi: "相册",
            pinyin: "xiàng cè",
            gloss: "photo album",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:gift",
        icon: IconData::HEROICONS_OUTLINE_GIFT,
        words: &[MappedWord {
            hanzi: "礼物",
            pinyin: "lǐ wù",
            gloss: "gift",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:light-bulb",
        icon: IconData::HEROICONS_OUTLINE_LIGHT_BULB,
        words: &[MappedWord {
            hanzi: "灯泡",
            pinyin: "dēng pào",
            gloss: "light bulb",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:lock-open",
        icon: IconData::HEROICONS_OUTLINE_LOCK_OPEN,
        words: &[MappedWord {
            hanzi: "开锁",
            pinyin: "kāi suǒ",
            gloss: "unlock",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:briefcase",
        icon: IconData::HEROICONS_SOLID_BRIEFCASE,
        words: &[MappedWord {
            hanzi: "公文包",
            pinyin: "gōng wén bāo",
            gloss: "briefcase",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:trash",
        icon: IconData::HEROICONS_OUTLINE_TRASH,
        words: &[MappedWord {
            hanzi: "垃圾桶",
            pinyin: "lā jī tǒng",
            gloss: "rubbish bin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:light-bulb-24",
        icon: IconData::OCTICONS_LIGHT_BULB_24,
        words: &[MappedWord {
            hanzi: "灯泡",
            pinyin: "dēng pào",
            gloss: "light bulb",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:basket-3",
        icon: IconData::BOOTSTRAP_BASKET_3,
        words: &[MappedWord {
            hanzi: "篮筐",
            pinyin: "lán kuāng",
            gloss: "basket",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cup",
        icon: IconData::BOOTSTRAP_CUP,
        words: &[MappedWord {
            hanzi: "杯子",
            pinyin: "bēi zi",
            gloss: "cup",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:paper-airplane-16",
        icon: IconData::OCTICONS_PAPER_AIRPLANE_16,
        words: &[MappedWord {
            hanzi: "纸飞机",
            pinyin: "zhǐ fēi jī",
            gloss: "paper airplane",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:plug-2",
        icon: IconData::LUCIDE_PLUG_2,
        words: &[MappedWord {
            hanzi: "插头",
            pinyin: "chā tóu",
            gloss: "plug",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:tv-2",
        icon: IconData::LUCIDE_TV_2,
        words: &[MappedWord {
            hanzi: "电视机",
            pinyin: "diàn shì jī",
            gloss: "television set",
            kind: AssociationKind::Conceptual,
        }],
    },
];
