use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:scale",
        icon: IconData::LUCIDE_SCALE,
        words: &[
            MappedWord {
                hanzi: "平衡",
                pinyin: "píng héng",
                gloss: "balance; equilibrium",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "天平",
                pinyin: "tiān píng",
                gloss: "balance scale",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "公平",
                pinyin: "gōng píng",
                gloss: "fair; impartial",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "法",
                pinyin: "fǎ",
                gloss: "law; method",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上诉",
                pinyin: "shàng sù",
                gloss: "appeal a judicial decision",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:banknote",
        icon: IconData::LUCIDE_BANKNOTE,
        words: &[
            MappedWord {
                hanzi: "钞票",
                pinyin: "chāo piào",
                gloss: "banknote",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "纸币",
                pinyin: "zhǐ bì",
                gloss: "paper money",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "现金",
                pinyin: "xiàn jīn",
                gloss: "cash",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "钱",
                pinyin: "qián",
                gloss: "money",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:coins",
        icon: IconData::LUCIDE_COINS,
        words: &[
            MappedWord {
                hanzi: "硬币",
                pinyin: "yìng bì",
                gloss: "coin",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "铜钱",
                pinyin: "tóng qián",
                gloss: "copper coin",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "零钱",
                pinyin: "líng qián",
                gloss: "small change",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "钱币",
                pinyin: "qián bì",
                gloss: "coins or money",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "金钱",
                pinyin: "jīn qián",
                gloss: "money",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "钱财",
                pinyin: "qián cái",
                gloss: "money and wealth",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:credit-card",
        icon: IconData::LUCIDE_CREDIT_CARD,
        words: &[
            MappedWord {
                hanzi: "信用卡",
                pinyin: "xìn yòng kǎ",
                gloss: "credit card",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "银行卡",
                pinyin: "yín háng kǎ",
                gloss: "bank card",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "刷卡",
                pinyin: "shuā kǎ",
                gloss: "pay by card",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "支付",
                pinyin: "zhī fù",
                gloss: "pay; payment",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "贷记卡",
                pinyin: "dài jì kǎ",
                gloss: "credit card",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:wallet",
        icon: IconData::LUCIDE_WALLET,
        words: &[
            MappedWord {
                hanzi: "钱包",
                pinyin: "qián bāo",
                gloss: "wallet",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "钱夹",
                pinyin: "qián jiā",
                gloss: "wallet; money clip",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:piggy-bank",
        icon: IconData::LUCIDE_PIGGY_BANK,
        words: &[
            MappedWord {
                hanzi: "储蓄罐",
                pinyin: "chǔ xù guàn",
                gloss: "piggy bank",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "存钱罐",
                pinyin: "cún qián guàn",
                gloss: "piggy bank",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "储蓄",
                pinyin: "chǔ xù",
                gloss: "savings; save money",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "存钱",
                pinyin: "cún qián",
                gloss: "save money; deposit money",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "扑满",
                pinyin: "pū mǎn",
                gloss: "coin bank",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:dollar-sign",
        icon: IconData::LUCIDE_DOLLAR_SIGN,
        words: &[
            MappedWord {
                hanzi: "美元",
                pinyin: "měi yuán",
                gloss: "US dollar",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "美金",
                pinyin: "měi jīn",
                gloss: "US dollars",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:euro",
        icon: IconData::LUCIDE_EURO,
        words: &[MappedWord {
            hanzi: "欧元",
            pinyin: "ōu yuán",
            gloss: "euro",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:pound-sterling",
        icon: IconData::LUCIDE_POUND_STERLING,
        words: &[MappedWord {
            hanzi: "英镑",
            pinyin: "yīng bàng",
            gloss: "pound sterling",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:japanese-yen",
        icon: IconData::LUCIDE_JAPANESE_YEN,
        words: &[
            MappedWord {
                hanzi: "日元",
                pinyin: "rì yuán",
                gloss: "Japanese yen",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "日圆",
                pinyin: "rì yuán",
                gloss: "Japanese yen",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bitcoin",
        icon: IconData::LUCIDE_BITCOIN,
        words: &[
            MappedWord {
                hanzi: "比特币",
                pinyin: "bǐ tè bì",
                gloss: "Bitcoin",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "加密货币",
                pinyin: "jiā mì huò bì",
                gloss: "cryptocurrency",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:trending-up",
        icon: IconData::LUCIDE_TRENDING_UP,
        words: &[
            MappedWord {
                hanzi: "增长",
                pinyin: "zēng zhǎng",
                gloss: "grow; increase",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "增幅",
                pinyin: "zēng fú",
                gloss: "rate of increase",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "升值",
                pinyin: "shēng zhí",
                gloss: "appreciate in value",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:trending-down",
        icon: IconData::LUCIDE_TRENDING_DOWN,
        words: &[
            MappedWord {
                hanzi: "衰退",
                pinyin: "shuāi tuì",
                gloss: "decline; recession",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "贬值",
                pinyin: "biǎn zhí",
                gloss: "depreciate in value",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "跌幅",
                pinyin: "diē fú",
                gloss: "rate of decline",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:percent",
        icon: IconData::LUCIDE_PERCENT,
        words: &[
            MappedWord {
                hanzi: "百分比",
                pinyin: "bǎi fēn bǐ",
                gloss: "percentage",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "百分数",
                pinyin: "bǎi fēn shù",
                gloss: "percentage",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "折扣",
                pinyin: "zhé kòu",
                gloss: "discount",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "比率",
                pinyin: "bǐ lǜ",
                gloss: "ratio; rate",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "百分号",
                pinyin: "bǎi fēn hào",
                gloss: "percent sign",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:calculator",
        icon: IconData::LUCIDE_CALCULATOR,
        words: &[
            MappedWord {
                hanzi: "计算器",
                pinyin: "jì suàn qì",
                gloss: "calculator",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "计算",
                pinyin: "jì suàn",
                gloss: "calculate",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "运算",
                pinyin: "yùn suàn",
                gloss: "computation",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "核算",
                pinyin: "hé suàn",
                gloss: "calculate; account for",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:gavel",
        icon: IconData::FONT_AWESOME_SOLID_GAVEL,
        words: &[
            MappedWord {
                hanzi: "法槌",
                pinyin: "fǎ chuí",
                gloss: "judge's gavel",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "法院",
                pinyin: "fǎ yuàn",
                gloss: "court of law",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "法官",
                pinyin: "fǎ guān",
                gloss: "judge",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "判决",
                pinyin: "pàn jué",
                gloss: "judgment; verdict",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "裁决",
                pinyin: "cái jué",
                gloss: "judicial ruling",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:sack-dollar",
        icon: IconData::FONT_AWESOME_SOLID_SACK_DOLLAR,
        words: &[MappedWord {
            hanzi: "钱袋",
            pinyin: "qián dài",
            gloss: "money sack",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:money-check",
        icon: IconData::FONT_AWESOME_SOLID_MONEY_CHECK,
        words: &[MappedWord {
            hanzi: "支票",
            pinyin: "zhī piào",
            gloss: "cheque",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:stamp",
        icon: IconData::FONT_AWESOME_SOLID_STAMP,
        words: &[MappedWord {
            hanzi: "印章",
            pinyin: "yìn zhāng",
            gloss: "stamp",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-invoice",
        icon: IconData::FONT_AWESOME_SOLID_FILE_INVOICE,
        words: &[MappedWord {
            hanzi: "发票",
            pinyin: "fā piào",
            gloss: "invoice",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:swiss-franc",
        icon: IconData::LUCIDE_SWISS_FRANC,
        words: &[MappedWord {
            hanzi: "瑞士法郎",
            pinyin: "Ruì shì fǎ láng",
            gloss: "Swiss franc",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:money-bill-transfer",
        icon: IconData::FONT_AWESOME_SOLID_MONEY_BILL_TRANSFER,
        words: &[MappedWord {
            hanzi: "汇款",
            pinyin: "huì kuǎn",
            gloss: "remittance",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:rupee-sign",
        icon: IconData::FONT_AWESOME_SOLID_RUPEE_SIGN,
        words: &[MappedWord {
            hanzi: "卢比",
            pinyin: "lú bǐ",
            gloss: "rupee",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ruble-sign",
        icon: IconData::FONT_AWESOME_SOLID_RUBLE_SIGN,
        words: &[MappedWord {
            hanzi: "卢布",
            pinyin: "lú bù",
            gloss: "rouble",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:won-sign",
        icon: IconData::FONT_AWESOME_SOLID_WON_SIGN,
        words: &[MappedWord {
            hanzi: "韩元",
            pinyin: "hán yuán",
            gloss: "Korean won",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:lira-sign",
        icon: IconData::FONT_AWESOME_SOLID_LIRA_SIGN,
        words: &[MappedWord {
            hanzi: "里拉",
            pinyin: "lǐ lā",
            gloss: "lira",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:baht-sign",
        icon: IconData::FONT_AWESOME_SOLID_BAHT_SIGN,
        words: &[MappedWord {
            hanzi: "泰铢",
            pinyin: "Tài zhū",
            gloss: "Thai baht",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:peso-sign",
        icon: IconData::FONT_AWESOME_SOLID_PESO_SIGN,
        words: &[MappedWord {
            hanzi: "比索",
            pinyin: "bǐ suǒ",
            gloss: "peso",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:vault",
        icon: IconData::FONT_AWESOME_SOLID_VAULT,
        words: &[MappedWord {
            hanzi: "金库",
            pinyin: "jīn kù",
            gloss: "vault",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-contract",
        icon: IconData::FONT_AWESOME_SOLID_FILE_CONTRACT,
        words: &[MappedWord {
            hanzi: "契约",
            pinyin: "qì yuē",
            gloss: "contract",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-holding-dollar",
        icon: IconData::FONT_AWESOME_SOLID_HAND_HOLDING_DOLLAR,
        words: &[MappedWord {
            hanzi: "捐款",
            pinyin: "juān kuǎn",
            gloss: "donation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:dong-sign",
        icon: IconData::FONT_AWESOME_SOLID_DONG_SIGN,
        words: &[MappedWord {
            hanzi: "越南盾",
            pinyin: "Yuè nán dùn",
            gloss: "Vietnamese dong",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tenge-sign",
        icon: IconData::FONT_AWESOME_SOLID_TENGE_SIGN,
        words: &[MappedWord {
            hanzi: "坚戈",
            pinyin: "jiān gē",
            gloss: "tenge",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:franc-sign",
        icon: IconData::FONT_AWESOME_SOLID_FRANC_SIGN,
        words: &[MappedWord {
            hanzi: "法郎",
            pinyin: "fǎ láng",
            gloss: "franc",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:receipt",
        icon: IconData::FONT_AWESOME_SOLID_RECEIPT,
        words: &[MappedWord {
            hanzi: "收据",
            pinyin: "shōu jù",
            gloss: "receipt",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-invoice-dollar",
        icon: IconData::FONT_AWESOME_SOLID_FILE_INVOICE_DOLLAR,
        words: &[MappedWord {
            hanzi: "账单",
            pinyin: "zhàng dān",
            gloss: "bill",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:building-columns",
        icon: IconData::FONT_AWESOME_SOLID_BUILDING_COLUMNS,
        words: &[MappedWord {
            hanzi: "银行",
            pinyin: "yín háng",
            gloss: "bank",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:scale-unbalanced",
        icon: IconData::FONT_AWESOME_SOLID_SCALE_UNBALANCED,
        words: &[MappedWord {
            hanzi: "不平衡",
            pinyin: "bù píng héng",
            gloss: "imbalance",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:landmark-dome",
        icon: IconData::FONT_AWESOME_SOLID_LANDMARK_DOME,
        words: &[MappedWord {
            hanzi: "议会",
            pinyin: "yì huì",
            gloss: "parliament",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:money-bill-trend-up",
        icon: IconData::FONT_AWESOME_SOLID_MONEY_BILL_TREND_UP,
        words: &[MappedWord {
            hanzi: "增值",
            pinyin: "zēng zhí",
            gloss: "appreciate in value",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:currency-exchange",
        icon: IconData::BOOTSTRAP_CURRENCY_EXCHANGE,
        words: &[MappedWord {
            hanzi: "兑换",
            pinyin: "duì huàn",
            gloss: "exchange currency",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:cash-coin",
        icon: IconData::BOOTSTRAP_CASH_COIN,
        words: &[MappedWord {
            hanzi: "找零",
            pinyin: "zhǎo líng",
            gloss: "give change",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:graph-up-arrow",
        icon: IconData::BOOTSTRAP_GRAPH_UP_ARROW,
        words: &[MappedWord {
            hanzi: "增长率",
            pinyin: "zēng zhǎng lǜ",
            gloss: "growth rate",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:currency",
        icon: IconData::LUCIDE_CURRENCY,
        words: &[MappedWord {
            hanzi: "货币",
            pinyin: "huò bì",
            gloss: "currency",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:cash",
        icon: IconData::BOOTSTRAP_CASH,
        words: &[MappedWord {
            hanzi: "现款",
            pinyin: "xiàn kuǎn",
            gloss: "cash payment",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:law-16",
        icon: IconData::OCTICONS_LAW_16,
        words: &[MappedWord {
            hanzi: "法律",
            pinyin: "fǎ lǜ",
            gloss: "law",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:lari-sign",
        icon: IconData::FONT_AWESOME_SOLID_LARI_SIGN,
        words: &[MappedWord {
            hanzi: "拉里",
            pinyin: "lā lǐ",
            gloss: "lari",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:brazilian-real-sign",
        icon: IconData::FONT_AWESOME_SOLID_BRAZILIAN_REAL_SIGN,
        words: &[MappedWord {
            hanzi: "雷亚尔",
            pinyin: "léi yà ěr",
            gloss: "Brazilian real",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:rupiah-sign",
        icon: IconData::FONT_AWESOME_SOLID_RUPIAH_SIGN,
        words: &[MappedWord {
            hanzi: "印尼盾",
            pinyin: "Yìn ní dùn",
            gloss: "Indonesian rupiah",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:litecoin-sign",
        icon: IconData::FONT_AWESOME_SOLID_LITECOIN_SIGN,
        words: &[MappedWord {
            hanzi: "莱特币",
            pinyin: "Lái tè bì",
            gloss: "litecoin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:circle-dollar-to-slot",
        icon: IconData::FONT_AWESOME_SOLID_CIRCLE_DOLLAR_TO_SLOT,
        words: &[MappedWord {
            hanzi: "投币",
            pinyin: "tóu bì",
            gloss: "insert a coin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:sack-xmark",
        icon: IconData::FONT_AWESOME_SOLID_SACK_XMARK,
        words: &[MappedWord {
            hanzi: "破产",
            pinyin: "pò chǎn",
            gloss: "bankruptcy",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cent-sign",
        icon: IconData::FONT_AWESOME_SOLID_CENT_SIGN,
        words: &[MappedWord {
            hanzi: "美分",
            pinyin: "Měi fēn",
            gloss: "US cent",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:kip-sign",
        icon: IconData::FONT_AWESOME_SOLID_KIP_SIGN,
        words: &[MappedWord {
            hanzi: "基普",
            pinyin: "jī pǔ",
            gloss: "kip currency",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-trend-up",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_TREND_UP,
        words: &[MappedWord {
            hanzi: "涨势",
            pinyin: "zhǎng shì",
            gloss: "upward trend",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:calculator",
        icon: IconData::FONT_AWESOME_SOLID_CALCULATOR,
        words: &[MappedWord {
            hanzi: "计算器",
            pinyin: "jì suàn qì",
            gloss: "calculator",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:coins",
        icon: IconData::FONT_AWESOME_SOLID_COINS,
        words: &[MappedWord {
            hanzi: "硬币",
            pinyin: "yìng bì",
            gloss: "coin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:credit-card",
        icon: IconData::FONT_AWESOME_SOLID_CREDIT_CARD,
        words: &[MappedWord {
            hanzi: "信用卡",
            pinyin: "xìn yòng kǎ",
            gloss: "credit card",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:wallet",
        icon: IconData::FONT_AWESOME_SOLID_WALLET,
        words: &[MappedWord {
            hanzi: "钱包",
            pinyin: "qián bāo",
            gloss: "wallet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:money-bills",
        icon: IconData::FONT_AWESOME_SOLID_MONEY_BILLS,
        words: &[MappedWord {
            hanzi: "钞票",
            pinyin: "chāo piào",
            gloss: "banknotes",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:calculator",
        icon: IconData::BOOTSTRAP_CALCULATOR,
        words: &[MappedWord {
            hanzi: "计算器",
            pinyin: "jì suàn qì",
            gloss: "calculator",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:receipt",
        icon: IconData::BOOTSTRAP_RECEIPT,
        words: &[MappedWord {
            hanzi: "收据",
            pinyin: "shōu jù",
            gloss: "receipt",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:scale",
        icon: IconData::HEROICONS_OUTLINE_SCALE,
        words: &[MappedWord {
            hanzi: "天平",
            pinyin: "tiān píng",
            gloss: "balance scale",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:wallet",
        icon: IconData::HEROICONS_OUTLINE_WALLET,
        words: &[MappedWord {
            hanzi: "钱包",
            pinyin: "qián bāo",
            gloss: "wallet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:gavel",
        icon: IconData::LUCIDE_GAVEL,
        words: &[MappedWord {
            hanzi: "法槌",
            pinyin: "fǎ chuí",
            gloss: "judge's gavel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:credit-card-2-back",
        icon: IconData::BOOTSTRAP_CREDIT_CARD_2_BACK,
        words: &[MappedWord {
            hanzi: "磁条",
            pinyin: "cí tiáo",
            gloss: "magnetic stripe",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:magnifying-glass-dollar",
        icon: IconData::FONT_AWESOME_SOLID_MAGNIFYING_GLASS_DOLLAR,
        words: &[MappedWord {
            hanzi: "估价",
            pinyin: "gū jià",
            gloss: "valuation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:money-check-dollar",
        icon: IconData::FONT_AWESOME_SOLID_MONEY_CHECK_DOLLAR,
        words: &[MappedWord {
            hanzi: "支票",
            pinyin: "zhī piào",
            gloss: "cheque",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:safe-2",
        icon: IconData::BOOTSTRAP_SAFE_2,
        words: &[MappedWord {
            hanzi: "保险柜",
            pinyin: "bǎo xiǎn guì",
            gloss: "safe",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:banknotes",
        icon: IconData::HEROICONS_OUTLINE_BANKNOTES,
        words: &[MappedWord {
            hanzi: "纸币",
            pinyin: "zhǐ bì",
            gloss: "banknotes",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:money-bill-wave",
        icon: IconData::FONT_AWESOME_SOLID_MONEY_BILL_WAVE,
        words: &[MappedWord {
            hanzi: "钞票",
            pinyin: "chāo piào",
            gloss: "banknote",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cash-stack",
        icon: IconData::BOOTSTRAP_CASH_STACK,
        words: &[MappedWord {
            hanzi: "现金",
            pinyin: "xiàn jīn",
            gloss: "cash",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chart-column",
        icon: IconData::FONT_AWESOME_SOLID_CHART_COLUMN,
        words: &[MappedWord {
            hanzi: "柱状图",
            pinyin: "zhù zhuàng tú",
            gloss: "column chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chart-pie",
        icon: IconData::FONT_AWESOME_SOLID_CHART_PIE,
        words: &[MappedWord {
            hanzi: "饼图",
            pinyin: "bǐng tú",
            gloss: "pie chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:credit-card-2-front",
        icon: IconData::BOOTSTRAP_CREDIT_CARD_2_FRONT,
        words: &[MappedWord {
            hanzi: "信用卡",
            pinyin: "xìn yòng kǎ",
            gloss: "credit card",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:graph-down",
        icon: IconData::BOOTSTRAP_GRAPH_DOWN,
        words: &[MappedWord {
            hanzi: "下降",
            pinyin: "xià jiàng",
            gloss: "decline",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:graph-up",
        icon: IconData::BOOTSTRAP_GRAPH_UP,
        words: &[MappedWord {
            hanzi: "上升",
            pinyin: "shàng shēng",
            gloss: "rise",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:piggy-bank",
        icon: IconData::BOOTSTRAP_PIGGY_BANK,
        words: &[MappedWord {
            hanzi: "存钱罐",
            pinyin: "cún qián guàn",
            gloss: "piggy bank",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:banknotes",
        icon: IconData::HEROICONS_SOLID_BANKNOTES,
        words: &[MappedWord {
            hanzi: "纸币",
            pinyin: "zhǐ bì",
            gloss: "banknote",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:credit-card",
        icon: IconData::HEROICONS_OUTLINE_CREDIT_CARD,
        words: &[MappedWord {
            hanzi: "信用卡",
            pinyin: "xìn yòng kǎ",
            gloss: "credit card",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:arrow-trending-up",
        icon: IconData::HEROICONS_OUTLINE_ARROW_TRENDING_UP,
        words: &[MappedWord {
            hanzi: "上涨",
            pinyin: "shàng zhǎng",
            gloss: "rise",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:arrow-trending-down",
        icon: IconData::HEROICONS_OUTLINE_ARROW_TRENDING_DOWN,
        words: &[MappedWord {
            hanzi: "下跌",
            pinyin: "xià diē",
            gloss: "fall in value",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:money-bill-1-wave",
        icon: IconData::FONT_AWESOME_SOLID_MONEY_BILL_1_WAVE,
        words: &[MappedWord {
            hanzi: "纸币",
            pinyin: "zhǐ bì",
            gloss: "banknote",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:bank-2",
        icon: IconData::BOOTSTRAP_BANK_2,
        words: &[MappedWord {
            hanzi: "银行",
            pinyin: "yín háng",
            gloss: "bank",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:graph-down-arrow",
        icon: IconData::BOOTSTRAP_GRAPH_DOWN_ARROW,
        words: &[MappedWord {
            hanzi: "下跌",
            pinyin: "xià diē",
            gloss: "decline",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-up-right-dots",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_UP_RIGHT_DOTS,
        words: &[MappedWord {
            hanzi: "增长",
            pinyin: "zēng zhǎng",
            gloss: "growth; increase",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:comment-dollar",
        icon: IconData::FONT_AWESOME_SOLID_COMMENT_DOLLAR,
        words: &[MappedWord {
            hanzi: "报价",
            pinyin: "bào jià",
            gloss: "quote a price",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:coin",
        icon: IconData::BOOTSTRAP_COIN,
        words: &[MappedWord {
            hanzi: "硬币",
            pinyin: "yìng bì",
            gloss: "coin",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:wallet-2",
        icon: IconData::BOOTSTRAP_WALLET_2,
        words: &[MappedWord {
            hanzi: "钱包",
            pinyin: "qián bāo",
            gloss: "wallet",
            kind: AssociationKind::Direct,
        }],
    },
];
