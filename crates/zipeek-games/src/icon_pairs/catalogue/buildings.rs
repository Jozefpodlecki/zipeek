use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:home",
        icon: IconData::LUCIDE_HOME,
        words: &[
            MappedWord {
                hanzi: "家",
                pinyin: "jiā",
                gloss: "home; family",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "房子",
                pinyin: "fáng zi",
                gloss: "house",
                kind: AssociationKind::Direct,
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
        key: "lucide:map-pin",
        icon: IconData::LUCIDE_MAP_PIN,
        words: &[
            MappedWord {
                hanzi: "地点",
                pinyin: "dì diǎn",
                gloss: "place; location",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "地址",
                pinyin: "dì zhǐ",
                gloss: "address",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "位置",
                pinyin: "wèi zhi",
                gloss: "position; location",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一带",
                pinyin: "yī dài",
                gloss: "vicinity; area",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:building-2",
        icon: IconData::LUCIDE_BUILDING_2,
        words: &[
            MappedWord {
                hanzi: "楼房",
                pinyin: "lóu fáng",
                gloss: "multistorey building",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "大楼",
                pinyin: "dà lóu",
                gloss: "large building",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "楼层",
                pinyin: "lóu céng",
                gloss: "storey; floor",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "建筑",
                pinyin: "jiàn zhù",
                gloss: "building; architecture",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "楼宇",
                pinyin: "lóu yǔ",
                gloss: "building",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:factory",
        icon: IconData::LUCIDE_FACTORY,
        words: &[
            MappedWord {
                hanzi: "工厂",
                pinyin: "gōng chǎng",
                gloss: "factory",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "厂房",
                pinyin: "chǎng fáng",
                gloss: "factory building",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "工业",
                pinyin: "gōng yè",
                gloss: "industry",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "制造",
                pinyin: "zhì zào",
                gloss: "manufacture",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "生产",
                pinyin: "shēng chǎn",
                gloss: "produce",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hospital",
        icon: IconData::FONT_AWESOME_SOLID_HOSPITAL,
        words: &[
            MappedWord {
                hanzi: "医院",
                pinyin: "yī yuàn",
                gloss: "hospital",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "住院",
                pinyin: "zhù yuàn",
                gloss: "be hospitalized",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "病房",
                pinyin: "bìng fáng",
                gloss: "hospital ward",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "出院",
                pinyin: "chū yuàn",
                gloss: "leave hospital",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hotel",
        icon: IconData::FONT_AWESOME_SOLID_HOTEL,
        words: &[
            MappedWord {
                hanzi: "酒店",
                pinyin: "jiǔ diàn",
                gloss: "hotel",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "宾馆",
                pinyin: "bīn guǎn",
                gloss: "hotel; guesthouse",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "旅馆",
                pinyin: "lǚ guǎn",
                gloss: "inn; hotel",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "住宿",
                pinyin: "zhù sù",
                gloss: "lodging; stay overnight",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "入住",
                pinyin: "rù zhù",
                gloss: "check in; move in",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "旅店",
                pinyin: "lǚ diàn",
                gloss: "inn",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:tent",
        icon: IconData::LUCIDE_TENT,
        words: &[
            MappedWord {
                hanzi: "帐篷",
                pinyin: "zhàng peng",
                gloss: "tent",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "露营",
                pinyin: "lù yíng",
                gloss: "camping",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "营地",
                pinyin: "yíng dì",
                gloss: "campsite",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "宿营",
                pinyin: "sù yíng",
                gloss: "camp overnight",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:landmark",
        icon: IconData::LUCIDE_LANDMARK,
        words: &[
            MappedWord {
                hanzi: "地标",
                pinyin: "dì biāo",
                gloss: "landmark",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "古迹",
                pinyin: "gǔ jì",
                gloss: "historic site",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "纪念馆",
                pinyin: "jì niàn guǎn",
                gloss: "memorial hall",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:church",
        icon: IconData::FONT_AWESOME_SOLID_CHURCH,
        words: &[
            MappedWord {
                hanzi: "教堂",
                pinyin: "jiào táng",
                gloss: "church",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "礼拜堂",
                pinyin: "lǐ bài táng",
                gloss: "church",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:mosque",
        icon: IconData::FONT_AWESOME_SOLID_MOSQUE,
        words: &[MappedWord {
            hanzi: "清真寺",
            pinyin: "qīng zhēn sì",
            gloss: "mosque",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:synagogue",
        icon: IconData::FONT_AWESOME_SOLID_SYNAGOGUE,
        words: &[MappedWord {
            hanzi: "犹太会堂",
            pinyin: "Yóu tài huì táng",
            gloss: "synagogue",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:torii-gate",
        icon: IconData::FONT_AWESOME_SOLID_TORII_GATE,
        words: &[MappedWord {
            hanzi: "鸟居",
            pinyin: "niǎo jū",
            gloss: "torii gate",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:archway",
        icon: IconData::FONT_AWESOME_SOLID_ARCHWAY,
        words: &[MappedWord {
            hanzi: "拱门",
            pinyin: "gǒng mén",
            gloss: "archway",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:warehouse",
        icon: IconData::FONT_AWESOME_SOLID_WAREHOUSE,
        words: &[
            MappedWord {
                hanzi: "仓库",
                pinyin: "cāng kù",
                gloss: "warehouse",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "库房",
                pinyin: "kù fáng",
                gloss: "storehouse",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "货仓",
                pinyin: "huò cāng",
                gloss: "warehouse",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:school",
        icon: IconData::FONT_AWESOME_SOLID_SCHOOL,
        words: &[
            MappedWord {
                hanzi: "学校",
                pinyin: "xué xiào",
                gloss: "school",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "学堂",
                pinyin: "xué táng",
                gloss: "school",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "校舍",
                pinyin: "xiào shè",
                gloss: "school building",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:dungeon",
        icon: IconData::FONT_AWESOME_SOLID_DUNGEON,
        words: &[MappedWord {
            hanzi: "地牢",
            pinyin: "dì láo",
            gloss: "dungeon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:monument",
        icon: IconData::FONT_AWESOME_SOLID_MONUMENT,
        words: &[MappedWord {
            hanzi: "纪念碑",
            pinyin: "jì niàn bēi",
            gloss: "monument",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:igloo",
        icon: IconData::FONT_AWESOME_SOLID_IGLOO,
        words: &[MappedWord {
            hanzi: "冰屋",
            pinyin: "bīng wū",
            gloss: "igloo",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:city",
        icon: IconData::FONT_AWESOME_SOLID_CITY,
        words: &[
            MappedWord {
                hanzi: "都市",
                pinyin: "dū shì",
                gloss: "city",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "城市",
                pinyin: "chéng shì",
                gloss: "city",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "城镇",
                pinyin: "chéng zhèn",
                gloss: "town",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "建筑群",
                pinyin: "jiàn zhù qún",
                gloss: "cluster of buildings",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:house-chimney",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_CHIMNEY,
        words: &[MappedWord {
            hanzi: "烟囱",
            pinyin: "yān cōng",
            gloss: "chimney",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:person-booth",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_BOOTH,
        words: &[MappedWord {
            hanzi: "投票站",
            pinyin: "tóu piào zhàn",
            gloss: "polling booth",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:elevator",
        icon: IconData::FONT_AWESOME_SOLID_ELEVATOR,
        words: &[
            MappedWord {
                hanzi: "电梯",
                pinyin: "diàn tī",
                gloss: "elevator",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "升降机",
                pinyin: "shēng jiàng jī",
                gloss: "lift",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:stairs",
        icon: IconData::FONT_AWESOME_SOLID_STAIRS,
        words: &[
            MappedWord {
                hanzi: "楼梯",
                pinyin: "lóu tī",
                gloss: "stairs",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "台阶",
                pinyin: "tái jiē",
                gloss: "steps",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:vihara",
        icon: IconData::FONT_AWESOME_SOLID_VIHARA,
        words: &[MappedWord {
            hanzi: "寺院",
            pinyin: "sì yuàn",
            gloss: "Buddhist monastery",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-medical",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_MEDICAL,
        words: &[MappedWord {
            hanzi: "诊所",
            pinyin: "zhěn suǒ",
            gloss: "clinic",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:restroom",
        icon: IconData::FONT_AWESOME_SOLID_RESTROOM,
        words: &[MappedWord {
            hanzi: "公厕",
            pinyin: "gōng cè",
            gloss: "public toilet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-flag",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_FLAG,
        words: &[MappedWord {
            hanzi: "大使馆",
            pinyin: "dà shǐ guǎn",
            gloss: "embassy",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tower-observation",
        icon: IconData::FONT_AWESOME_SOLID_TOWER_OBSERVATION,
        words: &[MappedWord {
            hanzi: "瞭望塔",
            pinyin: "liào wàng tǎ",
            gloss: "observation tower",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:building-ngo",
        icon: IconData::FONT_AWESOME_SOLID_BUILDING_NGO,
        words: &[MappedWord {
            hanzi: "非政府组织",
            pinyin: "fēi zhèng fǔ zǔ zhī",
            gloss: "non-governmental organisation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:building-user",
        icon: IconData::FONT_AWESOME_SOLID_BUILDING_USER,
        words: &[MappedWord {
            hanzi: "居民楼",
            pinyin: "jū mín lóu",
            gloss: "residential building",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:building-wheat",
        icon: IconData::FONT_AWESOME_SOLID_BUILDING_WHEAT,
        words: &[MappedWord {
            hanzi: "粮仓",
            pinyin: "liáng cāng",
            gloss: "granary",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:school-flag",
        icon: IconData::FONT_AWESOME_SOLID_SCHOOL_FLAG,
        words: &[MappedWord {
            hanzi: "校园",
            pinyin: "xiào yuán",
            gloss: "school grounds",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:shop-window",
        icon: IconData::BOOTSTRAP_SHOP_WINDOW,
        words: &[MappedWord {
            hanzi: "橱窗",
            pinyin: "chú chuāng",
            gloss: "shop window",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:building",
        icon: IconData::LUCIDE_BUILDING,
        words: &[MappedWord {
            hanzi: "建筑物",
            pinyin: "jiàn zhù wù",
            gloss: "building",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:houses",
        icon: IconData::BOOTSTRAP_HOUSES,
        words: &[MappedWord {
            hanzi: "民居",
            pinyin: "mín jū",
            gloss: "residential dwellings",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:building-un",
        icon: IconData::FONT_AWESOME_SOLID_BUILDING_UN,
        words: &[MappedWord {
            hanzi: "联合国",
            pinyin: "Lián hé guó",
            gloss: "United Nations",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-chimney-crack",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_CHIMNEY_CRACK,
        words: &[MappedWord {
            hanzi: "危房",
            pinyin: "wēi fáng",
            gloss: "unsafe house",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:bricks",
        icon: IconData::BOOTSTRAP_BRICKS,
        words: &[
            MappedWord {
                hanzi: "砖",
                pinyin: "zhuān",
                gloss: "brick",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "砖块",
                pinyin: "zhuān kuài",
                gloss: "a building brick",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "墙",
                pinyin: "qiáng",
                gloss: "wall",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "墙壁",
                pinyin: "qiáng bì",
                gloss: "wall of a building",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:gopuram",
        icon: IconData::FONT_AWESOME_SOLID_GOPURAM,
        words: &[
            MappedWord {
                hanzi: "塔",
                pinyin: "tǎ",
                gloss: "tower",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "塔楼",
                pinyin: "tǎ lóu",
                gloss: "tower of a building",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "heroicons-outline:building-office",
        icon: IconData::HEROICONS_OUTLINE_BUILDING_OFFICE,
        words: &[MappedWord {
            hanzi: "办公楼",
            pinyin: "bàn gōng lóu",
            gloss: "office building",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:building",
        icon: IconData::FONT_AWESOME_SOLID_BUILDING,
        words: &[MappedWord {
            hanzi: "建筑物",
            pinyin: "jiàn zhù wù",
            gloss: "building",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tent",
        icon: IconData::FONT_AWESOME_SOLID_TENT,
        words: &[MappedWord {
            hanzi: "帐篷",
            pinyin: "zhàng peng",
            gloss: "tent",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bridge-water",
        icon: IconData::FONT_AWESOME_SOLID_BRIDGE_WATER,
        words: &[MappedWord {
            hanzi: "桥梁",
            pinyin: "qiáo liáng",
            gloss: "bridge",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:toilet-portable",
        icon: IconData::FONT_AWESOME_SOLID_TOILET_PORTABLE,
        words: &[MappedWord {
            hanzi: "公厕",
            pinyin: "gōng cè",
            gloss: "public toilet",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:building",
        icon: IconData::BOOTSTRAP_BUILDING,
        words: &[MappedWord {
            hanzi: "建筑物",
            pinyin: "jiàn zhù wù",
            gloss: "building",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:hospital",
        icon: IconData::BOOTSTRAP_HOSPITAL,
        words: &[MappedWord {
            hanzi: "医院",
            pinyin: "yī yuàn",
            gloss: "hospital",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:home",
        icon: IconData::HEROICONS_OUTLINE_HOME,
        words: &[MappedWord {
            hanzi: "房子",
            pinyin: "fáng zi",
            gloss: "house",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE,
        words: &[MappedWord {
            hanzi: "房子",
            pinyin: "fáng zi",
            gloss: "house",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-chimney-window",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_CHIMNEY_WINDOW,
        words: &[MappedWord {
            hanzi: "住宅",
            pinyin: "zhù zhái",
            gloss: "house",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:house-door",
        icon: IconData::BOOTSTRAP_HOUSE_DOOR,
        words: &[MappedWord {
            hanzi: "住宅",
            pinyin: "zhù zhái",
            gloss: "residence",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:building-library",
        icon: IconData::HEROICONS_OUTLINE_BUILDING_LIBRARY,
        words: &[MappedWord {
            hanzi: "图书馆",
            pinyin: "tú shū guǎn",
            gloss: "library",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:home-modern",
        icon: IconData::HEROICONS_OUTLINE_HOME_MODERN,
        words: &[MappedWord {
            hanzi: "住宅",
            pinyin: "zhù zhái",
            gloss: "residence",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:buildings",
        icon: IconData::BOOTSTRAP_BUILDINGS,
        words: &[MappedWord {
            hanzi: "建筑群",
            pinyin: "jiàn zhù qún",
            gloss: "group of buildings",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:home-modern",
        icon: IconData::HEROICONS_SOLID_HOME_MODERN,
        words: &[MappedWord {
            hanzi: "住宅",
            pinyin: "zhù zhái",
            gloss: "residential house",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:building-office-2",
        icon: IconData::HEROICONS_OUTLINE_BUILDING_OFFICE_2,
        words: &[MappedWord {
            hanzi: "办公楼",
            pinyin: "bàn gōng lóu",
            gloss: "office building",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:building-flag",
        icon: IconData::FONT_AWESOME_SOLID_BUILDING_FLAG,
        words: &[MappedWord {
            hanzi: "政府",
            pinyin: "zhèng fǔ",
            gloss: "government",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:badge-wc",
        icon: IconData::BOOTSTRAP_BADGE_WC,
        words: &[MappedWord {
            hanzi: "厕所",
            pinyin: "cè suǒ",
            gloss: "toilet; lavatory",
            kind: AssociationKind::Conceptual,
        }],
    },
];
