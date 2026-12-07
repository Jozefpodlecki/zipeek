use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:utensils",
        icon: IconData::LUCIDE_UTENSILS,
        words: &[
            MappedWord {
                hanzi: "吃饭",
                pinyin: "chī fàn",
                gloss: "eat a meal",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "餐厅",
                pinyin: "cān tīng",
                gloss: "restaurant; dining room",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "筷子",
                pinyin: "kuài zi",
                gloss: "chopsticks",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "餐具",
                pinyin: "cān jù",
                gloss: "tableware",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "菜",
                pinyin: "cài",
                gloss: "dish; vegetable",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "盘",
                pinyin: "pán",
                gloss: "plate; tray",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "碗",
                pinyin: "wǎn",
                gloss: "bowl",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:apple",
        icon: IconData::LUCIDE_APPLE,
        words: &[
            MappedWord {
                hanzi: "苹果",
                pinyin: "píng guǒ",
                gloss: "apple",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "果实",
                pinyin: "guǒ shí",
                gloss: "fruit; fruit of a plant",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "水果",
                pinyin: "shuǐ guǒ",
                gloss: "fruit",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:banana",
        icon: IconData::LUCIDE_BANANA,
        words: &[
            MappedWord {
                hanzi: "香蕉",
                pinyin: "xiāng jiāo",
                gloss: "banana",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "香蕉皮",
                pinyin: "xiāng jiāo pí",
                gloss: "banana peel",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cherry",
        icon: IconData::LUCIDE_CHERRY,
        words: &[
            MappedWord {
                hanzi: "樱桃",
                pinyin: "yīng táo",
                gloss: "cherry",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "车厘子",
                pinyin: "chē lí zi",
                gloss: "sweet cherry",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:grape",
        icon: IconData::LUCIDE_GRAPE,
        words: &[
            MappedWord {
                hanzi: "葡萄",
                pinyin: "pú tao",
                gloss: "grape",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "葡萄干",
                pinyin: "pú tao gān",
                gloss: "raisins",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "葡萄藤",
                pinyin: "pú tao téng",
                gloss: "grapevine",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "葡萄园",
                pinyin: "pú tao yuán",
                gloss: "vineyard",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:citrus",
        icon: IconData::LUCIDE_CITRUS,
        words: &[
            MappedWord {
                hanzi: "柑橘",
                pinyin: "gān jú",
                gloss: "citrus fruit",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "橘子",
                pinyin: "jú zi",
                gloss: "mandarin orange",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "橙子",
                pinyin: "chéng zi",
                gloss: "orange",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "柠檬",
                pinyin: "níng méng",
                gloss: "lemon",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "橘",
                pinyin: "jú",
                gloss: "mandarin orange",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:carrot",
        icon: IconData::LUCIDE_CARROT,
        words: &[
            MappedWord {
                hanzi: "胡萝卜",
                pinyin: "hú luó bo",
                gloss: "carrot",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蔬菜",
                pinyin: "shū cài",
                gloss: "vegetables",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "红萝卜",
                pinyin: "hóng luó bo",
                gloss: "carrot",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:egg",
        icon: IconData::LUCIDE_EGG,
        words: &[
            MappedWord {
                hanzi: "鸡蛋",
                pinyin: "jī dàn",
                gloss: "chicken egg",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蛋",
                pinyin: "dàn",
                gloss: "egg",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "蛋壳",
                pinyin: "dàn ké",
                gloss: "eggshell",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "蛋黄",
                pinyin: "dàn huáng",
                gloss: "egg yolk",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "蛋白",
                pinyin: "dàn bái",
                gloss: "egg white; protein",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "煎蛋",
                pinyin: "jiān dàn",
                gloss: "fried egg",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "埙",
                pinyin: "xūn",
                gloss: "egg-shaped Chinese clay wind instrument",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:drumstick",
        icon: IconData::LUCIDE_DRUMSTICK,
        words: &[
            MappedWord {
                hanzi: "鸡腿",
                pinyin: "jī tuǐ",
                gloss: "chicken drumstick",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "鸡肉",
                pinyin: "jī ròu",
                gloss: "chicken meat",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "肉类",
                pinyin: "ròu lèi",
                gloss: "meat",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "鸡翅",
                pinyin: "jī chì",
                gloss: "chicken wing",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:croissant",
        icon: IconData::LUCIDE_CROISSANT,
        words: &[
            MappedWord {
                hanzi: "牛角面包",
                pinyin: "niú jiǎo miàn bāo",
                gloss: "croissant",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "羊角面包",
                pinyin: "yáng jiǎo miàn bāo",
                gloss: "croissant",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "面包",
                pinyin: "miàn bāo",
                gloss: "bread",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "烘焙",
                pinyin: "hōng bèi",
                gloss: "baking",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cookie",
        icon: IconData::LUCIDE_COOKIE,
        words: &[
            MappedWord {
                hanzi: "饼干",
                pinyin: "bǐng gān",
                gloss: "biscuit; cookie",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "曲奇",
                pinyin: "qū qí",
                gloss: "cookie",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "点心",
                pinyin: "diǎn xin",
                gloss: "snack; pastry",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:cake",
        icon: IconData::LUCIDE_CAKE,
        words: &[
            MappedWord {
                hanzi: "蛋糕",
                pinyin: "dàn gāo",
                gloss: "cake",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "甜点",
                pinyin: "tián diǎn",
                gloss: "dessert",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "生日蛋糕",
                pinyin: "shēng rì dàn gāo",
                gloss: "birthday cake",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "糕点",
                pinyin: "gāo diǎn",
                gloss: "cakes and pastries",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:ice-cream",
        icon: IconData::LUCIDE_ICE_CREAM,
        words: &[
            MappedWord {
                hanzi: "冰淇淋",
                pinyin: "bīng qí lín",
                gloss: "ice cream",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "冰激凌",
                pinyin: "bīng jī líng",
                gloss: "ice cream",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "甜筒",
                pinyin: "tián tǒng",
                gloss: "ice cream cone",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "冰糕",
                pinyin: "bīng gāo",
                gloss: "ice cream",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:pizza",
        icon: IconData::LUCIDE_PIZZA,
        words: &[
            MappedWord {
                hanzi: "披萨",
                pinyin: "pī sà",
                gloss: "pizza",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "比萨饼",
                pinyin: "bǐ sà bǐng",
                gloss: "pizza",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "比萨",
                pinyin: "bǐ sà",
                gloss: "pizza",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:cheese",
        icon: IconData::FONT_AWESOME_SOLID_CHEESE,
        words: &[
            MappedWord {
                hanzi: "奶酪",
                pinyin: "nǎi lào",
                gloss: "cheese",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "芝士",
                pinyin: "zhī shì",
                gloss: "cheese",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "乳制品",
                pinyin: "rǔ zhì pǐn",
                gloss: "dairy products",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hotdog",
        icon: IconData::FONT_AWESOME_SOLID_HOTDOG,
        words: &[
            MappedWord {
                hanzi: "热狗",
                pinyin: "rè gǒu",
                gloss: "hot dog",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "香肠",
                pinyin: "xiāng cháng",
                gloss: "sausage",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:chef-hat",
        icon: IconData::LUCIDE_CHEF_HAT,
        words: &[
            MappedWord {
                hanzi: "厨师帽",
                pinyin: "chú shī mào",
                gloss: "chef's hat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "厨师",
                pinyin: "chú shī",
                gloss: "cook; chef",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "烹饪",
                pinyin: "pēng rèn",
                gloss: "cook food",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "做饭",
                pinyin: "zuò fàn",
                gloss: "prepare a meal",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "烹调",
                pinyin: "pēng tiáo",
                gloss: "cook; culinary preparation",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "厨艺",
                pinyin: "chú yì",
                gloss: "cooking skill",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "厨子",
                pinyin: "chú zi",
                gloss: "cook",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "大厨",
                pinyin: "dà chú",
                gloss: "chef",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下厨",
                pinyin: "xià chú",
                gloss: "cook a meal",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:spoon",
        icon: IconData::FONT_AWESOME_SOLID_SPOON,
        words: &[
            MappedWord {
                hanzi: "勺子",
                pinyin: "sháo zi",
                gloss: "spoon",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "汤匙",
                pinyin: "tāng chí",
                gloss: "tablespoon; soup spoon",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "勺",
                pinyin: "sháo",
                gloss: "spoon; ladle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "舀",
                pinyin: "yǎo",
                gloss: "scoop; ladle",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "匙",
                pinyin: "chí",
                gloss: "spoon",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:microwave",
        icon: IconData::LUCIDE_MICROWAVE,
        words: &[
            MappedWord {
                hanzi: "微波炉",
                pinyin: "wēi bō lú",
                gloss: "microwave oven",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "微波",
                pinyin: "wēi bō",
                gloss: "microwave",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "加热",
                pinyin: "jiā rè",
                gloss: "heat up",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:refrigerator",
        icon: IconData::LUCIDE_REFRIGERATOR,
        words: &[
            MappedWord {
                hanzi: "冰箱",
                pinyin: "bīng xiāng",
                gloss: "refrigerator",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "电冰箱",
                pinyin: "diàn bīng xiāng",
                gloss: "refrigerator",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "冷藏",
                pinyin: "lěng cáng",
                gloss: "refrigerate",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "保鲜",
                pinyin: "bǎo xiān",
                gloss: "keep fresh",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "冷冻",
                pinyin: "lěng dòng",
                gloss: "freeze",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:fire-burner",
        icon: IconData::FONT_AWESOME_SOLID_FIRE_BURNER,
        words: &[
            MappedWord {
                hanzi: "炉灶",
                pinyin: "lú zào",
                gloss: "cooking stove",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "灶",
                pinyin: "zào",
                gloss: "stove",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "灶台",
                pinyin: "zào tái",
                gloss: "stovetop",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:sink",
        icon: IconData::FONT_AWESOME_SOLID_SINK,
        words: &[
            MappedWord {
                hanzi: "水槽",
                pinyin: "shuǐ cáo",
                gloss: "sink",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "洗碗池",
                pinyin: "xǐ wǎn chí",
                gloss: "kitchen sink",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "洗碗",
                pinyin: "xǐ wǎn",
                gloss: "wash dishes",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:bread-slice",
        icon: IconData::FONT_AWESOME_SOLID_BREAD_SLICE,
        words: &[
            MappedWord {
                hanzi: "面包片",
                pinyin: "miàn bāo piàn",
                gloss: "slice of bread",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "吐司",
                pinyin: "tǔ sī",
                gloss: "sliced bread; toast",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:pepper-hot",
        icon: IconData::FONT_AWESOME_SOLID_PEPPER_HOT,
        words: &[MappedWord {
            hanzi: "辣椒",
            pinyin: "là jiāo",
            gloss: "chilli pepper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bowl-rice",
        icon: IconData::FONT_AWESOME_SOLID_BOWL_RICE,
        words: &[
            MappedWord {
                hanzi: "米饭",
                pinyin: "mǐ fàn",
                gloss: "cooked rice",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "白米饭",
                pinyin: "bái mǐ fàn",
                gloss: "cooked white rice",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:jar",
        icon: IconData::FONT_AWESOME_SOLID_JAR,
        words: &[MappedWord {
            hanzi: "罐子",
            pinyin: "guàn zi",
            gloss: "jar",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:blender",
        icon: IconData::FONT_AWESOME_SOLID_BLENDER,
        words: &[MappedWord {
            hanzi: "搅拌机",
            pinyin: "jiǎo bàn jī",
            gloss: "blender",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:kitchen-set",
        icon: IconData::FONT_AWESOME_SOLID_KITCHEN_SET,
        words: &[MappedWord {
            hanzi: "炊具",
            pinyin: "chuī jù",
            gloss: "cooking utensils",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bacon",
        icon: IconData::FONT_AWESOME_SOLID_BACON,
        words: &[MappedWord {
            hanzi: "培根",
            pinyin: "péi gēn",
            gloss: "bacon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:burger",
        icon: IconData::FONT_AWESOME_SOLID_BURGER,
        words: &[
            MappedWord {
                hanzi: "汉堡包",
                pinyin: "hàn bǎo bāo",
                gloss: "hamburger",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "汉堡",
                pinyin: "hàn bǎo",
                gloss: "hamburger",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:bottle-water",
        icon: IconData::FONT_AWESOME_SOLID_BOTTLE_WATER,
        words: &[MappedWord {
            hanzi: "瓶装水",
            pinyin: "píng zhuāng shuǐ",
            gloss: "bottled water",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:plate-wheat",
        icon: IconData::FONT_AWESOME_SOLID_PLATE_WHEAT,
        words: &[MappedWord {
            hanzi: "粮食",
            pinyin: "liáng shi",
            gloss: "grain",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:jar-wheat",
        icon: IconData::FONT_AWESOME_SOLID_JAR_WHEAT,
        words: &[MappedWord {
            hanzi: "面粉",
            pinyin: "miàn fěn",
            gloss: "flour",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:egg-fried",
        icon: IconData::LUCIDE_EGG_FRIED,
        words: &[MappedWord {
            hanzi: "荷包蛋",
            pinyin: "hé bāo dàn",
            gloss: "fried egg",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bowl-food",
        icon: IconData::FONT_AWESOME_SOLID_BOWL_FOOD,
        words: &[MappedWord {
            hanzi: "饭碗",
            pinyin: "fàn wǎn",
            gloss: "rice bowl",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cookie-bite",
        icon: IconData::FONT_AWESOME_SOLID_COOKIE_BITE,
        words: &[
            MappedWord {
                hanzi: "咬",
                pinyin: "yǎo",
                gloss: "bite",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "啃",
                pinyin: "kěn",
                gloss: "gnaw or nibble",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "吃",
                pinyin: "chī",
                gloss: "eat",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:carrot",
        icon: IconData::FONT_AWESOME_SOLID_CARROT,
        words: &[MappedWord {
            hanzi: "胡萝卜",
            pinyin: "hú luó bo",
            gloss: "carrot",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cookie",
        icon: IconData::FONT_AWESOME_SOLID_COOKIE,
        words: &[MappedWord {
            hanzi: "饼干",
            pinyin: "bǐng gān",
            gloss: "biscuit; cookie",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:egg",
        icon: IconData::FONT_AWESOME_SOLID_EGG,
        words: &[MappedWord {
            hanzi: "鸡蛋",
            pinyin: "jī dàn",
            gloss: "chicken egg",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ice-cream",
        icon: IconData::FONT_AWESOME_SOLID_ICE_CREAM,
        words: &[MappedWord {
            hanzi: "冰淇淋",
            pinyin: "bīng qí lín",
            gloss: "ice cream",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:lemon",
        icon: IconData::FONT_AWESOME_SOLID_LEMON,
        words: &[MappedWord {
            hanzi: "柠檬",
            pinyin: "níng méng",
            gloss: "lemon",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pizza-slice",
        icon: IconData::FONT_AWESOME_SOLID_PIZZA_SLICE,
        words: &[MappedWord {
            hanzi: "比萨饼",
            pinyin: "bǐ sà bǐng",
            gloss: "pizza",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:egg-fried",
        icon: IconData::BOOTSTRAP_EGG_FRIED,
        words: &[MappedWord {
            hanzi: "荷包蛋",
            pinyin: "hé bāo dàn",
            gloss: "fried egg",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:cake",
        icon: IconData::HEROICONS_OUTLINE_CAKE,
        words: &[MappedWord {
            hanzi: "蛋糕",
            pinyin: "dàn gāo",
            gloss: "cake",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:apple-whole",
        icon: IconData::FONT_AWESOME_SOLID_APPLE_WHOLE,
        words: &[MappedWord {
            hanzi: "苹果",
            pinyin: "píng guǒ",
            gloss: "apple",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:drumstick-bite",
        icon: IconData::FONT_AWESOME_SOLID_DRUMSTICK_BITE,
        words: &[MappedWord {
            hanzi: "鸡腿",
            pinyin: "jī tuǐ",
            gloss: "chicken drumstick",
            kind: AssociationKind::Direct,
        }],
    },
];
