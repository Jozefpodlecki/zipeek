use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:shopping-bag",
        icon: IconData::LUCIDE_SHOPPING_BAG,
        words: &[
            MappedWord {
                hanzi: "买东西",
                pinyin: "mǎi dōng xi",
                gloss: "shop; buy things",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "商店",
                pinyin: "shāng diàn",
                gloss: "shop; store",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "购物",
                pinyin: "gòu wù",
                gloss: "shopping",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "上市",
                pinyin: "shàng shì",
                gloss: "come onto the market; go public",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "袋子",
                pinyin: "dài zi",
                gloss: "bag",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:package",
        icon: IconData::LUCIDE_PACKAGE,
        words: &[
            MappedWord {
                hanzi: "包裹",
                pinyin: "bāo guǒ",
                gloss: "parcel; wrap",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "包装",
                pinyin: "bāo zhuāng",
                gloss: "packaging; pack",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:shopping-cart",
        icon: IconData::LUCIDE_SHOPPING_CART,
        words: &[
            MappedWord {
                hanzi: "购物车",
                pinyin: "gòu wù chē",
                gloss: "shopping cart",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "手推车",
                pinyin: "shǒu tuī chē",
                gloss: "handcart",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "超市",
                pinyin: "chāo shì",
                gloss: "supermarket",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "采购",
                pinyin: "cǎi gòu",
                gloss: "purchase; procure",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:shop",
        icon: IconData::FONT_AWESOME_SOLID_SHOP,
        words: &[
            MappedWord {
                hanzi: "店铺",
                pinyin: "diàn pù",
                gloss: "shop; store",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "店面",
                pinyin: "diàn miàn",
                gloss: "storefront",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "零售",
                pinyin: "líng shòu",
                gloss: "retail",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "营业",
                pinyin: "yíng yè",
                gloss: "be open for business",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:cash-register",
        icon: IconData::FONT_AWESOME_SOLID_CASH_REGISTER,
        words: &[
            MappedWord {
                hanzi: "收银机",
                pinyin: "shōu yín jī",
                gloss: "cash register",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "收银",
                pinyin: "shōu yín",
                gloss: "receive payment",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "结账",
                pinyin: "jié zhàng",
                gloss: "settle the bill",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "收款",
                pinyin: "shōu kuǎn",
                gloss: "receive payment",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:tag",
        icon: IconData::LUCIDE_TAG,
        words: &[
            MappedWord {
                hanzi: "标签",
                pinyin: "biāo qiān",
                gloss: "label; tag",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "价签",
                pinyin: "jià qiān",
                gloss: "price tag",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "标价",
                pinyin: "biāo jià",
                gloss: "mark a price",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "标记",
                pinyin: "biāo jì",
                gloss: "mark; label",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:ticket",
        icon: IconData::LUCIDE_TICKET,
        words: &[
            MappedWord {
                hanzi: "票",
                pinyin: "piào",
                gloss: "ticket",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "门票",
                pinyin: "mén piào",
                gloss: "admission ticket",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "售票",
                pinyin: "shòu piào",
                gloss: "sell tickets",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "票价",
                pinyin: "piào jià",
                gloss: "ticket price",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "券",
                pinyin: "quàn",
                gloss: "ticket or voucher",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:concierge-bell",
        icon: IconData::LUCIDE_CONCIERGE_BELL,
        words: &[
            MappedWord {
                hanzi: "服务铃",
                pinyin: "fú wù líng",
                gloss: "service bell",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "服务台",
                pinyin: "fú wù tái",
                gloss: "service desk",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "接待",
                pinyin: "jiē dài",
                gloss: "receive guests; reception",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:box-open",
        icon: IconData::FONT_AWESOME_SOLID_BOX_OPEN,
        words: &[MappedWord {
            hanzi: "开箱",
            pinyin: "kāi xiāng",
            gloss: "unpack",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:store-slash",
        icon: IconData::FONT_AWESOME_SOLID_STORE_SLASH,
        words: &[MappedWord {
            hanzi: "停业",
            pinyin: "tíng yè",
            gloss: "close business",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cart-flatbed",
        icon: IconData::FONT_AWESOME_SOLID_CART_FLATBED,
        words: &[
            MappedWord {
                hanzi: "平板车",
                pinyin: "píng bǎn chē",
                gloss: "flatbed cart",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "推车",
                pinyin: "tuī chē",
                gloss: "wheeled trolley",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:boxes-stacked",
        icon: IconData::FONT_AWESOME_SOLID_BOXES_STACKED,
        words: &[MappedWord {
            hanzi: "库存",
            pinyin: "kù cún",
            gloss: "stock inventory",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:truck-fast",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK_FAST,
        words: &[MappedWord {
            hanzi: "快递",
            pinyin: "kuài dì",
            gloss: "express delivery",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pallet",
        icon: IconData::FONT_AWESOME_SOLID_PALLET,
        words: &[MappedWord {
            hanzi: "托盘",
            pinyin: "tuō pán",
            gloss: "pallet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-holding-heart",
        icon: IconData::FONT_AWESOME_SOLID_HAND_HOLDING_HEART,
        words: &[MappedWord {
            hanzi: "慈善",
            pinyin: "cí shàn",
            gloss: "charity",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hands-holding-child",
        icon: IconData::FONT_AWESOME_SOLID_HANDS_HOLDING_CHILD,
        words: &[MappedWord {
            hanzi: "抚养",
            pinyin: "fǔ yǎng",
            gloss: "raise a child",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hands-holding-circle",
        icon: IconData::FONT_AWESOME_SOLID_HANDS_HOLDING_CIRCLE,
        words: &[MappedWord {
            hanzi: "团结",
            pinyin: "tuán jié",
            gloss: "unity; solidarity",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:industry",
        icon: IconData::FONT_AWESOME_SOLID_INDUSTRY,
        words: &[MappedWord {
            hanzi: "产业",
            pinyin: "chǎn yè",
            gloss: "industry",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:shop-slash",
        icon: IconData::FONT_AWESOME_SOLID_SHOP_SLASH,
        words: &[MappedWord {
            hanzi: "歇业",
            pinyin: "xiē yè",
            gloss: "close a business",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:rectangle-ad",
        icon: IconData::FONT_AWESOME_SOLID_RECTANGLE_AD,
        words: &[MappedWord {
            hanzi: "广告牌",
            pinyin: "guǎng gào pái",
            gloss: "advertising sign",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:business-time",
        icon: IconData::FONT_AWESOME_SOLID_BUSINESS_TIME,
        words: &[MappedWord {
            hanzi: "工时",
            pinyin: "gōng shí",
            gloss: "hours of work",
            kind: AssociationKind::Conceptual,
        }],
    },
];
