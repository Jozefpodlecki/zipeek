use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:message-circle",
        icon: IconData::LUCIDE_MESSAGE_CIRCLE,
        words: &[
            MappedWord {
                hanzi: "聊天",
                pinyin: "liáo tiān",
                gloss: "chat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "说话",
                pinyin: "shuō huà",
                gloss: "speak",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "谈话",
                pinyin: "tán huà",
                gloss: "conversation; talk",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "信",
                pinyin: "xìn",
                gloss: "letter; message",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上报",
                pinyin: "shàng bào",
                gloss: "report to superiors",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "说",
                pinyin: "shuō",
                gloss: "speak or say",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "交谈",
                pinyin: "jiāo tán",
                gloss: "converse",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:users",
        icon: IconData::LUCIDE_USERS,
        words: &[
            MappedWord {
                hanzi: "大家",
                pinyin: "dà jiā",
                gloss: "everyone",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "朋友",
                pinyin: "péng you",
                gloss: "friend",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "人们",
                pinyin: "rén men",
                gloss: "people",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一起",
                pinyin: "yī qǐ",
                gloss: "together",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一同",
                pinyin: "yī tóng",
                gloss: "together",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一齐",
                pinyin: "yī qí",
                gloss: "together; in unison",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一行",
                pinyin: "yī xíng",
                gloss: "a party; a group of travellers",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "组",
                pinyin: "zǔ",
                gloss: "group; assemble",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:user",
        icon: IconData::LUCIDE_USER,
        words: &[
            MappedWord {
                hanzi: "个人",
                pinyin: "gè rén",
                gloss: "individual; personal",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "用户",
                pinyin: "yòng hù",
                gloss: "user",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:mic",
        icon: IconData::LUCIDE_MIC,
        words: &[
            MappedWord {
                hanzi: "话筒",
                pinyin: "huà tǒng",
                gloss: "microphone",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "麦克风",
                pinyin: "mài kè fēng",
                gloss: "microphone",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "录音",
                pinyin: "lù yīn",
                gloss: "sound recording; record audio",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "录音机",
                pinyin: "lù yīn jī",
                gloss: "audio recorder",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "录制",
                pinyin: "lù zhì",
                gloss: "record audio or video",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:languages",
        icon: IconData::LUCIDE_LANGUAGES,
        words: &[
            MappedWord {
                hanzi: "语言",
                pinyin: "yǔ yán",
                gloss: "language",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "翻译",
                pinyin: "fān yì",
                gloss: "translate; translation",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "词",
                pinyin: "cí",
                gloss: "word; term",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:link",
        icon: IconData::LUCIDE_LINK,
        words: &[
            MappedWord {
                hanzi: "链接",
                pinyin: "liàn jiē",
                gloss: "link",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "联系",
                pinyin: "lián xì",
                gloss: "contact; connection",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "一连",
                pinyin: "yī lián",
                gloss: "in succession",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "链条",
                pinyin: "liàn tiáo",
                gloss: "chain links",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:volume-2",
        icon: IconData::LUCIDE_VOLUME_2,
        words: &[
            MappedWord {
                hanzi: "音量",
                pinyin: "yīn liàng",
                gloss: "volume",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "声音",
                pinyin: "shēng yīn",
                gloss: "sound; voice",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:eye-off",
        icon: IconData::LUCIDE_EYE_OFF,
        words: &[
            MappedWord {
                hanzi: "看不见",
                pinyin: "kàn bú jiàn",
                gloss: "cannot see",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "不见",
                pinyin: "bù jiàn",
                gloss: "not see; disappear",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:phone",
        icon: IconData::LUCIDE_PHONE,
        words: &[
            MappedWord {
                hanzi: "电话",
                pinyin: "diàn huà",
                gloss: "telephone",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "打电话",
                pinyin: "dǎ diàn huà",
                gloss: "make a telephone call",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "通话",
                pinyin: "tōng huà",
                gloss: "talk on the phone",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "来电",
                pinyin: "lái diàn",
                gloss: "incoming call",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "热线",
                pinyin: "rè xiàn",
                gloss: "telephone hotline",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:mail",
        icon: IconData::LUCIDE_MAIL,
        words: &[
            MappedWord {
                hanzi: "邮件",
                pinyin: "yóu jiàn",
                gloss: "mail; email",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "信封",
                pinyin: "xìn fēng",
                gloss: "envelope",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "邮寄",
                pinyin: "yóu jì",
                gloss: "send by post",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "寄信",
                pinyin: "jì xìn",
                gloss: "mail a letter",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "邮政",
                pinyin: "yóu zhèng",
                gloss: "postal service",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "邮局",
                pinyin: "yóu jú",
                gloss: "post office",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "邮票",
                pinyin: "yóu piào",
                gloss: "postage stamp",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "邮包",
                pinyin: "yóu bāo",
                gloss: "postal parcel",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "邮递员",
                pinyin: "yóu dì yuán",
                gloss: "postal worker",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:reply",
        icon: IconData::LUCIDE_REPLY,
        words: &[
            MappedWord {
                hanzi: "回复",
                pinyin: "huí fù",
                gloss: "reply",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "回信",
                pinyin: "huí xìn",
                gloss: "reply to a letter",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "答复",
                pinyin: "dá fù",
                gloss: "reply; answer",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:megaphone",
        icon: IconData::LUCIDE_MEGAPHONE,
        words: &[
            MappedWord {
                hanzi: "扩音器",
                pinyin: "kuò yīn qì",
                gloss: "megaphone; loudspeaker",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "广播",
                pinyin: "guǎng bō",
                gloss: "broadcast",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "宣传",
                pinyin: "xuān chuán",
                gloss: "publicize; propaganda",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "喊话",
                pinyin: "hǎn huà",
                gloss: "call out; shout a message",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "喇叭",
                pinyin: "lǎ ba",
                gloss: "loudspeaker horn",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:newspaper",
        icon: IconData::LUCIDE_NEWSPAPER,
        words: &[
            MappedWord {
                hanzi: "报纸",
                pinyin: "bào zhǐ",
                gloss: "newspaper",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "新闻",
                pinyin: "xīn wén",
                gloss: "news",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "报道",
                pinyin: "bào dào",
                gloss: "report; news coverage",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "报刊",
                pinyin: "bào kān",
                gloss: "newspapers and periodicals",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:video",
        icon: IconData::LUCIDE_VIDEO,
        words: &[
            MappedWord {
                hanzi: "视频",
                pinyin: "shì pín",
                gloss: "video",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "录像",
                pinyin: "lù xiàng",
                gloss: "record video",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "视频通话",
                pinyin: "shì pín tōng huà",
                gloss: "video call",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:radio",
        icon: IconData::LUCIDE_RADIO,
        words: &[
            MappedWord {
                hanzi: "收音机",
                pinyin: "shōu yīn jī",
                gloss: "radio receiver",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "无线电",
                pinyin: "wú xiàn diàn",
                gloss: "radio; wireless communication",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "电台",
                pinyin: "diàn tái",
                gloss: "radio station",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:podcast",
        icon: IconData::LUCIDE_PODCAST,
        words: &[
            MappedWord {
                hanzi: "播客",
                pinyin: "bō kè",
                gloss: "podcast",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "音频节目",
                pinyin: "yīn pín jié mù",
                gloss: "audio programme",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:send",
        icon: IconData::LUCIDE_SEND,
        words: &[
            MappedWord {
                hanzi: "发送",
                pinyin: "fā sòng",
                gloss: "send",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "发出",
                pinyin: "fā chū",
                gloss: "send out; emit",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "投递",
                pinyin: "tóu dì",
                gloss: "deliver mail",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:contact",
        icon: IconData::LUCIDE_CONTACT,
        words: &[
            MappedWord {
                hanzi: "通讯录",
                pinyin: "tōng xùn lù",
                gloss: "address book; contacts",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "联系人",
                pinyin: "lián xì rén",
                gloss: "contact person",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:fax",
        icon: IconData::FONT_AWESOME_SOLID_FAX,
        words: &[MappedWord {
            hanzi: "传真机",
            pinyin: "chuán zhēn jī",
            gloss: "fax machine",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hands-asl-interpreting",
        icon: IconData::FONT_AWESOME_SOLID_HANDS_ASL_INTERPRETING,
        words: &[MappedWord {
            hanzi: "手语",
            pinyin: "shǒu yǔ",
            gloss: "sign language",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:quote-left",
        icon: IconData::FONT_AWESOME_SOLID_QUOTE_LEFT,
        words: &[MappedWord {
            hanzi: "引号",
            pinyin: "yǐn hào",
            gloss: "quotation mark",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:envelopes-bulk",
        icon: IconData::FONT_AWESOME_SOLID_ENVELOPES_BULK,
        words: &[MappedWord {
            hanzi: "群发",
            pinyin: "qún fā",
            gloss: "bulk mailing",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:microphone-slash",
        icon: IconData::FONT_AWESOME_SOLID_MICROPHONE_SLASH,
        words: &[
            MappedWord {
                hanzi: "静音",
                pinyin: "jìng yīn",
                gloss: "mute microphone",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "消音",
                pinyin: "xiāo yīn",
                gloss: "silence a sound",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:braille",
        icon: IconData::FONT_AWESOME_SOLID_BRAILLE,
        words: &[MappedWord {
            hanzi: "盲文",
            pinyin: "máng wén",
            gloss: "Braille",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:comment-dots",
        icon: IconData::FONT_AWESOME_SOLID_COMMENT_DOTS,
        words: &[MappedWord {
            hanzi: "省略号",
            pinyin: "shěng lüè hào",
            gloss: "ellipsis",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:comment-slash",
        icon: IconData::FONT_AWESOME_SOLID_COMMENT_SLASH,
        words: &[MappedWord {
            hanzi: "禁言",
            pinyin: "jìn yán",
            gloss: "muting",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:inbox",
        icon: IconData::FONT_AWESOME_SOLID_INBOX,
        words: &[MappedWord {
            hanzi: "收件箱",
            pinyin: "shōu jiàn xiāng",
            gloss: "inbox",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:phone-slash",
        icon: IconData::FONT_AWESOME_SOLID_PHONE_SLASH,
        words: &[
            MappedWord {
                hanzi: "拒接",
                pinyin: "jù jiē",
                gloss: "reject a call",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "挂断",
                pinyin: "guà duàn",
                gloss: "hang up a phone call",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:ear-deaf",
        icon: IconData::FONT_AWESOME_SOLID_EAR_DEAF,
        words: &[MappedWord {
            hanzi: "耳聋",
            pinyin: "ěr lóng",
            gloss: "deafness",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hands-bound",
        icon: IconData::FONT_AWESOME_SOLID_HANDS_BOUND,
        words: &[MappedWord {
            hanzi: "捆绑",
            pinyin: "kǔn bǎng",
            gloss: "binding",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:handshake",
        icon: IconData::FONT_AWESOME_SOLID_HANDSHAKE,
        words: &[MappedWord {
            hanzi: "握手",
            pinyin: "wò shǒu",
            gloss: "handshake",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:handshake-slash",
        icon: IconData::FONT_AWESOME_SOLID_HANDSHAKE_SLASH,
        words: &[MappedWord {
            hanzi: "毁约",
            pinyin: "huǐ yuē",
            gloss: "break an agreement",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:comment-medical",
        icon: IconData::FONT_AWESOME_SOLID_COMMENT_MEDICAL,
        words: &[MappedWord {
            hanzi: "问诊",
            pinyin: "wèn zhěn",
            gloss: "medical consultation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:comments",
        icon: IconData::FONT_AWESOME_SOLID_COMMENTS,
        words: &[MappedWord {
            hanzi: "对话",
            pinyin: "duì huà",
            gloss: "dialogue",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:comment-sms",
        icon: IconData::FONT_AWESOME_SOLID_COMMENT_SMS,
        words: &[MappedWord {
            hanzi: "短信",
            pinyin: "duǎn xìn",
            gloss: "text message",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:envelope-open-text",
        icon: IconData::FONT_AWESOME_SOLID_ENVELOPE_OPEN_TEXT,
        words: &[MappedWord {
            hanzi: "来信",
            pinyin: "lái xìn",
            gloss: "incoming letter",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:voicemail",
        icon: IconData::FONT_AWESOME_SOLID_VOICEMAIL,
        words: &[MappedWord {
            hanzi: "留言",
            pinyin: "liú yán",
            gloss: "leave a message",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:closed-captioning",
        icon: IconData::FONT_AWESOME_SOLID_CLOSED_CAPTIONING,
        words: &[MappedWord {
            hanzi: "字幕",
            pinyin: "zì mù",
            gloss: "closed captions",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ear-listen",
        icon: IconData::FONT_AWESOME_SOLID_EAR_LISTEN,
        words: &[MappedWord {
            hanzi: "倾听",
            pinyin: "qīng tīng",
            gloss: "listen attentively",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:rss",
        icon: IconData::FONT_AWESOME_SOLID_RSS,
        words: &[MappedWord {
            hanzi: "订阅",
            pinyin: "dìng yuè",
            gloss: "subscribe",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:chat-left-quote",
        icon: IconData::BOOTSTRAP_CHAT_LEFT_QUOTE,
        words: &[MappedWord {
            hanzi: "引语",
            pinyin: "yǐn yǔ",
            gloss: "quotation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:envelope-at",
        icon: IconData::BOOTSTRAP_ENVELOPE_AT,
        words: &[MappedWord {
            hanzi: "电子邮件",
            pinyin: "diàn zǐ yóu jiàn",
            gloss: "email",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:translate",
        icon: IconData::BOOTSTRAP_TRANSLATE,
        words: &[MappedWord {
            hanzi: "译文",
            pinyin: "yì wén",
            gloss: "translation",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:postcard",
        icon: IconData::BOOTSTRAP_POSTCARD,
        words: &[MappedWord {
            hanzi: "明信片",
            pinyin: "míng xìn piàn",
            gloss: "postcard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:document",
        icon: IconData::HEROICONS_OUTLINE_DOCUMENT,
        words: &[MappedWord {
            hanzi: "文书",
            pinyin: "wén shū",
            gloss: "written document",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:envelope-heart",
        icon: IconData::BOOTSTRAP_ENVELOPE_HEART,
        words: &[MappedWord {
            hanzi: "情书",
            pinyin: "qíng shū",
            gloss: "love letter",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:envelope-paper",
        icon: IconData::BOOTSTRAP_ENVELOPE_PAPER,
        words: &[MappedWord {
            hanzi: "信纸",
            pinyin: "xìn zhǐ",
            gloss: "letter paper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:share",
        icon: IconData::LUCIDE_SHARE,
        words: &[MappedWord {
            hanzi: "共享",
            pinyin: "gòng xiǎng",
            gloss: "share",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:message",
        icon: IconData::FONT_AWESOME_SOLID_MESSAGE,
        words: &[MappedWord {
            hanzi: "消息",
            pinyin: "xiāo xi",
            gloss: "message",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:broadcast",
        icon: IconData::BOOTSTRAP_BROADCAST,
        words: &[MappedWord {
            hanzi: "播送",
            pinyin: "bō sòng",
            gloss: "broadcast",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:postage",
        icon: IconData::BOOTSTRAP_POSTAGE,
        words: &[MappedWord {
            hanzi: "邮资",
            pinyin: "yóu zī",
            gloss: "postage",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:report-16",
        icon: IconData::OCTICONS_REPORT_16,
        words: &[MappedWord {
            hanzi: "报告",
            pinyin: "bào gào",
            gloss: "report",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:phone-outgoing",
        icon: IconData::LUCIDE_PHONE_OUTGOING,
        words: &[
            MappedWord {
                hanzi: "拨号",
                pinyin: "bō hào",
                gloss: "dial a number",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "呼出",
                pinyin: "hū chū",
                gloss: "make an outgoing call",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:voicemail",
        icon: IconData::LUCIDE_VOICEMAIL,
        words: &[MappedWord {
            hanzi: "语音信箱",
            pinyin: "yǔ yīn xìn xiāng",
            gloss: "voicemail",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:comments-dollar",
        icon: IconData::FONT_AWESOME_SOLID_COMMENTS_DOLLAR,
        words: &[MappedWord {
            hanzi: "议价",
            pinyin: "yì jià",
            gloss: "negotiate a price",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:mention-16",
        icon: IconData::OCTICONS_MENTION_16,
        words: &[MappedWord {
            hanzi: "提及",
            pinyin: "tí jí",
            gloss: "mention",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:quote-16",
        icon: IconData::OCTICONS_QUOTE_16,
        words: &[MappedWord {
            hanzi: "引述",
            pinyin: "yǐn shù",
            gloss: "quote",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tty",
        icon: IconData::FONT_AWESOME_SOLID_TTY,
        words: &[MappedWord {
            hanzi: "电传",
            pinyin: "diàn chuán",
            gloss: "teleprinter; telex",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:newspaper",
        icon: IconData::FONT_AWESOME_SOLID_NEWSPAPER,
        words: &[MappedWord {
            hanzi: "报纸",
            pinyin: "bào zhǐ",
            gloss: "newspaper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:phone",
        icon: IconData::FONT_AWESOME_SOLID_PHONE,
        words: &[MappedWord {
            hanzi: "电话",
            pinyin: "diàn huà",
            gloss: "telephone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:radio",
        icon: IconData::FONT_AWESOME_SOLID_RADIO,
        words: &[MappedWord {
            hanzi: "收音机",
            pinyin: "shōu yīn jī",
            gloss: "radio receiver",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:bell-off",
        icon: IconData::LUCIDE_BELL_OFF,
        words: &[MappedWord {
            hanzi: "静音",
            pinyin: "jìng yīn",
            gloss: "silence",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:mailbox-2",
        icon: IconData::BOOTSTRAP_MAILBOX_2,
        words: &[MappedWord {
            hanzi: "信箱",
            pinyin: "xìn xiāng",
            gloss: "mailbox",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:note-sticky",
        icon: IconData::FONT_AWESOME_SOLID_NOTE_STICKY,
        words: &[MappedWord {
            hanzi: "便签",
            pinyin: "biàn qiān",
            gloss: "sticky note",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:megaphone",
        icon: IconData::BOOTSTRAP_MEGAPHONE,
        words: &[MappedWord {
            hanzi: "扩音器",
            pinyin: "kuò yīn qì",
            gloss: "megaphone; loudspeaker",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:mic",
        icon: IconData::BOOTSTRAP_MIC,
        words: &[MappedWord {
            hanzi: "麦克风",
            pinyin: "mài kè fēng",
            gloss: "microphone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:newspaper",
        icon: IconData::BOOTSTRAP_NEWSPAPER,
        words: &[MappedWord {
            hanzi: "报纸",
            pinyin: "bào zhǐ",
            gloss: "newspaper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:inbox",
        icon: IconData::LUCIDE_INBOX,
        words: &[MappedWord {
            hanzi: "收件箱",
            pinyin: "shōu jiàn xiāng",
            gloss: "inbox",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bullhorn",
        icon: IconData::FONT_AWESOME_SOLID_BULLHORN,
        words: &[MappedWord {
            hanzi: "扩音器",
            pinyin: "kuò yīn qì",
            gloss: "megaphone; loudspeaker",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:envelope",
        icon: IconData::FONT_AWESOME_SOLID_ENVELOPE,
        words: &[MappedWord {
            hanzi: "信封",
            pinyin: "xìn fēng",
            gloss: "envelope",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:microphone",
        icon: IconData::FONT_AWESOME_SOLID_MICROPHONE,
        words: &[MappedWord {
            hanzi: "麦克风",
            pinyin: "mài kè fēng",
            gloss: "microphone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:postage-heart",
        icon: IconData::BOOTSTRAP_POSTAGE_HEART,
        words: &[MappedWord {
            hanzi: "邮票",
            pinyin: "yóu piào",
            gloss: "postage stamp",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-signature",
        icon: IconData::LUCIDE_FILE_SIGNATURE,
        words: &[MappedWord {
            hanzi: "签名",
            pinyin: "qiān míng",
            gloss: "signature",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:phone-incoming",
        icon: IconData::LUCIDE_PHONE_INCOMING,
        words: &[MappedWord {
            hanzi: "来电",
            pinyin: "lái diàn",
            gloss: "incoming call",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:address-book",
        icon: IconData::FONT_AWESOME_SOLID_ADDRESS_BOOK,
        words: &[MappedWord {
            hanzi: "通讯录",
            pinyin: "tōng xùn lù",
            gloss: "address book",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:language",
        icon: IconData::FONT_AWESOME_SOLID_LANGUAGE,
        words: &[MappedWord {
            hanzi: "翻译",
            pinyin: "fān yì",
            gloss: "translation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:phone-volume",
        icon: IconData::FONT_AWESOME_SOLID_PHONE_VOLUME,
        words: &[MappedWord {
            hanzi: "通话",
            pinyin: "tōng huà",
            gloss: "telephone conversation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:podcast",
        icon: IconData::FONT_AWESOME_SOLID_PODCAST,
        words: &[MappedWord {
            hanzi: "播客",
            pinyin: "bō kè",
            gloss: "podcast",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tower-broadcast",
        icon: IconData::FONT_AWESOME_SOLID_TOWER_BROADCAST,
        words: &[MappedWord {
            hanzi: "广播",
            pinyin: "guǎng bō",
            gloss: "broadcast",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:postcard-heart",
        icon: IconData::BOOTSTRAP_POSTCARD_HEART,
        words: &[MappedWord {
            hanzi: "贺卡",
            pinyin: "hè kǎ",
            gloss: "greeting card",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:voicemail",
        icon: IconData::BOOTSTRAP_VOICEMAIL,
        words: &[MappedWord {
            hanzi: "语音信箱",
            pinyin: "yǔ yīn xìn xiāng",
            gloss: "voice mailbox",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:address-card",
        icon: IconData::FONT_AWESOME_SOLID_ADDRESS_CARD,
        words: &[MappedWord {
            hanzi: "名片",
            pinyin: "míng piàn",
            gloss: "business card",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:envelope-open",
        icon: IconData::FONT_AWESOME_SOLID_ENVELOPE_OPEN,
        words: &[MappedWord {
            hanzi: "信封",
            pinyin: "xìn fēng",
            gloss: "open envelope",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:inbox",
        icon: IconData::BOOTSTRAP_INBOX,
        words: &[MappedWord {
            hanzi: "收件箱",
            pinyin: "shōu jiàn xiāng",
            gloss: "inbox",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:person-rolodex",
        icon: IconData::BOOTSTRAP_PERSON_ROLODEX,
        words: &[MappedWord {
            hanzi: "通讯录",
            pinyin: "tōng xùn lù",
            gloss: "address book",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:newspaper",
        icon: IconData::HEROICONS_OUTLINE_NEWSPAPER,
        words: &[MappedWord {
            hanzi: "报纸",
            pinyin: "bào zhǐ",
            gloss: "newspaper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:at-sign",
        icon: IconData::LUCIDE_AT_SIGN,
        words: &[MappedWord {
            hanzi: "艾特",
            pinyin: "ài tè",
            gloss: "mention with at sign",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:clipboard-signature",
        icon: IconData::LUCIDE_CLIPBOARD_SIGNATURE,
        words: &[MappedWord {
            hanzi: "签字",
            pinyin: "qiān zì",
            gloss: "sign a document",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:postcard-fill",
        icon: IconData::BOOTSTRAP_POSTCARD_FILL,
        words: &[MappedWord {
            hanzi: "明信片",
            pinyin: "míng xìn piàn",
            gloss: "postcard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:phone-forwarded",
        icon: IconData::LUCIDE_PHONE_FORWARDED,
        words: &[MappedWord {
            hanzi: "转接",
            pinyin: "zhuǎn jiē",
            gloss: "transfer a call",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:microphone-lines-slash",
        icon: IconData::FONT_AWESOME_SOLID_MICROPHONE_LINES_SLASH,
        words: &[MappedWord {
            hanzi: "静音",
            pinyin: "jìng yīn",
            gloss: "mute microphone",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:envelope-paper-heart",
        icon: IconData::BOOTSTRAP_ENVELOPE_PAPER_HEART,
        words: &[MappedWord {
            hanzi: "情书",
            pinyin: "qíng shū",
            gloss: "love letter",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:telephone-forward",
        icon: IconData::BOOTSTRAP_TELEPHONE_FORWARD,
        words: &[MappedWord {
            hanzi: "转接",
            pinyin: "zhuǎn jiē",
            gloss: "forward a call",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:identification",
        icon: IconData::HEROICONS_OUTLINE_IDENTIFICATION,
        words: &[MappedWord {
            hanzi: "身份证",
            pinyin: "shēn fèn zhèng",
            gloss: "identity card",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:envelope-open",
        icon: IconData::HEROICONS_OUTLINE_ENVELOPE_OPEN,
        words: &[MappedWord {
            hanzi: "信封",
            pinyin: "xìn fēng",
            gloss: "envelope",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:megaphone",
        icon: IconData::HEROICONS_SOLID_MEGAPHONE,
        words: &[MappedWord {
            hanzi: "扩音器",
            pinyin: "kuò yīn qì",
            gloss: "megaphone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "feather:voicemail",
        icon: IconData::FEATHER_VOICEMAIL,
        words: &[MappedWord {
            hanzi: "语音信箱",
            pinyin: "yǔ yīn xìn xiāng",
            gloss: "voicemail",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:envelope",
        icon: IconData::HEROICONS_OUTLINE_ENVELOPE,
        words: &[MappedWord {
            hanzi: "信封",
            pinyin: "xìn fēng",
            gloss: "envelope",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:language",
        icon: IconData::HEROICONS_OUTLINE_LANGUAGE,
        words: &[MappedWord {
            hanzi: "翻译",
            pinyin: "fān yì",
            gloss: "translation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:megaphone",
        icon: IconData::HEROICONS_OUTLINE_MEGAPHONE,
        words: &[MappedWord {
            hanzi: "扩音器",
            pinyin: "kuò yīn qì",
            gloss: "megaphone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:microphone",
        icon: IconData::HEROICONS_OUTLINE_MICROPHONE,
        words: &[MappedWord {
            hanzi: "麦克风",
            pinyin: "mài kè fēng",
            gloss: "microphone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:phone-arrow-down-left",
        icon: IconData::HEROICONS_OUTLINE_PHONE_ARROW_DOWN_LEFT,
        words: &[MappedWord {
            hanzi: "来电",
            pinyin: "lái diàn",
            gloss: "incoming call",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:signal-slash",
        icon: IconData::HEROICONS_OUTLINE_SIGNAL_SLASH,
        words: &[MappedWord {
            hanzi: "失联",
            pinyin: "shī lián",
            gloss: "lose contact",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:chat-bubble-left-right",
        icon: IconData::HEROICONS_OUTLINE_CHAT_BUBBLE_LEFT_RIGHT,
        words: &[MappedWord {
            hanzi: "对话",
            pinyin: "duì huà",
            gloss: "dialogue",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:chat-bubble-left-ellipsis",
        icon: IconData::HEROICONS_OUTLINE_CHAT_BUBBLE_LEFT_ELLIPSIS,
        words: &[MappedWord {
            hanzi: "聊天",
            pinyin: "liáo tiān",
            gloss: "chat",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:mail-search",
        icon: IconData::LUCIDE_MAIL_SEARCH,
        words: &[MappedWord {
            hanzi: "查找",
            pinyin: "chá zhǎo",
            gloss: "search mail",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:mails",
        icon: IconData::LUCIDE_MAILS,
        words: &[MappedWord {
            hanzi: "邮件",
            pinyin: "yóu jiàn",
            gloss: "mail",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:broadcast-pin",
        icon: IconData::BOOTSTRAP_BROADCAST_PIN,
        words: &[MappedWord {
            hanzi: "广播",
            pinyin: "guǎng bō",
            gloss: "broadcast",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:comment-discussion-24",
        icon: IconData::OCTICONS_COMMENT_DISCUSSION_24,
        words: &[MappedWord {
            hanzi: "讨论",
            pinyin: "tǎo lùn",
            gloss: "discussion",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:badge-cc",
        icon: IconData::BOOTSTRAP_BADGE_CC,
        words: &[MappedWord {
            hanzi: "字幕",
            pinyin: "zì mù",
            gloss: "subtitles; captions",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:phone-call",
        icon: IconData::LUCIDE_PHONE_CALL,
        words: &[MappedWord {
            hanzi: "通话",
            pinyin: "tōng huà",
            gloss: "phone call",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:chat-dots",
        icon: IconData::BOOTSTRAP_CHAT_DOTS,
        words: &[MappedWord {
            hanzi: "交谈",
            pinyin: "jiāo tán",
            gloss: "converse",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:comment-discussion-16",
        icon: IconData::OCTICONS_COMMENT_DISCUSSION_16,
        words: &[MappedWord {
            hanzi: "讨论",
            pinyin: "tǎo lùn",
            gloss: "to discuss",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:report-24",
        icon: IconData::OCTICONS_REPORT_24,
        words: &[MappedWord {
            hanzi: "举报",
            pinyin: "jǔ bào",
            gloss: "report misconduct",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:bell-alert",
        icon: IconData::HEROICONS_OUTLINE_BELL_ALERT,
        words: &[MappedWord {
            hanzi: "警报",
            pinyin: "jǐng bào",
            gloss: "alarm",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:mic-2",
        icon: IconData::LUCIDE_MIC_2,
        words: &[MappedWord {
            hanzi: "话筒",
            pinyin: "huà tǒng",
            gloss: "microphone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:users-rectangle",
        icon: IconData::FONT_AWESOME_SOLID_USERS_RECTANGLE,
        words: &[MappedWord {
            hanzi: "会议",
            pinyin: "huì yì",
            gloss: "meeting",
            kind: AssociationKind::Conceptual,
        }],
    },
];
