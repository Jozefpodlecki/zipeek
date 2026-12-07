use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:heart",
        icon: IconData::LUCIDE_HEART,
        words: &[
            MappedWord {
                hanzi: "爱",
                pinyin: "ài",
                gloss: "love",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "喜欢",
                pinyin: "xǐ huan",
                gloss: "like; enjoy",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "爱情",
                pinyin: "ài qíng",
                gloss: "romantic love",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一心",
                pinyin: "yī xīn",
                gloss: "wholeheartedly; single-mindedly",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "红桃",
                pinyin: "hóng táo",
                gloss: "hearts suit in playing cards",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "红心",
                pinyin: "hóng xīn",
                gloss: "heart symbol; hearts suit",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "爱心",
                pinyin: "ài xīn",
                gloss: "loving heart",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:help-circle",
        icon: IconData::LUCIDE_HELP_CIRCLE,
        words: &[
            MappedWord {
                hanzi: "问题",
                pinyin: "wèn tí",
                gloss: "question; problem",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "疑问",
                pinyin: "yí wèn",
                gloss: "question; doubt",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "不解",
                pinyin: "bù jiě",
                gloss: "puzzled; not understand",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "不知",
                pinyin: "bù zhī",
                gloss: "not know",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "问",
                pinyin: "wèn",
                gloss: "ask a question",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "问号",
                pinyin: "wèn hào",
                gloss: "question mark",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "疑惑",
                pinyin: "yí huò",
                gloss: "puzzlement or doubt",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:alert-triangle",
        icon: IconData::LUCIDE_ALERT_TRIANGLE,
        words: &[
            MappedWord {
                hanzi: "危险",
                pinyin: "wēi xiǎn",
                gloss: "danger; dangerous",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "警告",
                pinyin: "jǐng gào",
                gloss: "warn; warning",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "警示",
                pinyin: "jǐng shì",
                gloss: "warning",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "当心",
                pinyin: "dāng xīn",
                gloss: "take care; watch out",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "注意",
                pinyin: "zhù yì",
                gloss: "pay attention",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:angry",
        icon: IconData::LUCIDE_ANGRY,
        words: &[
            MappedWord {
                hanzi: "生气",
                pinyin: "shēng qì",
                gloss: "be angry",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "愤怒",
                pinyin: "fèn nù",
                gloss: "anger; furious",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "恼火",
                pinyin: "nǎo huǒ",
                gloss: "annoyed; angry",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "发怒",
                pinyin: "fā nù",
                gloss: "get angry",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:annoyed",
        icon: IconData::LUCIDE_ANNOYED,
        words: &[
            MappedWord {
                hanzi: "烦恼",
                pinyin: "fán nǎo",
                gloss: "troubled; vexed",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "厌烦",
                pinyin: "yàn fán",
                gloss: "be fed up",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "烦躁",
                pinyin: "fán zào",
                gloss: "irritable; restless",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:laugh",
        icon: IconData::LUCIDE_LAUGH,
        words: &[
            MappedWord {
                hanzi: "笑",
                pinyin: "xiào",
                gloss: "laugh; smile",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "大笑",
                pinyin: "dà xiào",
                gloss: "laugh loudly",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "哈哈大笑",
                pinyin: "hā hā dà xiào",
                gloss: "laugh heartily",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "欢笑",
                pinyin: "huān xiào",
                gloss: "joyful laughter",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "喜笑颜开",
                pinyin: "xǐ xiào yán kāi",
                gloss: "beam with happiness",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "眉开眼笑",
                pinyin: "méi kāi yǎn xiào",
                gloss: "smile all over with delight",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:meh",
        icon: IconData::LUCIDE_MEH,
        words: &[
            MappedWord {
                hanzi: "冷淡",
                pinyin: "lěng dàn",
                gloss: "indifferent; cool",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "无聊",
                pinyin: "wú liáo",
                gloss: "bored; boring",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "漠然",
                pinyin: "mò rán",
                gloss: "indifferent",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "无语",
                pinyin: "wú yǔ",
                gloss: "speechless",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:heart-crack",
        icon: IconData::LUCIDE_HEART_CRACK,
        words: &[
            MappedWord {
                hanzi: "心碎",
                pinyin: "xīn suì",
                gloss: "heartbroken",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "失恋",
                pinyin: "shī liàn",
                gloss: "suffer a breakup",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "伤心",
                pinyin: "shāng xīn",
                gloss: "sad; heartbroken",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:heart-handshake",
        icon: IconData::LUCIDE_HEART_HANDSHAKE,
        words: &[
            MappedWord {
                hanzi: "友善",
                pinyin: "yǒu shàn",
                gloss: "friendly; kind",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "互助",
                pinyin: "hù zhù",
                gloss: "mutual help",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "合作",
                pinyin: "hé zuò",
                gloss: "cooperate",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "和解",
                pinyin: "hé jiě",
                gloss: "reconcile",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "停战",
                pinyin: "tíng zhàn",
                gloss: "cease hostilities",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "休战",
                pinyin: "xiū zhàn",
                gloss: "truce",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:thumbs-up",
        icon: IconData::LUCIDE_THUMBS_UP,
        words: &[
            MappedWord {
                hanzi: "赞",
                pinyin: "zàn",
                gloss: "praise; like",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "赞成",
                pinyin: "zàn chéng",
                gloss: "agree with; approve",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "称赞",
                pinyin: "chēng zàn",
                gloss: "praise",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "认可",
                pinyin: "rèn kě",
                gloss: "approve; recognize",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:thumbs-down",
        icon: IconData::LUCIDE_THUMBS_DOWN,
        words: &[
            MappedWord {
                hanzi: "反对",
                pinyin: "fǎn duì",
                gloss: "oppose",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "不满",
                pinyin: "bù mǎn",
                gloss: "dissatisfied",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "否定",
                pinyin: "fǒu dìng",
                gloss: "negate; deny",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "否",
                pinyin: "fǒu",
                gloss: "deny; negative",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:face-surprise",
        icon: IconData::FONT_AWESOME_SOLID_FACE_SURPRISE,
        words: &[MappedWord {
            hanzi: "惊讶",
            pinyin: "jīng yà",
            gloss: "surprise",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-tired",
        icon: IconData::FONT_AWESOME_SOLID_FACE_TIRED,
        words: &[MappedWord {
            hanzi: "疲惫",
            pinyin: "pí bèi",
            gloss: "exhausted",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-sad-tear",
        icon: IconData::FONT_AWESOME_SOLID_FACE_SAD_TEAR,
        words: &[MappedWord {
            hanzi: "流泪",
            pinyin: "liú lèi",
            gloss: "shed tears",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-flushed",
        icon: IconData::FONT_AWESOME_SOLID_FACE_FLUSHED,
        words: &[MappedWord {
            hanzi: "脸红",
            pinyin: "liǎn hóng",
            gloss: "blush",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-kiss",
        icon: IconData::FONT_AWESOME_SOLID_FACE_KISS,
        words: &[
            MappedWord {
                hanzi: "亲吻",
                pinyin: "qīn wěn",
                gloss: "kiss",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "亲嘴",
                pinyin: "qīn zuǐ",
                gloss: "kiss on the mouth",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "接吻",
                pinyin: "jiē wěn",
                gloss: "kiss",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:face-dizzy",
        icon: IconData::FONT_AWESOME_SOLID_FACE_DIZZY,
        words: &[MappedWord {
            hanzi: "头晕",
            pinyin: "tóu yūn",
            gloss: "dizzy",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grimace",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIMACE,
        words: &[
            MappedWord {
                hanzi: "鬼脸",
                pinyin: "guǐ liǎn",
                gloss: "grimace",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "咧嘴",
                pinyin: "liě zuǐ",
                gloss: "draw back the corners of the mouth",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-stars",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_STARS,
        words: &[MappedWord {
            hanzi: "兴奋",
            pinyin: "xīng fèn",
            gloss: "excited",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-tongue",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_TONGUE,
        words: &[MappedWord {
            hanzi: "吐舌头",
            pinyin: "tǔ shé tou",
            gloss: "stick out tongue",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-wink",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_WINK,
        words: &[MappedWord {
            hanzi: "眨眼",
            pinyin: "zhǎ yǎn",
            gloss: "wink",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-frown",
        icon: IconData::FONT_AWESOME_SOLID_FACE_FROWN,
        words: &[MappedWord {
            hanzi: "皱眉",
            pinyin: "zhòu méi",
            gloss: "frown",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-beam-sweat",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_BEAM_SWEAT,
        words: &[MappedWord {
            hanzi: "尴尬",
            pinyin: "gān gà",
            gloss: "embarrassment",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-hearts",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_HEARTS,
        words: &[MappedWord {
            hanzi: "爱慕",
            pinyin: "ài mù",
            gloss: "adoration",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-kiss-wink-heart",
        icon: IconData::FONT_AWESOME_SOLID_FACE_KISS_WINK_HEART,
        words: &[MappedWord {
            hanzi: "飞吻",
            pinyin: "fēi wěn",
            gloss: "blown kiss",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-rolling-eyes",
        icon: IconData::FONT_AWESOME_SOLID_FACE_ROLLING_EYES,
        words: &[MappedWord {
            hanzi: "翻白眼",
            pinyin: "fān bái yǎn",
            gloss: "roll eyes",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-frown-open",
        icon: IconData::FONT_AWESOME_SOLID_FACE_FROWN_OPEN,
        words: &[MappedWord {
            hanzi: "苦恼",
            pinyin: "kǔ nǎo",
            gloss: "distressed",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-sad-cry",
        icon: IconData::FONT_AWESOME_SOLID_FACE_SAD_CRY,
        words: &[MappedWord {
            hanzi: "哭泣",
            pinyin: "kū qì",
            gloss: "cry",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-smile",
        icon: IconData::FONT_AWESOME_SOLID_FACE_SMILE,
        words: &[
            MappedWord {
                hanzi: "微笑",
                pinyin: "wēi xiào",
                gloss: "smile",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "开心",
                pinyin: "kāi xīn",
                gloss: "feel happy",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "高兴",
                pinyin: "gāo xìng",
                gloss: "happy or pleased",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "快乐",
                pinyin: "kuài lè",
                gloss: "happy; joyful",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "喜悦",
                pinyin: "xǐ yuè",
                gloss: "joy",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "欢喜",
                pinyin: "huān xǐ",
                gloss: "delighted",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "乐",
                pinyin: "lè",
                gloss: "happy; cheerful",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "笑容",
                pinyin: "xiào róng",
                gloss: "smile on a face",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "笑脸",
                pinyin: "xiào liǎn",
                gloss: "smiling face",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:emoji-sunglasses",
        icon: IconData::BOOTSTRAP_EMOJI_SUNGLASSES,
        words: &[MappedWord {
            hanzi: "酷",
            pinyin: "kù",
            gloss: "cool",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:emoji-wink",
        icon: IconData::BOOTSTRAP_EMOJI_WINK,
        words: &[MappedWord {
            hanzi: "挤眼",
            pinyin: "jǐ yǎn",
            gloss: "wink",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:frown",
        icon: IconData::LUCIDE_FROWN,
        words: &[MappedWord {
            hanzi: "蹙眉",
            pinyin: "cù méi",
            gloss: "knit one's brows",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-angry",
        icon: IconData::FONT_AWESOME_SOLID_FACE_ANGRY,
        words: &[MappedWord {
            hanzi: "怒容",
            pinyin: "nù róng",
            gloss: "angry expression",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-tongue-wink",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_TONGUE_WINK,
        words: &[MappedWord {
            hanzi: "做鬼脸",
            pinyin: "zuò guǐ liǎn",
            gloss: "make a silly face",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:heart-crack",
        icon: IconData::FONT_AWESOME_SOLID_HEART_CRACK,
        words: &[MappedWord {
            hanzi: "心碎",
            pinyin: "xīn suì",
            gloss: "heartbreak",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:thumbs-down",
        icon: IconData::FONT_AWESOME_SOLID_THUMBS_DOWN,
        words: &[MappedWord {
            hanzi: "反对",
            pinyin: "fǎn duì",
            gloss: "disapprove",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:thumbs-up",
        icon: IconData::FONT_AWESOME_SOLID_THUMBS_UP,
        words: &[MappedWord {
            hanzi: "赞同",
            pinyin: "zàn tóng",
            gloss: "approve",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-smile-wink",
        icon: IconData::FONT_AWESOME_SOLID_FACE_SMILE_WINK,
        words: &[MappedWord {
            hanzi: "眨眼",
            pinyin: "zhǎ yǎn",
            gloss: "wink",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:heartbreak",
        icon: IconData::BOOTSTRAP_HEARTBREAK,
        words: &[MappedWord {
            hanzi: "心碎",
            pinyin: "xīn suì",
            gloss: "heartbreak",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:emoji-kiss",
        icon: IconData::BOOTSTRAP_EMOJI_KISS,
        words: &[MappedWord {
            hanzi: "亲吻",
            pinyin: "qīn wěn",
            gloss: "kiss",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:emoji-heart-eyes",
        icon: IconData::BOOTSTRAP_EMOJI_HEART_EYES,
        words: &[MappedWord {
            hanzi: "爱慕",
            pinyin: "ài mù",
            gloss: "adore",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:hand-thumbs-up",
        icon: IconData::BOOTSTRAP_HAND_THUMBS_UP,
        words: &[MappedWord {
            hanzi: "赞成",
            pinyin: "zàn chéng",
            gloss: "approval",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:hand-thumbs-down",
        icon: IconData::BOOTSTRAP_HAND_THUMBS_DOWN,
        words: &[MappedWord {
            hanzi: "反对",
            pinyin: "fǎn duì",
            gloss: "disapproval",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:arrow-through-heart-fill",
        icon: IconData::BOOTSTRAP_ARROW_THROUGH_HEART_FILL,
        words: &[MappedWord {
            hanzi: "爱情",
            pinyin: "ài qíng",
            gloss: "romantic love",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:face-frown",
        icon: IconData::HEROICONS_OUTLINE_FACE_FROWN,
        words: &[MappedWord {
            hanzi: "不悦",
            pinyin: "bù yuè",
            gloss: "displeasure",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-squint-tears",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_SQUINT_TEARS,
        words: &[MappedWord {
            hanzi: "笑",
            pinyin: "xiào",
            gloss: "laugh",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-kiss-beam",
        icon: IconData::FONT_AWESOME_SOLID_FACE_KISS_BEAM,
        words: &[MappedWord {
            hanzi: "亲吻",
            pinyin: "qīn wěn",
            gloss: "kiss",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:heart-off",
        icon: IconData::LUCIDE_HEART_OFF,
        words: &[MappedWord {
            hanzi: "失恋",
            pinyin: "shī liàn",
            gloss: "lose one’s love; break up",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-laugh-wink",
        icon: IconData::FONT_AWESOME_SOLID_FACE_LAUGH_WINK,
        words: &[MappedWord {
            hanzi: "眨眼",
            pinyin: "zhǎ yǎn",
            gloss: "wink",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:heart-arrow",
        icon: IconData::BOOTSTRAP_HEART_ARROW,
        words: &[MappedWord {
            hanzi: "一见钟情",
            pinyin: "yī jiàn zhōng qíng",
            gloss: "love at first sight",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:emoji-laughing",
        icon: IconData::BOOTSTRAP_EMOJI_LAUGHING,
        words: &[MappedWord {
            hanzi: "大笑",
            pinyin: "dà xiào",
            gloss: "laugh loudly",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:emoji-frown",
        icon: IconData::BOOTSTRAP_EMOJI_FROWN,
        words: &[MappedWord {
            hanzi: "愁眉苦脸",
            pinyin: "chóu méi kǔ liǎn",
            gloss: "look miserable",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:emoji-angry",
        icon: IconData::BOOTSTRAP_EMOJI_ANGRY,
        words: &[MappedWord {
            hanzi: "愤怒",
            pinyin: "fèn nù",
            gloss: "anger",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-tongue-squint",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_TONGUE_SQUINT,
        words: &[MappedWord {
            hanzi: "吐舌头",
            pinyin: "tǔ shé tou",
            gloss: "stick out tongue",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-wide",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_WIDE,
        words: &[MappedWord {
            hanzi: "咧嘴",
            pinyin: "liě zuǐ",
            gloss: "grin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:person-heart",
        icon: IconData::BOOTSTRAP_PERSON_HEART,
        words: &[MappedWord {
            hanzi: "爱心",
            pinyin: "ài xīn",
            gloss: "affection",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:chat-heart",
        icon: IconData::BOOTSTRAP_CHAT_HEART,
        words: &[MappedWord {
            hanzi: "爱慕",
            pinyin: "ài mù",
            gloss: "to adore",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:hearts",
        icon: IconData::BOOTSTRAP_HEARTS,
        words: &[MappedWord {
            hanzi: "爱情",
            pinyin: "ài qíng",
            gloss: "romantic love",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-squint",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_SQUINT,
        words: &[MappedWord {
            hanzi: "大笑",
            pinyin: "dà xiào",
            gloss: "laugh heartily",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:face-grin-beam",
        icon: IconData::FONT_AWESOME_SOLID_FACE_GRIN_BEAM,
        words: &[MappedWord {
            hanzi: "笑容",
            pinyin: "xiào róng",
            gloss: "smile",
            kind: AssociationKind::Direct,
        }],
    },
];
